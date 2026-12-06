//! Native host for an RBel REPL's independent Codex conversations.
#[path = "../../rbel-bootstrap/adapter_frame.rs"]
mod adapter_frame;

use serde_json::{json, Value};
use std::io::{self, BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SETUP: Duration = Duration::from_secs(30);
const FIRST_RESPONSE: Duration = Duration::from_secs(8);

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
                "clientInfo": {"name": "rbel_codex", "title": "RBel", "version": "0.1.0"},
                "capabilities": {"experimentalApi": true}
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

    fn open_thread(&mut self, cwd: &std::path::Path, tools: &Value) -> Result<String> {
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
            "approvalPolicy": "never", "sandbox": "read-only", "dynamicTools": tools,
            "config": {"features.shell_tool": false, "features.unified_exec": false, "web_search": "disabled"}
        }))?;
        Ok(result["thread"]["id"]
            .as_str()
            .ok_or("Codex returned no thread ID")?
            .to_owned())
    }

    fn turn(&mut self, thread: &str, prompt: &str, tools: &Value, input: &mut impl io::Read, output: &mut impl Write) -> Result<String> {
        let id = self.request(
            "turn/start",
            json!({
                "threadId": thread,
                "input": [{"type": "text", "text": prompt, "text_elements": []}],
                "outputSchema": {
                    "type": "object", "additionalProperties": false,
                    "properties": {"reply": {"type": "string"}, "notes": {"type": "string"}},
                    "required": ["reply", "notes"]
                }
            }),
        )?;
        let first_response = Instant::now() + FIRST_RESPONSE;
        let mut announced = false;
        let mut turn = None;
        let mut finished = None;
        let mut replies = std::collections::HashMap::new();
        let mut early_tool_calls = std::collections::VecDeque::new();
        // Notifications and tool requests can arrive before the turn/start response.
        while turn.is_none() || finished.is_none() || !early_tool_calls.is_empty() {
            let queued = if turn.is_some() { early_tool_calls.pop_front() } else { None };
            let message = if let Some(message) = queued {
                message
            } else if announced {
                self.events.recv().map_err(|_| "Codex app-server closed stdout")??
            } else {
                match self.events.recv_timeout(first_response.saturating_duration_since(Instant::now())) {
                    Ok(message) => message?,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        progress(output, "I’m working through what happens next.")?;
                        announced = true;
                        continue;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => return Err("Codex app-server closed stdout".into()),
                }
            };
            if message.get("method").is_none() && message["id"].as_u64() == Some(id) {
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
                Some("item/tool/call") => {
                    let Some(active_turn) = turn.as_deref() else {
                        early_tool_calls.push_back(message);
                        continue;
                    };
                    if params["turnId"].as_str() != Some(active_turn) {
                        self.send(json!({"id": message["id"], "result": {
                            "success": false, "contentItems": [
                                {"type": "inputText", "text": "Tool call does not belong to the active turn"}
                            ]
                        }}))?;
                        continue;
                    }
                    let call_id = params["callId"].as_str().ok_or("missing tool call ID")?;
                    let tool = params["tool"].as_str().ok_or("missing tool name")?;
                    let namespace = params["namespace"].as_str();
                    let name = namespace.map_or_else(|| tool.to_owned(), |ns| format!("{ns}.{tool}"));
                    let declared = tools.as_array().into_iter().flatten().any(|spec| {
                        match namespace {
                            Some(ns) => spec["type"] == "namespace" && spec["name"] == ns
                                && spec["tools"].as_array().into_iter().flatten().any(|entry| entry["name"] == tool),
                            None => spec["type"] == "function" && spec["name"] == tool,
                        }
                    });
                    let fields = params["arguments"].as_object().and_then(|arguments| {
                        let mut fields = Vec::with_capacity(arguments.len() * 2);
                        for (name, value) in arguments {
                            if !value.is_i64() && !value.is_u64() {
                                return None;
                            }
                            fields.push(name.clone());
                            fields.push(value.to_string());
                        }
                        Some(fields)
                    });
                    let (success, text) = match (declared, fields) {
                        (true, Some(fields)) => {
                            output.write_all(&[3])?;
                            adapter_frame::write(output, &name)?;
                            adapter_frame::write(output, call_id)?;
                            adapter_frame::write_fields(output, &fields)?;
                            let mut status = [0];
                            input.read_exact(&mut status)?;
                            if status[0] > 1 {
                                return Err("invalid tool result status".into());
                            }
                            (status[0] == 0, adapter_frame::required(input)?)
                        }
                        (true, None) => (false, "Expected an object with integer arguments".into()),
                        (false, _) => (false, "Tool is unavailable for this turn".into()),
                    };
                    self.send(json!({"id": message["id"], "result": {
                        "success": success, "contentItems": [{"type": "inputText", "text": text}]
                    }}))?;
                }
                Some("item/completed") => {
                    let item = &params["item"];
                    if item["type"] == "agentMessage" && item["phase"] == "commentary" {
                        if let Some(text) = item["text"].as_str().filter(|text| !text.trim().is_empty()) {
                            progress(output, text)?;
                            announced = true;
                        }
                    }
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

fn progress(output: &mut impl Write, text: &str) -> Result<()> {
    output.write_all(&[2])?;
    adapter_frame::write(output, text)?;
    Ok(())
}

struct Adventure {
    thread: String,
    // Each running adventure owns an evolving private RBel Markdown file. Saved games
    // across evaluator restarts remain a separate persistence milestone.
    directory: tempfile::TempDir,
}

fn serve(input: &mut impl io::Read, output: &mut impl Write) -> Result<()> {
    let mut session = None;
    let mut threads = std::collections::HashMap::new();
    while let Some(mut key) = adapter_frame::read(input)? {
        let tools = if key == adapter_frame::TOOL_TURN {
            let fields = adapter_frame::read_fields(input)?;
            key = adapter_frame::required(input)?;
            let [name, properties @ ..] = fields.as_slice() else {
                return Err("missing tool name".into());
            };
            if properties.len() % 3 != 0 {
                return Err("invalid tool properties".into());
            }
            let mut schema = serde_json::Map::new();
            let mut required = Vec::new();
            for field in properties.chunks_exact(3) {
                let minimum = field[1].parse::<i64>()?;
                match field[2].as_str() {
                    "required" => required.push(&field[0]),
                    "optional" => {}
                    _ => return Err("invalid property presence".into()),
                }
                if schema.insert(field[0].clone(), json!({"type": "integer", "minimum": minimum})).is_some() {
                    return Err("duplicate tool property".into());
                }
            }
            json!([{"type": "namespace", "name": "cwp", "description": "Coworker Protocol actions",
                "tools": [{"type": "function", "name": name, "description": "Run the declared coworker action",
                    "inputSchema": {"type": "object", "properties": schema, "required": required, "additionalProperties": false}}]}])
        } else {
            json!([])
        };
        let prompt = adapter_frame::read(input)?.ok_or("missing Codex prompt frame")?;
        let reply = (|| -> Result<String> {
            let thread_key = (key, tools.to_string());
            if !threads.contains_key(&thread_key) {
                progress(output, "I’m working through what happens next.")?;
            }
            if session.is_none() {
                let cwd = tempfile::tempdir()?;
                let server = Server::start()?;
                session = Some((server, cwd));
            }
            let (server, cwd) = session.as_mut().unwrap();
            let thread = match threads.entry(thread_key) {
                std::collections::hash_map::Entry::Occupied(entry) => entry.into_mut(),
                std::collections::hash_map::Entry::Vacant(entry) => {
                    entry.insert(Adventure {
                        thread: server.open_thread(cwd.path(), &tools)?,
                        directory: tempfile::tempdir()?,
                    })
                }
            };
            let notes_path = thread.directory.path().join("gm-notes.rbel.md");
            let notes = match std::fs::read_to_string(&notes_path) {
                Ok(notes) => notes,
                Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
                Err(error) => return Err(error.into()),
            };
            let prompt = format!("{prompt}\nPrivate gm-notes.rbel.md (brief summary of earlier play):\n{notes}\nContinue this same adventure. Give brief player-facing commentary promptly when needed, without revealing private notes. Return JSON with reply (player-facing narration) and notes (the complete updated private gm-notes.rbel.md document as a string). Use Markdown prose and, when convenient, RBel data structures in fenced rbel code blocks (for example, a quoted association list assigned with set). Keep brief campaign notes for major changes that will matter in future scenes. Summarize the lasting consequence, without recording each action or roll. Update or replace outdated notes. When nothing significant changed, return the existing notes unchanged. Retain important secrets. Notes summarize earlier play. Later events in the supplied conversation, including replies from person or software GMs, advance that state and take precedence when they conflict. Use those events directly without requiring another notes entry. Do not undo a completed event merely because the previous notes predate it. Never include private notes in reply.");
            let result = server.turn(&thread.thread, &prompt, &tools, input, output)?;
            let result: Value = serde_json::from_str(&result)?;
            let reply = result["reply"].as_str().filter(|text| !text.trim().is_empty())
                .ok_or("Codex returned no player reply")?;
            let notes = result["notes"].as_str().ok_or("Codex returned no GM notes")?;
            let mut replacement = tempfile::NamedTempFile::new_in(thread.directory.path())?;
            replacement.write_all(notes.as_bytes())?;
            replacement.persist(&notes_path)?;
            Ok(reply.to_owned())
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
