mod chat;
mod storage;
use rbel_host::RbelHost;
use std::{env, path::Path, process::ExitCode};

fn run() -> Result<bool, String> {
    let project = Path::new("cwr.rbel.md");
    if !project.is_file() {
        return Err("run in a trusted project root containing cwr.rbel.md".into());
    }
    let mut host = RbelHost::new()?;
    host.load_document_source(
        Path::new("terminal.rbel.md"),
        include_str!("../../areas/cwr/adapters/terminal.rbel.md"),
    )?;
    // The example CI action can launch the ordinary RBel interpreter.
    let rbel = env::var("RBEL").unwrap_or_else(|_| {
        env::current_exe()
            .ok()
            .map(|exe| exe.with_file_name("cwr-rbel"))
            .filter(|path| path.is_file())
            .and_then(|path| path.into_os_string().into_string().ok())
            .unwrap_or_else(|| "rbel".into())
    });
    host.eval_text_json(
        "(fn (path) (xdr (get 'rbel/executable globe id) path) \"ok\")",
        &rbel,
    )?;
    host.load_document(project)
        .map_err(|e| format!("cwr.rbel.md: {e}"))?;
    let argv = env::args_os()
        .skip(1)
        .map(|a| a.into_string().map_err(|_| "expected UTF-8 arguments"))
        .collect::<Result<Vec<_>, _>>()?;
    let mut args = argv.as_slice();
    let json = args.first().is_some_and(|s| s == "--json");
    if json {
        args = &args[1..];
    }
    let explicit = args.first().is_some_and(|s| s == "--as");
    let actor = if explicit {
        let name = args.get(1).ok_or("expected --as COWORKER")?;
        args = &args[2..];
        name.as_str()
    } else {
        "you"
    };
    let local = Path::new("areas/cwr/adapters/local-chat.rbel.md").is_file()
        && host.eval_json("(if (get 'project/local-commands globe id) t 'false)")? == "true";
    let group = args.first().map(String::as_str).unwrap_or("");
    let help = args.len() <= 3 && args.last().is_some_and(|s| s == "--help");
    let chat = local && matches!(group, "conversation" | "assistant" | "graph");
    if explicit && !(chat || (local && help && args.len() == 1)) {
        return Err("--as selects a local conversation participant".into());
    }
    if local && !matches!(actor, "you" | "assistant") {
        return Err("invalid-session-binding".into());
    }
    if chat && !help && group == "graph" {
        let bind = match args {
            [_, cmd] if cmd == "status" => None,
            [_, cmd, flag, id] if cmd == "bind" && flag == "--id" => Some(id.as_str()),
            _ => return Err("try cwr graph --help".into()),
        };
        let graph = storage::Graph::select(bind, false).map_err(|e| e.to_string())?;
        if json {
            println!("{}", cwp_db::serde_json::json!({"id":graph.id}));
        } else {
            println!("{}", graph.id);
        }
        return Ok(true);
    }
    host.eval_json("(do (set terminal/args nil) \"ok\")")?;
    host.eval_text_json("(fn (name) (set terminal/actor name) \"ok\")", actor)?;
    for arg in args {
        host.eval_text_json("(fn (arg) (push arg terminal/args) \"ok\")", arg)?;
    }
    let flag = if json { "t" } else { "nil" };
    let status = if chat && !help {
        host.load_document(Path::new("areas/cwr/scenarios/hello-assistant.rbel.md"))?;
        host.load_document(Path::new("areas/cwr/adapters/persistence.rbel.md"))?;
        host.load_document(Path::new("areas/cwr/adapters/local-chat.rbel.md"))?;
        if matches!(args, [_, action] if group == "assistant" && action == "chat") {
            if actor != "you" {
                return Err("permission-denied".into());
            }
            if json {
                return Err("use --json assistant say for structured output".into());
            }
            if env::var_os("CWR_CHAT_WORKER").is_some() {
                return chat::worker(host);
            }
            drop(host);
            return chat::run().map(|_| true).map_err(|e| e.to_string());
        }
        let writing =
            host.eval_json("(chat/prepare terminal/actor (rev terminal/args))")? == "true";
        storage::Graph::select(None, writing)
            .map_err(|e| e.to_string())?
            .attach(&mut host);
        host.eval_json(&format!("(chat/main terminal/actor {flag})"))?
    } else {
        if local && help {
            host.eval_json(
                "(do (set terminal/extra (project/local-commands terminal/actor)) \"ok\")",
            )?;
        }
        let command = if json {
            "(cons \"--json\" (rev terminal/args))"
        } else {
            "(rev terminal/args)"
        };
        let session = if explicit {
            "nil"
        } else {
            "(cwr/open--session (project/open) 'person)"
        };
        host.eval_json(&format!("(terminal/main {session} {command})"))?
    };
    Ok(status == "\"ok\"")
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            let message = error.strip_prefix("Bel evaluator: ").unwrap_or(&error);
            let message = message
                .strip_prefix('"')
                .and_then(|text| text.strip_suffix('"'))
                .unwrap_or(message);
            eprintln!("cwr: {message}");
            ExitCode::FAILURE
        }
    }
}
