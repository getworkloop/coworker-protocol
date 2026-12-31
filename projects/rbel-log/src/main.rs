mod pool;
mod timing;
mod graph_output;
mod room;
mod snapshot;
use rbel_host::{wire, JsonSchema, RbelHost, RbelValue as Value};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use std::io::{self, IsTerminal};
use std::{env, error::Error, path::Path, thread, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const NEXT: &str = "SELECT position, entry FROM log WHERE position > ? ORDER BY position LIMIT 1";

fn storage_args(input: Value) -> Result<Vec<String>> {
    input.items()?.iter().map(|value| Ok(value.as_text()?)).collect()
}

fn request(db: &Connection, args: &[String]) -> Result<Value> {
    let [op, cursor, rest @ ..] = args else {
        return Err("missing log operation or position".into());
    };
    let after = cursor.parse::<i64>()?;
    if after < 0 {
        return Err("negative log position".into());
    }
    match (op.as_str(), rest) {
        ("append", [entry]) => {
            // Acquire the write lock before comparing the caller's position.
            let tx = rusqlite::Transaction::new_unchecked(db, TransactionBehavior::Immediate)?;
            let head: i64 =
                tx.query_row("SELECT coalesce(max(position),0) FROM log", [], |row| {
                    row.get(0)
                })?;
            if head != after {
                return Ok(Value::text("stale"));
            }
            let next = head.checked_add(1).ok_or("log is full")?;
            tx.execute(
                "INSERT INTO log(position, entry) VALUES (?, ?)",
                params![next, entry],
            )?;
            tx.commit()?;
            Ok(Value::text(&next.to_string()))
        }
        ("read" | "follow", []) => {
            loop {
                // Release the read transaction before waiting, including at the live edge.
                let timer = rbel_host::timing::start(rbel_host::timing::Stage::HistoryRead);
                let next = db
                    .query_row(NEXT, [after], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                    })
                    .optional()?;
                drop(timer);
                if let Some((pos, entry)) = next {
                    return Ok(Value::list(vec![
                        Value::text(&pos.to_string()),
                        Value::text(&entry),
                    ]));
                }
                if op == "read" {
                    return Ok(Value::list(Vec::new()));
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
        _ => Err("invalid log request".into()),
    }
}

fn string_list_schema() -> std::result::Result<JsonSchema, String> {
    let kind = |name: &str| Value::list(vec![Value::text("type"), Value::text(name)]);
    JsonSchema::read(&Value::list(vec![
        kind("array"),
        Value::list(vec![Value::text("items"), Value::list(vec![kind("string")])]),
    ]))
}

// A project can durably choose a value once, independently of its reply.
// Concurrent or restarted writers all receive the winning value.
fn records(db: &Connection, input: Value) -> Result<Value> {
    let args = input.items()?;
    let [op, collection, rest @ ..] = args.as_slice() else {
        return Err("missing record operation or collection".into());
    };
    db.execute_batch("CREATE TABLE IF NOT EXISTS records (
        collection TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL,
        UNIQUE(collection, key)
    ) STRICT;")?;
    let op = op.as_text()?;
    let collection = collection.as_text()?;
    match (op.as_str(), rest) {
        ("list", []) => {
            let mut stmt = db.prepare("SELECT value FROM records WHERE collection=? ORDER BY rowid")?;
            let rows = stmt.query_map([collection], |row| row.get::<_, String>(0))?;
            let mut values = Vec::new();
            for row in rows {
                values.push(Value::text(&row?));
            }
            Ok(Value::list(values))
        }
        ("get" | "get-list", [key]) | ("put" | "put-list", [key, _]) => {
            let key = key.as_text()?;
            // Earlier projects stored lists as JSON text. Decode the winning
            // row even if another worker committed it before this put.
            let schema = op.ends_with("-list").then(string_list_schema).transpose()?;

            if let [_, value] = rest {
                let value = match &schema {
                    Some(schema) => schema.encode(value)?,
                    None => value.as_text()?,
                };
                db.execute(
                    "INSERT INTO records(collection,key,value) VALUES (?,?,?)
                     ON CONFLICT(collection,key) DO NOTHING",
                    params![collection, key, value],
                )?;
            }
            let value = db.query_row(
                "SELECT value FROM records WHERE collection=? AND key=?",
                params![collection, key],
                |row| row.get::<_, String>(0),
            ).optional()?;
            match (value, schema) {
                (None, _) => Ok(Value::symbol("null")),
                (Some(text), Some(schema)) => Ok(schema.decode(&text)?),
                (Some(text), None) => Ok(Value::text(&text)),
            }
        }
        _ => Err("invalid record request".into()),
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().collect();
    if args.get(1).is_some_and(|a| a == "--project-pool") {
        return pool::run(&args[2..]);
    }
    let reader = args.get(1).is_some_and(|arg| arg == "--project-reader");
    let graph_cli = args.get(1).is_some_and(|arg| arg == "--graph");
    let json_output = graph_cli && args.get(3).is_some_and(|arg| arg == "--json");
    let rbel_output = graph_cli && args.get(3).is_some_and(|arg| arg == "--rbel");
    let command_index = if json_output || rbel_output { 4 } else { 3 };
    let (path, document, startup) = match args.as_slice() {
        [_, _, database, ..] if graph_cli && args.get(command_index).is_some_and(|cmd| cmd == "graph") => {
            if !Path::new("cwr.rbel.md").is_file() {
                return Err("run in a trusted graph project containing cwr.rbel.md".into());
            }
            (database.into(), None, String::new())
        }
        [_, flag, ..] if flag == "--graph" => {
            return Err("usage: cwr --graph DATABASE [--json | --rbel] graph run FILE | list-coworkers | show-coworker NAME | duplicate-coworker --name NAME --from SOURCE | edit-coworker --name NAME [--default REF] [--instructions TEXT] [--model MODEL]".into());
        }
        [_, flag, file] if flag == "--benchmark" => {
            RbelHost::benchmark(file.to_str().ok_or("expected UTF-8 benchmark path")?)?;
            return Ok(());
        }
        [_, flag, directory, database, args @ ..] if (flag == "--project" || reader) && args.len() <= 1 => {
            let entry = if reader { "project/open-reader" } else { "project/open" };
            let mut startup = format!("({entry})");
            if let Some(arg) = args.first() {
                let role = arg.to_str().ok_or("invalid role")?;
                if role.is_empty() || !role.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
                    return Err("expected a role name".into());
                }
                startup = format!("({entry} (text-to-symbol \"{role}\"))");
            }
            let root = Path::new(directory);
            if !root.join("cwr.rbel.md").is_file() {
                return Err(format!("missing {}/cwr.rbel.md", root.display()).into());
            }
            let db = env::current_dir()?.join(database);
            env::set_current_dir(root)?;
            (db, None, startup)
        }
        [_, database, document] if !reader => (database.into(), Some(Path::new(document)), String::new()),
        _ => return Err("usage: rbel-log --benchmark FILE | --project-reader DIR DATABASE [ROLE] | rbel-log DATABASE DOCUMENT.rbel.md | --project DIR DATABASE [ROLE]".into()),
    };
    let _report = RbelHost::planner_report();
    timing::install();
    if reader {
        // No schema setup, write lock, recovery or interactive expression input.
        let db = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        db.busy_timeout(Duration::from_secs(5))?;
        let mut host = RbelHost::new()?;
        initialize(&mut host, db, None, &startup)?;
        return read_turns(host);
    }
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS log (
        position INTEGER PRIMARY KEY, entry TEXT NOT NULL
    ) STRICT;",
    )?;
    if graph_cli {
        let mut host = RbelHost::new()?;
        initialize(&mut host, db, None, &startup)?;
        let command = &args[command_index + 1..];
        if command.first().is_some_and(|arg| arg == "run") {
            let [_, file] = command else {
                return Err("usage: cwr --graph DATABASE graph run FILE".into());
            };
            let source = std::fs::read_to_string(file)?;
            let reply = host.eval_text_value("graph-terminal/run-file", &source)?;
            println!("{}", graph_output::render(&reply, rbel_output)?);
            return Ok(());
        }
        host.eval_value("(do (set graph-args nil) \"ok\")")?;
        for arg in command {
            host.eval_text_value(
                "(fn (arg) (set graph-args (bel/cons arg graph-args)) \"ok\")",
                arg.to_str().ok_or("expected UTF-8 arguments")?,
            )?;
        }
        let structured = json_output || rbel_output;
        let reply = host.eval_value(if structured {
            "(graph-terminal/run (reverse graph-args) t)"
        } else {
            "(graph-terminal/run (reverse graph-args) nil)"
        })?;
        if !structured && reply.is_text() {
            println!("{}", reply.as_text()?);
        } else {
            println!("{}", graph_output::render(&reply, rbel_output)?);
        }
        return Ok(());
    }
    if document.is_none() && io::stdin().is_terminal() {
        RbelHost::run_repl(|host| initialize(host, db, None, &startup))?;
        return Ok(());
    }
    let mut host = RbelHost::new()?;
    initialize(&mut host, db, document, &startup)?;
    if document.is_none() {
        for line in io::stdin().lines() {
            let line = line?;
            if !line.trim().is_empty() {
                println!("=> {}", host.eval_printed(&line)?);
            }
        }
    }
    Ok(())
}

// Each turn enters a fixed project handler. Only the project decodes pipe
// data. Suspensions keep the reader's graph private to this evaluation.
fn read_turns(mut host: RbelHost) -> Result<()> {
    use rbel_host::{processes::Processes, Event};
    use std::num::NonZeroUsize;
    let mut runtime = Processes::new(NonZeroUsize::MIN, NonZeroUsize::new(32_768).unwrap(), 0, 0);
    loop {
        runtime.submit(host.start_evaluation("(project/read-turn)")?, None)?;
        loop {
            match runtime.tick().ok_or("reader stopped")?.1 {
                Event::Suspended => thread::yield_now(),
                Event::ExpressionComplete(reader, result) => {
                    if result.as_symbol() != Some("t") { return Ok(()); }
                    host = *reader;
                    break;
                }
                Event::Failed(error) => return Err(error.into()),
                _ => return Err("unexpected reader event".into()),
            }
        }
    }
}

fn initialize(
    host: &mut RbelHost,
    db: Connection,
    document: Option<&Path>,
    startup: &str,
) -> std::result::Result<(), String> {
    let read_only = db.is_readonly(rusqlite::MAIN_DB).map_err(|e| e.to_string())?;
    let db = std::rc::Rc::new(db);
    wire::bind(host);
    room::bind(host);
    if document.is_none() && !read_only {
        let store = db.clone();
        host.bind_value("records", move |input| {
            records(&store, input).map_err(|e| e.to_string())
        });
    }
    let cache_db = db.clone();
    host.bind_value("log", move |input| {
        storage_args(input)
            .and_then(|args| request(&db, &args))
            .map_err(|e| e.to_string())
    });
    host.load_document_source(Path::new("log.rbel.md"), include_str!("../log.rbel.md"))?;
    if let Some(document) = document {
        host.load_document(document)?;
        return Ok(());
    }
    host.load_document_source(
        Path::new("graph-log.rbel.md"),
        include_str!("../../../areas/cwr/adapters/graph-log.rbel.md"),
    )?;
    host.load_document_source(Path::new("runner.rbel.md"), include_str!("../runner.rbel.md"))?;
    if let Some(program) = env::var_os("RBEL_MODEL").filter(|_| !read_only) {
        if !Path::new(&program).is_absolute() {
            return Err("RBEL_MODEL requires an absolute executable path".into());
        }
        // Only the executable sees JSON. Both pipes carry a list of strings.
        let texts = string_list_schema()?;
        host.bind_value("model", move |input| {
            use std::io::Write;
            use std::process::{Command, Stdio};
            let input = texts.encode(&input)?;
            let mut child = Command::new(&program)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
                .map_err(|e| format!("starting model: {e}"))?;
            let sent = child.stdin.take().unwrap().write_all(input.as_bytes());
            let output = child.wait_with_output().map_err(|e| e.to_string())?;
            if !output.status.success() {
                return Err(format!("model exited with {}", output.status));
            }
            sent.map_err(|e| e.to_string())?;
            let reply = std::str::from_utf8(&output.stdout).map_err(|e| e.to_string())?;
            texts.decode(reply)
        });
    }
    if startup.is_empty() {
        host.load_document_source(
            Path::new("graph-terminal.rbel.md"),
            include_str!("../../../areas/cwr/adapters/graph-terminal.rbel.md"),
        )?;
        host.load_document(Path::new("cwr.rbel.md"))?;
        return Ok(());
    }
    host.load_document(Path::new("cwr.rbel.md"))?;
    let startup = if startup == r#"(project/open (text-to-symbol "launch"))"# {
        snapshot::install(host, cache_db).unwrap_or(startup)
    } else { startup };
    host.eval_printed(startup)?;
    Ok(())
}

#[cfg(test)]
mod profile;

#[test]
fn record_lists_preserve_existing_decisions() -> Result<()> {
    let db = Connection::open_in_memory()?;
    let request = |op: &str, key: &str, item: Option<Value>| {
        let mut args = vec![Value::text(op), Value::text("routes"), Value::text(key)];
        args.extend(item);
        records(&db, Value::list(args))
    };
    assert_eq!(request("get-list", "a", None)?.as_symbol(), Some("null"));
    request("put", "a", Some(Value::text(r#"["docs"]"#)))?;
    let choice = || Value::list(vec![Value::text("task"), Value::text("buy milk")]);
    let winner = request("put-list", "a", Some(choice()))?;
    assert_eq!(storage_args(winner)?, ["docs"]);
    assert_eq!(storage_args(request("get-list", "a", None)?)?, ["docs"]);
    request("put-list", "b", Some(choice()))?;
    assert_eq!(request("get", "b", None)?.as_text()?, r#"["task","buy milk"]"#);
    request("put", "c", Some(Value::text("[false]")))?;
    assert!(request("get-list", "c", None).is_err());
    Ok(())
}
