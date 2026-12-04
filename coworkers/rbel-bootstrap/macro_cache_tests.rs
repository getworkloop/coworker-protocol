use super::*;

fn form(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
fn quote(value: Value) -> Value { list([symbol("quote"), value]) }
macro_rules! fresh {
    () => {{
        if !base::aot::normal_macro_sources_audited() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            eprintln!("normal-macro feature case requires audited, enabled native plans");
            return;
        }
        certified_evaluator()
    }};
}
fn certified_evaluator() -> Evaluator {
    let e = Evaluator::for_stdin_document().unwrap();
    assert!(e.normal_macro_epoch().is_some(), "known bundled evaluator must be certified");
    e
}
fn warm(e: &mut Evaluator) -> Value {
    let syntax = form("(or nil (fn () 'fresh))");
    e.runtime_form(syntax.clone()).unwrap();
    let Value::Pair(pair) = &syntax else { unreachable!() };
    assert!(pair.host_expansion.borrow().as_ref().unwrap().normal_epoch.is_some());
    syntax
}

#[test]
fn certified_normal_macros_keep_tags_and_create_fresh_values() {
    let mut e = fresh!();
    for name in MACROS {
        assert!(normal_macro_tag(&e.globals[*name]));
    }
    for text in ["(and t (fn () 'value))", "(or nil (fn () 'value))", "(case 'a a (fn () 'value) nil)"] {
        let syntax = form(text);
        let first = e.runtime_form(syntax.clone()).unwrap();
        let second = e.runtime_form(syntax.clone()).unwrap();
        assert!(matches!(first, Value::Closure(_)) && matches!(second, Value::Closure(_)));
        assert!(!identical(&first, &second));
        let Value::Pair(pair) = syntax else { unreachable!() };
        assert!(pair.host_expansion.borrow().as_ref().unwrap().normal_epoch.is_some());
    }
    let syntax = form("(fu (s r m) (mev s r m))");
    let first = e.runtime_form(syntax.clone()).unwrap();
    let second = e.runtime_form(syntax).unwrap();
    assert!(!identical(&first, &second));
    let future = |value| {
        let frame = proper_list(value).unwrap();
        proper_list(frame[0].clone()).unwrap()[2].clone()
    };
    assert!(!identical(&future(first), &future(second)));
}

#[test]
fn helper_or_global_rebinding_never_recovers_trust_by_reattachment() {
    for name in ["bootstrap-or-form", "future-frame", "join", "unrelated-private-binding"] {
        let mut e = fresh!();
        let syntax = warm(&mut e);
        let original = e.globals.get(name).cloned();
        e.globals.insert(Rc::from(name), Value::Primitive(Primitive::Id));
        e.activate_bundled_compiler(false);
        assert!(e.normal_macro_epoch().is_none(), "{name}");
        if let Some(original) = original { e.globals.insert(Rc::from(name), original); }
        e.activate_bundled_compiler(false);
        e.certify_bundled_normal_macros();
        assert!(e.normal_macro_epoch().is_none(), "reattachment recertified {name}");
        let Value::Pair(pair) = syntax else { unreachable!() };
        assert!(!e.expansion_cache_valid(pair.host_expansion.borrow().as_ref().unwrap(), &Scope::default()));
    }
}

#[test]
fn descriptor_and_helper_body_writes_permanently_invalidate_certificate() {
    for name in ["or", "fu", "bootstrap-case-select"] {
        let mut e = fresh!();
        warm(&mut e);
        let target = e.globals[name].clone();
        let pair = match &target {
            Value::Closure(closure) => closure.body.clone(),
            Value::Pair(_) => target.clone(),
            _ => panic!("mutable audited syntax"),
        };
        let Value::Pair(cell) = &pair else { unreachable!() };
        assert!(cell.compiled_syntax.get());
        let original = cell.borrow().0.clone();
        e.runtime_call("xar", vec![pair.clone(), symbol("changed")]).unwrap();
        assert!(e.normal_macro_epoch().is_none());
        e.runtime_call("xar", vec![pair, original]).unwrap();
        e.activate_bundled_compiler(false);
        assert!(e.normal_macro_epoch().is_none());
    }
}

#[test]
fn all_lexical_consumers_block_warm_and_alias_cache_paths() {
    let mut e = fresh!();
    let syntax = warm(&mut e);
    let Value::Pair(pair) = &syntax else { unreachable!() };
    for name in CONSUMERS {
        let mut scope = Scope::default();
        scope.insert(Rc::from(*name), symbol("shadow"));
        assert!(e.normal_macro_allowed(&e.globals["or"], &scope).is_none(), "{name}");
        assert!(!e.expansion_cache_valid(pair.host_expansion.borrow().as_ref().unwrap(), &scope), "{name}");
    }
    let mut scope = Scope::default();
    scope.insert(Rc::from("alias"), e.globals["and"].clone());
    let alias = form("(alias t t t)");
    e.eval(alias.clone(), &scope, 0).unwrap();
    scope.insert(Rc::from("and"), symbol("shadow"));
    let Value::Pair(pair) = alias else { unreachable!() };
    assert!(!e.expansion_cache_valid(pair.host_expansion.borrow().as_ref().unwrap(), &scope));
}

#[test]
fn lexical_car_macro_observes_fresh_case_syntax_after_warm_cache() {
    let mut e = fresh!();
    let syntax = form("(case 'b a 'first b 'second)");
    crate::assert_value(&e.runtime_form(syntax.clone()).unwrap(), "second");
    let transformer = e.runtime_form(form("(rbel-closure (operand) (list 'fn nil (list 'quote operand)))")).unwrap();
    let replacement = list([symbol("lit"), symbol("mac"), transformer]);
    let mut scope = Scope::default();
    scope.insert(Rc::from("car"), replacement);
    assert!(e.normal_macro_epoch().is_some());
    let first = e.eval(syntax.clone(), &scope, 0).unwrap();
    let second = e.eval(syntax, &scope, 0).unwrap();
    assert!(matches!(first, Value::Pair(_)) && matches!(second, Value::Pair(_)));
    assert!(!identical(&first, &second), "cached case exposed generated AST identity");
}

#[test]
fn custom_normal_macro_effects_and_quoted_data_are_not_cached() {
    let mut e = fresh!();
    e.runtime_form(form("(set macro-events (join nil nil))")).unwrap();
    e.runtime_form(form("(mac replacement args (let changed (xdr macro-events (join 'called (cdr macro-events))) (list 'quote (list 'fresh))))")).unwrap();
    e.globals.insert(Rc::from("or"), e.globals["replacement"].clone());
    let syntax = form("(or)");
    let first = e.runtime_form(syntax.clone()).unwrap();
    let second = e.runtime_form(syntax.clone()).unwrap();
    assert!(!identical(&first, &second));
    crate::assert_value(&e.runtime_form(symbol("macro-events")).unwrap(), "(nil called called)");
    let Value::Pair(pair) = syntax else { unreachable!() };
    assert!(pair.host_expansion.borrow().is_none());
}

#[cfg(rbel_startup_images)]
#[test]
fn generic_image_restore_grants_no_certificate_or_normal_expansions() {
    let mut e = fresh!();
    let syntax = warm(&mut e);
    let bytes = e.encode_startup(&syntax).unwrap();
    let (mut restored, syntax) = Evaluator::decode_startup(Document::stdin().unwrap(), &bytes).unwrap();
    assert!(restored.normal_macros.is_none());
    let Value::Pair(pair) = &syntax else { unreachable!() };
    assert!(pair.host_expansion.borrow().is_none());
    restored.activate_bundled_compiler(false);
    assert!(restored.normal_macro_epoch().is_none());
    restored.runtime_form(syntax).unwrap();
    let generic = Evaluator::restore_library(Document::stdin().unwrap(), &bytes).unwrap();
    assert!(generic.normal_macros.is_none());
}

#[test]
fn bundled_repl_load_refreshes_only_an_existing_valid_certificate() {
    let mut e = fresh!();
    e.load_repl().unwrap();
    assert!(e.normal_macro_epoch().is_some());
    let mut untrusted = fresh!();
    untrusted.globals.insert(Rc::from("unrelated-private-binding"), symbol("changed"));
    untrusted.load_repl().unwrap();
    assert!(untrusted.normal_macro_epoch().is_none());
}


#[test]
fn only_exact_static_macro_records_need_no_normal_certificate() {
    let e = fresh!();
    for callable in [Value::Nil, Value::Primitive(Primitive::Id), list([symbol("junk"), symbol("static-mac"), Value::Nil]), list([symbol("lit"), symbol("mac"), Value::Nil]), list([symbol("lit"), symbol("static-mac"), Value::Nil, Value::Nil])] {
        let cached = HostExpansion { revision: e.expansion_revision, normal_epoch: None, callable, form: symbol("ready"), immediate_call: None };
        assert!(!e.expansion_cache_valid(&cached, &Scope::default()));
    }
    let cyclic = Value::pair(symbol("lit"), Value::Nil);
    let Value::Pair(pair) = &cyclic else { unreachable!() };
    pair.borrow_mut().1 = cyclic.clone();
    assert!(!static_macro_tag(&cyclic));
}

#[test]
fn pattern_fu_preserves_generated_predicate_syntax_freshness() {
    for enabled in [false, true] {
        let mut e = fresh!();
        if !enabled { e.normal_macros = None; }
        let events = list([Value::Nil]);
        let mut factory = proper_list(form("((rbel-closure (events) (rbel-closure (operand) (let recorded (xdr events (join operand (cdr events))) ''t))) 'placeholder)")).unwrap();
        factory[1] = quote(events.clone());
        let transformer = e.runtime_form(list(factory)).unwrap();
        let mut scope = Scope::default();
        scope.insert(Rc::from("predicate"), list([symbol("lit"), symbol("mac"), transformer]));
        let syntax = form("(fu ((t x predicate)) 'ready)");
        let future = |value| {
            let frame = proper_list(value).unwrap();
            proper_list(frame[0].clone()).unwrap()[2].clone()
        };
        let first = future(e.eval(syntax.clone(), &scope, 0).unwrap());
        let second = future(e.eval(syntax.clone(), &scope, 0).unwrap());
        assert_eq!(e.normal_macro_epoch().is_some(), enabled);
        // Construct both futures before the predicate's observation writes;
        // those writes cannot unshare an already captured generated body.
        crate::assert_value(&e.call(first, vec![symbol("atom")], &Scope::default(), 0).unwrap(), "ready");
        crate::assert_value(&e.call(second, vec![symbol("atom")], &Scope::default(), 0).unwrap(), "ready");
        let recorded = proper_list(events).unwrap();
        assert_eq!(recorded.len(), 3);
        assert!(!identical(&recorded[1], &recorded[2]), "pattern FU shared generated predicate syntax");
        let Value::Pair(pair) = syntax else { unreachable!() };
        assert!(pair.host_expansion.borrow().is_none());
    }
}

#[test]
fn destructured_fu_error_literals_match_uncached_reference() {
    for enabled in [false, true] {
        let mut e = fresh!();
        if !enabled { e.normal_macros = None; }
        let transformer = e.runtime_form(form("(rbel-closure (message) (list 'quote message))")).unwrap();
        let mut scope = Scope::default();
        scope.insert(Rc::from("err"), list([symbol("lit"), symbol("mac"), transformer]));
        let syntax = form("(fu ((x)) 'ready)");
        let future = |value| {
            let frame = proper_list(value).unwrap();
            proper_list(frame[0].clone()).unwrap()[2].clone()
        };
        let first = future(e.eval(syntax.clone(), &scope, 0).unwrap());
        let second = future(e.eval(syntax.clone(), &scope, 0).unwrap());
        let first = e.call(first, vec![symbol("atom")], &Scope::default(), 0).unwrap();
        let second = e.call(second, vec![symbol("atom")], &Scope::default(), 0).unwrap();
        crate::assert_value(&first, "(quote underargs)");
        assert!(identical(&first, &second), "the reference helper's literal is shared");
        let Value::Pair(pair) = syntax else { unreachable!() };
        assert!(pair.host_expansion.borrow().is_none());
        for text in ["(fu ((t x pair)) 'ready)", "(fu ((o x)) 'ready)"] {
            let syntax = form(text);
            e.runtime_form(syntax.clone()).unwrap();
            let Value::Pair(pair) = syntax else { unreachable!() };
            assert!(pair.host_expansion.borrow().is_none());
        }
    }
}

#[test]
fn lexical_id_macro_cannot_observe_a_warm_aliased_case_quote_node() {
    fn id_quote(value: &Value, fuel: &mut usize) -> Option<Value> {
        *fuel = fuel.checked_sub(1)?;
        let Value::Pair(pair) = value else { return None };
        let (head, tail) = pair.borrow().clone();
        if identical(&head, &symbol("id")) {
            let arguments = proper_list(tail.clone()).ok()?;
            if arguments.len() == 2 { return Some(arguments[1].clone()); }
        }
        if identical(&head, &symbol("quote")) || identical(&head, &symbol("lit")) { return None; }
        id_quote(&head, fuel).or_else(|| id_quote(&tail, fuel))
    }
    let mut e = fresh!();
    let mut scope = Scope::default();
    scope.insert(Rc::from("alias"), e.globals["case"].clone());
    let syntax = form("(alias 'b a 'first b 'second 'default)");
    crate::assert_value(&e.eval(syntax.clone(), &scope, 0).unwrap(), "second");
    let Value::Pair(pair) = &syntax else { unreachable!() };
    let saved = id_quote(&pair.host_expansion.borrow().as_ref().unwrap().form, &mut 2048).unwrap();
    let mut factory = proper_list(form("((rbel-closure (saved) (rbel-closure (left right) (list 'quote (id right saved)))) 'placeholder)")).unwrap();
    factory[1] = quote(saved);
    let transformer = e.runtime_form(list(factory)).unwrap();
    scope.insert(Rc::from("id"), list([symbol("lit"), symbol("mac"), transformer]));
    assert!(e.normal_macro_epoch().is_some());
    crate::assert_value(&e.eval(syntax, &scope, 0).unwrap(), "default");
}

#[test]
fn source_audit_flag_controls_bundled_certificate() {
    let e = Evaluator::for_stdin_document().unwrap();
    let attached = e.bundled_compiler.as_ref().is_some_and(|compiler|
        compiler.attached && compiler.dependencies == Some(e.compiler_dependencies()));
    if std::env::var_os("RBEL_TEST_EXPECT_MACRO_AUDIT_DISABLED").is_some() {
        assert!(!base::aot::normal_macro_sources_audited());
        assert!(attached, "an audit-only mismatch must retain unrelated native plans");
        assert!(e.normal_macros.is_none());
    }
    assert_eq!(e.normal_macro_epoch().is_some(), base::aot::normal_macro_sources_audited() && attached);
}


#[test]
fn warm_logical_aliases_honor_lexical_recursive_macro_consumers() {
    let mut e = fresh!();
    for (name, text) in [("and", "(alias t t t)"), ("or", "(alias nil nil t)")] {
        let mut scope = Scope::default();
        scope.insert(Rc::from("alias"), e.globals[name].clone());
        let syntax = form(text);
        crate::assert_value(&e.eval(syntax.clone(), &scope, 0).unwrap(), "t");
        let transformer = e.runtime_form(form("(rbel-closure args ''shadow)")).unwrap();
        scope.insert(Rc::from(name), list([symbol("lit"), symbol("mac"), transformer]));
        let Value::Pair(pair) = &syntax else { unreachable!() };
        assert!(!e.expansion_cache_valid(pair.host_expansion.borrow().as_ref().unwrap(), &scope));
        crate::assert_value(&e.eval(syntax, &scope, 0).unwrap(), "shadow");
    }
}
