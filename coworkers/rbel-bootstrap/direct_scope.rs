//! Fuse a canonical macro's single-argument application with its argument
//! future. The expander still owns syntax, including fresh sequence variables
//! and copied spines. No caller body or computed initializer runs here.

use super::*;

pub(in crate::eval) fn certify_direct_scope(e: &Evaluator) -> bool {
    // Seal only when all skipped steps have their own original native plan.
    // A later private redefinition or source edit expires the common seal.
    let plans: &[(&str, Native)] = &[
        ("evcall", try_symbol_call_prefix),
        ("evcall2", try_call_source_adapter),
        ("rbel/reference-evcall2", try_call_setup),
        ("rbel/source-frame", try_source_frame),
        ("applym", try_canonical_macro_dispatch),
        ("rbel/reference-canonical-applym", try_function_macro_route),
        ("rbel/source-fn-handler", try_source_function_constructor),
        ("applyf", try_dispatch_applyf),
        ("applylit", try_dispatch_applylit),
        ("applyclo", try_plain_closure_binding),
    ];
    e.public_function_constructor && call_future_syntax(e).is_some()
        && plans.iter().all(|&(name, code)| {
            let Some(Value::Closure(closure)) = e.globals.get(name) else { return false };
            closure.aot.for_evaluator(e).is_some_and(|plan| std::ptr::fn_addr_eq(plan.code, code))
        })
        && matches!((e.globals.get("rbel/source-fn"), e.globals.get("rbel/source-fn-shape")),
            (Some(actual), Some(expected)) if protected_syntax(actual) && protected_syntax(expected)
                && super::super::matches_syntax(actual, expected, &mut 512))
}

// The canonical-expansion guard has already excluded dynamic shadows of
// these operators. Check both form registries and resolve the live cell.
fn generated_operator(
    e: &mut Evaluator, name: &Value, expected: &str, env: &Value, forms: &Value, globe: &Value,
) -> Option<()> {
    if !matches!(live_association(name, forms.clone())?, Value::Nil)
        || !matches!(live_association(name, e.globals.get("forms")?.clone())?, Value::Nil)
    {
        return None;
    }
    let mut cell = live_association(name, env.clone())?;
    if matches!(cell, Value::Nil) { cell = e.public_cell(name, globe)?; }
    identical(&cdr(&cell).ok()?, e.globals.get(expected)?).then_some(())
}

#[inline(never)]
pub(super) fn enter(
    e: &mut Evaluator, args: &[Value], operator: &Value, forms: &Value, globe: &Value,
) -> Option<Step> {
    enter_known(e, args, operator, forms, globe, None)
}

pub(super) fn enter_known(
    e: &mut Evaluator, args: &[Value], operator: &Value, forms: &Value, globe: &Value,
    ready: Option<(Value, Value)>,
) -> Option<Step> {
    let [call, env, stack, results, _] = args else { return None };
    let is_sequence = identical(operator, e.globals.get("rbel/canonical-do")?);
    let is_nested = identical(operator, e.globals.get("rbel/canonical-withs")?);
    if !(is_sequence || is_nested || identical(operator, e.globals.get("rbel/canonical-let")?))
        || super::super::function_observer::active()
        || no_location(stack, &e.globals["smark"]) != Some(true)
        || !identical(globe, &e.globals["globe"])
    {
        return None;
    }
    let operands = cdr(call).ok()?;
    if !bounded_macro_spine(&operands) { return None; }
    let site = if call.source_site().is_some() {
        call.clone()
    } else {
        cdr(&live_stack_cell(&e.globals["rbel/source-mark"], stack.clone(), &e.globals["smark"])?).ok()?
    };
    let stack = compiled_source_frame(e, site.clone(), stack)?;
    if matches!(e.fast_library(&[symbol("canonical-expansion"), stack.clone(), globe.clone()]).ok()?, Value::Nil) {
        return None;
    }

    // A committed caller has already computed this initializer. Destructure
    // the fresh expansion directly, retaining its copied body and pattern.
    // A wait must still install the full application and argument future.
    #[cfg(test)]
    let prepared = ready.as_ref().filter(|_| !REFERENCE_BINDING.get());
    #[cfg(not(test))]
    let prepared = ready.as_ref();
    if let Some((expected, value)) = prepared {
        if !is_sequence && e.direct_scope && e.private_controls_current()
            && e.trusted_bundled_dependencies_current()
        {
            if let Ok(Some([binding, function, pattern, bodies, initializer])) =
                canonical_binding_result(e, &[operator.clone(), operands.clone()])
            {
                if is_nested {
                    if !named(&binding, "let") { return None; }
                    generated_operator(e, &binding, "rbel/canonical-let", env, forms, globe)?;
                } else if !matches!(binding, Value::Nil) { return None; }
                if !named(&function, "fn") { return None; }
                generated_operator(e, &function, "rbel/source-fn", env, forms, globe)?;
                let body = function_body(bodies)?;
                if !identical(expected, &initializer) { return None; }
                let action = bind(e, &pattern, value.clone(), env, body, &stack, results, globe, Some(&site))?;
                #[cfg(test)] {
                    let mut c = READY_BINDINGS.get();
                    c[usize::from(is_nested)] += 1;
                    READY_BINDINGS.set(c);
                }
                return Some(Step::AtSource { source: call.clone(), action: Box::new(action) });
            }
        }
    }

    let expanded = rbel_expand_canonical_macro(e, &[operator.clone(), operands.clone()]).ok()?;
    let [mut expression] = fixed_fields(&expanded)?;
    let machine = list([Value::Nil, globe.clone()]);
    // Empty withs and zero/one-form sequences may return arbitrary caller
    // syntax. Don't mistake a user's immediate application for a fresh one.
    let mut pending = false;
    let action = if (is_nested && matches!(car(&operands).ok()?, Value::Nil))
        || (is_sequence && matches!(cdr(&operands).ok()?, Value::Nil))
    {
        let ready = Value::pair(list([expression, env.clone()]), stack);
        dispatch_step(e, "mev", vec![ready, results.clone(), machine])
    } else {
        if is_nested {
            let name = car(&expression).ok()?;
            if !named(&name, "let") { return None; }
            generated_operator(e, &name, "rbel/canonical-let", env, forms, globe)?;
            let target = e.globals.get("rbel/canonical-let")?.clone();
            let [next] = fixed_fields(&rbel_expand_canonical_macro(e, &[target, cdr(&expression).ok()?]).ok()?)?;
            expression = next;
        }
        let [function, initializer] = fixed_fields(&expression)?;
        let name = car(&function).ok()?;
        if !named(&name, "fn") { return None; }
        generated_operator(e, &name, "rbel/source-fn", env, forms, globe)?;
        let Value::Pair(spec) = cdr(&function).ok()? else { return None };
        let (pattern, bodies) = spec.borrow().clone();
        let body = public_function_body(site, function_body(bodies)?);
        let value = if let Some((expression, result)) = ready {
            if !identical(&expression, &initializer) { return None; }
            Some(result)
        } else {
            leaf_operand_value(e, &initializer, env, &stack, globe)
        };
        if let Some(value) = value {
            bind(e, &pattern, value, env, body, &stack, results, globe, None)?
        } else {
            // Keep the original private closure, captures and public stack.
            // An initializer may capture, yield, mutate syntax, or throw.
            pending = e.library.expansion_history.is_none()
                && e.group_entry(&initializer, env, &body, globe, is_nested);
            let op = list([symbol("lit"), symbol("clo"), env.clone(), pattern, body]);
            let operands = cdr(&expression).ok()?;
            let state = [expression, env.clone(), stack.clone(), Value::pair(op.clone(), results.clone()), machine.clone()];
            let mut scope = argument_future_scope(&state, op, results.clone(), operands);
            scope.fresh_scope_call = true;
            let (params, code) = call_future_syntax(e)?;
            let future = compiled_future_frame(e, params, code, scope);
            let next = Value::pair(list([initializer, env.clone()]), Value::pair(future, stack));
            dispatch_step(e, "mev", vec![next, results.clone(), machine])
        }
    };
    // The original argument future is an exact fallback, even when a
    // downstream call captures its continuation or edits the live pattern.
    let action = if pending {
        super::group_scope::continue_group(e, action)
    } else { action };
    Some(Step::AtSource { source: call.clone(), action: Box::new(action) })
}

pub(super) fn resume(
    e: &Evaluator, scope: &Scope, stack: &Value, results: &Value, machine: &Value,
) -> Option<Step> {
    // try_argument_future has validated the source and the image seal. A
    // decline here resumes that same future, never the macro or initializer.
    let [Value::Nil, globe] = fixed_fields(machine)? else { return None; };
    if !e.direct_scope || super::super::function_observer::active()
        || !identical(&globe, &e.globals["globe"])
        || no_location(stack, &e.globals["smark"]) != Some(true)
        || fixed_fields::<1>(scope.get("es")?).is_none()
    {
        return None;
    }
    let Value::Pair(top) = results else { return None };
    let (value, tail) = top.borrow().clone();
    let LiteralCall::Closure([env, pattern, body]) = literal_call(scope.get("op")?)? else { return None };
    bind(e, &pattern, value, &env, body, stack, &tail, &globe, None)
}

fn bind(
    e: &Evaluator, pattern: &Value, value: Value, env: &Value, body: Value,
    stack: &Value, results: &Value, globe: &Value, installed: Option<&Value>,
) -> Option<Step> {
    // A freshly constructed closure cannot be a registered library target.
    // Skip speculative region compilation and enter the live body directly.
    // Re-read shared pattern and environment cells after the initializer.
    if !plain_environment(env.clone()) || !plain_parameters(pattern, &e.globals["vmark"], &mut 256, 32) {
        return None;
    }
    let bound = bind_plain_parameters(pattern, &list([value]), env.clone(), &e.globals["vmark"])?;
    let machine = list([Value::Nil, globe.clone()]);
    #[cfg(test)]
    HITS.with(|hits| hits.set(hits.get() + 1));
    if installed.is_some_and(|site| needs_source_body(site, &body)) {
        // Only a completed binding can supply the new source frame. No
        // initializer or callback can observe that frame before entering
        // the body. Its wrapper would replace it with an identical fresh
        // frame over the same tail. Retain the original plan check.
        source_frame_plan(e)?;
        #[cfg(test)] REUSED_FRAME.set(REUSED_FRAME.get() + 1);
    } else if let Some(action) = source_body_entry(e, &body, &bound, stack, results, &machine) {
        return Some(action);
    }
    let next = Value::pair(list([body, bound]), stack.clone());
    Some(dispatch_step(e, "mev", vec![next, results.clone(), machine]))
}

#[cfg(test)]
thread_local! { static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[cfg(test)]
thread_local! {
    static REFERENCE_BINDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static REUSED_FRAME: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static READY_BINDINGS: std::cell::Cell<[usize;2]> = const { std::cell::Cell::new([0;2]) };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aot_enabled() -> bool { std::env::var_os("RBEL_AOT_DISABLE").is_none() }

    fn parse(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn run(e: &mut Evaluator, text: &str) -> Value {
        e.runtime_call("bootstrap-evaluator", vec![parse(text)]).unwrap()
    }

    // Run the old canonical route with exactly the same already computed
    // initializer. Neither arm may evaluate the user's argument again.
    fn completed(
        e: &mut Evaluator, args: &[Value], key: &str, expected: &Value, value: &Value, baseline: bool,
    ) -> Option<(Value, Value, Value)> {
        REFERENCE_BINDING.set(baseline);
        READY_BINDINGS.set([0;2]);
        let globe = e.globals["globe"].clone();
        let operator = e.globals[key].clone();
        let forms = cdr(&public_binding(e, &symbol("forms"), &globe)).unwrap();
        let step = enter_known(e, args, &operator, &forms, &globe, Some((expected.clone(), value.clone())));
        REFERENCE_BINDING.set(false);
        let Step::AtSource { source, action } = step? else { panic!("source boundary") };
        assert!(identical(&source, &args[0]));
        let Step::Call(target, state) = *action else { panic!("missing transition") };
        assert!(identical(&target, &e.globals["mev"]));
        assert!(identical(&state[1], &args[3]));
        let [Value::Nil, current] = fixed_fields(&state[2]).unwrap() else { panic!("machine") };
        assert!(identical(&current, &globe));
        let [form, lexical] = fixed_fields(&car(&state[0]).unwrap()).unwrap();
        Some((form, lexical, cdr(&state[0]).unwrap()))
    }

    #[test]
    fn ready_binding_skips_only_the_generated_source_wrapper() {
        if !aot_enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let outer = list([symbol("outer")]);
        let inner = list([symbol("inner")]);
        let tail = list([list([symbol("later"), Value::Nil])]);
        let stack = compiled_source_frame(&e, outer.clone(), &tail).unwrap();
        let value = parse("(result)");
        let key = "rbel/canonical-let";
        let init = parse("(effect)");
        let user_body = list([symbol("read-bound"), symbol("x")]);
        let explicit = list([symbol("rbel/source-body"), inner.clone(), user_body.clone()]);
        let site = Rc::new(crate::source::SourceSite {
            file: Some(Rc::new(crate::source::Source::Bundled("base.bel"))), line: Some(3),
        });
        for (body, expected, mark, reused) in [
            (explicit.clone(), explicit.clone(), outer.clone(), true),
            (explicit.clone().with_source(site.clone()), user_body.clone(), inner.clone(), false),
            (user_body.clone(), user_body.clone(), outer.clone(), true),
            (symbol("x"), symbol("x"), outer.clone(), false),
        ] {
            let call = list([symbol("let"), symbol("x"), init.clone(), body]);
            let args = [call, Value::Nil, stack.clone(), Value::Nil, list([Value::Nil, e.globals["globe"].clone()])];
            for baseline in [true, false] {
                REUSED_FRAME.set(0);
                let (actual, _, entered) = completed(&mut e, &args, key, &init, &value, baseline).unwrap();
                assert_eq!(REUSED_FRAME.get(), usize::from(reused && !baseline));
                assert!(identical(&actual, &expected));
                assert!(!identical(&entered, &stack));
                assert!(identical(&cdr(&entered).unwrap(), &tail));
                let source = e.runtime_call("rbel/stack-source", vec![entered]).unwrap();
                assert!(identical(&source, &mark));
            }
        }
    }

    #[test]
    fn ready_binding_preserves_initializer_identity_residual_spines_and_source() {
        if !aot_enabled() { return; }
        for nested in [false, true] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let init = parse("(err 'already-evaluated)");
            let first = list([symbol("use"), symbol("x")]);
            let second = parse("(finish)");
            let tail = parse("(y (later))");
            let more = Value::pair(symbol("x"), Value::pair(init.clone(), tail.clone()));
            let bodies = list([first.clone(), second.clone()]);
            let (key, call) = if nested {
                ("rbel/canonical-withs", Value::pair(symbol("withs"), Value::pair(more, bodies.clone())))
            } else {
                let args = Value::pair(symbol("x"), Value::pair(init.clone(), bodies.clone()));
                ("rbel/canonical-let", Value::pair(symbol("let"), args))
            };
            let marker = list([symbol("source")]);
            let suffix = list([list([symbol("later"), Value::Nil])]);
            let stack = compiled_source_frame(&e, marker.clone(), &suffix).unwrap();
            let env = parse("((outer . live))");
            let value = parse("(result)");
            let args = [call, env.clone(), stack, parse("(prior)"), list([Value::Nil, e.globals["globe"].clone()])];
            let revision = e.expansion_revision;
            let mut copies = Vec::new();
            for baseline in [true, false, false] {
                let (form, lexical, stack) = completed(&mut e, &args, key, &init, &value, baseline).unwrap();
                assert_eq!(READY_BINDINGS.get()[usize::from(nested)], usize::from(!baseline));
                let cell = car(&lexical).unwrap();
                assert!(named(&car(&cell).unwrap(), "x"));
                assert!(identical(&cdr(&cell).unwrap(), &value));
                assert!(identical(&cdr(&lexical).unwrap(), &env));
                assert!(!identical(&stack, &args[2]));
                assert!(identical(&cdr(&stack).unwrap(), &suffix));
                assert!(identical(&e.runtime_call("rbel/stack-source", vec![stack]).unwrap(), &marker));
                let forms = if nested {
                    assert!(named(&car(&form).unwrap(), "withs"));
                    let fields = cdr(&form).unwrap();
                    assert!(identical(&car(&fields).unwrap(), &tail));
                    cdr(&fields).unwrap()
                } else {
                    assert!(named(&car(&form).unwrap(), "do"));
                    cdr(&form).unwrap()
                };
                assert!(!identical(&forms, &bodies));
                let [a, b] = fixed_fields(&forms).unwrap();
                assert!(identical(&a, &first) && identical(&b, &second));
                assert!(copies.iter().all(|prior| !identical(prior, &forms)));
                copies.push(forms);
            }
            assert_eq!(e.expansion_revision, revision);
            Primitive::Xar.call(&mut e, &[bodies, symbol("replaced")]).unwrap();
            for forms in copies {
                assert!(identical(&car(&forms).unwrap(), &first));
            }
            let (form, _, _) = completed(&mut e, &args, key, &init, &value, false).unwrap();
            let after = if nested { cdr(&cdr(&form).unwrap()).unwrap() } else { cdr(&form).unwrap() };
            assert!(named(&car(&after).unwrap(), "replaced"));
        }
    }

    #[test]
    fn ready_binding_rechecks_generated_operators_and_rejects_stale_or_malformed_arguments() {
        if !aot_enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let key = "rbel/canonical-withs";
        let init = parse("(effect)");
        let slot = list([init.clone()]);
        let parms = Value::pair(symbol("x"), slot.clone());
        let call = list([symbol("withs"), parms, symbol("x")]);
        let value = parse("(result)");
        let mut args = [call, Value::Nil, Value::Nil, Value::Nil, list([Value::Nil, e.globals["globe"].clone()])];
        for baseline in [true, false] {
            assert!(completed(&mut e, &args, key, &init, &value, baseline).is_some());
            assert!(completed(&mut e, &args, key, &parse("(effect)"), &value, baseline).is_none());
            for op in ["fn", "let"] {
                args[1] = list([Value::pair(symbol(op), symbol("shadow"))]);
                assert!(completed(&mut e, &args, key, &init, &value, baseline).is_none());
            }
            args[1] = Value::Nil;
            args[2] = list([list([list([e.globals["smark"].clone(), symbol("bind"),
                Value::pair(symbol("append"), symbol("shadow"))]), Value::Nil])]);
            assert!(completed(&mut e, &args, key, &init, &value, baseline).is_none());
            args[2] = Value::Nil;
        }
        let changed = parse("(changed)");
        let revision = e.expansion_revision;
        peer.runtime_call("xar", vec![slot, changed.clone()]).unwrap();
        assert_eq!(revision, e.expansion_revision);
        for baseline in [true, false] {
            assert!(completed(&mut e, &args, key, &init, &value, baseline).is_none());
            assert!(completed(&mut e, &args, key, &changed, &value, baseline).is_some());
        }
        args[0] = parse("(withs (x (changed)) t . tail)");
        for baseline in [true, false] {
            assert!(completed(&mut e, &args, key, &changed, &value, baseline).is_none());
        }
    }

    #[test]
    fn direct_scope_enters_live_bodies_and_preserves_nonlocal_returns() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if aot_enabled() { assert!(e.direct_scope, "missing certified call path"); }
        for (source, expected) in [
            ("(let (x y) '(one two) (list y x))", "(two one)"),
            ("(withs (x 'old (a b) (list x 'new) x b) (list a x))", "(old new)"),
            ("(let x 'old (set x 'edited) x)", "edited"),
            ("(do 'first (list 'last))", "(last)"),
            ("(let (x y) (ccc (fn (k) (set saved-scope k) '(a b))) (list y x))", "(b a)"),
            ("(saved-scope '(c d))", "(d c)"),
            ("(saved-scope '(e f))", "(f e)"),
        ] {
            HITS.set(0);
            crate::assert_value(&run(&mut e, source), expected);
            if aot_enabled() { assert!(HITS.get() > 0, "no binding handoff for {source}"); }
        }
    }

    #[test]
    fn direct_scope_rechecks_generated_operators_and_never_replays_effects() {
        for (source, expected) in [
            ("(let let (list 'lit 'mac (fn args ''replaced)) (withs (x 'original) x))", "replaced"),
            ("(withs (x (do (mac withs args ''changed) 'first) y 'second) y)", "changed"),
            ("(let effects nil (list (eif problem
                (let (x y) (do (set effects (join 'once effects)) 'atom) x)
                problem nil) effects))", "(atom-arg (once))"),
            ("(ccc (fn (escape) (let x (escape 'left) (err 'unreachable))))", "left"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            crate::assert_value(&run(&mut e, source), expected);
        }
    }

    #[test]
    fn direct_scope_declines_shadows_and_edited_helpers() {
        if !aot_enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut args = [
            parse("(withs (x 'value) x)"), Value::Nil, Value::Nil, Value::Nil,
            list([Value::Nil, e.globals["globe"].clone()]),
        ];
        assert!(matches!(try_symbol_call_prefix(&mut e, &args).unwrap(), Some(Step::AtSource { .. })));
        for name in ["let", "fn"] {
            args[1] = list([Value::pair(symbol(name), symbol("shadow"))]);
            let Some(Step::Call(target, _)) = try_symbol_call_prefix(&mut e, &args).unwrap() else { unreachable!() };
            assert!(identical(&target, &e.globals["evcall2"]));
        }
        args[1] = Value::Nil;
        args[2] = list([list([list([e.globals["smark"].clone(), symbol("bind"),
            Value::pair(symbol("append"), symbol("shadow"))]), Value::Nil])]);
        let Some(Step::Call(target, _)) = try_symbol_call_prefix(&mut e, &args).unwrap() else { unreachable!() };
        assert!(identical(&target, &e.globals["evcall2"]));
        args[2] = Value::Nil;
        let helper = e.globals["rbel/source-fn"].clone();
        Primitive::Xar.call(&mut e, &[helper, symbol("changed")]).unwrap();
        assert!(try_symbol_call_prefix(&mut e, &args).unwrap().is_none());
    }

    #[test]
    fn direct_scope_declines_after_another_evaluator_edits_fn() {
        let mut owner = Evaluator::for_stdin_document().unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let source = "(let x 'value x)";
        crate::assert_value(&run(&mut owner, source), "value");
        let args = [
            parse(source), Value::Nil, Value::Nil, Value::Nil,
            list([Value::Nil, owner.globals["globe"].clone()]),
        ];
        if aot_enabled() {
            assert!(matches!(try_symbol_call_prefix(&mut owner, &args).unwrap(), Some(Step::AtSource { .. })));
        }

        // Only the writer sees a local syntax revision. The owner must
        // invalidate its expansion proof through the shared write guard.
        let [_, _, mut body_slot] = fixed_fields(&owner.globals["rbel/source-fn"]).unwrap();
        for _ in 0..4 { body_slot = cdr(&body_slot).unwrap(); }
        writer.runtime_call("xar", vec![body_slot, parse("(quote (quote mutated))")]).unwrap();
        if aot_enabled() {
            let Some(Step::Call(target, _)) = try_symbol_call_prefix(&mut owner, &args).unwrap()
                else { panic!("expected ordinary macro dispatch after a shared edit") };
            assert!(identical(&target, &owner.globals["evcall2"]));
        }
        crate::assert_value(&run(&mut owner, "(fn unused)"), "mutated");
    }

    #[test]
    fn direct_scope_preserves_source_and_resumes_the_actual_argument_future() {
        if !aot_enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let pattern = parse("(a b)");
        let init = parse("(effect)");
        let body = list([symbol("use"), symbol("a")]);
        let call = list([symbol("let"), pattern.clone(), init.clone(), body.clone()]);
        let site = list([symbol("site")]);
        let tail = list([list([symbol("later"), Value::Nil])]);
        let stack = compiled_source_frame(&e, site.clone(), &tail).unwrap();
        let env = parse("((outer . kept))");
        let prior = list([symbol("prior")]);
        let globe = e.globals["globe"].clone();
        let machine = list([Value::Nil, globe.clone()]);
        let queued = list([list([symbol("thread")]), globe]);
        let mut args = [call.clone(), env.clone(), stack, prior.clone(), machine.clone()];
        let Some(Step::AtSource { source, action }) = try_symbol_call_prefix(&mut e, &args).unwrap()
            else { panic!("direct scope did not enter") };
        assert!(identical(&source, &call));
        let Step::Call(mev, state) = *action else { unreachable!() };
        assert!(identical(&mev, &e.globals["mev"]));
        let [first, future, _, _] = fixed_fields(&state[0]).unwrap();
        assert!(identical(&car(&first).unwrap(), &init));
        let [_, _, Value::Closure(future)] = fixed_fields(&car(&future).unwrap()).unwrap() else { unreachable!() };
        assert!(future.lexical.fresh_scope_call);
        let stack = cdr(&cdr(&state[0]).unwrap()).unwrap();
        let first_value = list([symbol("shared")]);
        let value = list([first_value.clone(), symbol("second")]);
        let returned = Value::pair(value.clone(), prior.clone());
        let Value::Pair(first_name) = pattern else { unreachable!() };
        first_name.borrow_mut().0 = symbol("changed");
        let mut live = [stack.clone(), returned, machine];
        let Some(Step::Call(mev, resumed)) = try_argument_future(&e, &future, &live)
            else { panic!("live plain pattern should resume directly") };
        assert!(identical(&mev, &e.globals["mev"]));
        assert!(identical(&resumed[1], &prior));
        let [entered, bound] = fixed_fields(&car(&resumed[0]).unwrap()).unwrap();
        assert!(identical(&entered, &body));
        let cell = car(&cdr(&bound).unwrap()).unwrap();
        assert!(named(&car(&cell).unwrap(), "changed"));
        assert!(identical(&cdr(&cell).unwrap(), &first_value));
        assert!(identical(&cdr(&cdr(&bound).unwrap()).unwrap(), &env));
        let source_stack = cdr(&resumed[0]).unwrap();
        assert!(identical(&cdr(&source_stack).unwrap(), &tail));
        assert!(identical(&e.runtime_call("rbel/stack-source", vec![source_stack]).unwrap(), &site));

        // A pending thread rules out both the initial shortcut and direct
        // resume. Only completion of the original call may be scheduled.
        live[2] = queued.clone();
        let Some(Step::AtSource { action, .. }) = try_argument_future(&e, &future, &live)
            else { panic!("expected ordinary argument completion") };
        let Step::Call(applyf, completed) = *action else { unreachable!() };
        assert!(identical(&applyf, &e.globals["applyf"]));
        assert!(identical(&car(&completed[1]).unwrap(), &value));
        assert!(identical(&completed[4], &prior));
        assert!(identical(&completed[5], &queued));
        args[4] = queued;
        assert!(try_symbol_call_prefix(&mut e, &args).unwrap().is_none());
    }
}
