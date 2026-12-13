use super::{canonical_private_if_and_quote, car, identical, list, named, ordinary_macro_transformer,
    protected_closure_source, protected_macro_registry, protected_syntax, same_syntax, symbol};
use crate::{eval::{value_for, Closure, Evaluator, Primitive, Scope}, Reader, Value};

pub(in crate::eval) struct PrivateCase {
    operator: Value,
}

fn read(source: &str) -> Value {
    Reader::new(source).read_one().expect("invalid private case compiler template")
}

fn matches_closure(closure: &Closure, parameters: &str, body: &Value) -> bool {
    closure.lexical.local_pair.iter().all(Option::is_none)
        && closure.lexical.other_locals.is_empty()
        && same_syntax(&read(parameters), &closure.parameters)
        && same_syntax(body, &closure.body)
        && protected_closure_source(closure)
}

// Construct the expected closure body of a bootstrap-template from its source.
fn template_body(form: Value) -> Value {
    let Value::Pair(pair) = form else { return list([symbol("quote"), form]); };
    let (first, rest) = pair.borrow().clone();
    if named(&first, "unquote") { return car(&rest).unwrap(); }
    list([list([symbol("lit"), symbol("prim"), symbol("join")]), template_body(first), template_body(rest)])
}

impl PrivateCase {
    pub(in crate::eval) fn certify(e: &Evaluator) -> Option<Self> {
        if !e.trusted_bundled_dependencies_current() || e.image_let.is_none()
            || !canonical_private_if_and_quote(e)
        { return None; }
        let operator = e.globals.get("case")?;
        let transformer = ordinary_macro_transformer(operator)?;
        let registry = e.globals.get("bootstrap-primitives")?.clone();
        let registered = value_for(&symbol("bootstrap-expand-case"), registry.clone())?;
        if !identical(&registered, &Value::Closure(transformer.clone()))
            || !protected_syntax(operator)
            || !protected_macro_registry(registry.clone(),
                &["bootstrap-expand-case", "join", "car", "cdr", "id", "type"])
            || !matches_closure(&transformer, "(expression . clauses)", &read(
                "(join (join (bootstrap-case-function (bootstrap-case-select clauses 'alternatives))
                       (join expression (bootstrap-case-thunks clauses))) nil)"))
        { return None; }
        for (name, primitive) in [("join", Primitive::Join), ("car", Primitive::Car),
            ("cdr", Primitive::Cdr), ("id", Primitive::Id), ("type", Primitive::Type)]
        {
            let expected = Value::Primitive(primitive);
            if !identical(e.globals.get(name)?, &expected)
                || !identical(&value_for(&symbol(name), registry.clone())?, &expected)
            { return None; }
        }
        for (name, parameters, source) in [
            ("bootstrap-case-thunks", "(clauses)", "(if (id clauses nil) (join '(fn nil nil) nil)
                (id (cdr clauses) nil) (join (bootstrap-thunk-form (car clauses)) nil)
                (join (bootstrap-thunk-form (car (cdr clauses))) (bootstrap-case-thunks (cdr (cdr clauses)))))"),
            ("bootstrap-case-select", "(clauses remaining)",
                "(if (id (cdr clauses) nil) (bootstrap-case-value remaining)
                    (bootstrap-case-arm (car clauses) remaining
                      (bootstrap-case-select (cdr (cdr clauses)) (bootstrap-case-tail remaining))))"),
        ] {
            let Value::Closure(helper) = e.globals.get(name)? else { return None };
            if !matches_closure(helper, parameters, &read(source)) { return None; }
        }
        for (name, parameters, template) in [
            ("bootstrap-thunk-form", "(body)", "(fn nil ,body)"),
            ("bootstrap-case-value", "(remaining)", "(car ,remaining)"),
            ("bootstrap-case-tail", "(remaining)", "(cdr ,remaining)"),
            ("bootstrap-case-arm", "(name remaining next)", "(if (id key ',name) (car ,remaining) ,next)"),
            ("bootstrap-case-function", "(body)", "(fn (key . alternatives) ,body)"),
        ] {
            let Value::Closure(helper) = e.globals.get(name)? else { return None };
            if !matches_closure(helper, parameters, &template_body(read(template))) { return None; }
        }
        Some(Self { operator: operator.clone() })
    }

    pub(in crate::eval) fn select(&self, e: &Evaluator, operator: &Value, args: &[Value],
        scope: &Scope, depth: usize) -> Option<Value>
    {
        // Bound expansion depth and decline before evaluating anything. The
        // generated selector and thunks resolve these names in the caller.
        if !e.private_controls_current() || !(2..=10).contains(&args.len())
            || args.len() % 2 != 0 || depth >= 1800
            || !e.trusted_bundled_dependencies_current() || !identical(&self.operator, operator)
            || ["fn", "if", "id", "car", "cdr", "quote"].iter().any(|name| scope.get(name).is_some())
        { return None; }
        let (key, rest) = args.split_first()?;
        let key = match key {
            Value::Symbol(name) => scope.get(name)?.clone(),
            Value::Pair(call) => {
                let call = call.borrow();
                if !named(&call.0, "car") { return None; }
                let Value::Pair(operand) = &call.1 else { return None };
                let operand = operand.borrow();
                let (Value::Symbol(name), Value::Nil) = &*operand else { return None };
                car(scope.get(name)?).ok()?
            }
            _ => return None,
        };
        let (default, clauses) = rest.split_last()?;
        // Constructing even an unselected thunk may compile (and mark) its
        // source. Keep the ordinary path whenever this would be observable.
        let may_mark = |arm: &Value| matches!(arm, Value::Pair(p) if super::super::Program::may_compile(p));
        if may_mark(default) { return None; }
        let mut selected = None;
        for clause in clauses.chunks_exact(2) {
            let label = &clause[0];
            let arm = &clause[1];
            if !matches!(label, Value::Symbol(_)) || may_mark(arm) { return None; }
            if selected.is_none() && identical(&key, label) { selected = Some(arm); }
        }
        Some(selected.unwrap_or(default).clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{eval::{proper_list, structurally_equal}, source::Document};

    fn hits() -> usize { super::super::super::PRIVATE_CASE_HITS.with(|hits| hits.replace(0)) }
    fn enabled() -> bool {
        super::super::has_generated_native_entries() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }

    fn probes(sources: &[&str]) -> (Evaluator, Vec<Value>) {
        let mut seed = Evaluator::for_stdin_document().unwrap();
        seed.globals.insert("private-case-probes".into(), list(sources.iter().map(|s| read(s))));
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut e = Evaluator::restore_library(Document::stdin().unwrap(), &image).unwrap();
        assert!(e.private_case.is_none());
        e.seal_trusted_bundled_dependencies();
        assert_eq!(e.private_case.is_some(), enabled());
        let forms = proper_list(e.globals["private-case-probes"].clone()).unwrap();
        (e, forms)
    }

    #[test]
    fn private_case_entry_and_template_peers() {
        if !enabled() { return; }
        fn quote(form: &Value) -> Option<Value> {
            let Value::Pair(p) = form else { return None };
            let (head, tail) = p.borrow().clone();
            if named(&head, "quote") {
                let [_, arg] = super::super::fixed_fields(form)?;
                return (!matches!(arg, Value::Nil)).then(|| form.clone());
            }
            quote(&head).or_else(|| quote(&tail))
        }
        let mut differences = Vec::new();
        for (target, edit) in [
            ("case", "quote"),
            ("bootstrap-case-select", "if"),
            ("bootstrap-case-thunks", "if"),
            ("bootstrap-case-thunks", "quote"),
            ("bootstrap-case-value", "quote"),
            ("bootstrap-case-tail", "quote"),
            ("bootstrap-case-arm", "quote"),
            ("bootstrap-case-function", "quote"),
            ("bootstrap-thunk-form", "quote"),
            ("bootstrap-case-function", "cdr"),
            ("bootstrap-case-function", "join"),
        ] {
            let fallback = matches!(target, "bootstrap-case-value" | "bootstrap-case-tail");
            let expected = if fallback { "other" } else { "ok" };
            let (mut e, forms) = probes(&[
                "(case (car input) wanted 'ok 'other)",
                "(case key wanted 'ok 'other)",
                "(case missing wanted 'ok)",
            ]);
            let mut scope = Scope::default();
            scope.insert("input".into(), if fallback { read("(unused)") } else { read("(wanted)") });
            scope.insert("key".into(), if fallback { symbol("unused") } else { symbol("wanted") });
            scope.insert("missing".into(), symbol("unused"));
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let helper = if target == "case" {
                ordinary_macro_transformer(&e.globals[target]).unwrap()
            } else {
                let Value::Closure(helper) = &e.globals[target] else { unreachable!() };
                helper.clone()
            };
            let site = if edit == "if" { helper.body.clone() } else { quote(&helper.body).unwrap() };
            let descriptor = if edit == "if" { "if" } else { "quote" };
            let owner = e.globals[descriptor].clone();
            let (key, replacement) = match edit {
                "cdr" => ("cdr", Value::Primitive(Primitive::Car)),
                "join" => ("join", Value::Primitive(Primitive::Id)),
                macro_name => {
                    let name = if macro_name == "if" { "bootstrap-expand-if" } else { "bootstrap-expand-quote" };
                    (name, peer.runtime_form(read("(rbel-closure args nil)")).unwrap())
                }
            };
            let registry = Value::pair(Value::pair(symbol(key), replacement),
                peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol(descriptor), owner.clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            while peer.expansion_revision >= e.expansion_revision {
                e.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
            }
            let plan = e.private_case.take();
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), expected);
            e.private_case = plan;
            hits();
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), expected);
            assert_eq!(hits(), 1);
            let revision = e.expansion_revision;
            let fill = |peer: &mut Evaluator| {
                if matches!(edit, "cdr" | "join") {
                    for _ in 0..3 {
                        peer.call(Value::Closure(helper.clone()), vec![symbol("body")], &Scope::default(), 0).unwrap();
                    }
                } else {
                    assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Nil)));
                }
            };
            fill(&mut peer);
            while peer.expansion_revision < revision {
                peer.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
            }
            assert_eq!(peer.expansion_revision, revision);
            fill(&mut peer);
            {
                let Value::Pair(pair) = &site else { unreachable!() };
                let cache = pair.host_expansion.borrow();
                let entry = cache.as_ref().unwrap();
                assert!(identical(&entry.callable, &owner));
                assert_eq!(entry.revision, revision);
                match edit {
                    "cdr" => assert!(matches!(entry.immediate_call.as_ref().unwrap().target.get(), Some(Primitive::Car))),
                    "join" => {
                        let super::super::super::ControlForm::Template { call, .. } =
                            &helper.program.get().unwrap().form else { unreachable!() };
                        assert!(matches!(call.target.get(), Some((r, Primitive::Id)) if r == revision));
                    }
                    _ => assert!(matches!(entry.form, Value::Nil)),
                }
            }
            let count = if target == "bootstrap-case-thunks" && edit == "quote" { 3 } else { 2 };
            for (index, form) in forms.iter().take(count).enumerate() {
                hits();
                let actual = e.eval(form.clone(), &scope, 0);
                let admitted = hits();
                let plan = e.private_case.take();
                let normal = e.eval(form.clone(), &scope, 0);
                e.private_case = plan;
                let show = |v: &std::result::Result<Value,String>| match v {
                    Ok(Value::Symbol(s)) => format!("symbol {s}"),
                    Ok(v) => v.type_name().to_owned(),
                    Err(m) => format!("err {m}"),
                };
                eprintln!("CASE_PEER site={target} edit={edit} car={} hits={admitted} actual={:?} normal={:?}", index == 0, show(&actual), show(&normal));
                let expected = match (target, edit, index) {
                    ("bootstrap-case-thunks", "quote", 0 | 1) => "symbol ok",
                    (_, "cdr", _) => "err expected a proper list",
                    _ => "err expected a callable value",
                };
                assert_eq!(show(&normal), expected, "{target} {edit} {index}");
                if show(&actual) != expected || (normal.is_err() && admitted != 0) {
                    differences.push((target, edit, index));
                }
            }
        }
        assert!(differences.is_empty(), "skipped displaced expansions {differences:?}");
    }

    #[test]
    fn private_case_declines_target_only_peer_writes() {
        use super::super::super::{ControlForm, ExpansionChange, ExpansionHistory};
        if !enabled() { return; }
        fn quotes(form: &Value, out: &mut Vec<Value>) {
            let Value::Pair(p) = form else { return };
            let (head, tail) = p.borrow().clone();
            if named(&head, "quote") {
                out.push(form.clone());
            } else {
                quotes(&head, out);
                quotes(&tail, out);
            }
        }
        for template in [false, true] {
            let (mut e, forms) = probes(&["(case key wanted 'ok 'other)"]);
            let mut scope = Scope::default();
            scope.insert("key".into(), symbol("wanted"));
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let (name, alternate) = if template { ("join", Primitive::Id) } else { ("cdr", Primitive::Car) };
            let registry = Value::pair(Value::pair(symbol(name), Value::Primitive(alternate)),
                peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol("quote"), e.globals["quote"].clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            while peer.expansion_revision > e.expansion_revision {
                e.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
            }
            while peer.expansion_revision < e.expansion_revision {
                peer.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
            }
            let Value::Closure(helper) = e.globals["bootstrap-case-function"].clone() else { unreachable!() };
            let ControlForm::Template { call, .. } = &helper.program.get().unwrap().form else { unreachable!() };
            let mut sites = Vec::new();
            quotes(&helper.body, &mut sites);
            assert!(!sites.is_empty());
            let argument = |site: &Value| list([symbol("join"), site.clone(), Value::Nil]);
            for site in &sites {
                e.runtime_form(site.clone()).unwrap();
                if template { e.runtime_form(argument(site)).unwrap(); }
                let Value::Pair(pair) = site else { unreachable!() };
                let cache = pair.host_expansion.borrow();
                let entry = cache.as_ref().unwrap();
                assert_eq!(entry.revision, e.expansion_revision);
                assert!(entry.immediate_call.as_ref().unwrap().target.get() == template.then_some(Primitive::Cdr));
            }
            assert!(call.target.get().is_none());
            hits();
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "ok");
            assert_eq!(hits(), 1);
            assert!(e.private_controls_current());
            peer.with_expansion_history(|peer| {
                if template {
                    peer.call(Value::Closure(helper.clone()), vec![symbol("body")], &Scope::default(), 0).unwrap();
                    assert!(matches!(call.target.get(), Some((r, Primitive::Id)) if r == e.expansion_revision));
                } else {
                    let result = peer.runtime_form(argument(&sites[0])).unwrap();
                    crate::assert_value(&result, "(lit)");
                }
                let ExpansionHistory(changes) = peer.library.expansion_history.as_ref().unwrap();
                assert!(!changes.is_empty());
                for change in changes {
                    match change {
                        ExpansionChange::Site(..) => panic!("non-isolated static expansion"),
                        ExpansionChange::Immediate(..) => assert!(!template),
                        ExpansionChange::Template(..) => assert!(template),
                    }
                }
                Some(())
            }).unwrap();
            assert!(!e.private_controls_current());
            drop(peer);
            for reattach in [false, true] {
                if reattach { e.activate_bundled_compiler(false); }
                assert!(!e.private_controls_current());
                hits();
                let actual = e.eval(forms[0].clone(), &scope, 0);
                assert_eq!(hits(), 0);
                let plan = e.private_case.take();
                let normal = e.eval(forms[0].clone(), &scope, 0);
                e.private_case = plan;
                assert!(normal.is_err());
                assert_eq!(actual.err(), normal.err());
            }
        }
    }

    #[test]
    fn private_case_reaches_the_bundled_bqex_site() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert_eq!(e.private_case.is_some(), enabled());
        // Exercise the inner case plan via the original backquote expander.
        // The whole-expansion plan would skip this private dispatch site.
        let Value::Closure(expander) = &e.globals["bqex"] else { unreachable!() };
        expander.aot.set(None);
        let args = vec![read("(a (comma b) c)"), Value::Nil];
        hits();
        let value = e.runtime_call("bqex", args.clone()).unwrap();
        let count = hits();
        assert_eq!(count > 0, enabled());
        e.private_case = None;
        let reference = e.runtime_call("bqex", args).unwrap();
        assert!(structurally_equal(&value, &reference));
        assert_eq!(hits(), 0);
    }

    #[test]
    fn private_case_preserves_first_match_identity_and_lazy_caller_scope() {
        let (mut e, forms) = probes(&[
            "(case (car input) wanted key wanted (err 'duplicate) (err 'default))",
            "(case input unused (err 'unselected) alternatives)",
            "(case input wanted (rbel-closure nil key) (err 'unselected))",
            "(case input wanted (xar cell 'once) (err 'unselected))",
        ]);
        let mut scope = Scope::default();
        let held = read("(held)");
        scope.insert("key".into(), held.clone());
        scope.insert("alternatives".into(), held.clone());
        scope.insert("cell".into(), read("(before)"));
        scope.insert("input".into(), read("(wanted)"));
        hits();
        assert!(identical(&e.eval(forms[0].clone(), &scope, 0).unwrap(), &held));
        scope.insert("input".into(), symbol("wanted"));
        assert!(identical(&e.eval(forms[1].clone(), &scope, 0).unwrap(), &held));
        let captured = e.eval(forms[2].clone(), &scope, 0).unwrap();
        assert!(identical(&e.call(captured, vec![], &Scope::default(), 0).unwrap(), &held));
        e.eval(forms[3].clone(), &scope, 0).unwrap();
        crate::assert_value(scope.get("cell").unwrap(), "(once)");
        assert_eq!(hits(), usize::from(enabled()) * 4);
    }

    #[test]
    fn private_case_declines_changed_helpers_and_unsupported_calls() {
        let (mut e, forms) = probes(&[
            "(case (car input) wanted 'ok 'other)",
            "(case input wanted 'ok)",  // implicit default
            "(case input (not-a-symbol) 'other 'ok)",
            "(case input unused (rbel-branch t nil nil) 'ok)",
        ]);
        let mut scope = Scope::default();
        scope.insert("input".into(), read("(wanted)"));
        for name in ["fn", "if", "id", "car", "cdr", "quote"] {
            let mut changed = scope.clone();
            changed.insert(name.into(), e.globals[name].clone());
            hits();
            crate::assert_value(&e.eval(forms[0].clone(), &changed, 0).unwrap(), "ok");
            assert_eq!(hits(), 0, "shadowed {name}");
        }
        hits();
        scope.insert("input".into(), symbol("wanted"));
        assert_eq!(e.eval(forms[0].clone(), &scope, 0).err().as_deref(), Some("expected a pair"));
        for form in &forms[1..] {
            crate::assert_value(&e.eval(form.clone(), &scope, 0).unwrap(), "ok");
        }
        assert_eq!(hits(), 0);
        scope.insert("input".into(), read("(wanted)"));
        for depth in [1800, 2045, 2047] {
            let result = e.eval(forms[0].clone(), &scope, depth);
            assert_eq!(hits(), 0);
            let plan = e.private_case.take();
            let reference = e.eval(forms[0].clone(), &scope, depth);
            e.private_case = plan;
            match (reference, result) {
                (Ok(a), Ok(b)) => assert!(identical(&a, &b)),
                (Err(a), Err(b)) => assert_eq!(a, b),
                _ => panic!("depth behavior differs at {depth}"),
            }
        }
        let Value::Closure(helper) = &e.globals["bootstrap-case-value"] else { panic!() };
        let body = helper.body.clone();
        let original = car(&body).unwrap();
        Primitive::Xar.call(&mut e, &[body, original]).unwrap();
        crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "ok");
        assert_eq!(hits(), 0);
    }
}
