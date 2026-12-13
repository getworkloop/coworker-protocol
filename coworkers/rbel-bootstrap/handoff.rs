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
    Forward(Step),
}

fn pending_controls(e: &Evaluator, quote: &Rc<super::super::Closure>) -> Option<()> {
    // These helpers have no required native plans. A changed protected
    // field expires the library seal. Bound even the check for protection
    // so that an unprotected source with a cycle can only decline.
    fn guarded(value: &Value, fuel: &mut usize) -> bool {
        let Value::Pair(link) = value else { return true };
        if !link.compiled_syntax.get() || *fuel == 0 { return false; }
        *fuel -= 1;
        let fields = link.borrow();
        guarded(&fields.0, fuel) && guarded(&fields.1, fuel)
    }
    e.private_case.as_ref()?;
    e.short_circuit.as_ref()?;
    e.image_let.as_ref()?;
    if !e.library.canonical_host_if(&e.globals) { return None; }
    let helper = |name: &str| match e.globals.get(name)? {
        Value::Closure(source) => Some(source),
        _ => None,
    };
    for name in ["applyf", "applylit", "inwhere", "cadr", "no", "=", "some"] {
        helper(name)?.aot.for_evaluator(e)?;
    }
    let mut fuel = 128;
    for name in ["mem", "in", "cddr"] {
        let closure = helper(name)?;
        if !(guarded(&closure.parameters, &mut fuel) && guarded(&closure.body, &mut fuel)) {
            return None;
        }
    }
    warm_control_targets(e, quote)?;
    let warm = |name: &str, paths: &[&str]| {
        let owner = helper(name)?;
        for path in paths { warm_private_site(e, owner, path)?; }
        Some(())
    };
    // A pending atom cannot select a location. A literal primitive
    // selects the membership check and the first builtin tag, skipping
    // the closure validator, optional patterns and all extension paths.
    warm("applylit", &["dddadda", "dddaddda", "dddadddadddadadda", "dddadddadddddadadda",
                       "dddadddadddddddadda", "dddadddadddddddaddda",
                       "dddadddadddddddadddda", "dddadddadddddddaddddda"])?;
    warm("mem", &["dda", "dddada"])?;
    warm("some", &[""])?;
    warm("rbel/builtin-applylit", &["ddda"])?;
    let transformer = ordinary_macro_transformer(e.globals.get("case")?)?;
    warm_private_site(e, &transformer, "dadadadda")?;
    warm("bootstrap-case-thunks", &[""])?;
    warm("bootstrap-case-select", &[""])?;
    for &name in PROJECTION_TEMPLATES {
        if name != "bootstrap-or-form" { warm_template(e, name)?; }
    }
    Some(())
}

// A nested selector and a bare operand have no intervening call once the
// selector is known to succeed. Resolve actual cells now. The subject may
// have been edited by the previous callback, including through an alias.
#[inline(never)]
fn selector_operands(
    e: &mut Evaluator, fields: &[Value; 4], operator: &Value, globe: &Value,
) -> Option<Step> {
    let [call, lexical, stack, prior] = fields;
    let [_, first, second] = fixed_fields(call)?;
    let (selector, other, pending) = match (&first, &second) {
        (v @ Value::Pair(_), w @ (Value::Symbol(_) | Value::Character(_))) => (v, w, true),
        (w @ (Value::Symbol(_) | Value::Character(_)), v @ Value::Pair(_)) => (v, w, false),
        _ => return None,
    };
    let [Value::Symbol(name), input] = fixed_fields(selector)? else { return None };
    if !matches!(name.as_ref(), "car" | "cdr") || !matches!(input, Value::Symbol(_) | Value::Pair(_))
        || no_location(stack, e.globals.get("smark")?) != Some(true)
        || !attached(e, "vref", try_variable_access)
    { return None; }
    let quote = e.selector_guard(stack, globe)?;
    if pending { pending_controls(e, quote)?; }
    warm_selector_path(e)?;

    let resolve = |e: &mut Evaluator, form: &Value| {
        let (key, _) = ordinary_call_name(e, form, globe)?;
        if !matches!(live_association(&key, e.globals.get("forms")?.clone())?, Value::Nil) {
            return None;
        }
        let cell = live_lookup_cell(e, &key, lexical, stack, globe)?;
        let LiteralCall::Primitive(actual) = literal_call(&cdr(&cell).ok()?)? else { return None };
        if !identical(&actual, &key) { return None; }
        match &actual {
            Value::Symbol(name) if name.as_ref() == "car" => Some(true),
            Value::Symbol(name) if name.as_ref() == "cdr" => Some(false),
            _ => None,
        }
    };
    let outer = resolve(e, selector)?;
    let (subject, inner) = if matches!(input, Value::Pair(_)) {
        let [key, subject @ Value::Symbol(_)] = fixed_fields(&input)? else { return None };
        if !named(&key, "car") && !named(&key, "cdr") { return None; }
        (subject, Some(resolve(e, &input)?))
    } else {
        (input.clone(), None)
    };
    let read = |e: &mut Evaluator, expression: &Value|
        leaf_operand_value(e, expression, lexical, stack, globe);
    // A non-pair selector must signal through its actual private handler.
    // Nothing above has executed an operand or changed the caller.
    let select = |e: &mut Evaluator| {
        let mut value = read(e, &subject)?;
        if let Some(head) = inner { value = pair_field(&value, head).ok()?; }
        pair_field(&value, outer).ok()
    };
    let args = if pending {
        [select(e)?, read(e, other)?]
    } else {
        [read(e, other)?, select(e)?]
    };
    let action = dispatch_step(e, "applyf", vec![
        operator.clone(), list(args), lexical.clone(), stack.clone(), prior.clone(), machine(globe),
    ]);
    let mut step = Step::AtSource { source: call.clone(), action: Box::new(action) };
    if selector.source_site().is_some() {
        step = Step::AtSource { source: selector.clone(), action: Box::new(step) };
    }
    if inner.is_some() && input.source_site().is_some() {
        step = Step::AtSource { source: input, action: Box::new(step) };
    }
    #[cfg(test)] {
        let mut count = SELECTED.get();
        count[usize::from(pending)] += 1;
        SELECTED.set(count);
    }
    Some(step)
}

#[cfg(test)]
thread_local! {
    static SELECTED: std::cell::Cell<[usize; 2]> = const { std::cell::Cell::new([0; 2]) };
}

#[cfg(test)]
mod selector_tests {
    use super::*;

    fn read(source: &str) -> Value { crate::Reader::new(source).read_one().unwrap() }
    fn warm(e: &mut Evaluator) {
        let run = |e: &mut Evaluator, expr: &str| e.runtime_call("bootstrap-evaluator", vec![read(expr)]).unwrap();
        crate::assert_value(&run(e, "(no nil)"), "t");
        for _ in 0..3 {
            crate::assert_value(&run(e, r#"(id (car "ab") \a)"#), "t");
        }
        SELECTED.set([0; 2]);
    }
    fn ready() -> Option<Evaluator> {
        if HANDOFF.is_none() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return None; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return None; }
        warm(&mut e);
        Some(e)
    }
    fn state(form: &str, first: Value, expected: Value) -> [Value; 4] {
        let lexical = list([Value::pair(symbol("xs"), first), Value::pair(symbol("expected"), expected)]);
        [read(form), lexical, Value::Nil, read("(prior)")]
    }
    fn entered(e: &mut Evaluator, args: &[Value; 4], depth: usize) -> Option<Vec<Value>> {
        let globe = e.globals["globe"].clone();
        SELECTED.set([0; 2]);
        let next = operation(e, args, &globe, depth);
        if SELECTED.get() == [0,0] { return None; }
        let Some(Next::Exit(mut step)) = next else { panic!("source handoff") };
        let [_, a, b] = fixed_fields(&args[0]).unwrap();
        let selected = if matches!(a, Value::Pair(_)) { a } else { b };
        let [_, inner] = fixed_fields(&selected).unwrap();
        let mut sources = vec![];
        if inner.source_site().is_some() { sources.push(inner); }
        if selected.source_site().is_some() { sources.push(selected); }
        sources.push(args[0].clone());
        for expected in sources {
            let Step::AtSource { source, action } = step else { panic!("source handoff") };
            assert!(identical(&source, &expected));
            step = *action;
        }
        let Step::Call(target, passed) = step else { panic!("applyf") };
        assert!(identical(&target, &e.globals["applyf"]));
        assert!(identical(&passed[2], &args[1]) && identical(&passed[3], &args[2]));
        assert!(identical(&passed[4], &args[3]));
        Some(passed)
    }

    fn result_step(e: &Evaluator, name: &str, args: Value, stack: Value, prior: Value) -> Step {
        let op = list([symbol("lit"), symbol("prim"), symbol(name)]);
        let action = dispatch_step(e, "applyf", vec![
            op, args, Value::Nil, stack, prior, machine(&e.globals["globe"]),
        ]);
        Step::AtSource { source: read("(op x)"), action: Box::new(action) }
    }

    fn result(e: &mut Evaluator, step: &Step, depth: usize) -> Option<[Value; 2]> {
        let globe = e.globals["globe"].clone();
        let mut vm = crate::eval::base::Machine {
            frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth,
        };
        completed_call(e, &mut vm, step, &globe, &mut false)
    }

    #[test]
    fn completed_call_keeps_selected_values_and_fresh_constructor_cells() {
        let Some(mut e) = ready() else { return };
        let item = read("(shared . payload)");
        let pair = Value::pair(item.clone(), item.clone());
        let prior = read("(earlier)");
        let delivery = result_step(&e, "car", list([pair.clone()]), Value::Nil, prior.clone());
        let [_, results] = result(&mut e, &delivery, 0).expect("warm returned operand");
        assert!(identical(&car(&results).unwrap(), &item));
        assert!(identical(&cdr(&results).unwrap(), &prior));
        let joined = result_step(&e, "join", list([item.clone(), item.clone()]), Value::Nil, Value::Nil);
        let (_, a) = result(&mut e, &joined, 0).map(|[s, r]| (s, car(&r).unwrap())).unwrap();
        let [_, b] = result(&mut e, &joined, 0).unwrap();
        assert!(identical(&car(&a).unwrap(), &item) && identical(&cdr(&a).unwrap(), &item));
        assert!(!identical(&a, &car(&b).unwrap()));
        DIRECT_RESULTS.set(0);
        let answer = e.runtime_call("bootstrap-evaluator", vec![read("(id (car '(yes)) 'yes)")]).unwrap();
        crate::assert_value(&answer, "t");
        assert!(DIRECT_RESULTS.get() > 0);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let replacement = read("(updated)");
        peer.runtime_call("xar", vec![pair, replacement.clone()]).unwrap();
        let [_, result] = result(&mut e, &delivery, 0).unwrap();
        assert!(identical(&car(&result).unwrap(), &replacement));
    }

    #[test]
    fn completed_call_preserves_real_source_return_and_untouched_declines() {
        let Some(mut e) = ready() else { return };
        use crate::source::{Source, SourceSite};
        let file = Rc::new(Source::Bundled("bootstrap-dispatch.bel"));
        let stack = list([list([read("(id a b)"), Value::Nil])]);
        let mut step = result_step(&e, "cdr", read("((item . suffix))"), stack.clone(), Value::Nil);
        let Step::AtSource { source, .. } = &mut step else { unreachable!() };
        *source = source.clone().with_source(Rc::new(SourceSite { file: Some(file.clone()), line: Some(51) }));
        let globe = e.globals["globe"].clone();
        let mut vm = crate::eval::base::Machine {
            frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 3,
        };
        e.origin = None;
        let [s, r] = completed_call(&mut e, &mut vm, &step, &globe, &mut false).unwrap();
        assert!(identical(&s, &stack) && named(&car(&r).unwrap(), "suffix"));
        assert_eq!(vm.depth, 4);
        assert_eq!(vm.frames.len(), 1);
        assert!(e.origin == Some(file));
        assert!(matches!(e.run_machine(Step::Done(Value::Nil), vm).unwrap(), Value::Nil));
        assert!(e.origin.is_none());
        assert!(result(&mut e, &step, 1699).is_none());
        for (name, values) in [
            ("car", "(bad)"), ("id", "(x)"), ("xar", "((unchanged) new)"), ("car", "((a) b)"),
        ] {
            let value = read(values);
            let rejected = result_step(&e, name, value.clone(), Value::Nil, Value::Nil);
            assert!(result(&mut e, &rejected, 0).is_none());
            crate::assert_value(&value, values);
        }
        let mark = e.globals["smark"].clone();
        for entry in [symbol("pending"), list([mark.clone(), symbol("loc"), Value::Nil]),
            list([mark, symbol("fut"), read("(lit mac replacement)")])] {
            let rejected = result_step(&e, "car", read("((ok))"),
                list([list([entry, Value::Nil])]), Value::Nil);
            assert!(result(&mut e, &rejected, 0).is_none());
        }
        assert!(e.origin.is_none());
    }

    #[test]
    fn completed_call_rechecks_primitive_plans_sites_observers_and_peer_edits() {
        let Some(mut e) = ready() else { return };
        let step = result_step(&e, "car", read("((a))"), Value::Nil, Value::Nil);
        assert!(result(&mut e, &step, 0).is_some());
        let Value::Closure(owner) = &e.globals["applyprim"] else { unreachable!() };
        let Value::Pair(site) = literal_at(owner.body.clone(), "ddda").unwrap() else { unreachable!() };
        let old = site.host_expansion.take().unwrap();
        assert!(result(&mut e, &step, 0).is_none());
        assert!(site.host_expansion.borrow().is_none());
        site.host_expansion.replace(Some(old));
        let Value::Closure(get) = e.globals["get"].clone() else { unreachable!() };
        let old = get.aot.take();
        assert!(result(&mut e, &step, 0).is_none());
        get.aot.set(old);
        assert!(result(&mut e, &step, 0).is_some());
        use crate::eval::base::function_observer;
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(result(&mut e, &step, 0).is_none());
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        assert!(result(&mut e, &step, 0).is_some());
        let cell = live_association(&symbol("car"), e.globals["bootstrap-primitives"].clone()).unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xdr", vec![cell, Value::Primitive(Primitive::Cdr)]).unwrap();
        assert!(result(&mut e, &step, 0).is_none());
    }

    #[test]
    fn selector_handoff_preserves_the_live_item_and_suffix() {
        let Some(mut e) = ready() else { return };
        let tail = read("(later)");
        let item = Value::pair(symbol("first"), tail.clone());
        let input = list([item.clone()]);
        let left = state("(id (car xs) expected)", input.clone(), item.clone());
        let right = state("(join expected (cdr (car xs)))", input, item.clone());
        let actual = entered(&mut e, &left, 0).expect("pending selector");
        let [a, b] = fixed_fields(&actual[1]).unwrap();
        assert!(identical(&a, &item) && identical(&a, &b));
        assert_eq!(SELECTED.get(), [0,1]);
        let actual = entered(&mut e, &right, 0).expect("final selector chain");
        let [a, b] = fixed_fields(&actual[1]).unwrap();
        assert!(identical(&a, &item) && identical(&b, &tail));
        assert_eq!(SELECTED.get(), [1,0]);
        let replacement = read("(new)");
        e.runtime_call("xdr", vec![item, replacement.clone()]).unwrap();
        assert!(entered(&mut e, &right, 0).is_none(), "leave cold private branches intact");
        warm(&mut e);
        let actual = entered(&mut e, &right, 0).unwrap();
        let [_, new] = fixed_fields(&actual[1]).unwrap();
        assert!(identical(&new, &replacement));
    }

    #[test]
    fn selector_handoff_keeps_errors_dynamic_shadows_observers_and_raw_futures_in_bel() {
        let Some(mut e) = ready() else { return };
        let left = state("(id (car xs) expected)", read("(a)"), symbol("a"));
        assert!(entered(&mut e, &left, 0).is_some());
        assert!(entered(&mut e, &left, 1700).is_none());
        for args in [state("(id (car xs) expected)", symbol("bad"), symbol("a")),
                     state("(id (car xs) (effect))", read("(a)"), symbol("a")),
                     state("(id missing (cdr xs))", read("(a)"), symbol("a"))] {
            assert!(entered(&mut e, &args, 0).is_none());
        }
        for (kind, payload) in [("fut", read("(lit mac m)")), ("loc", symbol("where")),
                               ("bind", read("(car lit prim cdr)"))] {
            let mut args = left.clone();
            let marker = list([e.globals["smark"].clone(), symbol(kind), payload]);
            args[2] = list([list([marker, Value::Nil])]);
            assert!(entered(&mut e, &args, 0).is_none());
        }
        let mut shadow = left.clone();
        shadow[1] = Value::pair(read("(car lit prim cdr)"), shadow[1].clone());
        assert!(entered(&mut e, &shadow, 0).is_none());
        use crate::eval::base::function_observer;
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(entered(&mut e, &left, 0).is_none());
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        assert!(entered(&mut e, &left, 0).is_some());
    }

    #[test]
    fn selector_handoff_leaves_displaced_caches_and_cold_primitive_sites_alone() {
        let Some(mut e) = ready() else { return };
        let left = state("(id (car xs) expected)", read("(a)"), symbol("a"));
        let right = state("(id expected (car xs))", read("(a)"), symbol("a"));
        for (name, path) in [("applyprim", "ddda"), ("applyprim", "dddaddaddda"),
                             ("some", ""), ("mem", "dddada"), ("applylit", "dddadddadddddddadda")] {
            let Value::Closure(owner) = &e.globals[name] else { unreachable!() };
            let Value::Pair(site) = literal_at(owner.body.clone(), path).unwrap() else { unreachable!() };
            let saved = site.host_expansion.take().unwrap();
            assert!(entered(&mut e, &left, 0).is_none());
            assert_eq!(entered(&mut e, &right, 0).is_some(), name != "applyprim");
            assert!(site.host_expansion.borrow().is_none());
            site.host_expansion.replace(Some(saved));
            assert!(entered(&mut e, &left, 0).is_some());
        }
        let original = e.primitive_resolution.clone();
        e.primitive_resolution.1.insert(Rc::from("car"), Value::Primitive(Primitive::Cdr));
        assert!(entered(&mut e, &right, 0).is_none());
        e.primitive_resolution = original;
        assert!(entered(&mut e, &right, 0).is_some());
    }
}

// A successful symbol prefix creates two fresh objects: a result pair
// containing the operator and the next machine. For ordinary calls the
// source adapter forwards both unchanged. Create them only for an actual
// argument future, whose lexical scope can escape.
fn operation(e: &mut Evaluator, fields: &[Value; 4], globe: &Value, depth: usize) -> Option<Next> {
    let [call, lexical, stack, prior] = fields;
    if !attached(e, "evcall", try_symbol_call_prefix) { return None; }
    let (name, forms) = ordinary_call_name(e, call, globe)?;
    let prefix = [call, lexical, stack, prior];
    if matches!(name, Value::Pair(_)) {
        if depth >= 1699 { return None; }
        let step = computed_prefix(e, prefix, name, &forms, globe, &machine(globe))?;
        #[cfg(test)] FORWARDED.set(FORWARDED.get() + 1);
        return Some(Next::Forward(step));
    }
    let cell = live_lookup_cell(e, &name, lexical, stack, globe)?;
    if matches!(cell, Value::Nil) { return None; }
    let operator = cdr(&cell).ok()?;
    if scope_operator(e, &name) || !ordinary_call_operator(&operator)
        || !attached(e, "evcall2", try_call_source_adapter)
        || !attached(e, "rbel/reference-evcall2", try_call_setup)
    {
        if depth >= 1699 { return None; }
        #[cfg(test)] FORWARDED.set(FORWARDED.get() + 1);
        return Some(Next::Forward(resolved_prefix(e, prefix, &name, operator, &forms, globe)));
    }
    if let Some(step) = complete_leaf_operands(e, call, lexical, stack, &operator, prior, globe.clone()) {
        return Some(Next::Exit(step));
    }

    if depth < 1700 {
        if let Some(step) = selector_operands(e, fields, &operator, globe) {
            return Some(Next::Exit(step));
        }
    }
    let operands = cdr(call).ok()?;
    let args = [call.clone(), lexical.clone(), stack.clone(),
        Value::pair(operator.clone(), prior.clone()), machine(globe)];
    let next = schedule_operands(e, &args, operator, prior, operands)?;
    Some(Next::Resume([next, prior.clone()]))
}

// The expression and every operand have already run. The generated
// argument return and the leaf path both yield this same source-wrapped
// applyf call. Take only a successful, warmed primitive path back to mev.
// A failed proof leaves the caller's actual Step and registers untouched.
#[inline(never)]
fn completed_call(
    e: &mut Evaluator, vm: &mut super::super::Machine, step: &Step, globe: &Value,
    proof: &mut bool,
) -> Option<[Value; 2]> {
    if vm.depth >= 1699 { return None; }
    let mut action = step;
    while let Step::AtSource { action: next, .. } = action { action = next; }
    let Step::Call(callee, fields) = action else { return None };
    let [operator, arguments, _, stack, results, input] = fields.as_slice() else { return None };
    let [lit, kind, key] = fixed_fields(operator)?;
    if !named(&lit, "lit") || !named(&kind, "prim") { return None; }
    let Value::Symbol(name) = &key else { return None };
    let expected = match name.as_ref() {
        "car" => Some(Primitive::Car),
        "cdr" => Some(Primitive::Cdr),
        "id" => Some(Primitive::Id),
        "join" => Some(Primitive::Join),
        "type" => Some(Primitive::Type),
        "list" => None,
        _ => return None,
    };
    let [Value::Nil, root] = fixed_fields(input)? else { return None };
    if !identical(&root, globe) || !identical(callee, e.globals.get("applyf")?)
        || no_location(stack, e.globals.get("smark")?) != Some(true)
    { return None; }
    // Includes the caller's real stack. A raw macro future could observe
    // the omitted private let bindings. A location or a pending atom must
    // take the full validator, including its own shared expansion sites.
    e.selector_guard(stack, globe)?;
    if !*proof {
        // These plans and shared conditional sites cannot change inside
        // this loop. Each future, variable and registry row is read anew.
        e.binding_template.as_ref()?.controls.as_ref()?;
        warm_dispatch_path(e)?;
        let checked = |name: &str, n: usize| {
            let Value::Closure(c) = e.globals.get(name)? else { return None };
            let plan = c.aot.for_evaluator(e)?;
            (c.accumulator.is_none() && (plan.arity.0..=plan.arity.1).contains(&n))
                .then_some(plan.code)
        };
        if !std::ptr::fn_addr_eq(checked("applyf", 6)?, try_dispatch_applyf as Native)
            || !std::ptr::fn_addr_eq(checked("applylit", 6)?, try_dispatch_applylit as Native)
        { return None; }
        checked("get", 3)?;
        checked("reduce", 2)?;
        *proof = true;
    }

    // applyprim uses get with id on the live private registry, not a
    // cached operand resolution. Reject unknown or changed descriptors.
    let row = live_association(&key, e.globals.get("bootstrap-primitives")?.clone())?;
    let target = cdr(&row).ok()?;
    let value = if let Some(expected) = expected {
        if !matches!(target, Value::Primitive(actual) if actual == expected) { return None; }
        match expected {
            Primitive::Id | Primitive::Join => {
                let args: [Value; 2] = fixed_fields(arguments)?;
                expected.call(e, &args).ok()?
            }
            _ => {
                let args: [Value; 1] = fixed_fields(arguments)?;
                expected.call(e, &args).ok()?
            }
        }
    } else {
        // An attached rest constructor must itself reach its guarded
        // append plan. Keep its actual return value and pair identity.
        if !identical(&target, e.globals.get("list")?) { return None; }
        let Value::Closure(c) = target else { return None };
        let plan = c.aot.for_evaluator(e)?;
        if c.accumulator.is_some() || plan.arity != (0, 12) {
            return None;
        }
        let mut rest = arguments.clone();
        let mut args = Vec::new();
        while let Value::Pair(cell) = rest {
            if args.len() == plan.arity.1 { return None; }
            let fields = cell.borrow();
            args.push(fields.0.clone());
            rest = fields.1.clone();
        }
        if !matches!(rest, Value::Nil) || args.len() < plan.arity.0 { return None; }
        let Step::Done(value) = (plan.code)(e, &args).ok()?? else { return None };
        value
    };

    // Preserve every real source transition and its restoration frame.
    // The successful primitives above cannot inspect source locations.
    let mut action = step;
    while let Step::AtSource { source, action: next } = action {
        let _ = e.start_source_action(vm, source.clone(), Step::Done(Value::Nil));
        action = next;
    }
    #[cfg(test)]
    DIRECT_RESULTS.set(DIRECT_RESULTS.get() + 1);
    Some([stack.clone(), Value::pair(value, results.clone())])
}

#[cfg(test)]
thread_local! {
    static DIRECT_RESULTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
    static FORWARDED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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

        // A forwarded binding can commit an initializer. Exit immediately
        // with its real continuation, before reusing any proof in this loop.
        // Exit on an unknown target, on observable effects and on a
        // bounded back edge. Each exit owns the *current* arguments.
        let mut state = [stack.clone(), prior.clone()];
        let mut proof = false;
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
                Transfer::Operation(fields) => match operation(e, &fields, &globe, vm.depth) {
                    Some(Next::Resume(next)) => next,
                    Some(Next::Forward(step)) => return Ok(Some(step)),
                    Some(Next::Exit(step)) => match completed_call(e, vm, &step, &globe, &mut proof) {
                        Some(next) => next,
                        None => return Ok(Some(step)),
                    },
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
                    let step = argument_return(e, &c, &s, &r, FutureInput::Idle(&globe))
                        .unwrap_or_else(|| {
                            let args = [s, r, machine(&globe)];
                            try_operator_future(e, &c, &args)
                                .unwrap_or_else(|| Step::Call(Value::Closure(c), Vec::from(args)))
                        });
                    let Some(next) = completed_call(e, vm, &step, &globe, &mut proof)
                        else { return Ok(Some(step)) };
                    next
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
    fn linked_prefix_keeps_the_exact_machine_on_a_computed_operator_future() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let call = read("((choose f) (next x))");
        let environment = read("((x . held))");
        let stack = list([frame(symbol("later"))]);
        let results = read("(previous)");
        let globe = e.globals["globe"].clone();
        let fields = [call.clone(), environment.clone(), stack.clone(), results.clone()];
        let Some(Next::Forward(Step::Call(target, state))) =
            operation(&mut e, &fields, &globe, 0) else { panic!("computed operator") };
        assert!(identical(&target, &e.globals["mev"]));
        let c = future(&cdr(&state[0]).unwrap());
        for (name, source) in [("e", &call), ("a", &environment), ("s", &stack),
                               ("r", &results), ("m", &state[2])] {
            assert!(identical(c.lexical.get(name).unwrap(), source), "capture {name}");
        }
        let first = fixed_fields::<2>(&state[2]).unwrap();
        assert!(matches!(first[0], Value::Nil) && identical(&first[1], &globe));
        let resume = list([read("(other)"), globe.clone()]);
        let args = [stack, results, resume.clone()];
        let Some(Step::Call(adapter, actual)) = try_operator_future(&e, &c, &args)
            else { panic!("resume") };
        assert!(identical(&adapter, &e.globals["evcall2"]));
        assert!(identical(&actual[4], &resume));
        assert!(!identical(&resume, &state[2]));
        assert!(operation(&mut e, &fields, &globe, 1699).is_none());
        let Value::Closure(entry) = e.globals["evcall"].clone() else { unreachable!() };
        let saved = entry.aot.take();
        assert!(operation(&mut e, &fields, &globe, 0).is_none());
        entry.aot.set(saved);
        assert!(matches!(operation(&mut e, &fields, &globe, 0), Some(Next::Forward(_))));
    }

    #[test]
    fn linked_prefix_reuses_the_lookup_but_calls_the_live_adapter_after_a_shadow() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let call = read("(let value initial body)");
        let replacement = read("(lit prim join)");
        let scope = list([Value::pair(symbol("let"), replacement.clone())]);
        let prior = read("(result)");
        let stack = list([frame(symbol("next"))]);
        let fields = [call.clone(), scope.clone(), stack.clone(), prior.clone()];
        let globe = e.globals["globe"].clone();
        let Some(Next::Forward(Step::Call(target, args))) =
            operation(&mut e, &fields, &globe, 0) else { panic!("declined scope adapter") };
        assert!(identical(&target, &e.globals["evcall2"]));
        assert!(identical(&args[0], &call) && identical(&args[1], &scope));
        assert!(identical(&args[2], &stack));
        assert!(identical(&car(&args[3]).unwrap(), &replacement));
        assert!(identical(&cdr(&args[3]).unwrap(), &prior));
        let [Value::Nil, root] = fixed_fields(&args[4]).unwrap() else { unreachable!() };
        assert!(identical(&globe, &root));
    }

    #[test]
    fn linked_prefix_executes_the_initializer_once_and_preserves_its_alias() {
        if !active() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        FORWARDED.set(0);
        let answer = e.evaluate_bel(read(
            "(let cell (list 'held) (let result (do (xdr cell (cons 'once (cdr cell))) cell)
                 (list cell result)))")).unwrap();
        crate::assert_value(&answer, "((held once) (held once))");
        let [cell, returned] = fixed_fields(&answer).unwrap();
        assert!(identical(&cell, &returned));
        assert!(FORWARDED.get() > 0);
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
