// Each turn runs in a separate process group. Interrupting it leaves the
// terminal loop alive and releases the worker's graph and response locks.
use cwp_db::serde_json;
use rbel_host::RbelHost;
use std::{
    env,
    io::{self, IsTerminal, Write},
    os::unix::process::CommandExt,
    process::{Command, Stdio},
    sync::atomic::{AtomicI32, Ordering},
};

const SIGINT: i32 = 2;
static WORKER: AtomicI32 = AtomicI32::new(0);
extern "C" {
    fn signal(sig: i32, handler: extern "C" fn(i32)) -> usize;
    fn kill(pid: i32, sig: i32) -> i32;
}

extern "C" fn interrupt(_: i32) {
    let pid = WORKER.load(Ordering::Relaxed);
    if pid > 0 {
        // kill is async-signal-safe. A negative PID addresses the entire group.
        unsafe {
            kill(-pid, SIGINT);
        }
    }
}

fn turn(line: &str) -> io::Result<()> {
    let mut child = Command::new(env::current_exe()?)
        .args(["assistant", "chat"])
        .env("CWR_CHAT_WORKER", "1")
        .process_group(0)
        .stdin(Stdio::piped())
        .spawn()?;
    WORKER.store(child.id() as i32, Ordering::Relaxed);
    let sent = child.stdin.take().unwrap().write_all(line.as_bytes());
    let status = child.wait();
    WORKER.store(0, Ordering::Relaxed);
    use std::os::unix::process::ExitStatusExt;
    if status?.signal() == Some(SIGINT) {
        eprintln!("\nInterrupted. Use /history to check for an unfinished reply.");
    } else {
        sent?;
    }
    Ok(())
}

pub fn run() -> io::Result<()> {
    // exec restores the default SIGINT disposition in the worker.
    if unsafe { signal(SIGINT, interrupt) } == usize::MAX {
        return Err(io::Error::last_os_error());
    }
    eprintln!("Hello Assistant · /history · /quit · Ctrl-C interrupts a reply");
    turn("/history")?;
    let stdin = io::stdin();
    loop {
        if stdin.is_terminal() {
            eprint!("you> ");
        }
        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 || line.trim() == "/quit" {
            return Ok(());
        }
        if !line.trim().is_empty() {
            turn(line.trim_end_matches(['\r', '\n']))?;
        }
    }
}

pub fn worker(mut host: RbelHost) -> Result<bool, String> {
    env::remove_var("CWR_CHAT_WORKER");
    let line = io::read_to_string(io::stdin()).map_err(|e| e.to_string())?;
    let history = line == "/history";
    let retry = line.strip_prefix("/retry ");
    if line == "/retry" || retry.is_some_and(|s| s.parse::<u64>().is_err()) {
        return Err("use /retry NUMBER from /history".into());
    }
    host.eval_json("(chat/open)")?;
    let graph = match super::storage::Graph::select(None, !history && retry.is_none()) {
        Ok(graph) => graph,
        Err(e) if history && e.to_string() == super::storage::UNBOUND => return Ok(true),
        Err(e) => return Err(e.to_string()),
    };
    graph.attach(&mut host);
    let buffer = std::cell::RefCell::new(String::new());
    host.bind("cwr.stream", move |input| {
        let mut streamed = buffer.borrow_mut();
        let (done, text): (bool, String) =
            serde_json::from_str(input).map_err(|e| e.to_string())?;
        let mut out = io::stdout().lock();
        if done {
            // Some providers send only a final item. Others stream a
            // progress message followed by the full answer.
            let rest = if streamed.ends_with(&text) {
                ""
            } else if let Some(suffix) = text.strip_prefix(streamed.as_str()) {
                suffix
            } else {
                writeln!(out).map_err(|e| e.to_string())?;
                &text
            };
            writeln!(out, "{rest}").map_err(|e| e.to_string())?;
        } else {
            streamed.push_str(&text);
            write!(out, "{text}").map_err(|e| e.to_string())?;
        }
        out.flush().map_err(|e| e.to_string())?;
        Ok("true".into())
    });
    if history {
        host.eval_json("(chat/show)")?;
    } else if let Some(id) = retry {
        host.eval_text_json("chat/retry", id)?;
    } else {
        host.eval_text_json("chat/ask-line", &line)?;
    }
    Ok(true)
}
