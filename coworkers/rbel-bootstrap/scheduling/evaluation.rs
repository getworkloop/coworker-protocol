//! A suspended evaluation owns its host. No other request can observe an
//! unfinished stack, mutate its globals or resume a stale copy.
use super::*;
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
    pub fn resume(mut self, steps: NonZeroUsize) -> Result<Turn> {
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
