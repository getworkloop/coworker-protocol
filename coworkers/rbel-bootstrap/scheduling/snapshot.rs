//! Native CLI snapshot reads. Only bytes and cancellation flags cross threads.
//! A fresh process per job also releases cyclic evaluator graphs on every exit.
use super::*;
use crate::ReplyToken;
mod shared;
pub(crate) use shared::bind_writer;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, mpsc, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub(crate) static CLI: AtomicBool = AtomicBool::new(false);
const LIMIT: usize = 32;
const MAX_BYTES: usize = 64 << 20;

fn trace(message: impl std::fmt::Display) {
    if std::env::var_os("RBEL_SNAPSHOT_TRACE").is_some() {
        let ms = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis();
        let line = format!("{ms} snapshot {} {message}\n", std::process::id());
        let _ = std::io::stderr().write_all(line.as_bytes());
    }
}

pub(crate) fn worker() -> Result<()> {
    let index: usize = std::env::args().nth(2).and_then(|v| v.parse().ok()).ok_or("missing job")?;
    let mut bytes = Vec::new();
    std::io::stdin().take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > MAX_BYTES { return Err("image too large".into()); }
    trace(format!("restore {index}"));
    let (mut evaluator, tasks) = Evaluator::decode_startup(Document::stdin()?, &bytes)?;
    drop(bytes);
    evaluator.activate_bundled_compiler(false);
    evaluator.seal_trusted_bundled_dependencies();
    evaluator.prepare_character_guard();
    let task = proper_list(tasks)?.get(index).cloned().ok_or("bad task")?;
    trace(format!("read {index}"));
    let value = evaluator.runtime_call("bel", vec![list([list([symbol("quote"), task])])])?;
    trace(format!("done {index}"));
    let result = evaluator.encode_graph(&value, true, false)?;
    std::io::stdout().write_all(&result).map_err(|e| e.to_string())
}

struct Job {
    id: u64,
    index: usize,
    image: Arc<Vec<u8>>,
    interest: ReplyToken,
}

impl Job {
    fn run(self) -> Option<Vec<u8>> {
        let stop = || !self.interest.is_live();
        if stop() { return None }
        let mut child = Command::new(std::env::current_exe().ok()?)
            .args(["--snapshot-worker", &self.index.to_string()])
            .env_remove("RBEL_SNAPSHOT_WORKERS")
            .stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().ok()?;
        let start = Instant::now();
        let mut input = child.stdin.take()?;
        let output = child.stdout.take()?;
        let image = self.image;
        let send = std::thread::spawn(move || input.write_all(&image));
        let read = std::thread::spawn(move || {
            let mut bytes = Vec::new();
            output.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
            Ok::<_,std::io::Error>(bytes)
        });
        let success = loop {
            match child.try_wait() {
                Ok(Some(status)) => break status.success(),
                Ok(None) if !stop() && start.elapsed() < Duration::from_secs(60) =>
                    std::thread::sleep(Duration::from_millis(2)),
                _ => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break false;
                }
            }
        };
        let sent = send.join();
        let bytes = read.join().ok()?.ok()?;
        sent.ok()?.ok()?;
        (success && bytes.len() <= MAX_BYTES).then_some(bytes)
    }
}

struct Pool {
    jobs: Option<mpsc::Sender<Job>>,
    threads: Vec<std::thread::JoinHandle<()>>,
    replies: mpsc::Receiver<(u64, Option<Vec<u8>>)>,
}

impl Pool {
    fn new(n: usize) -> Self {
        let (jobs, rx) = mpsc::channel::<Job>();
        let rx = Arc::new(Mutex::new(rx));
        let (tx, replies) = mpsc::channel();
        let mut threads = Vec::new();
        for _ in 0..n {
            let (rx, tx) = (rx.clone(), tx.clone());
            threads.push(std::thread::spawn(move || loop {
                let job = rx.lock().unwrap().recv();
                let Ok(job) = job else { break };
                let id = job.id;
                let result = std::panic::catch_unwind(|| job.run()).unwrap_or(None);
                if tx.send((id, result)).is_err() { break }
            }));
        }
        Self { jobs: Some(jobs), replies, threads }
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        self.jobs.take();
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

#[derive(Default)]
pub(super) struct Scheduler {
    pool: Option<Pool>,
    shared: Option<shared::Arena>,
    readers: Option<shared::Readers>,
    pub(super) deadline: Option<Instant>,
    pub(super) ticks: u16,
    pending: HashMap<u64, (Value, ReplyToken)>,
    next: u64,
}

impl Drop for Scheduler {
    fn drop(&mut self) {
        for (_, cancel) in self.pending.values() { cancel.retire(); }
    }
}

pub(super) fn dispatch(e: &mut Evaluator, op: &Value, arg: &Value) -> Result<Value> {
    if !CLI.load(Ordering::Relaxed) { return Ok(Value::Nil) }
    let Value::Symbol(op) = op else { return Err("expected snapshot operation".into()) };
    let n = std::env::var("RBEL_SNAPSHOT_WORKERS").ok()
        .and_then(|v| v.parse::<usize>().ok()).unwrap_or(0).min(8);
    if n == 0 { return Ok(Value::Nil) }
    if e.snapshots.shared.is_some() && !matches!(op.as_ref(), "enabled" | "submit" | "cancel" | "poll" | "wait") {
        return shared::dispatch(e, op, arg, n);
    }
    match op.as_ref() {
        "enabled" => Ok(symbol("t")),
        "submit" => {
            let tasks = proper_list(arg.clone())?;
            if tasks.is_empty() || tasks.len() + e.snapshots.pending.len() > LIMIT {
                return Ok(Value::Nil)
            }
            e.snapshots.next.checked_add(tasks.len() as u64).ok_or("snapshot IDs exhausted")?;
            let mut reads = Vec::new();
            let mut callbacks = Vec::new();
            for task in tasks {
                let pair = proper_list(task)?;
                let [read, finish] = pair.as_slice() else { return Err("expected read and finish".into()) };
                reads.push(read.clone());
                callbacks.push(finish.clone());
            }
            if e.snapshots.shared.is_some() {
                return shared::submit(&mut e.snapshots, reads, callbacks);
            }
            let start = Instant::now();
            let image = Arc::new(e.encode_graph(&list(reads), true, true)?);
            trace(format!("freeze {} {} {}", callbacks.len(), image.len(), start.elapsed().as_micros()));
            if image.len() > MAX_BYTES { return Ok(Value::Nil) }
            let scheduler = &mut e.snapshots;
            let pool = scheduler.pool.get_or_insert_with(|| Pool::new(n));
            for (index, callback) in callbacks.into_iter().enumerate() {
                scheduler.next += 1;
                let id = scheduler.next;
                let interest = ReplyToken::new();
                pool.jobs.as_ref().unwrap().send(Job { id, index, image: image.clone(), interest: interest.clone() })
                    .map_err(|_| "snapshot pool stopped")?;
                scheduler.pending.insert(id, (callback, interest));
            }
            Ok(symbol("t"))
        }
        "cancel" => {
            for (callback, flag) in e.snapshots.pending.values_mut() {
                if identical(callback, arg) {
                    flag.retire();
                    *callback = Value::Nil;
                }
            }
            Ok(Value::Nil)
        }
        "poll" | "wait" => {
            if e.snapshots.pending.is_empty() { return Ok(Value::Nil) }
            let replies = if let Some(pool) = &e.snapshots.readers { &pool.replies }
                else { &e.snapshots.pool.as_ref().unwrap().replies };
            let (id, bytes) = if op.as_ref() == "wait" {
                replies.recv().map_err(|_| "snapshot pool stopped")?
            } else if let Ok(reply) = replies.try_recv() { reply } else { return Ok(Value::Nil) };
            let Some((callback, interest)) = e.snapshots.pending.remove(&id) else {
                return Ok(list([Value::Nil]));
            };
            if interest.retire() {
                let result = bytes.and_then(|bytes| Evaluator::decode_data(&bytes).ok())
                    .map(|value| list([value])).unwrap_or(Value::Nil);
                return Ok(list([callback, result]));
            }
            Ok(list([Value::Nil]))
        }
        _ => Err("unknown snapshot operation".into()),
    }
}
