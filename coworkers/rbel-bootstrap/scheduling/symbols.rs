//! A read with no globals, callbacks or writes can borrow a host for just one
//! turn. The only live data between turns are a list cursor and UTF-8 buffer.
use super::*;
use crate::{RbelHost, RbelValue};
use std::num::NonZeroUsize;

const CHUNK: usize = 256;

pub(super) struct Scan {
    cursor: Value,
    name: String,
    error: Option<&'static str>,
    tagged: bool,
}

impl Scan {
    pub(super) fn new(cursor: Value) -> Box<Self> {
        Box::new(Self {
            cursor,
            name: String::new(),
            error: None,
            tagged: false,
        })
    }

    pub(super) fn recognize(primitive: Primitive, arguments: &[Value]) -> Option<Box<Self>> {
        match (primitive, arguments) {
            (Primitive::Sym, [text]) => Some(Self::new(text.clone())),
            // Bel's primitive-result protocol wraps successes and errors.
            // Preserve normal arity and malformed argument list handling.
            (Primitive::PrimitiveResult, [Value::Primitive(Primitive::Sym), Value::Pair(args)]) => {
                let fields = args.borrow();
                if !matches!(fields.1, Value::Nil) {
                    return None;
                }
                let mut scan = Self::new(fields.0.clone());
                scan.tagged = true;
                Some(scan)
            }
            _ => None,
        }
    }

    pub(super) fn advance(mut self: Box<Self>) -> Result<Step> {
        for _ in 0..CHUNK {
            let Value::Pair(pair) = &self.cursor else {
                break;
            };
            let next = {
                let fields = pair.borrow();
                // bel_text validates the whole spine before inspecting characters.
                // Defer the first character error until we know the tail is valid.
                if self.error.is_none() {
                    match fields.0 {
                        Value::Character(c) => self.name.push(c),
                        Value::Surrogate(_) => self.error = Some(
                            "text contains an unpaired surrogate that cannot be encoded as UTF-8",
                        ),
                        _ => self.error = Some("expected REPL text"),
                    }
                }
                fields.1.clone()
            };
            self.cursor = next;
        }
        let result = match self.cursor {
            Value::Pair(_) => return Ok(Step::Symbol(self)),
            Value::Nil => match self.error {
                Some(error) => Err(error),
                None if self.name == "nil" => Ok(Value::Nil),
                None => Ok(symbol(&self.name)),
            },
            _ => Err("expected a proper list"),
        };
        match (self.tagged, result) {
            (true, Ok(value)) => Ok(Step::Done(entry(symbol("t"), value))),
            (true, Err(error)) => Ok(Step::Done(entry(Value::Nil, symbol(error)))),
            (false, Ok(value)) => Ok(Step::Done(value)),
            (false, Err(error)) => Err(error.into()),
        }
    }
}

/// A prepared, private character list. No host references or program code.
#[must_use]
pub struct SymbolRead(Box<scheduling::Pending>);

#[must_use]
pub enum SymbolTurn {
    Suspended(SymbolRead),
    Complete(RbelValue),
}

/// Drain after cancellation. Dropping this early releases the rest synchronously.
#[must_use]
pub struct Cleanup(Value);

impl Cleanup {
    /// Release at most 256 list cells. Returns true when drained.
    pub fn drain_batch(&mut self) -> bool {
        for _ in 0..CHUNK {
            let Value::Pair(pair) = &self.0 else {
                return true;
            };
            // Keep the successor alive so Pair::drop cannot walk the suffix.
            let next = pair.borrow().1.clone();
            self.0 = next;
        }
        matches!(self.0, Value::Nil)
    }
}

impl SymbolRead {
    /// Preparing the input takes linear time outside the turn budget.
    pub fn new(text: &str) -> Self {
        Self(Box::new(scheduling::Pending {
            step: Step::Symbol(Scan::new(text_value(text))),
            machine: Machine {
                frames: vec![],
                operand_buffers: None,
                scope: Rc::default(),
                depth: 0,
            },
            #[cfg(rbel_startup_images)]
            fold: Default::default(),
            #[cfg(rbel_startup_images)]
            tail: None,
        }))
    }

    pub fn cancel(self) -> Cleanup {
        match self.0.step {
            Step::Symbol(scan) => Cleanup(scan.cursor),
            Step::Done(_) => Cleanup(Value::Nil),
            _ => unreachable!("a standalone symbol read has no other steps"),
        }
    }
}

impl RbelHost {
    /// A standalone symbol scan cannot access or change evaluator bindings,
    /// source, planner hints or capabilities. No suspended job borrows the host.
    pub fn resume_symbol(&mut self, read: SymbolRead, steps: NonZeroUsize) -> Result<SymbolTurn> {
        let pending = *read.0;
        let mut budget = scheduling::Budget {
            remaining: steps.get(),
            ..Default::default()
        };
        match self
            .evaluator
            .drive(pending.step, pending.machine, None, Some(&mut budget))?
        {
            MachineExit::Done(value) => Ok(SymbolTurn::Complete(RbelValue(value))),
            MachineExit::Suspended(next) => Ok(SymbolTurn::Suspended(SymbolRead(next))),
        }
    }
}
