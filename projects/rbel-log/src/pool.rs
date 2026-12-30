//! Bounded read-only processes. The scheduler owns each pipe from pin through
//! reply. Blocking I/O runs off the scheduler thread, one driver per reader.
use super::Result;
use rbel_host::{
    processes::{Delivery, Pid, Processes},
    Event, RbelHost, ReplyToken,
};
use std::{
    collections::{HashMap, VecDeque},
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
    Reply(ReplyToken, std::result::Result<String, String>),
    Ready(u32),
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

const LIMIT: usize = 32;
const MAX_COMMAND: usize = 16384;

struct Batch {
    ids: Vec<u64>,
    position: u64,
    command: String,
    background: bool,
    deadline: Instant,
}

impl Batch {
    fn complete_if_current(self, value: &str) {
        let expired = Instant::now() >= self.deadline;
        self.complete(if expired { "busy" } else { value });
    }

    fn complete(self, value: &str) {
        for id in self.ids {
            println!("{id} {value}");
        }
    }
}

struct Job {
    batch: Batch,
    driver: Driver,
}

fn open(args: &[OsString], events: mpsc::SyncSender<Message>) -> Result<Driver> {
    let mut child = Command::new(std::env::current_exe()?)
        .arg("--project-reader")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut writer = child.stdin.take().unwrap();
    let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
    let (tx, rx) = mpsc::channel::<(ReplyToken, String)>();
    let driver = Driver { child, tx };
    let id = driver.child.id();
    thread::Builder::new()
        .name(format!("project-reader-{id}"))
        .spawn(move || {
            if !matches!(lines.next(), Some(Ok(line)) if line == "(ready)") {
                let _ = events.send(Message::Stop);
                return;
            }
            if events.send(Message::Ready(id)).is_err() {
                return;
            }
            for (token, line) in rx {
                let value = if writeln!(writer, "{line}").is_ok() {
                    lines.next().and_then(|line| line.ok())
                } else {
                    None
                };
                let failed = value.is_none();
                if events
                    .send(Message::Reply(
                        token,
                        value.ok_or_else(|| "reader pipe closed".into()),
                    ))
                    .is_err()
                    || failed
                {
                    break;
                }
            }
        })?;
    Ok(driver)
}

fn evaluator() -> Result<RbelHost> {
    let mut host = RbelHost::new()?;
    host.bind_request("reader/exchange");
    Ok(host)
}

// Neither command nor position is interpolated into source. The second
// message is consumed even on pin mismatch before returning the host.
const READ: &str = r#"
(let expected (rbel/capability "process/receive" "next")
  (let command (rbel/capability "process/receive" "next")
    (let pin (rbel/capability "reader/exchange" "(pin)")
      (if (= pin expected) (rbel/capability "reader/exchange" command) "busy"))))"#;

struct Pool {
    runtime: Processes,
    idle: Vec<(bool, Driver, RbelHost)>,
    jobs: HashMap<Pid, Job>,
    pending: VecDeque<Batch>,
}

impl Pool {
    fn submit(&mut self, line: &str) -> Result<()> {
        if let Some(id) = line.strip_prefix("cancel ") {
            let id = id.parse::<u64>()?;
            for item in &mut self.pending {
                item.ids.retain(|key| *key != id);
            }
            self.pending.retain(|b| !b.ids.is_empty());
            for (&pid, job) in &mut self.jobs {
                job.batch.ids.retain(|key| *key != id);
                // Let a healthy shared bootstrap finish. A new join at
                // this prefix may still reuse it. No publication to a
                // disconnected peer, even if no new join arrives.
                if job.batch.ids.is_empty() && !job.batch.background {
                    self.runtime.cancel(pid);
                }
            }
            return Ok(());
        }
        let (background, line) = line
            .strip_prefix("background ")
            .map_or((false, line), |s| (true, s));
        let mut fields = line.splitn(3, ' ');
        let id = fields.next().unwrap().parse::<u64>()?;
        let position = fields.next().ok_or("missing position")?.parse::<u64>()?;
        let command = fields.next().ok_or("missing command")?;
        if command.len() > MAX_COMMAND {
            println!("{id} busy");
            return Ok(());
        }
        if background {
            if !self.idle.iter().any(|(bg, _, _)| *bg)
                && !self.jobs.values().any(|job| job.batch.background)
            {
                println!("{id} busy");
                return Ok(());
            }
            // Only identical reads (including authenticated member and
            // committed prefix) may share a result.
            for batch in self
                .pending
                .iter_mut()
                .chain(self.jobs.values_mut().map(|job| &mut job.batch))
            {
                if batch.background
                    && batch.ids.len() < LIMIT
                    && batch.position == position
                    && batch.command == command
                {
                    batch.ids.push(id);
                    return Ok(());
                }
            }
        }
        if (!background && !self.idle.iter().any(|(bg, _, _)| !*bg))
            || (background && self.pending.len() >= LIMIT)
        {
            println!("{id} busy");
            return Ok(());
        }
        self.pending.push_back(Batch {
            ids: vec![id],
            position,
            command: command.to_owned(),
            background,
            deadline: Instant::now() + Duration::from_secs(if background { 15 } else { 60 }),
        });
        Ok(())
    }

    fn dispatch(&mut self) -> Result<()> {
        for _ in 0..self.pending.len() {
            let batch = self.pending.pop_front().unwrap();
            if batch.deadline <= Instant::now() {
                batch.complete("busy");
                continue;
            }
            let Some(index) = self
                .idle
                .iter()
                .rposition(|(bg, _, _)| *bg == batch.background)
            else {
                self.pending.push_back(batch);
                continue;
            };
            let (_, driver, host) = self.idle.remove(index);
            let pid = self.runtime.spawn(host, READ, Some(batch.deadline))?;
            if self.runtime.send(pid, format!("(pin {})", batch.position)) != Delivery::Sent
                || self.runtime.send(pid, batch.command.clone()) != Delivery::Sent
            {
                return Err("reader mailbox full".into());
            }
            self.jobs.insert(pid, Job { batch, driver });
        }
        Ok(())
    }
}

pub(super) fn run(args: &[OsString]) -> Result<()> {
    let (tx, rx) = mpsc::sync_channel(16);
    let mut pool = Pool {
        runtime: Processes::new(
            NonZeroUsize::new(3).unwrap(),
            NonZeroUsize::new(256).unwrap(),
            2,
            MAX_COMMAND + 64,
        ),
        idle: Vec::new(),
        jobs: HashMap::new(),
        pending: VecDeque::new(),
    };
    // Own each child before waiting for its handshake. EOF, startup
    // failure and pool teardown then reap even a half-started replacement.
    let mut warming = HashMap::new();
    let warm = || open(args, tx.clone());
    for background in [false, false, true] {
        let driver = warm()?;
        warming.insert(driver.child.id(), (background, driver, Instant::now()));
    }
    let mut announced = false;
    let input = tx.clone();
    thread::spawn(move || {
        for line in io::stdin().lines().map_while(|l| l.ok()) {
            if input.send(Message::Read(line)).is_err() {
                return;
            }
        }
        let _ = input.send(Message::Stop);
    });
    loop {
        if warming
            .values()
            .any(|(_, _, start)| start.elapsed() >= Duration::from_secs(60))
        {
            return Err("reader startup timed out".into());
        }
        pool.dispatch()?;
        let ran = if let Some((pid, event)) = pool.runtime.tick() {
            match event {
                Event::Waiting { token, input, .. } => {
                    if !pool.runtime.authorized(pid, &token)
                        || pool.jobs[&pid].driver.tx.send((token, input)).is_err()
                    {
                        pool.runtime.cancel(pid);
                    }
                }
                Event::Suspended | Event::Cleaning => (),
                Event::ExpressionComplete(host, result) => {
                    let Job { batch, driver } = pool.jobs.remove(&pid).unwrap();
                    pool.idle.push((batch.background, driver, *host));
                    let value = result.as_text()?;
                    batch.complete_if_current(&value);
                }
                Event::Failed(_) | Event::Cancelled => {
                    let Job { batch, driver } = pool.jobs.remove(&pid).unwrap();
                    // Reap the single affected pipe before a replacement can
                    // reuse its slot. Late replies carry retired tokens.
                    drop(driver);
                    let driver = warm()?;
                    warming.insert(
                        driver.child.id(),
                        (batch.background, driver, Instant::now()),
                    );
                    batch.complete("busy");
                }
                _ => return Err("unexpected reader event".into()),
            }
            true
        } else {
            false
        };
        // Service one input between turns so a busy continuation cannot
        // starve a cancellation or a sibling's completed pipe read.
        let deadline = pool
            .runtime
            .deadline()
            .into_iter()
            .chain(pool.pending.iter().map(|b| b.deadline))
            .chain(
                warming
                    .values()
                    .map(|(_, _, at)| *at + Duration::from_secs(60)),
            )
            .min();
        let message = if ran {
            match rx.try_recv() {
                Ok(message) => message,
                Err(mpsc::TryRecvError::Empty) => continue,
                Err(mpsc::TryRecvError::Disconnected) => return Ok(()),
            }
        } else {
            match deadline {
                None => rx.recv()?,
                Some(end) => match rx.recv_timeout(end.saturating_duration_since(Instant::now())) {
                    Ok(message) => message,
                    Err(mpsc::RecvTimeoutError::Timeout) => continue,
                    Err(e) => return Err(e.into()),
                },
            }
        };
        match message {
            Message::Stop => return Ok(()),
            Message::Ready(id) => {
                let (background, driver, _) = warming.remove(&id).ok_or("unknown reader")?;
                pool.idle.push((background, driver, evaluator()?));
                if !announced && pool.idle.len() == 3 {
                    let mut ids = pool
                        .idle
                        .iter()
                        .rev()
                        .filter(|(bg, _, _)| !*bg)
                        .map(|(_, d, _)| d.child.id());
                    let background = pool
                        .idle
                        .iter()
                        .find(|(bg, _, _)| *bg)
                        .unwrap()
                        .1
                        .child
                        .id();
                    println!(
                        "ready {} {} {background}",
                        ids.next().unwrap(),
                        ids.next().unwrap()
                    );
                    announced = true;
                }
            }
            Message::Reply(token, value) => {
                pool.runtime.reply(token, value);
            }
            Message::Read(line) => pool.submit(&line)?,
        }
    }
}
