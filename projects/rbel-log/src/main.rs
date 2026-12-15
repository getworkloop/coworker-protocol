use rbel_host::RbelHost;
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde_json::{json, Value};
use std::{env, error::Error, path::Path, thread, time::Duration};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const NEXT: &str = "SELECT position, entry FROM log WHERE position > ? ORDER BY position LIMIT 1";

fn request(db: &Connection, input: &str) -> Result<Value> {
    let args: Vec<String> = serde_json::from_str(input)?;
    let [op, cursor, rest @ ..] = args.as_slice() else {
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
                return Ok(json!("stale"));
            }
            let next = head.checked_add(1).ok_or("log is full")?;
            tx.execute(
                "INSERT INTO log(position, entry) VALUES (?, ?)",
                params![next, entry],
            )?;
            tx.commit()?;
            Ok(json!(next.to_string()))
        }
        ("read" | "follow", []) => {
            loop {
                // Release the read transaction before waiting, including at the live edge.
                let next = db
                    .query_row(NEXT, [after], |row| {
                        Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
                    })
                    .optional()?;
                if let Some((pos, entry)) = next {
                    return Ok(json!([pos.to_string(), entry]));
                }
                if op == "read" {
                    return Ok(Value::Null);
                }
                thread::sleep(Duration::from_millis(20));
            }
        }
        _ => Err("invalid log request".into()),
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().collect();
    let [_, path, document] = args.as_slice() else {
        return Err("usage: rbel-log DATABASE DOCUMENT.rbel.md".into());
    };
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS log (
        position INTEGER PRIMARY KEY, entry TEXT NOT NULL
    ) STRICT;",
    )?;
    let mut host = RbelHost::new()?;
    host.bind("log", move |input| {
        request(&db, input)
            .map(|v| v.to_string())
            .map_err(|e| e.to_string())
    });
    host.load_document_source(Path::new("log.rbel.md"), include_str!("../log.rbel.md"))?;
    host.load_document(Path::new(document))?;
    Ok(())
}
