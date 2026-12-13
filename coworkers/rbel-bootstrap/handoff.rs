//! Direct branches between source-checked tail entries. Until a real
//! continuation can observe it, the fresh empty-queue machine is only a
//! globe. The public expression stack and every captured location stay live.
use super::*;

type Selector = fn(&mut Evaluator, &[Value]) -> Result<Option<Transfer>>;
pub(super) struct Entries {
    pub(super) entry: Native,
    pub(super) expression: (Native, Selector),
    pub(super) marker: (Native, Selector),
}

pub(super) enum Transfer {
    Resume([Value; 2]),
    Lookup([Value; 4]),
    Operation([Value; 4]),
    Form(Value, [Value; 4]),
    Invoke(Value, [Value; 2]),
    Signal(Value, [Value; 3]),
}

#[inline]
fn machine(globe: &Value) -> Value { list([Value::Nil, globe.clone()]) }

#[inline]
fn plan(e: &Evaluator, target: &Value, arity: usize) -> Option<Native> {
    let Value::Closure(c) = target else { return None };
    let plan = c.aot.for_evaluator(e)?;
    (c.accumulator.is_none() && plan.arity == (arity, arity)).then_some(plan.code)
}

#[inline]
fn attached(e: &Evaluator, name: &str, code: Native) -> bool {
    e.globals.get(name).and_then(|target| plan(e, target, 5))
        .is_some_and(|f| std::ptr::fn_addr_eq(f, code))
}

enum Next {
    Resume([Value; 2]),
    Exit(Step),
}

// A successful symbol prefix creates two fresh objects: a result pair
// containing the operator and the next machine. For ordinary calls the
// source adapter forwards both unchanged. Create them only for an actual
// argument future, whose lexical scope can escape.
fn operation(e: &mut Evaluator, fields: &[Value; 4], globe: &Value) -> Option<Next> {
    let [call, lexical, stack, prior] = fields;
    if !attached(e, "evcall", try_symbol_call_prefix) { return None; }
    let (name, _) = ordinary_call_name(e, call, globe)?;
    let Value::Symbol(key) = &name else { return None };
    // An initializer can run, or its expansion can allocate a fresh name.
    // Leave that route intact, before attempting any expansion here.
    if e.direct_scope && matches!(key.as_ref(), "let" | "withs" | "do") { return None; }
    let cell = live_lookup_cell(e, &name, lexical, stack, globe)?;
    let operator = cdr(&cell).ok()?;
    if !ordinary_call_operator(&operator) || !attached(e, "evcall2", try_call_source_adapter)
        || !attached(e, "rbel/reference-evcall2", try_call_setup)
    { return None; }
    if let Some(step) = complete_leaf_operands(e, call, lexical, stack, &operator, prior, globe.clone()) {
        return Some(Next::Exit(step));
    }

    let operands = cdr(call).ok()?;
    let args = [call.clone(), lexical.clone(), stack.clone(),
        Value::pair(operator.clone(), prior.clone()), machine(globe)];
    let next = schedule_operands(e, &args, operator, prior, operands)?;
    Some(Next::Resume([next, prior.clone()]))
}

// Bind an already returned result to the original branch future. Its
// source is (if2 (cdr es) a s r m). Read the suffix now: a predicate
// could have edited it, reached the same continuation twice, or rebound
// one of the callees. No condition or caller operand is re-evaluated.
fn resume_branch(
    e: &Evaluator, c: &super::super::Closure, stack: &Value, results: &Value,
) -> Option<[Value; 2]> {
    if !identical(&c.body, e.compiled_literals.get(BRANCH_FUTURE_BODY)?)
        || !identical(&c.parameters, e.compiled_literals.get(BRANCH_FUTURE_PARAMETERS)?)
        || !matches!((&c.parameters, &c.body), (Value::Pair(_), Value::Pair(_)))
        || c.aot.get().is_some() || c.program.get().is_some() || c.accumulator.is_some()
        || c.lexical.get("if2").is_some() || c.lexical.get("cdr").is_some()
        || !matches!(e.globals.get("cdr"), Some(Value::Primitive(Primitive::Cdr)))
        || !attached(e, "if2", try_resume_public_branch)
    { return None; }
    let suffix = cdr(c.lexical.get("es")?).ok()?;
    select_branch(&suffix, c.lexical.get("a")?, stack, results)
}

#[cfg(test)]
thread_local! {
    static TRANSFERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Entries {
    pub(super) fn run(
        &self, e: &mut Evaluator, entry: &Rc<super::super::Closure>, args: &[Value],
        vm: &mut super::super::Machine,
    ) -> Result<Option<Step>> {
        let [stack, prior, input] = args else { return Ok(None) };
        if matches!(stack, Value::Nil) || !e.trusted_bundled_dependencies_current()
            || !e.library_definitions_current() || !e.private_controls_current()
            || e.compiled_character_check
            || e.trace.is_some() || super::super::function_observer::active()
            || !matches!(e.globals.get("mev"), Some(Value::Closure(c)) if Rc::ptr_eq(c, entry))
            || !e.globals.get("ev").and_then(|c| plan(e, c, 3))
                .is_some_and(|f| std::ptr::fn_addr_eq(f, self.expression.0))
        { return Ok(None); }
        let Some([Value::Nil, globe]) = fixed_fields(input) else { return Ok(None) };
        if !identical(&globe, &e.globals["globe"]) { return Ok(None); }

        // No step in this loop runs a user callable or writes a pair.
        // Exit on an unknown target, on observable effects and on a
        // bounded back edge. Each exit owns the *current* arguments.
        let mut state = [stack.clone(), prior.clone()];
        for _ in 0..128 {
            if matches!(state[0], Value::Nil) {
                return Ok(Some(Step::Done(car(&state[1])?)));
            }
            #[cfg(test)]
            TRANSFERS.set(TRANSFERS.get() + 1);
            if let Some(entered) = source_stack(e, &state[0]) {
                state[0] = entered;
                continue;
            }
            let Some(mut action) = (self.expression.1)(e, &state)? else {
                let [s, r] = state;
                return Ok(Some(dispatch_step(e, "ev", vec![s, r, machine(&globe)])));
            };
            if let Transfer::Form(target, fields) = &action {
                let code = plan(e, target, 5);
                if code.is_some_and(|f| std::ptr::fn_addr_eq(f, self.marker.0)) {
                    if let Some(next) = (self.marker.1)(e, fields)? { action = next; }
                } else if code.is_some_and(|f| std::ptr::fn_addr_eq(f, try_start_public_branch as Native)) {
                    let [x, a, s, r] = fields;
                    if let Some(next) = prepare_branch(e, x, a, s, r, || machine(&globe)) {
                        state = next;
                        continue;
                    }
                }
            }
            state = match action {
                Transfer::Resume(next) => next,
                Transfer::Lookup([x, a, s, r]) => {
                    if attached(e, "vref", try_variable_access) {
                        if let Some((s, result)) = resolved_variable(e, &x, &a, &s, &globe)? {
                            state = [s, Value::pair(result, r)];
                            continue;
                        }
                    }
                    return Ok(Some(dispatch_step(e, "vref", vec![x, a, s, r, machine(&globe)])));
                }
                Transfer::Operation(fields) => match operation(e, &fields, &globe) {
                    Some(Next::Resume(next)) => next,
                    Some(Next::Exit(step)) => return Ok(Some(step)),
                    None => {
                        let [x, a, s, r] = fields;
                        return Ok(Some(dispatch_step(e, "evcall", vec![x, a, s, r, machine(&globe)])));
                    }
                },
                Transfer::Invoke(Value::Closure(c), [s, r]) => {
                    if let Some(next) = resume_branch(e, &c, &s, &r) {
                        // A subsequent raw macro can evaluate its expansion in
                        // the caller's scope. Install all three bound parameters,
                        // including the original result tail and fresh machine.
                        let mut scope = c.lexical.as_ref().clone();
                        let mut fields = vec![s, r, machine(&globe)];
                        Evaluator::bind_parameters(c.parameters.clone(), &mut fields, &mut scope)?;
                        if let Some(current) = Rc::get_mut(&mut vm.scope) {
                            *current = scope;
                        } else {
                            vm.scope = Rc::new(scope);
                        }
                        state = next;
                        continue;
                    }
                    let args = [s, r, machine(&globe)];
                    let step = try_argument_future(e, &c, &args)
                        .or_else(|| try_operator_future(e, &c, &args))
                        .unwrap_or_else(|| Step::Call(Value::Closure(c), Vec::from(args)));
                    return Ok(Some(step));
                }
                Transfer::Invoke(target, [s, r]) =>
                    return Ok(Some(Step::Call(target, vec![s, r, machine(&globe)]))),
                Transfer::Form(target, [x, a, s, r]) =>
                    return Ok(Some(Step::Call(target, vec![x, a, s, r, machine(&globe)]))),
                Transfer::Signal(target, [x, s, r]) =>
                    return Ok(Some(Step::Call(target, vec![x, s, r, machine(&globe)]))),
            };
        }
        let [s, r] = state;
        Ok(Some(dispatch_step(e, "mev", vec![s, r, machine(&globe)])))
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::{function_observer, Machine};

    fn active() -> bool {
        HANDOFF.is_some() && !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }

    fn frame(form: Value) -> Value { list([form, Value::Nil]) }

    fn enter(e: &mut Evaluator, args: &[Value], depth: usize) -> Result<Option<Step>> {
        let Value::Closure(entry) = e.globals["mev"].clone() else { unreachable!() };
        let plan = entry.aot.for_evaluator(e).expect("live entry");
        let mut machine = Machine {
            frames: vec![], operand_buffers: None, scope: Rc::default(), depth,
        };
        let step = plan.execute(e, &entry, args, &mut machine);
        assert_eq!(machine.depth, depth);
        assert!(machine.frames.is_empty());
        step
    }

    #[test]
    fn future_observes_fresh_machine_and_original_result_aliases() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let future = e.runtime_form(crate::Reader::new("(rbel-closure (s r m) m)").read_one().unwrap()).unwrap();
        let mark = list([e.globals["smark"].clone(), symbol("fut"), future.clone()]);
        let tail = list([frame(symbol("o"))]);
        let stack = Value::pair(frame(mark), tail.clone());
        let results = list([symbol("prior")]);
        let machine = machine(&e.globals["globe"]);
        let args = [stack, results.clone(), machine.clone()];
        TRANSFERS.set(0);
        let Some(Step::Call(target, actual)) = enter(&mut e, &args, 0).unwrap() else { panic!("future") };
        assert!(TRANSFERS.get() > 0);
        assert!(identical(&target, &future));
        assert!(identical(&actual[0], &tail) && identical(&actual[1], &results));
        assert!(!identical(&actual[2], &machine));
        assert!(!identical(&cdr(&actual[2]).unwrap(), &cdr(&machine).unwrap()));
        let [Value::Nil, globe] = fixed_fields(&actual[2]).unwrap() else { panic!("scheduler") };
        assert!(identical(&globe, &e.globals["globe"]));
        let escaped = e.runtime_call("mev", args.to_vec()).unwrap();
        assert!(!identical(&escaped, &machine) && !identical(&escaped, &actual[2]));
        assert!(identical(&car(&cdr(&escaped).unwrap()).unwrap(), &globe));
    }

    #[test]
    fn malformed_and_protected_markers_keep_the_live_error_and_handler_edges() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mark = e.globals["smark"].clone();
        let results = list([symbol("returned")]);
        let machine = machine(&e.globals["globe"]);
        let malformed = Value::pair(symbol("op"), symbol("dotted"));
        let protected = list([mark.clone(), symbol("prot"), symbol("cleanup")]);
        let location = list([frame(list([mark, symbol("loc"), Value::Nil]))]);
        for (form, rest, name) in [
            (malformed, Value::Nil, "sigerr"),
            (protected, Value::Nil, "evmark"),
            (symbol("x"), location, "vref"),
        ] {
            let args = [Value::pair(frame(form), rest.clone()), results.clone(), machine.clone()];
            let Some(Step::Call(target, actual)) = enter(&mut e, &args, 0).unwrap() else { panic!("expected {name}") };
            assert!(identical(&target, &e.globals[name]), "{name}");
            let [.., s, r, m] = actual.as_slice() else { unreachable!() };
            assert!(identical(s, &rest) && identical(r, &results));
            assert!(!identical(m, &machine));
        }
        let malformed = [symbol("invalid-stack"), results, machine];
        assert_eq!(enter(&mut e, &malformed, 0).err().as_deref(), Some("expected a pair"));
    }

    #[test]
    fn disabled_transfers_keep_queue_observer_and_depth_boundaries() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let args = [list([frame(symbol("t"))]), Value::Nil, machine(&globe)];
        TRANSFERS.set(0);
        assert!(matches!(enter(&mut e, &args, 1799).unwrap(), Some(Step::Done(value)) if named(&value, "t")));
        assert_eq!(TRANSFERS.replace(0), 1);
        assert!(matches!(enter(&mut e, &args, 1800).unwrap(), Some(Step::Call(f, _)) if identical(&f, &e.globals["ev"])));
        let mut queued = args.clone();
        queued[2] = list([list([symbol("other")]), globe]);
        assert!(enter(&mut e, &queued, 0).unwrap().is_none());
        let Value::Closure(ev) = e.globals["ev"].clone() else { unreachable!() };
        let plan = ev.aot.take();
        assert!(matches!(enter(&mut e, &args, 0).unwrap(), Some(Step::Call(f, _)) if identical(&f, &e.globals["ev"])));
        ev.aot.set(plan);
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(matches!(enter(&mut e, &args, 0).unwrap(), Some(Step::Call(f, _)) if identical(&f, &e.globals["ev"])));
        function_observer::interactive_stop(&e).unwrap();
        assert_eq!(TRANSFERS.get(), 0);
    }

    #[test]
    fn scheduler_respects_a_shared_control_fill() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let args = vec![list([frame(symbol("t"))]), Value::Nil, machine(&e.globals["globe"])];
        TRANSFERS.set(0);
        assert!(named(&e.runtime_call("mev", args.clone()).unwrap(), "t"));
        assert_eq!(TRANSFERS.get(), 1);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        while peer.expansion_revision <= e.expansion_revision {
            peer.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
        }
        let helper = e.globals["bootstrap-case-select"].clone();
        assert!(e.private_controls_current());
        peer.call(helper, vec![read("(key arm default)"), symbol("alternatives")],
            &Scope::default(), 0).unwrap();
        drop(peer);
        assert!(!e.private_controls_current());
        for reattach in [false, true] {
            if reattach { e.activate_bundled_compiler(false); }
            assert!(!e.private_controls_current());
            TRANSFERS.set(0);
            assert!(named(&e.runtime_call("mev", args.clone()).unwrap(), "t"));
            assert_eq!(TRANSFERS.get(), 0);
        }
    }

    #[test]
    fn scheduler_rechecks_live_list_construction_at_the_handoff_boundary() {
        if !active() { return; }
        fn probe(site: &str, offset: u64, native: bool) -> [Result<bool>; 2] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let globe = e.globals["globe"].clone();
            let input = machine(&globe);
            let future = e.runtime_form(read("(rbel-closure (s r m) m)")).unwrap();
            let mark = list([e.globals["smark"].clone(), symbol("fut"), future]);
            let args = [list([frame(mark)]), Value::Nil, input.clone()];
            let run = |e: &mut Evaluator| -> Result<bool> {
                let result = e.runtime_call("mev", args.to_vec())?;
                if matches!(result, Value::Nil) { return Ok(false); }
                let [Value::Nil, actual] = fixed_fields(&result).expect("scheduler answer")
                    else { panic!("scheduler answer") };
                assert!(identical(&actual, &globe) && !identical(&result, &input));
                Ok(true)
            };
            for _ in 0..5 {
                e.runtime_call("xar", vec![read("(unused)"), symbol("edit")]).unwrap();
            }
            TRANSFERS.set(0);
            assert_eq!(run(&mut e), Ok(true));
            assert!(TRANSFERS.replace(0) > 0);
            super::super::direct_traversal_controls::replace_conditional(&e, site, offset);
            assert!(!e.private_controls_current());
            assert_eq!(e.list_controls_current(), site == "some");
            if native {
                let step = enter(&mut e, &args, 0).unwrap();
                // Some is not a dependency of list. The normal generated
                // entry may still run, but not the fused scheduler.
                assert_eq!(step.is_some(), site == "some");
            } else {
                let Value::Closure(entry) = &e.globals["mev"] else { unreachable!() };
                entry.aot.take();
            }
            let first = run(&mut e);
            e.runtime_call("xar", vec![read("(unused)"), symbol("edit")]).unwrap();
            let next = run(&mut e);
            assert_eq!(TRANSFERS.get(), 0);
            [first, next]
        }
        for site in ["append", "reduce", "some"] {
            for offset in [0, 1] {
                let ordinary = probe(site, offset, false);
                let linked = probe(site, offset, true);
                assert_eq!(linked, ordinary, "{site} +{offset}");
                if site == "append" { assert_eq!(linked[0], Ok(offset != 0)); }
                if site == "some" { assert_eq!(linked, [Ok(true), Ok(true)]); }
            }
        }
    }

    #[test]
    fn transfer_cap_preserves_terminal_results_and_yields_cyclic_stacks() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let machine = machine(&e.globals["globe"]);
        for length in [127, 128, 129, 256] {
            let stack = list(std::iter::repeat_n(frame(symbol("t")), length));
            TRANSFERS.set(0);
            let value = e.runtime_call("mev", vec![stack, Value::Nil, machine.clone()]).unwrap();
            assert!(named(&value, "t"), "length {length}");
            assert_eq!(TRANSFERS.get(), length);
        }

        let mark = list([e.globals["smark"].clone(), symbol("bind"), Value::Nil]);
        let stack = list([frame(mark)]);
        let Value::Pair(cell) = &stack else { unreachable!() };
        cell.borrow_mut().1 = stack.clone();
        let results = list([symbol("prior")]);
        let args = [stack.clone(), results.clone(), machine];
        TRANSFERS.set(0);
        let step = enter(&mut e, &args, 0).unwrap();
        cell.borrow_mut().1 = Value::Nil;
        let Some(Step::Call(target, actual)) = step else { panic!("expected a bounded return") };
        assert!(identical(&target, &e.globals["mev"]));
        assert!(identical(&actual[0], &stack) && identical(&actual[1], &results));
        assert_eq!(TRANSFERS.get(), 128);
    }

    #[test]
    fn source_handoff_keeps_call_identity_after_operator_and_operand_work() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let call = list([symbol("car"), Value::Nil]);
        let results = list([symbol("prior")]);
        let machine = machine(&e.globals["globe"]);
        let args = [list([frame(call.clone())]), results.clone(), machine.clone()];
        let Some(Step::AtSource { source, action }) = enter(&mut e, &args, 0).unwrap() else { panic!("source") };
        assert!(identical(&source, &call));
        let Step::Call(target, args) = *action else { unreachable!() };
        assert!(identical(&target, &e.globals["applyf"]));
        assert!(identical(&args[4], &results));
        assert!(!identical(&args[5], &machine));
    }

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn future(stack: &Value) -> Rc<super::super::super::Closure> {
        let [mark, _] = fixed_fields(&car(stack).unwrap()).unwrap();
        let [_, _, Value::Closure(value)] = fixed_fields(&mark).unwrap() else { panic!("future") };
        value
    }

    #[test]
    fn ordinary_call_handoff_keeps_a_real_escapable_future() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let call = read("(car (cdr '(x y)))");
        let inner = car(&cdr(&call).unwrap()).unwrap();
        let rest = list([frame(symbol("o"))]);
        let stack = Value::pair(frame(call.clone()), rest.clone());
        let prior = list([symbol("prior")]);
        let input = machine(&e.globals["globe"]);
        let args = [stack, prior.clone(), input.clone()];
        let Some(Step::AtSource { source, action }) = enter(&mut e, &args, 0).unwrap()
            else { panic!("inner call") };
        let Step::Call(target, actual) = *action else { unreachable!() };
        assert!(identical(&target, &e.globals["applyf"]));
        assert!(identical(&source, &inner));
        assert!(identical(&actual[4], &prior));
        let c = future(&actual[3]);
        assert!(identical(c.lexical.get("call").unwrap(), &call));
        assert!(identical(c.lexical.get("s").unwrap(), &rest));
        let saved_results = c.lexical.get("results").unwrap();
        assert!(identical(&cdr(saved_results).unwrap(), &prior));
        assert!(identical(&car(saved_results).unwrap(), c.lexical.get("op").unwrap()));
        let saved = c.lexical.get("m").unwrap();
        assert!(!identical(saved, &actual[5]) && !identical(saved, &input));
        let operands = c.lexical.get("es").unwrap();
        assert!(identical(operands, &cdr(&call).unwrap()));
        let live = [rest, Value::pair(symbol("one"), prior), actual[5].clone()];
        assert!(matches!(try_argument_future(&e, &c, &live), Some(Step::AtSource { source, .. })
            if identical(&source, &call)));
        e.runtime_call("xdr", vec![operands.clone(), symbol("dotted")]).unwrap();
        assert!(try_argument_future(&e, &c, &live).is_none());
    }

    #[test]
    fn branch_reads_live_suffix_and_declines_replaced_helper() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let call = read("(if (car '(x)) 'old 'other)");
        let input = machine(&e.globals["globe"]);
        let args = [list([frame(call.clone())]), Value::Nil, input.clone()];
        let Some(Step::AtSource { action, .. }) = enter(&mut e, &args, 0).unwrap()
            else { panic!("condition") };
        let Step::Call(_, actual) = *action else { unreachable!() };
        let c = future(&actual[3]);
        let operands = c.lexical.get("es").unwrap();
        assert!(identical(operands, &cdr(&call).unwrap()));
        let saved = c.lexical.get("m").unwrap();
        assert!(!identical(saved, &input) && !identical(saved, &actual[5]));
        let replacement = read("('edited 'other)");
        e.runtime_call("xdr", vec![operands.clone(), replacement.clone()]).unwrap();
        let prior = read("(prior)");
        let results = Value::pair(symbol("t"), prior.clone());
        let [s, r] = resume_branch(&e, &c, &Value::Nil, &results).expect("branch");
        assert!(identical(&car(&car(&s).unwrap()).unwrap(), &car(&replacement).unwrap()));
        assert!(identical(&r, &prior));
        let Value::Closure(helper) = &e.globals["if2"] else { unreachable!() };
        helper.aot.take();
        assert!(resume_branch(&e, &c, &Value::Nil, &results).is_none());
    }

    #[test]
    fn scheduler_respects_private_source_edits_and_rebinding() {
        if !active() { return; }
        for rebind in [true, false] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let args = vec![list([frame(symbol("t"))]), Value::Nil, machine(&e.globals["globe"])];
            let before = e.runtime_call("mev", args.clone()).unwrap();
            assert!(named(&before, "t"));
            if rebind {
                let f = e.runtime_form(read("(rbel-closure (s r m) 'changed)")).unwrap();
                e.runtime_call("rbel-bind", vec![symbol("ev"), f]).unwrap();
            } else {
                let Value::Closure(target) = &e.globals["ev"] else { unreachable!() };
                peer.runtime_call("xar", vec![target.body.clone(), symbol("quote")]).unwrap();
                peer.runtime_call("xdr", vec![target.body.clone(), read("(changed)")]).unwrap();
            }
            TRANSFERS.set(0);
            let result = e.runtime_call("mev", args).unwrap();
            assert!(named(&result, "changed"));
            assert_eq!(TRANSFERS.get(), 0);
        }
    }

    #[test]
    fn dynamic_macro_after_return_sees_the_original_future_scope() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let condition = read("(if t o t)");
        let retained = cdr(&condition).unwrap();
        let prior = list([symbol("prior")]);
        let input = machine(&e.globals["globe"]);
        for variable in ["es", "s", "r", "m"] {
            // A macro-valued raw future can evaluate its result in the
            // private caller's scope. Its own parameters are distinct.
            let f = e.runtime_form(read(&format!("(rbel-closure (x y z) '{variable})"))).unwrap();
            let callable = list([symbol("lit"), symbol("mac"), f]);
            let marker = list([e.globals["smark"].clone(), symbol("fut"), callable]);
            let tail = list([frame(marker)]);
            let stack = Value::pair(frame(condition.clone()), tail.clone());
            let args = vec![stack, prior.clone(), input.clone()];
            let [prepared, _] = prepare_branch(&e, &retained, &Value::Nil, &tail, &prior, || input.clone()).unwrap();
            let branch = future(&cdr(&prepared).unwrap());
            let ordinary = e.call(Value::Closure(branch), vec![tail.clone(), Value::pair(symbol("t"), prior.clone()),
                machine(&e.globals["globe"])], &Scope::default(), 0).unwrap();
            let linked = e.runtime_call("mev", args).unwrap();
            for value in [ordinary, linked] {
                match variable {
                "es" => assert!(identical(&value, &retained)),
                "s" => assert!(identical(&value, &tail)),
                "r" => {
                    assert!(named(&car(&value).unwrap(), "t"));
                    assert!(identical(&cdr(&value).unwrap(), &prior));
                }
                "m" => {
                    assert!(!identical(&value, &input));
                    let [Value::Nil, globe] = fixed_fields(&value).unwrap() else { panic!("machine") };
                    assert!(identical(&globe, &e.globals["globe"]));
                }
                _ => unreachable!(),
                }
            }
        }
    }
}
