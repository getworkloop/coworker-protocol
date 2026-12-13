use super::{canonical_private_if_and_quote, car, identical, list, named, ordinary_macro_transformer,
    protected_closure_source, protected_macro_registry, protected_syntax, same_syntax, symbol};
use crate::{eval::{value_for, Closure, Evaluator, Primitive, Scope}, Reader, Value};

pub(in crate::eval) struct PrivateCase {
    operator: Value,
    quote: std::rc::Weak<Closure>,
    parameters: Option<ParameterWalk>,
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

#[cfg(test)]
thread_local! {
    pub(super) static PROJECTED_CASES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The caller invokes an unshadowed private unary accessor on a local.
// Its attached source must consist only of primitive pair projections.
// Derive the path from that live body, including the actual parameter.
fn projection(e: &Evaluator, scope: &Scope, operator: &Value, input: &Value) -> Option<Value> {
    let Value::Symbol(name) = operator else { return None };
    if scope.get(name).is_some() { return None; }
    let Value::Closure(closure) = e.globals.get(name)? else { return None };
    if closure.aot.for_evaluator(e)?.arity != (1, 1) || closure.accumulator.is_some() { return None; }
    let [Value::Symbol(parameter)] = super::fixed_fields(&closure.parameters)? else { return None };
    if matches!(parameter.as_ref(), "car" | "cdr") { return None; }
    fn read(form: &Value, name: &str, value: &Value, fuel: usize) -> Option<Value> {
        if named(form, name) { return Some(value.clone()); }
        let [Value::Symbol(op), next] = super::fixed_fields(form)? else { return None };
        let operand = read(&next, name, value, fuel.checked_sub(1)?)?;
        match op.as_ref() {
            "car" => car(&operand).ok(),
            "cdr" => super::cdr(&operand).ok(),
            _ => None,
        }
    }
    read(&closure.body, &parameter, input, 4)
}

// The caller's fn can compile a template for an unchosen arm. A computed
// operator beginning with a symbol other than lit cannot be (lit prim ...).
fn non_template_operator(pair: &crate::Pair) -> bool {
    let fields = pair.borrow();
    let Value::Pair(operator) = &fields.0 else { return false };
    let operator = operator.borrow();
    matches!(&operator.0, Value::Symbol(tag) if tag.as_ref() != "lit")
}

fn conditional_ready(e: &Evaluator, form: &Value, nested: bool) -> Option<()> {
    let Value::Pair(site) = form else { return None };
    let cache = site.host_expansion.borrow();
    let expansion = cache.as_ref()?;
    if !site.stable_expansion_shape.get() || expansion.revision != e.expansion_revision || expansion.immediate_call.is_some()
        || !identical(&expansion.callable, e.globals.get("if")?)
    { return None; }
    let [tag, test, yes, no] = super::fixed_fields(&expansion.form)?;
    if !named(&tag, "rbel-branch") { return None; }
    if nested {
        let [_, a, b, c, d, last] = super::fixed_fields(form)?;
        let [branch, second, left, right] = super::fixed_fields(&no)?;
        (identical(&test, &a) && identical(&yes, &b) && named(&branch, "rbel-branch")
            && identical(&second, &c) && identical(&left, &d) && identical(&right, &last)).then_some(())
    } else {
        let [_, a, b, c] = super::fixed_fields(form)?;
        (identical(&test, &a) && identical(&yes, &b) && identical(&no, &c)).then_some(())
    }
}

// The original macro would touch these shared sources. Never omit a fill,
// a displaced expansion or a primitive lookup a peer could later expose.
// Fresh generated selectors also resolve fn, if and quote. Their omitted
// static expansions live only on newly allocated, unreachable syntax.
fn projected_sites_ready(
    e: &Evaluator, operator: &Value, original_quote: &std::rc::Weak<Closure>,
) -> Option<()> {
    if !e.library_definitions_current() || e.trace.is_some() || super::super::function_observer::active()
        || !e.library.canonical_host_if(&e.globals)
    { return None; }
    let (revision, resolved) = &e.primitive_resolution;
    let Value::Closure(quote) = resolved.get("bootstrap-expand-quote")? else { return None };
    if *revision != e.expansion_revision || original_quote.as_ptr() != std::rc::Rc::as_ptr(quote)
        || !matches!(resolved.get("cdr"), Some(Value::Primitive(Primitive::Cdr)))
        || !matches!(resolved.get("join"), Some(Value::Primitive(Primitive::Join)))
    { return None; }
    for (name, expected) in [("car", Primitive::Car), ("type", Primitive::Type), ("id", Primitive::Id)] {
        if resolved.get(name).is_some_and(|actual|
            !matches!(actual, Value::Primitive(p) if *p == expected))
        { return None; }
    }
    for name in ["host-expand-pattern-fn", "bootstrap-expand-if"] {
        let target = resolved.get(name)?;
        if !identical(target, e.globals.get(name)?) { return None; }
        let Value::Closure(helper) = target else { return None };
        helper.aot.for_evaluator(e)?;
    }
    let helper = |name: &str| match e.globals.get(name)? {
        Value::Closure(c) => Some(c),
        _ => None,
    };
    let transformer = ordinary_macro_transformer(operator)?;
    let [_, application, _] = super::fixed_fields(&transformer.body)?;
    let [_, function, _] = super::fixed_fields(&application)?;
    let [_, select] = super::fixed_fields(&function)?;
    let [_, _, alternatives] = super::fixed_fields(&select)?;
    let [_, expected] = super::fixed_fields(&alternatives)?;
    let Value::Pair(site) = alternatives else { return None };
    let cache = site.host_expansion.borrow();
    let entry = cache.as_ref()?;
    let immediate = entry.immediate_call.as_ref()?;
    let Value::Pair(literal) = &immediate.operand else { return None };
    let literal = literal.borrow();
    if !site.stable_expansion_shape.get() || entry.revision != e.expansion_revision
        || !identical(&entry.callable, e.globals.get("quote")?) || immediate.name.as_ref() != "cdr"
        || immediate.target.get() != Some(Primitive::Cdr) || !named(&literal.0, "lit")
        || !identical(&literal.1, &expected)
    { return None; }
    conditional_ready(e, &helper("bootstrap-case-select")?.body, false)?;
    conditional_ready(e, &helper("bootstrap-case-thunks")?.body, true)?;
    for name in ["bootstrap-case-arm", "bootstrap-case-tail", "bootstrap-case-value",
                 "bootstrap-case-function", "bootstrap-thunk-form"] {
        super::warm_template(e, name)?;
    }
    Some(())
}

// This is a proof about the private validator, not a cache of the answer
// for any particular parameter list. A mutable signature is walked anew.
struct ParameterWalk {
    owner: std::rc::Weak<Closure>,
    sources: std::cell::OnceCell<bool>,
}

#[cfg(test)]
thread_local! {
    pub(super) static VALIDATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl ParameterWalk {
    fn new(e: &Evaluator) -> Option<Self> {
        let Value::Closure(owner) = e.globals.get("okparms")? else { return None };
        Some(Self { owner: std::rc::Rc::downgrade(owner), sources: Default::default() })
    }

    // Delay parsing the reference bodies until a hot candidate appears.
    // All quoted syntax is private and must already be protected. Require
    // the same attached native callers on the live epoch as on the image.
    fn check_sources(e: &Evaluator) -> Option<()> {
        for (name, params, body) in [
            ("okparms", "(p)", "(if (no p) t (variable p) t (atom p) nil
                (caris p t) (oktoparm p)
                (and (if (caris (car p) o) (oktoparm (car p)) (okparms (car p)))
                     (okparms (cdr p))))"),
            ("oktoparm", "(pattern)", "(and (okparms (cadr pattern))
                (or (= (car pattern) o) (caddr pattern))
                (no (cdr (cddr pattern))))"),
            ("caris", "(x y . options)", "(let f (if options (car options) =)
                (begins x (list y) f))"),
            ("begins", "(xs pat . options)", "(let f (if options (car options) =)
                (if (no pat) t (atom xs) nil
                    (f (car xs) (car pat)) (begins (cdr xs) (cdr pat) f) nil))"),
            ("cddr", "(x)", "(cdr (cdr x))"),
            ("variable", "(e)", "(if (atom e) (no (literal e)) (id (car e) vmark))"),
            ("literal", "(e)", "(or (in e t nil o 'apply)
                (in (type e) 'char 'stream 'subprocess 'deadline)
                (caris e 'lit) (string e))"),
        ] {
            let Value::Closure(owner) = e.globals.get(name)? else { return None };
            if !matches_closure(owner, params, &read(body)) { return None; }
        }
        let Value::Closure(form) = e.globals.get("bootstrap-or-form")? else { return None };
        let template = read("((fn (value next) (if value value (next))) ,first (fn nil ,rest))");
        let disjunction = ordinary_macro_transformer(e.globals.get("or")?)?;
        let body = read("(if (id args nil) nil (id (cdr args) nil) (car args)
            (bootstrap-or-form (car args) (join 'or (cdr args))))");
        (matches_closure(form, "(first rest)", &template_body(template))
            && matches_closure(&disjunction, "args", &body)).then_some(())
    }

    fn simple(mut pattern: Value) -> bool {
        let mut optional = false;
        for _ in 0..12 {
            let Value::Pair(link) = pattern else { return false };
            let (name, tail) = link.borrow().clone();
            if let Some([tag, variable]) = super::fixed_fields(&name) {
                if !named(&tag, "o") || !super::ordinary_parameter_symbol(&variable) { return false; }
                optional = true;
            } else if optional || !super::ordinary_parameter_symbol(&name) {
                return false;
            }
            if matches!(tail, Value::Nil) { return optional; }
            pattern = tail;
        }
        false
    }

    #[inline(never)]
    fn validate(&self, e: &Evaluator, pattern: &Value, quote: &std::rc::Weak<Closure>, depth: usize) -> Option<Value> {
        if depth >= 1600 || !e.trusted_bundled_dependencies_current()
            || !e.private_controls_current() || !e.library_definitions_current()
            || e.trace.is_some() || super::super::function_observer::active()
            || !matches!(e.globals.get("vmark"), Some(Value::Pair(_)))
            || !Self::simple(pattern.clone())
        { return None; }

        // Leave the first actual publications in the VM, including the
        // second visit that installs immediate and nested template targets.
        e.image_let.as_ref()?;
        e.short_circuit.as_ref()?;
        let owner = |name: &str| match e.globals.get(name)? {
            Value::Closure(f) => Some(f),
            _ => None,
        };
        super::warm_control_targets(e, &quote.upgrade()?)?;
        for name in ["variable", "literal", "atom", "no", "cadr", "=", "list", "append"] {
            owner(name)?.aot.for_evaluator(e)?;
        }
        for operator in ["and", "or"] {
            ordinary_macro_transformer(e.globals.get(operator)?)?.aot.for_evaluator(e)?;
        }
        for (name, paths) in [
            ("okparms", &["", "dddddddddada"][..]),
            ("caris", &["dda"]),
            ("begins", &["dda", "ddda"]),
        ] {
            let closure = owner(name)?;
            for path in paths { super::warm_private_site(e, closure, path)?; }
        }
        super::warm_template(e, "bootstrap-or-form")?;
        if !*self.sources.get_or_init(|| Self::check_sources(e).is_some()) { return None; }
        // The (o name) arm tests the actual tag before the expression for
        // a default. No evaluated default or unchosen operand is involved.
        #[cfg(test)] VALIDATIONS.set(VALIDATIONS.get() + 1);
        Some(e.globals.get("t")?.clone())
    }
}

impl PrivateCase {
    #[inline]
    pub(in crate::eval) fn parameters(
        &self, e: &Evaluator, closure: &std::rc::Rc<Closure>, pattern: &Value, depth: usize,
    ) -> Option<Value> {
        let plan = self.parameters.as_ref()?;
        if plan.owner.as_ptr() != std::rc::Rc::as_ptr(closure) || !matches!(pattern, Value::Pair(_)) {
            return None;
        }
        plan.validate(e, pattern, &self.quote, depth)
    }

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
        let Value::Closure(quote) = crate::eval::library::Library::private_static_macro_target(
            &e.globals, "quote", "bootstrap-expand-quote",
        )? else { return None };
        Some(Self {
            operator: operator.clone(), quote: std::rc::Rc::downgrade(&quote),
            parameters: ParameterWalk::new(e),
        })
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
        let (key, projected) = match key {
            Value::Symbol(name) => (scope.get(name)?.clone(), false),
            Value::Pair(call) => {
                let call = call.borrow();
                let Value::Pair(operand) = &call.1 else { return None };
                let operand = operand.borrow();
                let (Value::Symbol(name), Value::Nil) = &*operand else { return None };
                let input = scope.get(name)?;
                if named(&call.0, "car") {
                    (car(input).ok()?, false)
                } else {
                    let key = projection(e, scope, &call.0, input)?;
                    projected_sites_ready(e, operator, &self.quote)?;
                    (key, true)
                }
            }
            _ => return None,
        };
        let (default, clauses) = rest.split_last()?;
        // Constructing even an unselected thunk may compile (and mark) its
        // source. Keep the ordinary path whenever this would be observable.
        let may_mark = |arm: &Value| matches!(arm, Value::Pair(p)
            if super::super::Program::may_compile(p) && !(projected && non_template_operator(p)));
        if may_mark(default) { return None; }
        let mut selected = None;
        for clause in clauses.chunks_exact(2) {
            let label = &clause[0];
            let arm = &clause[1];
            if !matches!(label, Value::Symbol(_)) || may_mark(arm) { return None; }
            if selected.is_none() && identical(&key, label) { selected = Some(arm); }
        }
        #[cfg(test)]
        if projected { PROJECTED_CASES.set(PROJECTED_CASES.get() + 1); }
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

    fn validation_count() -> usize { VALIDATIONS.replace(0) }

    #[test]
    fn private_parameters_reenter_shared_macro_after_reattachment() {
        if !enabled() { return; }
        for name in ["and", "or"] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let signature = read("(a b (o c))");
            e.runtime_call("xar", vec![read("(unused)"), symbol("updated")]).unwrap();
            hot_signature(&mut e, &signature);
            let descriptor = e.globals[name].clone();
            let owner = ordinary_macro_transformer(&descriptor).unwrap();
            assert!(owner.aot.for_evaluator(&e).is_some());
            peer.runtime_call("rbel-bind", vec![symbol(name), descriptor]).unwrap();
            peer.activate_bundled_compiler(false);
            assert!(owner.aot.for_evaluator(&e).is_none());
            assert!(e.trusted_bundled_dependencies_current());
            let valid = e.runtime_call("okparms", vec![signature]).unwrap();
            assert!(named(&valid, "t"), "{name}");
            assert_eq!(validation_count(), 0, "{name}");
            let Value::Pair(site) = &owner.body else { unreachable!() };
            assert!(site.host_expansion.borrow().as_ref().is_some_and(|expansion|
                expansion.revision == e.expansion_revision), "{name}");
        }
    }

    fn hot_signature(e: &mut Evaluator, signature: &Value) {
        validation_count();
        for _ in 0..2 {
            let value = e.runtime_call("okparms", vec![signature.clone()]).unwrap();
            assert!(named(&value, "t"));
            assert_eq!(validation_count(), 0, "cold template and immediate targets must be installed");
        }
        let value = e.runtime_call("okparms", vec![signature.clone()]).unwrap();
        assert!(named(&value, "t"));
        assert_eq!(validation_count(), 1);
    }

    #[test]
    fn private_parameters_recheck_aliases_depth_and_changed_helpers() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let alias = list([symbol("name")]);
        let optional = Value::pair(symbol("o"), alias.clone());
        let signature = list([symbol("x"), symbol("y"), optional]);
        e.runtime_call("xar", vec![read("(unused)"), symbol("updated")]).unwrap();
        hot_signature(&mut e, &signature);
        let target = e.globals["okparms"].clone();
        let value = e.call(target, vec![signature.clone()], &Scope::default(), 1600).unwrap();
        assert!(named(&value, "t"));
        assert_eq!(validation_count(), 0, "keep deep recursive frames");

        let good = e.runtime_call("okparms", vec![read("(x (o y) (o z))")]).unwrap();
        assert!(named(&good, "t"));
        assert_eq!(validation_count(), 1);
        for shape in ["(x (o y explicit))", "(x (t y pair))", "(lit (o y))", "(x (o t))",
                      "(x (o y) z)", "(x . rest)", "((x y) (o z))"] {
            assert!(!ParameterWalk::simple(read(shape)), "{shape}");
        }

        e.runtime_call("xar", vec![alias.clone(), symbol("t")]).unwrap();
        assert!(matches!(e.runtime_call("okparms", vec![signature.clone()]), Ok(Value::Nil)));
        assert_eq!(validation_count(), 0);
        e.runtime_call("xar", vec![alias, symbol("new-name")]).unwrap();
        hot_signature(&mut e, &signature);
        let reject = e.runtime_form(read("(rbel-closure (arg) nil)")).unwrap();
        e.runtime_call("rbel-bind", vec![symbol("oktoparm"), reject]).unwrap();
        assert!(matches!(e.runtime_call("okparms", vec![signature]), Ok(Value::Nil)));
        assert_eq!(validation_count(), 0);
    }

    #[test]
    fn private_parameters_respect_the_same_revision_peer_branch() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(helper) = &e.globals["okparms"] else { unreachable!() };
        let site = helper.body.clone();
        let branch = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
        let row = Value::pair(symbol("bootstrap-expand-if"), branch);
        let registry = Value::pair(row, peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), e.globals["if"].clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision >= e.expansion_revision {
            e.runtime_call("xar", vec![read("(unused)"), symbol("updated")]).unwrap();
        }
        let signature = read("(x (o fallback))");
        hot_signature(&mut e, &signature);
        assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Nil)));
        while peer.expansion_revision < e.expansion_revision {
            peer.runtime_call("xar", vec![read("(unused)"), symbol("updated")]).unwrap();
        }
        assert_eq!(peer.expansion_revision, e.expansion_revision);
        assert!(matches!(peer.runtime_form(site), Ok(Value::Nil)));
        assert!(!e.private_controls_current());
        assert!(matches!(e.runtime_call("okparms", vec![signature]), Ok(Value::Nil)));
        assert_eq!(validation_count(), 0);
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
                "(case (cadr input) wanted 'ok 'other)",
                "(case missing wanted 'ok)",
            ]);
            let mut scope = Scope::default();
            scope.insert("input".into(), if fallback { read("(unused unused)") } else { read("(wanted wanted)") });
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
            crate::assert_value(&warm(&mut e, &forms[2], &scope), expected);
            assert!(e.private_controls_current());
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
            assert!(!e.private_controls_current());
            let count = if target == "bootstrap-case-thunks" && edit == "quote" { 4 } else { 3 };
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
                    ("bootstrap-case-thunks", "quote", 0 | 1 | 2) => "symbol ok",
                    (_, "cdr", _) => "err expected a proper list",
                    _ => "err expected a callable value",
                };
                assert_eq!(show(&normal), expected, "{target} {edit} {index}");
                if show(&actual) != expected || admitted != 0 || projected_hits() != 0 {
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

    fn projected_hits() -> usize { PROJECTED_CASES.replace(0) }

    fn warm(e: &mut Evaluator, form: &Value, scope: &Scope) -> Value {
        let mut value = Value::Nil;
        for _ in 0..3 {
            projected_hits();
            value = e.eval(form.clone(), scope, 0).unwrap();
        }
        assert_eq!(projected_hits(), 1, "projection should be warm");
        value
    }

    #[test]
    fn projected_case_keeps_real_private_dispatch_and_live_payload_identity() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let held = read("(held)");
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let arguments = vec![read("(lit prim car)"), list([list([held.clone()])]),
                             Value::Nil, Value::Nil, Value::Nil, machine];
        for _ in 0..3 {
            projected_hits();
            let value = e.runtime_call("rbel/builtin-applylit", arguments.clone()).unwrap();
            assert!(identical(&value, &held));
        }
        assert_eq!(projected_hits(), 1);
        let plan = e.private_case.take();
        let ordinary = e.runtime_call("rbel/builtin-applylit", arguments).unwrap();
        assert!(identical(&ordinary, &held));
        assert_eq!(projected_hits(), 0);
        e.private_case = plan;
    }

    #[test]
    fn projected_case_observes_captures_effects_and_displaced_templates() {
        if !enabled() { return; }
        let (mut e, forms) = probes(&[
            "(case (cadr source) wanted ((fn (v) v) cell) wanted (err 'duplicate) (err 'default))",
            "(case (cadr source) wanted (xar cell 'selected) other (err 'wrong) (err 'default))",
            "(case (cadr source) wanted cell other (rbel-branch t nil nil) nil)",
            "(case (cadr source) wanted cell other ((lit prim join) nil nil) nil)",
        ]);
        let held = read("(held)");
        let mut scope = Scope::default();
        scope.insert("source".into(), read("(unused wanted)"));
        scope.insert("cell".into(), held.clone());
        assert!(identical(&warm(&mut e, &forms[0], &scope), &held));
        e.eval(forms[1].clone(), &scope, 0).unwrap();
        crate::assert_value(&held, "(selected)");
        assert_eq!(projected_hits(), 1);
        for form in &forms[2..] {
            assert!(identical(&e.eval(form.clone(), &scope, 0).unwrap(), &held));
            assert_eq!(projected_hits(), 0);
        }
        warm(&mut e, &forms[0], &scope);
        let Value::Closure(helper) = e.globals["bootstrap-case-tail"].clone() else { unreachable!() };
        let super::super::super::ControlForm::Template { call, .. } = &helper.program.get().unwrap().form
            else { unreachable!() };
        // A peer can refill a shared target at a different revision.
        call.target.set(None);
        assert!(identical(&e.eval(forms[0].clone(), &scope, 0).unwrap(), &held));
        assert_eq!(projected_hits(), 0);
        assert!(matches!(call.target.get(), Some((r, Primitive::Join)) if r == e.expansion_revision));
        assert!(identical(&warm(&mut e, &forms[0], &scope), &held));
    }

    #[test]
    fn projected_case_declines_live_shadows_observation_depth_and_malformed_keys() {
        if !enabled() { return; }
        use super::super::super::function_observer;
        let (mut e, forms) = probes(&["(case (cadr input) wanted 'ok 'other)"]);
        let mut scope = Scope::default();
        scope.insert("input".into(), read("(unused wanted)"));
        crate::assert_value(&warm(&mut e, &forms[0], &scope), "ok");
        let mut shadow = scope.clone();
        shadow.insert("cadr".into(), Value::Primitive(Primitive::Car));
        crate::assert_value(&e.eval(forms[0].clone(), &shadow, 0).unwrap(), "other");
        assert_eq!(projected_hits(), 0);
        crate::assert_value(&e.eval(forms[0].clone(), &scope, 1800).unwrap(), "ok");
        assert_eq!(projected_hits(), 0);
        let _session = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(function_observer::active());
        crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "ok");
        assert_eq!(projected_hits(), 0);
        function_observer::interactive_stop(&e).unwrap();
        scope.insert("input".into(), symbol("atom"));
        assert_eq!(e.eval(forms[0].clone(), &scope, 0).err().as_deref(), Some("expected a pair"));
        assert_eq!(projected_hits(), 0);
    }

    #[test]
    fn projected_case_shared_edits_take_the_real_selector_and_accessor() {
        if !enabled() { return; }
        for edit_selector in [false, true] {
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let (mut e, forms) = probes(&["(case (cadr input) wanted 'ok 'other)"]);
            let mut scope = Scope::default();
            scope.insert("input".into(), read("(unused wanted)"));
            crate::assert_value(&warm(&mut e, &forms[0], &scope), "ok");
            let target = if edit_selector { "bootstrap-case-select" } else { "cadr" };
            let Value::Closure(closure) = &e.globals[target] else { unreachable!() };
            let body = closure.body.clone();
            if edit_selector {
                peer.runtime_call("xar", vec![body.clone(), symbol("quote")]).unwrap();
                peer.runtime_call("xdr", vec![body, list([read("(car (cdr alternatives))")])]).unwrap();
            } else {
                peer.runtime_call("xar", vec![body, symbol("cdr")]).unwrap();
            }
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "other");
            assert_eq!(projected_hits(), 0, "peer edited {target}");
            e.activate_bundled_compiler(false);
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "other");
            assert_eq!(projected_hits(), 0, "reattached {target}");
            e.private_case = None;
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "other");
        }
    }

    #[test]
    fn projected_case_replays_displaced_quote_conditional_and_template_sites() {
        if !enabled() { return; }
        for name in ["quote", "bootstrap-case-select", "bootstrap-case-tail"] {
            let (mut e, forms) = probes(&["(case (cadr input) wanted 'ok 'other)"]);
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let mut scope = Scope::default();
            scope.insert("input".into(), read("(unused wanted)"));
            if peer.expansion_revision == e.expansion_revision {
                peer.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
            }
            let original = e.expansion_revision;
            crate::assert_value(&warm(&mut e, &forms[0], &scope), "ok");
            if name == "quote" {
                let transformer = ordinary_macro_transformer(&e.globals["case"]).unwrap();
                let [_, application, _] = super::super::fixed_fields(&transformer.body).unwrap();
                let [_, function, _] = super::super::fixed_fields(&application).unwrap();
                let [_, select] = super::super::fixed_fields(&function).unwrap();
                let [_, _, alternatives] = super::super::fixed_fields(&select).unwrap();
                peer.runtime_form(alternatives.clone()).unwrap();
                let Value::Pair(site) = alternatives else { unreachable!() };
                assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, peer.expansion_revision);
            } else {
                let Value::Closure(helper) = e.globals[name].clone() else { unreachable!() };
                let mut args = vec![symbol("alternatives")];
                if name == "bootstrap-case-select" { args.insert(0, read("(key arm default)")); }
                for _ in 0..3 {
                    peer.call(Value::Closure(helper.clone()), args.clone(), &Scope::default(), 0).unwrap();
                }
                if name == "bootstrap-case-select" {
                    let Value::Pair(site) = &helper.body else { unreachable!() };
                    assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, peer.expansion_revision);
                } else {
                    let super::super::super::ControlForm::Template { call, .. } =
                        &helper.program.get().unwrap().form else { unreachable!() };
                    assert!(matches!(call.target.get(), Some((r, Primitive::Join)) if r == peer.expansion_revision));
                }
            }
            assert_eq!(e.expansion_revision, original);
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "ok");
            assert_eq!(projected_hits(), 0, "peer displaced {name}");
            assert!(!e.private_controls_current());
            drop(peer);
            e.activate_bundled_compiler(false);
            assert!(!e.private_controls_current());
            crate::assert_value(&e.eval(forms[0].clone(), &scope, 0).unwrap(), "ok");
            assert_eq!(projected_hits(), 0, "reattached after {name}");
        }
    }

    #[test]
    fn projected_case_keeps_missing_and_displaced_private_resolutions() {
        if !enabled() { return; }
        let (mut e, forms) = probes(&["(case (cadr input) wanted 'ok 'other)"]);
        let mut scope = Scope::default();
        scope.insert("input".into(), read("(unused wanted)"));
        crate::assert_value(&warm(&mut e, &forms[0], &scope), "ok");
        let form = proper_list(forms[0].clone()).unwrap();
        let plan = e.private_case.as_ref().unwrap();
        for name in ["bootstrap-expand-quote", "host-expand-pattern-fn", "bootstrap-expand-if",
                     "join", "cdr", "id", "car", "type"] {
            let old = e.primitive_resolution.1.remove(name);
            let optional = matches!(name, "id" | "car" | "type");
            assert_eq!(plan.select(&e, &e.globals["case"], &form[1..], &scope, 0).is_some(), optional);
            assert!(!e.primitive_resolution.1.contains_key(name));
            let replacement = e.globals[if name == "bootstrap-expand-if" {
                "host-expand-pattern-fn"
            } else { "bootstrap-expand-if" }].clone();
            e.primitive_resolution.1.insert(name.into(), replacement.clone());
            assert!(plan.select(&e, &e.globals["case"], &form[1..], &scope, 0).is_none());
            assert!(identical(&e.primitive_resolution.1[name], &replacement));
            e.primitive_resolution.1.remove(name);
            if let Some(original) = old { e.primitive_resolution.1.insert(name.into(), original); }
        }
    }
}
