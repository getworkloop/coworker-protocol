//! Optional round-robin policy. A queue slot follows a request through
//! cancellation, so a rush of disconnects cannot evade admission control.
use crate::eval::RequestMode;
use crate::{Cleanup, Evaluation, RbelHost, RbelValue, SymbolRead, SymbolTurn, Turn};
use std::collections::VecDeque;
use std::num::NonZeroUsize;
use std::sync::Arc;

/// Opaque identity for one capability invocation. May cross threads. Only
/// the first reply to a live wait is accepted, even if the token was cloned.
#[derive(Clone, Debug)]
pub struct ReplyToken(Arc<()>);

#[derive(Clone)]
pub(crate) enum Input {
    Text(String),
    Value(RbelValue),
}

struct Waiting {
    mode: RequestMode,
    id: RequestId,
    token: ReplyToken,
    task: Evaluation,
}

/// Unique within one scheduler. A retired ID is never reassigned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(u64);

impl RequestId {
    pub(crate) fn number(self) -> u64 {
        self.0
    }
}

pub enum Request {
    Expression(Evaluation),
    Symbol(SymbolRead),
}

enum Work {
    Running(Request),
    Cleaning(Cleanup),
    Discard(Evaluation),
    Failed(Evaluation, String),
}

/// Both wait variants, Suspended and Cleaning retain their queue slot. All other events are final.
#[must_use]
pub enum Event {
    Suspended,
    /// Dispatch this data without blocking the evaluator thread, then reply.
    Waiting {
        token: ReplyToken,
        capability: String,
        input: String,
    },
    /// Native input is a local alias, not a snapshot. Never send it off-thread.
    ValueWaiting {
        token: ReplyToken,
        capability: String,
        input: RbelValue,
    },
    Cleaning,
    Cancelled,
    Failed(String),
    ExpressionComplete(Box<RbelHost>, RbelValue),
    SymbolComplete(RbelValue),
}

pub struct HostScheduler {
    slots: VecDeque<(RequestId, Work)>,
    waiting: Vec<Waiting>,
    capacity: NonZeroUsize,
    budget: NonZeroUsize,
    last_id: u64,
}

impl HostScheduler {
    /// Limit outstanding jobs, including cleanup. The budget counts outer
    /// dispatches per active turn. Cleanup gets one batch per turn.
    pub fn new(capacity: NonZeroUsize, budget: NonZeroUsize) -> Self {
        Self {
            slots: VecDeque::new(),
            waiting: Vec::new(),
            capacity,
            budget,
            last_id: 0,
        }
    }

    pub fn outstanding(&self) -> usize {
        self.slots.len() + self.waiting.len()
    }

    /// On saturation or ID exhaustion the caller keeps the unstarted request.
    pub fn submit(&mut self, request: Request) -> Result<RequestId, Request> {
        if self.outstanding() == self.capacity.get() {
            return Err(request);
        }
        let Some(number) = self.last_id.checked_add(1) else {
            return Err(request);
        };
        self.last_id = number;
        let id = RequestId(number);
        self.slots.push_back((id, Work::Running(request)));
        Ok(id)
    }

    /// Wake exactly one continuation at the back of the runnable queue.
    /// Unknown, duplicate, stale and foreign replies have no effect.
    pub fn reply(&mut self, token: ReplyToken, result: Result<String, String>) -> bool {
        self.wake(token, RequestMode::Text, || {
            result.map(|s| RbelValue::text(&s))
        })
    }

    /// Reply to ValueWaiting on the evaluator thread. A wrong reply type leaves the wait live.
    pub fn reply_value(&mut self, token: ReplyToken, result: Result<RbelValue, String>) -> bool {
        self.wake(token, RequestMode::Value, || result)
    }

    fn wake(
        &mut self,
        token: ReplyToken,
        mode: RequestMode,
        result: impl FnOnce() -> Result<RbelValue, String>,
    ) -> bool {
        let Some(index) = self
            .waiting
            .iter()
            .position(|w| Arc::ptr_eq(&w.token.0, &token.0) && w.mode == mode)
        else {
            return false;
        };
        let Waiting { id, mut task, .. } = self.waiting.swap_remove(index);
        let work = match task.reply(result()) {
            Ok(()) => Work::Running(Request::Expression(task)),
            Err(error) => Work::Failed(task, error),
        };
        self.slots.push_back((id, work));
        true
    }

    /// Mark a live request for disposal without running it again. Keep its
    /// place in the rotation. Returns false for unknown or already cancelled IDs.
    pub fn cancel(&mut self, id: RequestId) -> bool {
        if let Some(index) = self.waiting.iter().position(|w| w.id == id) {
            let wait = self.waiting.swap_remove(index);
            self.slots.push_back((id, Work::Discard(wait.task)));
            return true;
        }
        let Some(index) = self.slots.iter().position(|(key, _)| *key == id) else {
            return false;
        };
        if !matches!(self.slots[index].1, Work::Running(_)) {
            return false;
        }
        let (_, Work::Running(request)) = self.slots.remove(index).unwrap() else {
            unreachable!()
        };
        let work = match request {
            Request::Expression(read) => Work::Discard(read),
            Request::Symbol(read) => Work::Cleaning(read.cancel()),
        };
        self.slots.insert(index, (id, work));
        true
    }

    /// None means no runnable work. If outstanding() is nonzero, wait for
    /// external completions or cancellations instead of spinning. The borrowed host
    /// services pure symbol reads only. Each expression carries its own host.
    pub fn run_one(&mut self, reader: &mut RbelHost) -> Option<(RequestId, Event)> {
        let (id, work) = self.slots.pop_front()?;
        let event = match work {
            Work::Running(Request::Expression(read)) => match read.run_scheduled(self.budget) {
                Ok(Turn::Suspended(next)) => {
                    if let Some((capability, input)) = next.request().cloned() {
                        let token = ReplyToken(Arc::new(()));
                        let (mode, event) = match input {
                            Input::Text(input) => (
                                RequestMode::Text,
                                Event::Waiting {
                                    token: token.clone(),
                                    capability,
                                    input,
                                },
                            ),
                            Input::Value(input) => (
                                RequestMode::Value,
                                Event::ValueWaiting {
                                    token: token.clone(),
                                    capability,
                                    input,
                                },
                            ),
                        };
                        self.waiting.push(Waiting {
                            id,
                            token,
                            mode,
                            task: next,
                        });
                        return Some((id, event));
                    }
                    self.slots
                        .push_back((id, Work::Running(Request::Expression(next))));
                    Event::Suspended
                }
                Ok(Turn::Complete(host, value)) => Event::ExpressionComplete(host, value),
                Err(message) => Event::Failed(message),
            },
            Work::Running(Request::Symbol(read)) => match reader.resume_symbol(read, self.budget) {
                Ok(SymbolTurn::Suspended(next)) => {
                    self.slots
                        .push_back((id, Work::Running(Request::Symbol(next))));
                    Event::Suspended
                }
                Ok(SymbolTurn::Complete(value)) => Event::SymbolComplete(value),
                Err(message) => Event::Failed(message),
            },
            Work::Cleaning(mut cleanup) => {
                if cleanup.drain_batch() {
                    Event::Cancelled
                } else {
                    self.slots.push_back((id, Work::Cleaning(cleanup)));
                    Event::Cleaning
                }
            }
            Work::Failed(task, error) => {
                drop(task);
                Event::Failed(error)
            }
            Work::Discard(read) => {
                // General host teardown is still synchronous.
                drop(read);
                Event::Cancelled
            }
        };
        Some((id, event))
    }
}
