//! A public evaluation can span several turns and up to two machine runs.
use super::*;
use crate::trace;
#[cfg(feature = "scheduling")]
use std::num::NonZeroUsize;

pub(super) enum Execution {
    Start(Value),
    #[cfg(feature = "scheduling")]
    Resume(Box<Run>, Box<scheduling::Pending>),
}

pub(super) enum Outcome {
    Done(Value),
    #[cfg(feature = "scheduling")]
    Paused(Execution),
}

pub(super) struct Run {
    entry: Option<trace::Span>,
    span: Option<trace::Span>,
    paused_trace: Option<trace::Trace>,
    #[cfg(feature = "scheduling")]
    label: Option<String>,
    profiling: bool,
    origin: Option<Rc<Source>>,
    #[cfg(rbel_startup_images)]
    scan: Option<crate::eval::library::Scan>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fallback: Option<(Value, bool)>,
}

impl Evaluator {
    pub(crate) fn evaluate_bel(&mut self, form: Value) -> Result<Value> {
        let _timer = crate::timing::start(crate::timing::Stage::Evaluate);
        match self.evaluate_turn(
            Execution::Start(form),
            #[cfg(feature = "scheduling")]
            None,
        )? {
            Outcome::Done(value) => Ok(value),
            #[cfg(feature = "scheduling")]
            Outcome::Paused(_) => unreachable!("unlimited turn"),
        }
    }

    pub(super) fn evaluate_turn(
        &mut self,
        execution: Execution,
        #[cfg(feature = "scheduling")] limit: Option<NonZeroUsize>,
    ) -> Result<Outcome> {
        let _scope = function_observer::EvaluationScope::enter(&self.profile_control);
        #[cfg(feature = "scheduling")]
        let mut budget = limit.map(|n| scheduling::Budget {
            remaining: n.get(),
            ..Default::default()
        });
        let (mut run, mut step, mut machine, _observation) = match execution {
            Execution::Start(form) => {
                let name = match &form {
                    Value::Pair(pair) => match &pair.borrow().0 {
                        Value::Symbol(name) => Some(name.clone()),
                        _ => None,
                    },
                    _ => None,
                };
                let name = name.as_deref();
                let label = crate::observe::enabled().then(|| {
                    let subject = name
                        .filter(|s| {
                            s.len() <= 80
                                && s.chars()
                                    .all(|c| c.is_ascii_alphanumeric() || "_-/?!*+<>=.".contains(c))
                        })
                        .unwrap_or("RBel form");
                    format!("evaluating {subject} (execution or uninstrumented wait)")
                });
                // Keep the stop command out of the trace, even across turns.
                let paused_trace = self
                    .trace
                    .as_ref()
                    .filter(|_| name == Some("std/trace/stop"))
                    .cloned();
                if let Some(trace) = &paused_trace {
                    trace.pause(true);
                }
                let span = self
                    .trace
                    .as_ref()
                    .and_then(|trace| trace.begin(name.unwrap_or("rbel/evaluate")));
                let observation = label.as_deref().map(crate::observe::enter);
                function_observer::refresh(self);
                let mut run = Run {
                    entry: None,
                    span,
                    paused_trace,
                    #[cfg(feature = "scheduling")]
                    label,
                    profiling: false,
                    origin: self.origin.clone(),
                    #[cfg(rbel_startup_images)]
                    scan: self.library.scan.take(),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    fallback: None,
                };
                let step = function_observer::start(self).and_then(|profiling| {
                    run.profiling = profiling;
                    run.select(self, form)
                });
                match step {
                    Ok(step) => (run, step, Run::machine(), observation),
                    Err(err) => return run.finish(self, Err(err)),
                }
            }
            #[cfg(feature = "scheduling")]
            Execution::Resume(run, pending) => {
                #[cfg(rbel_startup_images)]
                {
                    let b = budget.as_mut().expect("resumed with a limit");
                    b.fold = pending.fold;
                    b.tail = pending.tail;
                    b.append = pending.append;
                }
                let observation = run.label.as_deref().map(crate::observe::enter);
                (*run, pending.step, pending.machine, observation)
            }
        };
        loop {
            let result = match self.drive(
                step,
                machine,
                None,
                #[cfg(feature = "scheduling")]
                budget.as_mut(),
            ) {
                #[cfg(feature = "scheduling")]
                Ok(MachineExit::Suspended(pending)) => {
                    _scope.suspend();
                    return Ok(Outcome::Paused(Execution::Resume(Box::new(run), pending)));
                }
                Ok(MachineExit::Done(value)) => Ok(value),
                Err(err) => Err(err),
            };
            self.origin = run.origin.clone();
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            if let Some((form, previous)) = run.fallback.take() {
                self.compiled_character_check = previous;
                if result.is_err() {
                    // Only effect-free public plans may retry. Keep the unused
                    // portion of this turn, even when it is exactly zero.
                    trace::finish(run.entry.take(), "fallback");
                    #[cfg(rbel_startup_images)]
                    {
                        self.library.scan = None;
                    }
                    step = match run.reference(self, form) {
                        Ok(step) => step,
                        Err(err) => return run.finish(self, Err(err)),
                    };
                    machine = Run::machine();
                    continue;
                }
            }
            return run.finish(self, result.map_err(|err| format!("Bel evaluator: {err}")));
        }
    }
}

impl Run {
    fn machine() -> Machine {
        Machine {
            frames: Vec::new(),
            operand_buffers: None,
            scope: Rc::default(),
            depth: 0,
        }
    }

    fn select(&mut self, e: &mut Evaluator, form: Value) -> Result<Step> {
        // Global-only compiled plans cannot resolve lexical shadowing.
        if let Some(env) = &e.document_locals {
            let stack = list([list([form, env.clone()])]);
            let machine = list([Value::Nil, e.globals["globe"].clone()]);
            let ev = e
                .globals
                .get("ev")
                .cloned()
                .ok_or("Bel evaluator: missing runtime function: ev")?;
            return Ok(Step::Call(ev, vec![stack, Value::Nil, machine]));
        }
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if !function_observer::active() {
            if let Some(plan) = e.public_plan(&form) {
                self.entry = e
                    .trace
                    .as_ref()
                    .and_then(|t| t.begin("rbel/compiled-entry"));
                self.fallback = Some((
                    form,
                    std::mem::replace(&mut e.compiled_character_check, true),
                ));
                return Ok(e.public_plan_step(plan));
            }
        }
        self.reference(e, form)
    }

    fn reference(&mut self, e: &Evaluator, form: Value) -> Result<Step> {
        let evaluator = e
            .globals
            .get("bootstrap-evaluator")
            .cloned()
            .ok_or("bundled Bel evaluator was not installed")?;
        self.entry = e
            .trace
            .as_ref()
            .and_then(|t| t.begin("rbel/reference-entry"));
        Ok(Step::Call(evaluator, vec![form]))
    }

    fn finish(self, e: &mut Evaluator, result: Result<Value>) -> Result<Outcome> {
        #[cfg(rbel_startup_images)]
        {
            e.library.scan = self.scan;
        }
        let status = if result.is_ok() { "ok" } else { "error" };
        trace::finish(self.entry, status);
        let profile_result = if self.profiling {
            function_observer::finish()
        } else {
            Ok(())
        };
        if let Some(guard) = e.character_guard.as_mut() {
            guard.sweep_pending();
        }
        trace::finish(self.span, status);
        if let Some(trace) = self.paused_trace {
            trace.pause(false);
        }
        profile_result?;
        result.map(Outcome::Done)
    }
}
