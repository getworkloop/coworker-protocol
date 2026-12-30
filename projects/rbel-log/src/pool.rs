//! Bounded read-only processes. The scheduler owns each pipe from pin through
//! reply. Blocking I/O runs off the scheduler thread, one driver per reader.
use super::Result;
use rbel_host::{Event, HostScheduler, RbelHost, RbelValue, ReplyToken, Request, RequestId};
use std::{
    collections::HashMap,
    ffi::OsString,
    io::{self, BufRead, BufReader, Write},
    num::NonZeroUsize,
    process::{Child, Command, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

enum Message {
    Read(String),
    Reply(ReplyToken, String),
    Stop,
}

struct Driver {
    child: Child,
    tx: mpsc::Sender<(ReplyToken, String)>,
}
impl Drop for Driver {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

struct Job {
    id: u64,
    driver: Driver,
    deadline: Instant,
}

fn open(args: &[OsString], events: mpsc::SyncSender<Message>) -> Result<(Driver, RbelHost)> {
    let mut child = Command::new(std::env::current_exe()?)
        .arg("--project-reader")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut writer = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    if lines.next().transpose()?.as_deref() != Some("(ready)") {
        return Err("reader startup failed".into());
    }
    let (tx, rx) = mpsc::channel::<(ReplyToken, String)>();
    thread::spawn(move || {
        for (token, line) in rx {
            if writeln!(writer, "{line}").is_err() {
                break;
            }
            let Some(Ok(reply)) = lines.next() else { break };
            if events.send(Message::Reply(token, reply)).is_err() {
                break;
            }
        }
        let _ = events.send(Message::Stop);
    });
    let mut host = RbelHost::new()?;
    host.bind_request("reader/exchange");
    Ok((Driver { child, tx }, host))
}

// Only this fixed expression is evaluated. A pin mismatch must never run
// the query against a newer graph than the requested prefix.
const READ: &str = r#"
(let pin (rbel/capability "reader/exchange" "(pin)")
  (if (= pin (rbel/capability "reader/expected" nil))
      (rbel/capability "reader/exchange" (rbel/capability "reader/command" nil))
      "busy"))"#;

pub(super) fn run(args: &[OsString]) -> Result<()> {
    let (tx, rx) = mpsc::sync_channel(16);
    let mut idle = vec![open(args, tx.clone())?, open(args, tx.clone())?];
    let mut jobs = HashMap::<RequestId, Job>::new();
    let mut scheduler = HostScheduler::new(
        NonZeroUsize::new(idle.len()).unwrap(),
        NonZeroUsize::new(256).unwrap(),
    );
    let mut symbols = RbelHost::new()?;
    println!("ready {} {}", idle[1].0.child.id(), idle[0].0.child.id());
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(|l| l.ok()) {
            if tx.send(Message::Read(line)).is_err() {
                return;
            }
        }
        let _ = tx.send(Message::Stop);
    });
    loop {
        // On a broken or wedged pipe drop both children. The caller sees
        // EOF and retires pending reads before falling back to the writer.
        let message = match jobs.values().map(|job| job.deadline).min() {
            None => rx.recv()?,
            Some(end) => rx.recv_timeout(
                end.checked_duration_since(Instant::now())
                    .ok_or("reader timeout")?,
            )?,
        };
        match message {
            Message::Stop => return Ok(()),
            Message::Reply(token, value) => {
                if !scheduler.reply(token, Ok(value)) {
                    return Err("unexpected reader reply".into());
                }
            }
            Message::Read(line) => {
                let mut fields = line.splitn(3, ' ');
                let id = fields.next().unwrap().parse::<u64>()?;
                let position = fields.next().ok_or("missing position")?.parse::<u64>()?;
                let command = fields.next().ok_or("missing command")?.to_owned();
                let Some((driver, mut host)) = idle.pop() else {
                    println!("{id} busy");
                    continue;
                };
                let expected = format!("(pin {position})");
                host.bind_value("reader/expected", move |_| Ok(RbelValue::text(&expected)));
                host.bind_value("reader/command", move |_| Ok(RbelValue::text(&command)));
                let request = Request::Expression(host.start_evaluation(READ)?);
                let key = scheduler
                    .submit(request)
                    .map_err(|_| "reader admission failed")?;
                jobs.insert(
                    key,
                    Job {
                        id,
                        driver,
                        deadline: Instant::now() + Duration::from_secs(60),
                    },
                );
            }
        }
        while let Some((key, event)) = scheduler.run_one(&mut symbols) {
            match event {
                Event::Waiting { token, input, .. } => jobs[&key].driver.tx.send((token, input))?,
                Event::Suspended => (),
                Event::ExpressionComplete(host, result) => {
                    let Job { id, driver, .. } = jobs.remove(&key).unwrap();
                    idle.push((driver, *host));
                    println!("{id} {}", result.as_text()?);
                }
                Event::Failed(e) => return Err(e.into()),
                _ => return Err("unexpected reader event".into()),
            }
        }
    }
}
