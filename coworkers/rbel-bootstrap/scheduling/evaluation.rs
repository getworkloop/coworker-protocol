//! A suspended evaluation owns its host. No other request can observe an
//! unfinished stack, mutate its globals or resume a stale copy.
use super::*;
use crate::{eval::RequestMode, queue::Input};
use crate::{RbelHost, RbelValue};
use std::num::NonZeroUsize;

#[derive(Default)]
pub(super) struct Budget {
    pub(super) remaining: usize,
    #[cfg(rbel_startup_images)]
    pub(super) fold: aot::ApplicationFoldProof,
    #[cfg(rbel_startup_images)]
    pub(super) tail: Option<(usize, std::rc::Weak<Pair>)>,
    #[cfg(rbel_startup_images)]
    pub(super) append: Option<Box<aot::lists::Append>>,
}

pub(super) struct Pending {
    pub(super) step: Step,
    pub(super) machine: Machine,
    #[cfg(rbel_startup_images)]
    pub(super) fold: aot::ApplicationFoldProof,
    #[cfg(rbel_startup_images)]
    pub(super) tail: Option<(usize, std::rc::Weak<Pair>)>,
    #[cfg(rbel_startup_images)]
    pub(super) append: Option<Box<aot::lists::Append>>,
}

pub(super) struct Call {
    request: (String, Input),
    tagged: bool,
}

// The public Bel evaluator asks for a tagged primitive result so that its
// dynamic error handler remains on the continuation. Native calls do not.
pub(super) fn begin_request(e: &Evaluator, op: Primitive, args: &[Value]) -> Option<Step> {
    if e.request_capabilities.is_empty() {
        return None;
    }
    let parsed;
    let (arguments, tagged) = match (op, args) {
        (Primitive::Capability, args) => (args, false),
        (Primitive::PrimitiveResult, [Value::Primitive(Primitive::Capability), operands]) => {
            parsed = proper_list(operands.clone()).ok()?;
            (parsed.as_slice(), true)
        }
        _ => return None,
    };
    let [key, input] = arguments else { return None };
    let name = match key {
        Value::Symbol(s) => s.to_string(),
        _ => crate::document_repl::bel_text(key.clone()).ok()?,
    };
    let mode = *e.request_capabilities.get(&name)?;
    if e.capabilities.contains_key(name.as_str()) {
        return None;
    }
    let data = match mode {
        RequestMode::Text => Input::Text(crate::document_repl::bel_text(input.clone()).ok()?),
        RequestMode::Value => Input::Value(RbelValue(input.clone())),
    };
    Some(Step::Await(Box::new(Call {
        request: (name, data),
        tagged,
    })))
}

/// Single-use continuation. Dropping it discards the entire host synchronously.
/// Neither cancellation nor an error rolls back effects.
#[must_use]
pub struct Evaluation {
    host: Box<RbelHost>,
    execution: execution::Execution,
    profile: function_observer::TurnProfile,
}

#[must_use]
pub enum Turn {
    Suspended(Evaluation),
    Complete(Box<RbelHost>, RbelValue),
}

impl RbelHost {
    /// Install an opt-in, one-shot wakeup at the next outer Bel scheduler
    /// boundary. The private Bel helper decides whether a switch is legal.
    pub fn bind_checkpoint(&mut self, signal: Rc<std::cell::Cell<bool>>, callback: &str) {
        self.evaluator.checkpoint = Some((signal, symbol(callback)));
    }

    /// Grant a scheduled expression one named text request/reply capability.
    /// A registered synchronous callback takes precedence.
    pub fn bind_request(&mut self, name: &str) {
        self.evaluator
            .request_capabilities
            .insert(name.to_owned(), RequestMode::Text);
    }

    /// Suspend with a native value. Keep aliases on the evaluator thread.
    /// Hosts should convert to owned transport data before replying.
    pub fn bind_value_request(&mut self, name: &str) {
        self.evaluator
            .request_capabilities
            .insert(name.to_owned(), RequestMode::Value);
    }

    /// Parse one trusted expression synchronously and prepare the
    /// Bel entry. Use a dedicated host per outstanding evaluation.
    pub fn start_evaluation(mut self, expression: &str) -> Result<Evaluation> {
        let form = crate::document_repl::read_one(&mut self.evaluator, expression)?;
        Ok(Evaluation {
            host: Box::new(self),
            execution: execution::Execution::Start(form),
            profile: Default::default(),
        })
    }
}

impl Evaluation {
    /// Limit outer machine dispatches. A nested call, primitive or optimized
    /// operation may do arbitrary work during a single dispatch.
    pub fn resume(self, steps: NonZeroUsize) -> Result<Turn> {
        let result = self.run_scheduled(steps)?;
        if let Turn::Suspended(task) = &result {
            if task.request().is_some() {
                return Err("request capability requires HostScheduler".into());
            }
        }
        Ok(result)
    }

    pub(crate) fn request(&self) -> Option<&(String, Input)> {
        if let execution::Execution::Resume(_, pending) = &self.execution {
            if let Step::Await(request) = &pending.step {
                return Some(&request.request);
            }
        }
        None
    }

    pub(crate) fn reply(&mut self, result: Result<RbelValue>) -> Result<()> {
        let execution::Execution::Resume(_, pending) = &mut self.execution else {
            unreachable!("only waiting evaluations accept replies")
        };
        let Step::Await(call) = &pending.step else {
            unreachable!()
        };
        let value = match result {
            Ok(value) if call.tagged => entry(symbol("t"), value.0),
            Ok(value) => value.0,
            Err(error) => {
                let message = format!("host capability {}: {error}", call.request.0);
                if !call.tagged {
                    return Err(message);
                }
                entry(Value::Nil, symbol(&message))
            }
        };
        pending.step = Step::Done(value);
        Ok(())
    }

    pub(crate) fn run_scheduled(mut self, steps: NonZeroUsize) -> Result<Turn> {
        let e = &mut self.host.evaluator;
        let result = {
            let _observer = self.profile.attach(&e.profile_control);
            e.evaluate_turn(self.execution, Some(steps))?
        };
        match result {
            execution::Outcome::Paused(next) => {
                self.execution = next;
                Ok(Turn::Suspended(self))
            }
            execution::Outcome::Done(value) => Ok(Turn::Complete(self.host, RbelValue(value))),
        }
    }
}
