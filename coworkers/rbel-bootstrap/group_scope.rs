//! Keep Bel's actual expansion, argument future and live stack at a compiled
//! call boundary. Public code never sees a substitute closure or synthetic
//! lexical representation. The register machine lives for one segment only.
use super::*;

pub(in crate::eval) struct State {
    pub(in crate::eval) form: Value,
    pub(in crate::eval) lexical: Value,
    pub(in crate::eval) stack: Value,
}

pub(in crate::eval) struct Caller<'a> {
    results: &'a Value,
    machine: &'a Value,
}

fn ready(e: &Evaluator, step: &Step) -> Option<State> {
    let Step::Call(target, args) = step else { return None };
    let [Value::Pair(frames), _, _] = args.as_slice() else { return None };
    if !identical(target, e.globals.get("mev")?) { return None; }
    let (top, stack) = frames.borrow().clone();
    let [form, lexical] = fixed_fields(&top)?;
    Some(State { form, lexical, stack })
}

// This must be the actual continuation created on the pending initializer
// path of direct_scope::enter. An ordinary argument or captured user
// continuation is never consumed by the compiler.
fn pending(e: &Evaluator, stack: &Value) -> Option<(Rc<super::super::Closure>, Value)> {
    let Value::Pair(top) = stack else { return None };
    let (frame, tail) = top.borrow().clone();
    let [entry, Value::Nil] = fixed_fields(&frame)? else { return None };
    let [mark, kind, Value::Closure(future)] = fixed_fields(&entry)? else { return None };
    if !identical(&mark, e.globals.get("smark")?) || !named(&kind, "fut")
        || !future.lexical.fresh_scope_call { return None; }
    Some((future, tail))
}

impl Caller<'_> {
    pub(in crate::eval) fn bind(
        &self, e: &mut Evaluator, state: &State, returned: Option<(Value, Value)>,
    ) -> Option<(State, bool)> {
        let args = [state.form.clone(), state.lexical.clone(), state.stack.clone(),
            self.results.clone(), self.machine.clone()];
        let step = if returned.is_some() {
            let [Value::Nil, globe] = fixed_fields(self.machine)? else { return None };
            let name = pair_field(&state.form, true).ok()?;
            let forms = pair_field(&public_binding(e, &symbol("bel/forms"), &globe), false).ok()?;
            if !matches!(public_binding(e, &name, &forms), Value::Nil)
                || !matches!(live_association(&name, e.globals.get("forms")?.clone())?, Value::Nil) {
                return None;
            }
            let cell = live_lookup_cell(e, &name, &state.lexical, &state.stack, &globe)?;
            let operator = pair_field(&cell, false).ok()?;
            direct_scope::enter_known(e, &args, &operator, &forms, &globe, returned)?
        } else {
            symbol_call_prefix(e, &args)?
        };
        let Step::AtSource { action, .. } = step else { return None };
        let next = ready(e, &action)?;
        // The direct route always installs a source marker. When the
        // initializer is a leaf, the real body is ready immediately.
        let suspended = if let Some((future, _)) = pending(e, &next.stack) {
            if identical(&state.stack, &next.stack) { return None; }
            let [init] = fixed_fields(future.lexical.get("es")?)?;
            if !identical(&init, &next.form) { return None; }
            true
        } else { false };
        Some((next, suspended))
    }

    pub(in crate::eval) fn resume(&self, e: &Evaluator, pending_stack: &Value, value: Value) -> Option<State> {
        let (future, stack) = pending(e, pending_stack)?;
        let args = [stack, Value::pair(value, self.results.clone()), self.machine.clone()];
        ready(e, &try_argument_future(e, &future, &args)?)
    }

    // Consume only the fresh future we actually created. A source frame
    // may precede it, but a bind, callback or other dynamic mark must stay
    // at the public boundary. Never construct a replacement continuation.
    pub(in crate::eval) fn follow(
        &self, e: &Evaluator, stack: &Value, destination: &Value, answer: &Value,
    ) -> Option<State> {
        let mut rest = stack.clone();
        for _ in 0..64 {
            if identical(&rest, destination) {
                let (future, tail) = pending(e, destination)?;
                let scope = &future.lexical;
                if !identical(scope.get("r")?, self.results) || !identical(scope.get("s")?, &tail) {
                    return None;
                }
                return self.resume(e, destination, answer.clone());
            }
            let Value::Pair(top) = rest else { return None };
            let (frame, more) = top.borrow().clone();
            let [entry, Value::Nil] = fixed_fields(&frame)? else { return None };
            let [marker, kind, Value::Pair(cell)] = fixed_fields(&entry)? else { return None };
            if !identical(&marker, e.globals.get("smark")?) || !named(&kind, "bind")
                || !identical(&cell.borrow().0, e.globals.get("rbel/source-mark")?) {
                return None;
            }
            rest = more;
        }
        None
    }

    // A long do expands to nested single-argument applications. Retain the
    // ordinary argument future of the next one. It is deliberately not a
    // direct-scope future and must be resumed by the live evaluator.
    pub(in crate::eval) fn sequence_argument(
        &self, e: &mut Evaluator, state: &State, next: &Value,
    ) -> Option<Value> {
        let [Value::Pair(_), expression] = fixed_fields(&state.form)? else { return None };
        if !identical(next, &expression) || !e.direct_scope || !e.private_controls_current() {
            return None;
        }
        for (name, expected) in [("evcall", try_symbol_call_prefix as Native),
            ("evcall2", try_call_source_adapter as Native),
            ("rbel/reference-evcall2", try_call_setup as Native)]
        {
            let Value::Closure(op) = e.globals.get(name)? else { return None };
            if !std::ptr::fn_addr_eq(op.aot.for_evaluator(e)?.code, expected) { return None; }
        }
        let args = [state.form.clone(), state.lexical.clone(), state.stack.clone(),
            self.results.clone(), self.machine.clone()];
        let Step::Call(adapter, args) = symbol_call_prefix(e, &args)? else { return None };
        if !identical(&adapter, e.globals.get("evcall2")?) { return None; }
        let Step::Call(setup, args) = try_call_source_adapter(e, &args).ok()?? else { return None };
        if !identical(&setup, e.globals.get("rbel/reference-evcall2")?) { return None; }
        let action = try_call_setup(e, &args).ok()??;
        let waiting = ready(e, &action)?;
        if !identical(&waiting.form, next) || !identical(&waiting.lexical, &state.lexical)
            || identical(&waiting.stack, &state.stack) { return None; }
        Some(waiting.stack)
    }

    pub(in crate::eval) fn member(
        &self, e: &Evaluator, pattern: &Value, args: Vec<Value>, body: &Value, stack: Value,
    ) -> Option<State> {
        let lexical = bind_plain_parameters(pattern, &list(args), Value::Nil, e.globals.get("vmark")?)?;
        if let Some(step) = source_body_entry(e, body, &lexical, &stack, self.results, self.machine) {
            return ready(e, &step);
        }
        if matches!(body, Value::Pair(p) if named(&p.borrow().0, "rbel/source-body")) {
            return None;
        }
        Some(State { form: body.clone(), lexical, stack })
    }
}

pub(super) fn continue_group(e: &mut Evaluator, action: Step) -> Step {
    if !e.direct_scope || e.library.expansion_history.is_some() { return action; }
    let Step::Call(_, args) = &action else { return action };
    let [_, results, machine] = args.as_slice() else { return action };
    let Some(state) = ready(e, &action) else { return action };
    let Some([Value::Nil, globe]) = fixed_fields(machine) else { return action };
    let caller = Caller { results, machine };
    let Some((value, stack, source)) = e.fold_call_group(state, &caller, &globe, true)
        else { return action };
    let action = dispatch_step(e, "mev", vec![stack, Value::pair(value, results.clone()), machine.clone()]);
    if let Some(source) = source {
        Step::AtSource { source, action: Box::new(action) }
    } else { action }
}

#[cfg(test)]
pub(in crate::eval) fn probe(
    e: &mut Evaluator, form: Value, lexical: Value,
) -> Option<Value> {
    let state = State { form, lexical, stack: Value::Nil };
    let globe = e.globals["globe"].clone();
    let machine = list([Value::Nil, globe.clone()]);
    let caller = Caller { results: &Value::Nil, machine: &machine };
    e.fold_call_group(state, &caller, &globe, false).map(|exit| exit.0)
}
