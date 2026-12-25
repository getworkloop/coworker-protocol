//! Optional round-robin policy. A queue slot follows a request through
//! cancellation, so a rush of disconnects cannot evade admission control.
use crate::{Cleanup, Evaluation, RbelHost, RbelValue, SymbolRead, SymbolTurn, Turn};
use std::collections::VecDeque;
use std::num::NonZeroUsize;

/// Unique within one scheduler. A retired ID is never reassigned.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RequestId(u64);

pub enum Request {
    Expression(Evaluation),
    Symbol(SymbolRead),
}

enum Work {
    Running(Request),
    Cleaning(Cleanup),
    Discard(Evaluation),
}

/// Suspended and Cleaning retain their queue slot. All other events are final.
#[must_use]
pub enum Event {
    Suspended,
    Cleaning,
    Cancelled,
    Failed(String),
    ExpressionComplete(Box<RbelHost>, RbelValue),
    SymbolComplete(RbelValue),
}

pub struct HostScheduler {
    slots: VecDeque<(RequestId, Work)>,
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
            capacity,
            budget,
            last_id: 0,
        }
    }

    pub fn outstanding(&self) -> usize {
        self.slots.len()
    }

    /// On saturation or ID exhaustion the caller keeps the unstarted request.
    pub fn submit(&mut self, request: Request) -> Result<RequestId, Request> {
        if self.slots.len() == self.capacity.get() {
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

    /// Mark a live request for disposal without running it again. Keep its
    /// place in the rotation. Returns false for unknown or already cancelled IDs.
    pub fn cancel(&mut self, id: RequestId) -> bool {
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

    /// Advance one slot, returning None for an idle queue. The borrowed host
    /// services pure symbol reads only. Each expression carries its own host.
    pub fn run_one(&mut self, reader: &mut RbelHost) -> Option<(RequestId, Event)> {
        let (id, work) = self.slots.pop_front()?;
        let event = match work {
            Work::Running(Request::Expression(read)) => match read.resume(self.budget) {
                Ok(Turn::Suspended(next)) => {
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
            Work::Discard(read) => {
                // General host teardown is still synchronous.
                drop(read);
                Event::Cancelled
            }
        };
        Some((id, event))
    }
}
