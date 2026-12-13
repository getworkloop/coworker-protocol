//! Compile the syntax *returned* by a public transformer. Neither the
//! operands nor the resulting program run here. The selected closure
//! can also be called directly through an alias.
use super::*;

struct Entry {
    source: std::rc::Weak<crate::Pair>,
    prepared: Option<SourceTemplate>,
    shape: Option<Shape>,
}

// For a mutable definition, keep a flat copy of its authenticated
// structure. A new body can match the same grammar and still run other
// helpers. Compare it to the sealed source and lower its live constants.
struct Shape(Vec<Option<Value>>);

impl Shape {
    fn capture(source: &Value) -> Self {
        fn walk(source: &Value, items: &mut Vec<Option<Value>>) {
            if let Value::Pair(cell) = source {
                items.push(None);
                let pair = cell.borrow();
                walk(&pair.0, items);
                walk(&pair.1, items);
            } else {
                items.push(Some(source.clone()));
            }
        }
        let mut items = Vec::new();
        walk(source, &mut items);
        Self(items)
    }

    fn matches(&self, form: &Value) -> bool {
        fn walk(form: &Value, items: &mut std::slice::Iter<'_, Option<Value>>) -> bool {
            match (items.next(), form) {
                (Some(None), Value::Pair(cell)) => {
                    let pair = cell.borrow();
                    walk(&pair.0, items) && walk(&pair.1, items)
                }
                (Some(Some(expected)), value) => identical(expected, value),
                _ => false,
            }
        }
        let mut items = self.0.iter();
        walk(form, &mut items) && items.next().is_none()
    }
}

// Only inspect the authenticated image once. A stored plan requires
// protected source. A weak identity on mutable bodies prevents address
// reuse while leaving their current syntax to be lowered on each call.
pub(super) struct Index {
    targets: std::collections::HashMap<usize, Entry>,
    transformer: Rc<super::super::Closure>,
    protected_at: u64,
}

impl Index {
    pub(super) fn collect(e: &Evaluator, globe: &Value) -> Option<Self> {
        let registry = e.globals.get("bootstrap-primitives")?;
        let row = live_association(&symbol("bquote"), registry.clone())?;
        let Value::Closure(transformer) = cdr(&row).ok()? else { return None };
        let [arg] = fixed_fields(&transformer.parameters)?;
        if !named(&arg, "e") || transformer.lexical.local_pair.iter().any(Option::is_some)
            || !transformer.lexical.other_locals.is_empty()
        { return None; }
        let mut targets = std::collections::HashMap::new();
        let mut rest = globe.clone();
        for _ in 0..4096 {
            let Value::Pair(node) = rest else { break };
            let node = node.borrow();
            rest = node.1.clone();
            let Value::Pair(row) = &node.0 else { continue };
            let Some([tag, kind, target]) = fixed_fields(&row.borrow().1) else { continue };
            if !named(&tag, "lit") || !named(&kind, "mac") { continue; }
            let Value::Pair(pair) = &target else { continue };
            let Some(plan) = lower(&target) else { continue };
            // The bounded lowering already established a finite graph.
            let stable = protected_syntax(&target);
            targets.insert(Rc::as_ptr(pair) as usize, Entry {
                source: Rc::downgrade(pair),
                prepared: stable.then_some(plan),
                shape: (!stable).then(|| Shape::capture(&target)),
            });
        }
        Some(Self { targets, transformer, protected_at: crate::PROGRAM_WRITES.get() })
    }

    fn ready(&self, e: &Evaluator) -> Option<()> {
        if self.protected_at == u64::MAX || self.protected_at != crate::PROGRAM_WRITES.get()
            || !e.trusted_bundled_dependencies_current() || !e.public_leaf_quote
            || !e.public_function_constructor || self.transformer.aot.get().is_some()
            || self.transformer.program.get().is_some() || self.transformer.accumulator.is_some()
        { return None; }
        let image = e.image_let.as_ref()?;
        if !identical(e.globals.get("let")?, &image.binding)
            || !identical(e.globals.get("fn")?, &image.function)
        { return None; }
        // A peer may move an attached plan without changing any pair.
        for name in ["mev", "ev", "evmark", "evcall", "evcall2", "rbel/reference-evcall2", "vref",
                     "applyf", "applylit", "applyclo", "applym", "rbel/reference-canonical-applym",
                     "bqex", "append", "list", "reduce", "get", "rbel/source-frame"] {
            let Value::Closure(c) = e.globals.get(name)? else { return None };
            c.aot.for_evaluator(e)?;
        }
        Some(())
    }
}

// Only variable substitution and a splice of the actual rest parameter.
// Keep all computations in unquotes, nested quotes, malformed tails and
// arbitrary splices in the evaluator.
fn template(form: &Value, names: &[Rc<str>], rest: usize, fuel: &mut usize, depth: usize) -> Option<bool> {
    *fuel = fuel.checked_sub(1)?;
    let depth = depth.checked_sub(1)?;
    let Value::Pair(cell) = form else {
        return matches!(form, Value::Nil | Value::Symbol(_) | Value::Character(_)).then_some(false);
    };
    let fields = cell.borrow();
    if named(&fields.0, "comma") || named(&fields.0, "comma-at") {
        let [Value::Symbol(name)] = fixed_fields(&fields.1)? else { return None };
        let index = names.iter().position(|n| n == &name)?;
        return (index == rest || named(&fields.0, "comma")).then_some(true);
    }
    if named(&fields.0, "bquote") { return None; }
    let left = template(&fields.0, names, rest, fuel, depth)?;
    let right = template(&fields.1, names, rest, fuel, depth)?;
    Some(left || right)
}

fn variable(name: &str) -> bool {
    !matches!(name, "o" | "t" | "nil" | "lit" | "apply" | "scope" | "globe"
        | "lock" | "ins" | "outs" | "err" | "quote" | "bquote" | "cons" | "append"
        | "spa" | "spd" | "splice" | "let" | "letu" | "uvar" | "fn" | "do" | "list")
}

// A proper parameter list can cause public region preparation to install
// watches or change the template cache. The normal region builder declines
// a rest parameter before any of that work. Preserve that restriction.
fn lower(target: &Value) -> Option<SourceTemplate> {
    let [tag, kind, Value::Nil, mut params, body] = fixed_fields(target)? else { return None };
    if !named(&tag, "lit") || !named(&kind, "clo") { return None; }
    let mut names = Vec::new();
    let mut parameters = Vec::new();
    while let Value::Pair(link) = params {
        if names.len() >= 8 { return None; }
        let (Value::Symbol(name), tail) = link.borrow().clone() else { return None };
        names.push(name);
        parameters.push(TemplateParameter::Required);
        params = tail;
    }
    let Value::Symbol(tail) = params else { return None };
    let rest = names.len();
    names.push(tail);
    parameters.push(TemplateParameter::Rest);
    let quoted = if let Some([op, Value::Symbol(name), value]) = fixed_fields(&body) {
        if !named(&op, "letu") { return None; }
        names.push(name);
        value
    } else { body };
    let [op, source] = fixed_fields(&quoted)?;
    if !named(&op, "bquote") || names.iter().enumerate().any(|(i, name)|
        !variable(name) || names[..i].contains(name))
        || !template(&source, &names, rest, &mut 128, 32)?
    { return None; }
    let (builder, true) = expand_quasiquote(&source, 0, &mut 128, 32)? else { return None };
    let slots: Vec<_> = names.iter().map(|name| name.as_ref()).collect();
    let constructor = SyntaxConstruction::compile(&builder, &slots, 96)?;
    Some(SourceTemplate {
        target: target.clone(), temporaries: names.len() - parameters.len(), parameters, constructor,
    })
}

// Return a candidate to try_dispatch_applyf. Only that caller may
// commit it after publishing the real private constructor expansions.
pub(super) fn enter(e: &mut Evaluator, args: &[Value]) -> Option<Step> {
    let [target @ Value::Pair(pair), operands, _, stack, results, machine] = args else { return None };
    let templates = e.binding_template.as_ref()?;
    let index = templates.constructors.as_ref()?;
    let entry = index.targets.get(&(Rc::as_ptr(pair) as usize))?;
    if entry.source.as_ptr() != Rc::as_ptr(pair) { return None; }
    let [Value::Nil, globe] = fixed_fields(machine)? else { return None };
    if !bounded_macro_spine(operands) || !no_location(stack, &e.globals["smark"])? { return None; }
    index.ready(e)?;
    let live;
    let plan = match &entry.prepared {
        Some(plan) => plan,
        None => {
            if !entry.shape.as_ref()?.matches(target) { return None; }
            live = lower(target)?;
            &live
        }
    };
    let marker = templates.variable_marker.clone();
    let fresh = plan.temporaries != 0;
    let answer = plan.materialize(operands.clone(), &marker)?;
    if !e.constructor_sources_ready(pair, stack, &globe, fresh)
        || !e.binding_template_allowed(stack, &globe, true)
    { return None; }
    Some(dispatch_step(e, "mev", vec![stack.clone(), Value::pair(answer, results.clone()), machine.clone()]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::base::function_observer;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn application(e: &Evaluator, name: &str, text: &str) -> [Value; 6] {
        let descriptor = crate::eval::value_for(&symbol(name), e.globals["rbel/printer-globe"].clone()).unwrap();
        let [_, _, target] = fixed_fields(&descriptor).unwrap();
        [target, read(text), Value::Nil, Value::Nil, Value::Nil, list([Value::Nil, e.globals["globe"].clone()])]
    }

    fn ordinary(e: &mut Evaluator, args: &[Value]) -> Value {
        let saved = e.binding_template.as_mut().unwrap().constructors.take().unwrap();
        let value = e.runtime_call("applyf", args.to_vec()).unwrap();
        e.binding_template.as_mut().unwrap().constructors = Some(saved);
        value
    }

    fn measure(e: &mut Evaluator, args: &[Value]) -> (Value, usize) {
        TEMPLATE_PROBE.replace(Some((args[0].clone(), 0)));
        let result = e.runtime_call("applyf", args.to_vec()).unwrap();
        (result, TEMPLATE_PROBE.take().unwrap().1)
    }

    #[test]
    fn live_constructors_keep_aliases_and_allocate_fresh_temporaries() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (name, text) in [
            ("each", "(x (a b) (quote run) (quote after))"),
            ("while", "((call x) (do a b))"),
            ("when", "((if x y) (a b))"),
            ("loop", "(v (a) (cdr v) v (f v))"),
        ] {
            let args = application(&e, name, text);
            let anchors = list([args[0].clone(), args[1].clone()]);
            let _ = ordinary(&mut e, &args);
            let expected = ordinary(&mut e, &args);
            let (actual, hits) = measure(&mut e, &args);
            assert_eq!(hits, 1, "{name} under a warm private transformer");
            assert!(same_syntax(&actual, &expected));
            assert!(full_quasiquote_probe_tests::matching_pairs(&actual, &expected, &anchors), "{name}");
            let again = e.runtime_call("applyf", args.to_vec()).unwrap();
            assert!(!identical(&actual, &again));
            if name == "while" {
                assert!(!identical(&literal_at(actual, "da").unwrap(), &literal_at(again, "da").unwrap()));
            }
        }
    }

    #[test]
    fn live_constructors_decline_observed_calls_and_recheck_peer_syntax() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let args = application(&e, "each", "(v items (f v))");
        let _ = ordinary(&mut e, &args);
        let expected = ordinary(&mut e, &args);
        assert!(enter(&mut e, &args).is_some());
        let mut changed = args.clone();
        changed[5] = list([list([symbol("queued")]), e.globals["globe"].clone()]);
        assert!(enter(&mut e, &changed).is_none());
        changed = args.clone();
        changed[3] = list([list([list([e.globals["smark"].clone(), symbol("bind"),
            Value::pair(symbol("cons"), symbol("other"))]), Value::Nil])]);
        assert!(enter(&mut e, &changed).is_none());
        TEMPLATE_PROBE.replace(Some((args[0].clone(), 0)));
        let call = e.globals["applyf"].clone();
        let deep = e.call(call, args.to_vec(), &Scope::default(), 1700).unwrap();
        assert!(same_syntax(&deep, &expected));
        assert_eq!(TEMPLATE_PROBE.take().unwrap().1, 0);
        {
            let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
            function_observer::interactive_start(&e, Value::Nil).unwrap();
            function_observer::refresh(&e);
            assert!(enter(&mut e, &args).is_none());
            function_observer::interactive_stop(&e).unwrap();
            function_observer::refresh(&e);
        }
        e.runtime_call("xar", vec![read("(unrelated)"), symbol("edited")]).unwrap();
        let (answer, _) = measure(&mut e, &args);
        assert!(same_syntax(&answer, &expected));
        assert!(same_syntax(&ordinary(&mut e, &args), &expected));
        assert!(enter(&mut e, &args).is_some());
        let [_, _, _, _, body] = fixed_fields(&args[0]).unwrap();
        let [_, quoted] = fixed_fields(&body).unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![body, symbol("quote")]).unwrap();
        assert!(enter(&mut e, &args).is_none());
        assert!(identical(&e.runtime_call("applyf", args.to_vec()).unwrap(), &quoted));
    }

    #[test]
    fn live_constructor_retains_operands_and_public_return_tail() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut args = application(&e, "when", "(x (call x))");
        let _ = ordinary(&mut e, &args);
        let _ = ordinary(&mut e, &args);
        let tail = read("(kept result)");
        args[4] = tail.clone();
        let Some(Step::Call(target, state)) = enter(&mut e, &args) else { unreachable!() };
        assert!(identical(&target, &e.globals["mev"]));
        assert!(identical(&state[0], &args[3]) && identical(&state[2], &args[5]));
        assert!(identical(&cdr(&state[1]).unwrap(), &tail));
        let result = car(&state[1]).unwrap();
        let original = literal_at(args[1].clone(), "da").unwrap();
        e.runtime_call("xar", vec![original, symbol("changed")]).unwrap();
        let mut normal = args.clone();
        normal[4] = Value::Nil;
        assert!(same_syntax(&result, &ordinary(&mut e, &normal)));
    }

    #[test]
    fn live_constructor_rechecks_even_another_well_formed_body() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let args = application(&e, "each", "(x (a b) (call x))");
        for _ in 0..2 { let _ = ordinary(&mut e, &args); }
        assert_eq!(measure(&mut e, &args).1, 1);
        let [_, _, _, parameters, body] = fixed_fields(&args[0]).unwrap();
        let name = car(&parameters).unwrap();
        let slot = cdr(&body).unwrap();
        let original = car(&slot).unwrap();
        let other = list([list([symbol("comma"), name])]);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![slot.clone(), other]).unwrap();
        assert!(lower(&args[0]).is_some());
        let (result, hits) = measure(&mut e, &args);
        assert_eq!(hits, 0);
        assert!(same_syntax(&result, &ordinary(&mut e, &args)));
        peer.runtime_call("xar", vec![slot, original]).unwrap();
        assert!(same_syntax(&measure(&mut e, &args).0, &ordinary(&mut e, &args)));
    }

    #[test]
    fn live_constructor_leaves_peer_registry_changes_and_unknown_targets_to_bel() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for replacement in [Value::Primitive(Primitive::Id), Value::Nil, symbol("unknown")] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let args = application(&e, "loop", "(v (a) (cdr v) v (f v))");
            for _ in 0..2 { let _ = ordinary(&mut e, &args); }
            assert_eq!(measure(&mut e, &args).1, 1);
            let row = live_association(&symbol("join"), e.globals["bootstrap-primitives"].clone()).unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            peer.runtime_call("xdr", vec![row, replacement]).unwrap();
            e.runtime_call("xar", vec![read("(x)"), Value::Nil]).unwrap();
            let revision = e.primitive_resolution.0;
            let count = e.primitive_resolution.1.len();
            assert!(try_binding_template(&mut e, &args).is_none());
            assert_eq!(e.primitive_resolution.0, revision);
            assert_eq!(e.primitive_resolution.1.len(), count);
        }
    }

    #[test]
    fn splice_keeps_live_source_edits_across_successive_attachments() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for name in ["each", "when"] {
            let mut owner = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let args = application(&owner, name, "(x things (f x))");
            let [_, _, _, _, body] = fixed_fields(&args[0]).unwrap();
            let [_, original] = fixed_fields(&body).unwrap();
            let before = ordinary(&mut owner, &args);
            owner.activate_bundled_compiler(false);
            for _ in 0..2 { let _ = ordinary(&mut owner, &args); }
            assert_eq!(measure(&mut owner, &args).1, 1, "{name} after attachment");
            let revision = owner.expansion_revision;
            peer.runtime_call("xar", vec![body.clone(), symbol("quote")]).unwrap();
            assert_eq!(owner.expansion_revision, revision);
            for reconnect in [false, true] {
                if reconnect { owner.activate_bundled_compiler(false); }
                let (actual, hits) = measure(&mut owner, &args);
                assert_eq!(hits, 0, "{name}");
                assert!(identical(&actual, &original), "{name}");
            }
            peer.runtime_call("xar", vec![body, symbol("bquote")]).unwrap();
            owner.activate_bundled_compiler(false);
            let (actual, _) = measure(&mut owner, &args);
            assert!(same_syntax(&actual, &before), "{name} restored");
        }
    }

    #[test]
    fn splice_rechecks_peer_changes_to_helpers_after_reattachment() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name, helper, text, replacement) in [
            ("while", "uvar", "(p (f x))", "(quote alternate)"),
            ("when", "spa", "(p (f x))", "(quote (alternate))"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let args = application(&e, name, text);
            let before = ordinary(&mut e, &args);
            e.activate_bundled_compiler(false);
            for _ in 0..2 { let _ = ordinary(&mut e, &args); }
            assert_eq!(measure(&mut e, &args).1, 1);
            let function = crate::eval::value_for(&symbol(helper), e.globals["rbel/printer-globe"].clone()).unwrap();
            let cell = literal_at(function, "dddd").unwrap();
            let revision = e.expansion_revision;
            peer.runtime_call("xar", vec![cell, read(replacement)]).unwrap();
            assert_eq!(e.expansion_revision, revision);
            for reconnect in [false, true] {
                if reconnect { e.activate_bundled_compiler(false); }
                let (actual, hits) = measure(&mut e, &args);
                assert_eq!(hits, 0, "{helper}");
                let saved = e.binding_template.take();
                let expected = e.runtime_call("applyf", args.to_vec()).unwrap();
                e.binding_template = saved;
                assert!(!same_syntax(&expected, &before), "{helper}");
                assert!(same_syntax(&expected, &actual), "{helper}");
            }
        }
    }

    #[test]
    fn live_constructor_bounds_reject_computation_cycles_and_shadowed_helpers() {
        for source in [
            "(lit clo nil (v . body) (bquote ((comma (call v)) (comma-at body))))",
            "(lit clo nil (v . body) (bquote ((comma-at v) (comma-at body))))",
            "(lit clo nil (cons . body) (bquote ((comma cons) (comma-at body))))",
            "(lit clo nil (v . v) (bquote ((comma v))))",
            "(lit clo nil (v) (bquote ((comma v))))",
        ] { assert!(lower(&read(source)).is_none()); }
        let source = read("(lit clo nil (v . body) (bquote ((comma v))))");
        let Value::Pair(root) = literal_at(source.clone(), "ddddada").unwrap() else { unreachable!() };
        root.borrow_mut().1 = Value::Pair(root.clone());
        assert!(lower(&source).is_none());
        root.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn splice_preserves_real_join_publication_across_peer_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name, text, joins) in [
            ("each", "(x (a b) (call x))", false),
            ("while", "((call x) (do a b))", true),
            ("when", "((if x y) (a b))", false),
            ("loop", "(v (a) (cdr v) v (f v))", true),
        ] {
            let run = |disabled| {
                let mut e = Evaluator::for_stdin_document().unwrap();
                if disabled { e.binding_template.as_mut().unwrap().constructors = None; }
                let args = application(&e, name, text);
                let mut peer = Evaluator::for_stdin_document().unwrap();
                for _ in 0..2 { e.runtime_call("applyf", args.to_vec()).unwrap(); }
                e.runtime_call("xar", vec![read("(data)"), symbol("written")]).unwrap();
                let (_, hits) = measure(&mut e, &args);
                let revision = e.expansion_revision;
                let row = live_association(&symbol("join"), e.globals["bootstrap-primitives"].clone()).unwrap();
                peer.runtime_call("xdr", vec![row, Value::Primitive(Primitive::Id)]).unwrap();
                assert_eq!(e.expansion_revision, revision);
                let actual = e.runtime_form(read("((lit prim join) (lit . held) nil)")).unwrap();
                (actual, hits)
            };
            let (answer, hits) = run(true);
            assert_eq!(hits, 0);
            assert_eq!(matches!(answer, Value::Pair(_)), joins, "{name}");
            let (candidate, hits) = run(false);
            assert_eq!(hits, 1, "{name}");
            assert!(same_syntax(&candidate, &answer), "{name}");
        }
    }

    #[test]
    fn splice_declines_after_attached_plan_moves_or_owner_disappears() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for helper in ["applylit", "applyclo", "mev", "bqex", "get", "reduce",
                       "host-pattern-contains", "host-expand-pattern-fn", "bootstrap-expand-if"] {
            let mut owner = Evaluator::for_stdin_document().unwrap();
            let mut other = Evaluator::for_stdin_document().unwrap();
            let args = application(&owner, "while", "(p (f x))");
            let expected = ordinary(&mut owner, &args);
            let _ = ordinary(&mut owner, &args);
            assert_eq!(measure(&mut owner, &args).1, 1, "{helper} before move");
            let Value::Closure(c) = owner.globals[helper].clone() else { unreachable!() };
            assert!(c.aot.for_evaluator(&owner).is_some());
            other.runtime_call("rbel-bind", vec![symbol(helper), Value::Closure(c.clone())]).unwrap();
            other.activate_bundled_compiler(false);
            assert!(c.aot.for_evaluator(&owner).is_none(), "{helper} moved");
            let (result, hits) = measure(&mut owner, &args);
            assert_eq!(hits, 0, "{helper} moved");
            assert!(same_syntax(&result, &expected), "{helper} moved");
            drop(other);
            owner.runtime_call("xar", vec![read("(other)"), symbol("edited")]).unwrap();
            let (result, hits) = measure(&mut owner, &args);
            assert_eq!(hits, 0, "{helper} dropped");
            assert!(same_syntax(&result, &ordinary(&mut owner, &args)), "{helper} dropped");
        }
    }

    #[test]
    fn splice_reads_live_public_aliases_after_peer_replaces_a_constructor_helper() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name,helper,text,alternative) in [
            ("while","uvar","(p (f x))","(quote replacement)"),
            ("when","spa","(p (f x))","(quote (replacement))"),
        ] {
            let mut owner = Evaluator::for_stdin_document().unwrap();
            let args = application(&owner, name, text);
            for _ in 0..2 { let _ = ordinary(&mut owner, &args); }
            let (before, hits) = measure(&mut owner, &args);
            assert_eq!(hits, 1);
            let library = owner.globals["rbel/printer-globe"].clone();
            let function = crate::eval::value_for(&symbol(helper), library).unwrap();
            let body = literal_at(function, "dddd").unwrap();
            let revision = owner.expansion_revision;
            let mut peer = Evaluator::for_stdin_document().unwrap();
            peer.runtime_call("xar", vec![body, read(alternative)]).unwrap();
            assert_eq!(revision, owner.expansion_revision);
            let (actual, hits) = measure(&mut owner, &args);
            assert_eq!(hits, 0, "peer {helper}");
            owner.binding_template = None;
            let expected = owner.runtime_call("applyf", args.to_vec()).unwrap();
            assert!(!same_syntax(&before, &expected), "{helper} ineffective probe");
            assert!(same_syntax(&actual, &expected), "{helper} peer result");
        }
    }

    #[test]
    fn splice_leaves_errors_cyclic_operands_and_empty_rest_in_order() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut args = application(&e, "each", "(item items)");
        let expected = ordinary(&mut e, &args);
        let actual = e.runtime_call("applyf", args.to_vec()).unwrap();
        assert!(same_syntax(&actual, &expected));
        for operands in [read("nil"), read("(item)"), read("(item items . broken)")] {
            args[1] = operands;
            assert!(enter(&mut e, &args).is_none());
        }
        let Value::Pair(tail) = read("(last)") else { unreachable!() };
        args[1] = list([symbol("item"), symbol("items")]);
        let Value::Pair(end) = cdr(&args[1]).unwrap() else { unreachable!() };
        end.borrow_mut().1 = Value::Pair(tail.clone());
        tail.borrow_mut().1 = Value::Pair(tail.clone());
        assert!(enter(&mut e, &args).is_none());
        tail.borrow_mut().1 = Value::Nil;
    }
}
