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
}

pub(super) struct Pending {
    pub(super) step: Step,
    pub(super) machine: Machine,
    #[cfg(rbel_startup_images)]
    pub(super) fold: aot::ApplicationFoldProof,
    #[cfg(rbel_startup_images)]
    pub(super) tail: Option<(usize, std::rc::Weak<Pair>)>,
}

/// Single-use continuation. Dropping it discards the entire host synchronously.
/// Neither cancellation nor an error rolls back effects.
#[must_use]
pub struct Evaluation {
    host: Box<RbelHost>,
    pending: Box<Pending>,
    origin: Option<Rc<Source>>,
    #[cfg(rbel_startup_images)]
    scan: Option<crate::eval::library::Scan>,
}

#[must_use]
pub enum Turn {
    Suspended(Evaluation),
    Complete(Box<RbelHost>, RbelValue),
}

impl RbelHost {
    /// Parse one trusted expression synchronously and prepare the reference
    /// Bel entry. Use a dedicated host per outstanding evaluation.
    pub fn start_evaluation(mut self, expression: &str) -> Result<Evaluation> {
        let form = crate::document_repl::read_one(&mut self.evaluator, expression)?;
        let evaluator = self
            .evaluator
            .globals
            .get("bootstrap-evaluator")
            .cloned()
            .ok_or("bundled Bel evaluator was not installed")?;
        let origin = self.evaluator.origin.clone();
        #[cfg(rbel_startup_images)]
        let scan = self.evaluator.library.scan.take();
        Ok(Evaluation {
            host: Box::new(self),
            pending: Box::new(Pending {
                step: Step::Call(evaluator, vec![form]),
                machine: Machine {
                    frames: Vec::new(),
                    operand_buffers: None,
                    scope: Rc::default(),
                    depth: 0,
                },
                #[cfg(rbel_startup_images)]
                fold: Default::default(),
                #[cfg(rbel_startup_images)]
                tail: None,
            }),
            origin,
            #[cfg(rbel_startup_images)]
            scan,
        })
    }
}

impl Evaluation {
    /// Limit outer machine dispatches. A nested call, primitive or optimized
    /// operation may do arbitrary work during a single dispatch.
    pub fn resume(mut self, steps: NonZeroUsize) -> Result<Turn> {
        let pending = *self.pending;
        let budget = Budget {
            remaining: steps.get(),
            #[cfg(rbel_startup_images)]
            fold: pending.fold,
            #[cfg(rbel_startup_images)]
            tail: pending.tail,
        };
        let e = &mut self.host.evaluator;
        match e
            .drive(pending.step, pending.machine, None, Some(budget))
            .map_err(|err| format!("Bel evaluator: {err}"))?
        {
            MachineExit::Suspended(next) => {
                self.pending = next;
                Ok(Turn::Suspended(self))
            }
            MachineExit::Done(value) => {
                e.origin = self.origin;
                #[cfg(rbel_startup_images)]
                {
                    e.library.scan = self.scan;
                }
                if let Some(guard) = e.character_guard.as_mut() {
                    guard.sweep_pending();
                }
                Ok(Turn::Complete(self.host, RbelValue(value)))
            }
        }
    }
}
