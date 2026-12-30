//! Isolated scheduled expressions. Only data and one-shot reply tokens leave
//! the owner thread. Child names select trusted factories, never source text.
use crate::{Event, HostScheduler, RbelHost, ReplyToken, Request, RequestId};
use std::{
    collections::{HashMap, HashSet, VecDeque},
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

/// Explicit authority for a fresh trusted evaluation. Descendants may
/// request only subsets of both sets. Fuel is per invocation.
#[derive(Clone, Debug, Default)]
pub struct Policy {
    pub grants: HashSet<String>,
    pub children: HashSet<String>,
    pub fuel: u64,
}

struct Process {
    policy: Option<Policy>,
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
    programs: HashMap<&'static str, (&'static str, Policy)>,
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
            programs: HashMap::new(),
            messages,
            bytes,
        }
    }

    /// Only registered factories may be spawned from RBEL. Each constructs
    /// its own host and grants, with no inherited native capabilities.
    pub fn register(&mut self, name: &'static str, factory: Factory) {
        self.children.insert(name, factory);
    }

    /// Managed programs never call a host factory. This prevents a child
    /// from silently installing additional synchronous bindings.
    pub fn program(&mut self, name: &'static str, source: &'static str, policy: Policy) {
        self.programs.insert(name, (source, policy));
    }

    pub fn launch(
        &mut self,
        source: &str,
        policy: Policy,
        deadline: Option<Instant>,
    ) -> Result<Pid, String> {
        self.managed(source, policy, deadline, None)
    }

    fn managed(
        &mut self,
        source: &str,
        policy: Policy,
        deadline: Option<Instant>,
        parent: Option<Pid>,
    ) -> Result<Pid, String> {
        self.check_capacity()?;
        let mut host = RbelHost::new()?;
        for name in &policy.grants {
            if name.starts_with("process/") {
                return Err("reserved process grant".into());
            }
            host.bind_request(name);
        }
        host.evaluator.process_fuel = Some(policy.fuel);
        self.start(host, source, deadline, parent, Some(policy))
    }

    pub fn outstanding(&self) -> usize {
        self.queue.outstanding()
    }

    fn check_capacity(&self) -> Result<(), String> {
        if self.queue.full() {
            return Err("process capacity exhausted".into());
        }
        Ok(())
    }

    pub fn spawn(
        &mut self,
        host: RbelHost,
        source: &str,
        deadline: Option<Instant>,
    ) -> Result<Pid, String> {
        self.start(host, source, deadline, None, None)
    }

    fn start(
        &mut self,
        mut host: RbelHost,
        source: &str,
        deadline: Option<Instant>,
        parent: Option<Pid>,
        policy: Option<Policy>,
    ) -> Result<Pid, String> {
        self.check_capacity()?;
        for name in [
            "process/self",
            "process/parent",
            "process/spawn",
            "process/send",
            "process/receive",
        ] {
            host.bind_request(name);
        }
        self.admit(host.start_evaluation(source)?, deadline, parent, policy)
    }

    /// Admit an already parsed host without installing messaging or spawn
    /// bindings. Useful for a dedicated worker with its own data protocol.
    pub fn submit(
        &mut self,
        task: crate::Evaluation,
        deadline: Option<Instant>,
    ) -> Result<Pid, String> {
        self.admit(task, deadline, None, None)
    }

    fn admit(
        &mut self,
        task: crate::Evaluation,
        deadline: Option<Instant>,
        parent: Option<Pid>,
        policy: Option<Policy>,
    ) -> Result<Pid, String> {
        let task = Request::Expression(task);
        let pid = Pid(
            self.queue
                .submit(task)
                .map_err(|_| "process capacity exhausted")?,
            self.scope,
        );
        self.live.insert(
            pid,
            Process {
                policy,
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

    /// Revoke the whole subtree. Disposal still occupies admission slots.
    pub fn cancel(&mut self, pid: Pid) -> bool {
        if !self.cancel_one(pid) {
            return false;
        }
        self.cancel_children(pid);
        true
    }

    fn cancel_children(&mut self, pid: Pid) {
        let mut stack = vec![pid];
        while let Some(owner) = stack.pop() {
            let children: Vec<_> = self
                .live
                .iter()
                .filter_map(|(&id, p)| (p.parent == Some(owner)).then_some(id))
                .collect();
            for child in children {
                self.cancel_one(child);
                stack.push(child);
            }
        }
    }

    fn cancel_one(&mut self, pid: Pid) -> bool {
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

    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(crate) fn exchange(&mut self, pid: Pid, token: ReplyToken) -> bool {
        self.authorized(pid, &token) && self.queue.resolve(token, crate::Evaluation::exchange)
    }

    pub fn reply(&mut self, token: ReplyToken, result: Result<String, String>) -> bool {
        let Some(id) = self.queue.pending(&token) else {
            return false;
        };
        let pid = Pid(id, self.scope);
        if !self.authorized(pid, &token) {
            self.cancel(pid);
            return false;
        }
        let result = if self.live[&pid].policy.is_some()
            && match &result {
                Ok(v) | Err(v) => v.len() > self.bytes,
            } {
            Err("process reply too large".into())
        } else {
            result
        };
        self.queue.reply(token, result)
    }

    /// Check immediately before committing a driver operation on the owner
    /// thread. The driver must also check application grants and version.
    pub fn authorized(&self, pid: Pid, token: &ReplyToken) -> bool {
        self.live
            .get(&pid)
            .is_some_and(|p| !p.closing && p.deadline.is_none_or(|d| Instant::now() < d))
            && self.queue.pending(token) == Some(pid.0)
    }

    /// One fair turn. Expiration wins before the next evaluator dispatch,
    /// including when a completion has just been queued.
    pub fn run_one(&mut self, _symbols: &mut RbelHost) -> Option<(Pid, Event)> {
        self.tick()
    }

    pub fn tick(&mut self) -> Option<(Pid, Event)> {
        if self.deadline().is_some_and(|end| end <= Instant::now()) {
            let now = Instant::now();
            let expired: Vec<_> = self
                .live
                .iter()
                .filter_map(|(&id, p)| p.deadline.filter(|end| *end <= now).map(|_| id))
                .collect();
            for pid in expired {
                self.cancel(pid);
            }
        }
        let (key, event) = self.queue.dispatch(None)?;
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
            Event::Waiting { token, input, .. }
                if self.live[&pid].policy.is_some() && input.len() > self.bytes =>
            {
                self.queue
                    .reply(token, Err("process request too large".into()));
                Event::Suspended
            }
            ev @ (Event::Waiting { .. } | Event::Suspended | Event::Cleaning) => ev,
            terminal => {
                let process = self.live.remove(&pid).unwrap();
                if process.policy.is_some() {
                    self.cancel_children(pid);
                }
                terminal
            }
        };
        Some((pid, event))
    }

    fn child(&mut self, parent: Pid, name: &str) -> Result<Pid, String> {
        self.check_capacity()?;
        let owner = &self.live[&parent];
        if let Some(policy) = &owner.policy {
            let (source, child) = self.programs.get(name).ok_or("unknown child")?;
            if !policy.children.contains(name)
                || !child.grants.is_subset(&policy.grants)
                || !child.children.is_subset(&policy.children)
                || child.fuel > policy.fuel
            {
                return Err("child authority denied".into());
            }
            return self.managed(source, child.clone(), owner.deadline, Some(parent));
        }
        let make = self.children.get(name).ok_or("unknown child")?;
        let (host, source) = make()?;
        self.start(
            host,
            source,
            self.live[&parent].deadline,
            Some(parent),
            None,
        )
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
