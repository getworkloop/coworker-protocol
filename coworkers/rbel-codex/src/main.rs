//! Native host for one RBel REPL's Codex conversation.
#[path = "../../rbel-bootstrap/adapter_frame.rs"]
mod adapter_frame;

use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SETUP: Duration = Duration::from_secs(30);
const TURN: Duration = Duration::from_secs(120);

struct Server {
    child: Child,
    input: ChildStdin,
    events: Receiver<std::result::Result<Value, String>>,
    next_id: u64,
}

impl Server {
    fn start() -> Result<Self> {
        let executable = std::env::var_os("RBEL_CODEX").unwrap_or_else(|| "codex".into());
        let mut child = Command::new(executable)
            .args(["app-server", "--listen", "stdio://"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = child.stdin.take().unwrap();
        let output = child.stdout.take().unwrap();
        let (send, events) = mpsc::sync_channel(32);
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let message = line.map_err(|error| error.to_string()).and_then(|line| {
                    serde_json::from_str(&line).map_err(|error| error.to_string())
                });
                if send.send(message).is_err() {
                    break;
                }
            }
        });
        let mut server = Self {
            child,
            input,
            events,
            next_id: 1,
        };
        server.call(
            "initialize",
            json!({
                "clientInfo": {"name": "rbel_codex", "title": "RBel", "version": "0.1.0"}
            }),
        )?;
        server.send(json!({"method": "initialized"}))?;
        Ok(server)
    }

    fn send(&mut self, message: Value) -> Result<()> {
        serde_json::to_writer(&mut self.input, &message)?;
        self.input.write_all(b"\n")?;
        self.input.flush()?;
        Ok(())
    }

    fn request(&mut self, method: &str, params: Value) -> Result<u64> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(json!({"id": id, "method": method, "params": params}))?;
        Ok(id)
    }

    fn next(&self, deadline: Instant) -> Result<Value> {
        match self
            .events
            .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        {
            Ok(message) => message.map_err(Into::into),
            Err(mpsc::RecvTimeoutError::Timeout) => Err("Codex app-server timed out".into()),
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                Err("Codex app-server closed stdout".into())
            }
        }
    }

    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        let id = self.request(method, params)?;
        let deadline = Instant::now() + SETUP;
        loop {
            let message = self.next(deadline)?;
            if message["id"].as_u64() == Some(id) {
                return rpc_result(&message).cloned();
            }
        }
    }

    fn open_thread(&mut self, cwd: &std::path::Path) -> Result<String> {
        let models = self.call("model/list", json!({}))?;
        let model = models["data"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|model| model["isDefault"].as_bool() == Some(true))
            .and_then(|model| model["model"].as_str())
            .ok_or("Codex did not advertise a default model")?;
        let result = self.call("thread/start", json!({
            "cwd": cwd, "model": model, "ephemeral": true,
            "approvalPolicy": "never", "sandbox": "read-only",
            "config": {"features.shell_tool": false, "features.unified_exec": false, "web_search": "disabled"}
        }))?;
        Ok(result["thread"]["id"]
            .as_str()
            .ok_or("Codex returned no thread ID")?
            .to_owned())
    }

    fn turn(&mut self, thread: &str, prompt: &str) -> Result<String> {
        let id = self.request(
            "turn/start",
            json!({
                "threadId": thread,
                "input": [{"type": "text", "text": prompt, "text_elements": []}]
            }),
        )?;
        let deadline = Instant::now() + TURN;
        let mut turn = None;
        let mut finished = None;
        let mut replies = std::collections::HashMap::new();
        // A completion notification can arrive before the turn/start response.
        while turn.is_none() || finished.is_none() {
            let message = self.next(deadline)?;
            if message["id"].as_u64() == Some(id) {
                turn = Some(
                    rpc_result(&message)?["turn"]["id"]
                        .as_str()
                        .ok_or("Codex returned no turn ID")?
                        .to_owned(),
                );
            }
            let params = &message["params"];
            if params["threadId"].as_str() != Some(thread) {
                continue;
            }
            match message["method"].as_str() {
                Some("item/completed") => {
                    let item = &params["item"];
                    if item["type"] == "agentMessage" && item["phase"] != "commentary" {
                        if let (Some(turn), Some(text)) =
                            (params["turnId"].as_str(), item["text"].as_str())
                        {
                            replies.insert(turn.to_owned(), text.to_owned());
                        }
                    }
                }
                Some("turn/completed") => finished = Some(params["turn"].clone()),
                _ => {}
            }
        }
        let turn = turn.unwrap();
        let finished = finished.unwrap();
        if finished["id"].as_str() != Some(&turn) || finished["status"] != "completed" {
            return Err(format!("Codex turn did not complete: {finished}").into());
        }
        replies
            .remove(&turn)
            .filter(|text| !text.trim().is_empty())
            .ok_or_else(|| "Codex completed without a reply".into())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn rpc_result(message: &Value) -> Result<&Value> {
    message
        .get("result")
        .ok_or_else(|| format!("Codex request failed: {}", message["error"]).into())
}

fn serve(input: &mut impl io::Read, output: &mut impl Write) -> Result<()> {
    let mut session = None;
    while let Some(prompt) = adapter_frame::read(input)? {
        let reply = (|| -> Result<String> {
            if session.is_none() {
                let cwd = tempfile::tempdir()?;
                let mut server = Server::start()?;
                let thread = server.open_thread(cwd.path())?;
                session = Some((server, thread, cwd));
            }
            let (server, thread, _) = session.as_mut().unwrap();
            server.turn(thread, &prompt)
        })();
        match reply {
            Ok(text) => {
                output.write_all(&[0])?;
                adapter_frame::write(output, &text)?;
            }
            Err(error) => {
                output.write_all(&[1])?;
                adapter_frame::write(output, &error.to_string())?;
                return Ok(());
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    serve(&mut io::stdin().lock(), &mut io::stdout().lock())
}
