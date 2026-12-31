//! Isolated scheduled expressions. Only data and one-shot reply tokens leave
//! the owner thread. Child names select trusted factories, never source text.
use crate::{Event, HostScheduler, RbelHost, ReplyToken, Request, RequestId};
use std::{
    collections::{HashMap, VecDeque},
    num::NonZeroUsize,
    time::Instant,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Pid(RequestId, u64);

#[derive(Debug, PartialEq, Eq)]
pub enum Delivery {
    Sent,
    Full,
    Closed,
}

struct Process {
    parent: Option<Pid>,
    mailbox: VecDeque<String>,
    bytes: usize,
    receiver: Option<ReplyToken>,
    deadline: Option<Instant>,
    closing: bool,
}

pub type Factory = fn() -> Result<(RbelHost, &'static str), String>;

pub struct Processes {
    scope: u64,
    queue: HostScheduler,
    live: HashMap<Pid, Process>,
    children: HashMap<&'static str, Factory>,
    messages: usize,
    bytes: usize,
}

impl Processes {
    pub fn new(slots: NonZeroUsize, budget: NonZeroUsize, messages: usize, bytes: usize) -> Self {
        use std::sync::atomic::{AtomicU64, Ordering};
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let scope = NEXT
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .expect("scope IDs exhausted");
        Self {
            scope,
            queue: HostScheduler::new(slots, budget),
            live: HashMap::new(),
            children: HashMap::new(),
            messages,
            bytes,
        }
    }

    /// Only registered factories may be spawned from RBEL. Each constructs
    /// its own host and grants, with no inherited native capabilities.
    pub fn register(&mut self, name: &'static str, factory: Factory) {
        self.children.insert(name, factory);
    }

    pub fn spawn(
        &mut self,
        host: RbelHost,
        source: &str,
        deadline: Option<Instant>,
    ) -> Result<Pid, String> {
        self.start(host, source, deadline, None)
    }

    fn start(
        &mut self,
        mut host: RbelHost,
        source: &str,
        deadline: Option<Instant>,
        parent: Option<Pid>,
    ) -> Result<Pid, String> {
        for name in [
            "process/self",
            "process/parent",
            "process/spawn",
            "process/send",
            "process/receive",
        ] {
            host.bind_request(name);
        }
        let task = Request::Expression(host.start_evaluation(source)?);
        let pid = Pid(
            self.queue
                .submit(task)
                .map_err(|_| "process capacity exhausted")?,
            self.scope,
        );
        self.live.insert(
            pid,
            Process {
                parent,
                mailbox: VecDeque::new(),
                bytes: 0,
                receiver: None,
                deadline,
                closing: false,
            },
        );
        Ok(pid)
    }

    pub fn send(&mut self, pid: Pid, message: String) -> Delivery {
        let Some(p) = self.live.get_mut(&pid) else {
            return Delivery::Closed;
        };
        if p.closing {
            return Delivery::Closed;
        }
        if message.len() > self.bytes - p.bytes || p.mailbox.len() >= self.messages {
            return Delivery::Full;
        }
        if let Some(token) = p.receiver.take() {
            if !self.queue.reply(token, Ok(message)) {
                return Delivery::Closed;
            }
        } else {
            p.bytes += message.len();
            p.mailbox.push_back(message);
        }
        Delivery::Sent
    }

    pub fn cancel(&mut self, pid: Pid) -> bool {
        if pid.1 != self.scope || !self.queue.cancel(pid.0) {
            return false;
        }
        let p = self.live.get_mut(&pid).unwrap();
        p.closing = true;
        p.receiver = None;
        p.deadline = None;
        p.mailbox.clear();
        true
    }

    pub fn deadline(&self) -> Option<Instant> {
        self.live.values().filter_map(|p| p.deadline).min()
    }

    pub fn reply(&mut self, token: ReplyToken, result: Result<String, String>) -> bool {
        self.queue.reply(token, result)
    }

    pub fn reply_value(
        &mut self,
        token: ReplyToken,
        result: Result<crate::RbelValue, String>,
    ) -> bool {
        self.queue.reply_value(token, result)
    }

    /// One fair turn. Expiration wins before the next evaluator dispatch,
    /// including when a completion has just been queued.
    pub fn run_one(&mut self, symbols: &mut RbelHost) -> Option<(Pid, Event)> {
        let now = Instant::now();
        if self.deadline().is_some_and(|end| end <= now) {
            let expired: Vec<_> = self
                .live
                .iter()
                .filter_map(|(&id, p)| p.deadline.filter(|end| *end <= now).map(|_| id))
                .collect();
            for pid in expired {
                self.cancel(pid);
            }
        }
        let (key, event) = self.queue.run_one(symbols)?;
        let pid = Pid(key, self.scope);
        let event = match event {
            Event::Waiting {
                token,
                capability,
                input,
            } if capability.starts_with("process/") => {
                let result = match capability.as_str() {
                    "process/self" => Ok(key.number().to_string()),
                    "process/parent" => Ok(self.live[&pid]
                        .parent
                        .map(|p| p.0.number().to_string())
                        .unwrap_or_default()),
                    "process/spawn" => self
                        .child(pid, &input)
                        .map(|child| child.0.number().to_string()),
                    "process/send" => self.route(pid, &input),
                    "process/receive" => {
                        let p = self.live.get_mut(&pid).unwrap();
                        if let Some(value) = p.mailbox.pop_front() {
                            p.bytes -= value.len();
                            Ok(value)
                        } else {
                            p.receiver = Some(token);
                            return Some((pid, Event::Suspended));
                        }
                    }
                    _ => Err("unknown process capability".into()),
                };
                self.queue.reply(token, result);
                Event::Suspended
            }
            ev @ (Event::Waiting { .. }
            | Event::ValueWaiting { .. }
            | Event::Suspended
            | Event::Cleaning) => ev,
            terminal => {
                self.live.remove(&pid);
                terminal
            }
        };
        Some((pid, event))
    }

    fn child(&mut self, parent: Pid, name: &str) -> Result<Pid, String> {
        let make = self.children.get(name).ok_or("unknown child")?;
        let (host, source) = make()?;
        self.start(host, source, self.live[&parent].deadline, Some(parent))
    }

    fn route(&mut self, from: Pid, input: &str) -> Result<String, String> {
        let (id, text) = input
            .split_once(' ')
            .ok_or("expected recipient and message")?;
        let id = id.parse::<u64>().map_err(|_| "invalid recipient")?;
        // A numeric address alone grants nothing. Only self and immediate
        // parent/child relationships can exchange data.
        let to = self.live.iter().find_map(|(&pid, p)| {
            (pid.0.number() == id
                && (from == pid || p.parent == Some(from) || self.live[&from].parent == Some(pid)))
            .then_some(pid)
        });
        Ok(match to.map(|pid| self.send(pid, text.to_owned())) {
            Some(Delivery::Sent) => "sent",
            Some(Delivery::Full) => "full",
            _ => "closed",
        }
        .into())
    }
}
