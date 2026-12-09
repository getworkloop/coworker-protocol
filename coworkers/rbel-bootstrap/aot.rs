use super::{identical, list, pair_field, symbol, Evaluator, Primitive, Rc, Result, Scope, Step, Value};

#[path = "accumulator.rs"]
mod accumulator;
pub(in super::super) use accumulator::AccumulatorLoop;

#[cfg(rbel_startup_images)]
#[path = "private_case.rs"]
mod private_case;
#[cfg(rbel_startup_images)]
pub(in super::super) use private_case::PrivateCase;

pub(super) type Native = fn(&mut Evaluator, &[Value]) -> Result<Option<Step>>;
type PublicLowerer = fn(&mut Evaluator, &[Value]) -> Result<Value>;

#[derive(Clone, Copy)]
pub(in super::super) struct Plan {
    pub(super) dependencies: (u64, u64),
    pub(super) arity: (usize, usize),
    pub(super) code: Native,
}

fn fixed_fields<const SIZE: usize>(value: &Value) -> Option<[Value; SIZE]> {
    let mut rest = value.clone();
    let mut items = std::array::from_fn(|_| Value::Nil);
    for item in &mut items {
        let Value::Pair(cell) = rest else { return None };
        let fields = cell.borrow();
        *item = fields.0.clone();
        rest = fields.1.clone();
    }
    matches!(rest, Value::Nil).then_some(items)
}

// Lower the canonical binding pipeline to a traversal over the live stack.
// Scan past the first match so malformed later frames still reach Bel.
fn live_stack_cell(key: &Value, mut stack: Value, marker: &Value) -> Option<Value> {
    if matches!(key, Value::Nil) { return None; }
    let mut found = Value::Nil;
    for _ in 0..512 {
        let Value::Pair(link) = stack else {
            return matches!(stack, Value::Nil).then_some(found);
        };
        let (frame, rest) = link.borrow().clone();
        stack = rest;
        let expression = pair_field(&frame, true).ok()?;
        let expression = match expression {
            Value::Pair(expression) => expression,
            Value::Closure(_) | Value::Primitive(_) => return None,
            _ => continue,
        };
        let expression = expression.borrow();
        if !identical(&expression.0, marker) { continue; }
        let tags = match &expression.1 {
            Value::Pair(tags) => tags,
            Value::Closure(_) | Value::Primitive(_) => return None,
            _ => continue,
        };
        let tags = tags.borrow();
        if !named(&tags.0, "bind") { continue; }
        let cell = pair_field(&tags.1, true).ok()?;
        if !matches!(cell, Value::Nil)
            && identical(&pair_field(&cell, true).ok()?, key)
            && matches!(found, Value::Nil)
        {
            found = cell;
        }
    }
    matches!(stack, Value::Nil).then_some(found)
}

fn try_binding(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }
    let [key, stack] = args else { return Ok(None); };
    Ok(live_stack_cell(key, stack.clone(), &evaluator.globals["smark"]).map(Step::Done))
}

fn live_association(key: &Value, mut entries: Value) -> Option<Value> {
    for _ in 0..512 {
        let Value::Pair(link) = entries else {
            return matches!(entries, Value::Nil).then_some(Value::Nil);
        };
        let (cell, tail) = link.borrow().clone();
        if identical(&pair_field(&cell, true).ok()?, key) {
            return Some(cell);
        }
        entries = tail;
    }
    None
}

fn try_live_lookup(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }
    let [key, lexical, stack, globe] = args else { return Ok(None); };
    let Some(dynamic) = live_stack_cell(key, stack.clone(), &evaluator.globals["smark"]) else {
        return Ok(None);
    };
    if !matches!(dynamic, Value::Nil) { return Ok(Some(Step::Done(dynamic))); }
    let Some(local) = live_association(key, lexical.clone()) else { return Ok(None); };
    if !matches!(local, Value::Nil) { return Ok(Some(Step::Done(local))); }
    let Some(global) = evaluator.public_cell(key, globe).or_else(|| live_association(key, globe.clone())) else {
        return Ok(None);
    };
    if !matches!(global, Value::Nil) { return Ok(Some(Step::Done(global))); }
    let result = match key {
        Value::Symbol(name) if name.as_ref() == "scope" => Value::pair(key.clone(), lexical.clone()),
        Value::Symbol(name) if name.as_ref() == "globe" => Value::pair(key.clone(), globe.clone()),
        _ => Value::Nil,
    };
    Ok(Some(Step::Done(result)))
}

fn unary_length(mut digits: Value, limit: usize) -> Option<usize> {
    for len in 0..=limit {
        match digits {
            Value::Nil => return Some(len),
            Value::Pair(cell) => {
                let fields = cell.borrow();
                if !matches!(&fields.0, Value::Symbol(name) if name.as_ref() == "t") {
                    return None;
                }
                digits = fields.1.clone();
            }
            _ => return None,
        }
    }
    None
}

fn whole_length(value: &Value, limit: usize) -> Option<usize> {
    let [literal, kind, real, imaginary] = fixed_fields(value)?;
    if !named(&literal, "lit") || !named(&kind, "num") {
        return None;
    }
    let [sign, numerator, denominator] = fixed_fields(&real)?;
    let [imaginary_sign, imaginary_numerator, imaginary_denominator] = fixed_fields(&imaginary)?;
    if !named(&sign, "+")
        || !named(&imaginary_sign, "+")
        || !matches!(imaginary_numerator, Value::Nil)
        || unary_length(denominator, 1) != Some(1)
        || unary_length(imaginary_denominator, 1) != Some(1)
    {
        return None;
    }
    unary_length(numerator, limit)
}

fn named(value: &Value, expected: &str) -> bool {
    matches!(value, Value::Symbol(name) if name.as_ref() == expected)
}

fn trusted_unit(evaluator: &Evaluator) -> Option<Value> {
    if !CANONICAL_PRS_IMAGE_SOURCES || !evaluator.trusted_bundled_dependencies_current() {
        return None;
    }
    let unit = evaluator.globals.get("i1")?;
    (unary_length(unit.clone(), 1) == Some(1)).then(|| unit.clone())
}

// The reference + produces a fresh unary spine ending in the shared i1 cell.
fn build_whole(total: usize, unit: Value) -> Value {
    let numerator = if total == 0 {
        Value::Nil
    } else {
        Value::list(std::iter::repeat_n(symbol("t"), total - 1), unit.clone())
    };
    let real = list([symbol("+"), numerator, unit.clone()]);
    let imaginary = list([symbol("+"), Value::Nil, unit]);
    list([symbol("lit"), symbol("num"), real, imaginary])
}

fn try_whole_add(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    const MAX_DIGITS: usize = 4096;
    let [left, right] = args else { return Ok(None); };
    let Some(unit) = trusted_unit(evaluator) else { return Ok(None); };
    let Some(total) = whole_length(left, MAX_DIGITS).zip(whole_length(right, MAX_DIGITS))
        .map(|(left, right)| left + right).filter(|&value| value <= MAX_DIGITS)
    else {
        return Ok(None);
    };
    Ok(Some(Step::Done(build_whole(total, unit))))
}

#[inline]
fn car(value: &Value) -> Result<Value> { pair_field(value, true) }

#[inline]
fn cdr(value: &Value) -> Result<Value> { pair_field(value, false) }

#[inline]
fn space(value: &Value) -> Value {
    if super::super::super::document_repl::space(value) {
        super::symbol("t")
    } else {
        Value::Nil
    }
}

use super::super::super::document_repl::host;

#[allow(dead_code)]
fn truth(value: bool) -> Value {
    Value::truth(value)
}

fn type_value(evaluator: &mut Evaluator, value: Value) -> Result<Value> {
    Primitive::Type.call(evaluator, &[value])
}

fn try_repl_fold(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if matches!(args[2], Value::Nil) { return Ok(Some(Step::Done(args[1].clone()))); }
    if !matches!(args[0], Value::Closure(_)) { return Ok(None); }
    let Some(Value::Closure(target)) = evaluator.globals.get("repl-fold") else { return Ok(None) };
    // The callee and the remaining operand are captured before the callback runs.
    let Some(tail_operand) = literal_at(target.body.clone(), "ddaddda") else { return Ok(None) };
    Ok(Some(Step::Fold(Box::new(super::Fold {
        target: target.clone(), function: args[0].clone(), state: args[1].clone(),
        items: args[2].clone(), tail_operand, dependencies: evaluator.compiler_dependencies(),
    }))))
}

type NativeCondition = fn(&Evaluator) -> bool;

fn canonical_private_if(evaluator: &Evaluator) -> bool {
    super::super::library::Library::canonical_private_if(&evaluator.globals)
}

fn canonical_private_if_and_quote(evaluator: &Evaluator) -> bool {
    if !canonical_private_if(evaluator) { return false; }
    let Some(Value::Closure(branch)) = evaluator.globals.get("bootstrap-expand-if") else { return false };
    protected_closure_source(branch) && protected_syntax(&evaluator.globals["if"])
        && canonical_private_quote_source(evaluator)
        && protected_macro_registry(evaluator.globals["bootstrap-primitives"].clone(),
            &["bootstrap-expand-if", "bootstrap-expand-quote", "cdr"])
}

fn canonical_private_quote_source(evaluator: &Evaluator) -> bool {
    use super::super::super::Reader;

    let Some(Value::Closure(quote)) = super::super::library::Library::private_static_macro_target(
        &evaluator.globals, "quote", "bootstrap-expand-quote",
    ) else { return false };
    if quote.lexical.local_pair.iter().any(Option::is_some) || !quote.lexical.other_locals.is_empty() {
        return false;
    }
    let parameters = list([super::symbol("value")]);
    let source = "(join (lit prim cdr) (join (join (car (lit)) value) nil))";
    same_syntax(&parameters, &quote.parameters)
        && Reader::new(source).read_one().is_ok_and(|body| same_syntax(&body, &quote.body))
        && protected_syntax(&evaluator.globals["quote"])
        && protected_closure_source(&quote)
}

fn region_prefix_helper(evaluator: &mut Evaluator, captures: &Value) -> Value {
    if !matches!(evaluator.globals.get("err"), Some(Value::Primitive(Primitive::Error)))
        || !matches!(evaluator.globals.get("join"), Some(Value::Primitive(Primitive::Join)))
        || !matches!(evaluator.globals.get("car"), Some(Value::Primitive(Primitive::Car)))
        || !canonical_private_quote_source(evaluator)
        || !protected_macro_registry(evaluator.globals["bootstrap-primitives"].clone(),
            &["bootstrap-expand-quote", "car", "cdr", "id", "type"])
        || !matches!(public_plan_member(evaluator, &[super::symbol("quote"), captures.clone()]), Ok(Value::Nil))
    {
        return Value::Nil;
    }
    let canonical = [("car", Primitive::Car), ("cdr", Primitive::Cdr),
        ("id", Primitive::Id), ("type", Primitive::Type)];
    if canonical.into_iter().all(|(name, primitive)| {
        matches!(evaluator.resolve_primitive(&super::symbol(name)),
            Some(Value::Primitive(current)) if current == primitive)
    }) {
        Value::Primitive(Primitive::RegionBindPrefix)
    } else {
        Value::Nil
    }
}

fn region_prefix_scope(factory: Value, helper: Value) -> Value {
    if matches!(helper, Value::Nil) { return factory; }
    list([
        list([
            super::symbol("rbel-closure"), list([super::symbol("rbel-region-bind-prefix")]), factory,
        ]),
        helper,
    ])
}

// Call only after matching a finite descriptor or closure source. Image aliases
// can share a cell with the public globe, which the dependency walk skips.
fn protected_syntax(value: &Value) -> bool {
    let Value::Pair(pair) = value else { return true };
    let parts = pair.borrow();
    pair.compiled_syntax.get() && protected_syntax(&parts.0) && protected_syntax(&parts.1)
}

fn protected_closure_source(closure: &super::Closure) -> bool {
    protected_syntax(&closure.parameters) && protected_syntax(&closure.body)
}

fn protected_macro_registry(mut entries: Value, names: &[&str]) -> bool {
    // Lookup takes the first matching key. A change to any earlier link or
    // key can redirect it. The quoted expansion itself calls (lit prim cdr).
    let mut required: std::collections::HashSet<_> = names.iter().copied().collect();
    while let Value::Pair(link) = entries {
        if !link.compiled_syntax.get() { return false; }
        let (entry, tail) = link.borrow().clone();
        if let Value::Pair(cell) = entry {
            if !cell.compiled_syntax.get() { return false; }
            if let Value::Symbol(key) = &cell.borrow().0 {
                required.remove(key.as_ref());
                if required.is_empty() { return true; }
            }
        }
        entries = tail;
    }
    false
}

#[cfg(rbel_startup_images)]
pub(super) fn protected_macro_binding(evaluator: &Evaluator, descriptor: &Value, name: &str) -> bool {
    protected_syntax(descriptor) && evaluator.globals.get("bootstrap-primitives")
        .is_some_and(|entries| protected_macro_registry(entries.clone(), &[name]))
}

fn canonical_identity_prefix_context(evaluator: &Evaluator) -> bool {
    use super::super::super::Reader;

    canonical_private_if_and_quote(evaluator)
        && protected_macro_registry(evaluator.globals["bootstrap-primitives"].clone(),
            &["bootstrap-expand-let", "host-expand-pattern-fn"])
        && [("let", "(lit mac (lit prim bootstrap-expand-let))"),
            ("fn", "(lit static-mac (lit prim host-expand-pattern-fn))")].iter().all(|(name, source)|
            evaluator.globals.get(*name).is_some_and(|descriptor|
                Reader::new(source).read_one().is_ok_and(|expected| same_syntax(&expected, descriptor))
                    && protected_syntax(descriptor)))
        && ["no", "atom", "bootstrap-expand-let", "host-expand-pattern-fn",
            "bootstrap-parameter-list-p", "bootstrap-expand-fn"].iter().all(|name|
            matches!(evaluator.globals.get(*name), Some(Value::Closure(closure))
                if protected_closure_source(closure)))
}

fn identity_prefix_context_current(evaluator: &Evaluator) -> bool {
    #[cfg(rbel_startup_images)]
    { evaluator.image_let.is_some() && evaluator.trusted_bundled_dependencies_current() }
    #[cfg(not(rbel_startup_images))]
    { let _ = evaluator; false }
}

#[cfg(rbel_startup_images)]
pub(in super::super) struct FixedQuasiquote {
    pub(super) operator: Value,
    pub(super) quote: Value,
    pub(super) expander: Rc<super::Closure>,
    join_literal: Value,
}

#[cfg(rbel_startup_images)]
impl FixedQuasiquote {
    pub(in super::super) fn certify(evaluator: &Evaluator) -> Option<Self> {
        // The ordinary transformer uses if and quote, calls itself through
        // the private global, and emits the registered join and cdr primitives.
        if !canonical_private_if_and_quote(evaluator) { return None; }
        let read = |source| crate::Reader::new(source).read_one().ok();
        let operator = evaluator.globals.get("quasiquote")?;
        let descriptor = read("(lit mac (lit prim bootstrap-expand-quasiquote))")?;
        if !same_syntax(&descriptor, operator) || !protected_syntax(operator) { return None; }
        let registry = evaluator.globals.get("bootstrap-primitives")?.clone();
        if !protected_macro_registry(registry.clone(), &["bootstrap-expand-quasiquote", "join"]) {
            return None;
        }
        let name = super::symbol("bootstrap-expand-quasiquote");
        let registered = super::super::value_for(&name, registry)?;
        let Value::Closure(expander) = &registered else { return None };
        if !evaluator.globals.get("bootstrap-expand-quasiquote")
            .is_some_and(|current| identical(current, &registered))
        { return None; }
        let body = read(r#"
            (if (id (type template) 'pair)
                (if (id (car template) 'unquote)
                    (if (id (type (cdr template)) 'pair)
                        (if (id (cdr (cdr template)) nil)
                            (car (cdr template))
                            (err 'invalid-unquote))
                        (err 'invalid-unquote))
                    (join '(lit prim join)
                          (join (bootstrap-expand-quasiquote (car template))
                                (join (bootstrap-expand-quasiquote (cdr template)) nil))))
                (join 'quote (join template nil)))
        "#)?;
        if !same_syntax(&read("(template)")?, &expander.parameters)
            || !same_syntax(&body, &expander.body)
            || expander.lexical.local_pair.iter().any(Option::is_some)
            || !expander.lexical.other_locals.is_empty()
            || !protected_closure_source(expander)
        { return None; }
        let join_literal = literal_at(expander.body.clone(), "ddadddadada")?;
        if !same_syntax(&read("(lit prim join)")?, &join_literal) {
            return None;
        }
        Some(Self { operator: operator.clone(), quote: evaluator.globals.get("quote")?.clone(),
                    expander: expander.clone(), join_literal })
    }

    pub(super) fn compile_small_template(&self, template: &Value) -> Option<Value> {
        self.compile_node(template, &mut 192, 32)
    }

    fn compile_node(&self, node: &Value, budget: &mut usize, depth: usize) -> Option<Value> {
        *budget = budget.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        match node {
            Value::Pair(pair) => {
                let (head, tail) = &*pair.borrow();
                if named(head, "unquote") {
                    let Value::Pair(input) = tail else { return None; };
                    let input = input.borrow();
                    return matches!(input.1, Value::Nil).then(|| input.0.clone());
                }
                let left = self.compile_node(head, budget, depth)?;
                let right = self.compile_node(tail, budget, depth)?;
                Some(list([self.join_literal.clone(), left, right]))
            }
            // The private Bel type system calls these pairs, but car and cdr
            // reject them. Let the original expander handle that case.
            Value::Closure(_) | Value::Primitive(_) => None,
            atom => Some(list([symbol("quote"), atom.clone()])),
        }
    }
}

type Entry = (&'static str, (usize, usize), &'static str, &'static str, Option<Native>, bool, &'static [(usize, &'static str)], Option<NativeCondition>);

include!(concat!(env!("RBEL_STARTUP_IMAGES"), "/compiled.rs"));

#[cfg(rbel_startup_images)]
pub(super) fn certified_simple_fn_plan(plan: Option<Plan>) -> bool {
    if !CANONICAL_SIMPLE_FN_SOURCE { return false; }
    let Some(plan) = plan else { return false; };
    NATIVE.iter().find(|entry| entry.0 == "host-expand-pattern-fn")
        .and_then(|entry| entry.4)
        .is_some_and(|expected| std::ptr::fn_addr_eq(plan.code, expected))
}

#[cfg(rbel_startup_images)]
pub(in super::super) fn has_generated_native_entries() -> bool { !NATIVE.is_empty() }

#[cfg(rbel_startup_images)]
pub(in super::super) fn has_canonical_prs_sources() -> bool { CANONICAL_PRS_IMAGE_SOURCES && !NATIVE.is_empty() }

const PUBLIC_LOOKUP_LIMIT: usize = 512;

thread_local! {
    static PUBLIC_LOOKUP_FUEL: Value = list(std::iter::repeat_n(Value::Nil, PUBLIC_LOOKUP_LIMIT));
}

pub(in super::super) fn make_public_plan(evaluator: &mut Evaluator, form: Value) -> Option<Value> {
    if evaluator.bundled_compiler.as_ref()?.dependencies != Some(evaluator.compiler_dependencies()) {
        return None;
    }
    let globe = evaluator.globals.get("globe")?.clone();
    let forms = evaluator.globals.get("forms")?.clone();
    let library = list(PUBLIC_LIBRARY.iter().filter_map(|name| {
        let Value::Closure(closure) = evaluator.globals.get(*name)? else { return None };
        let syntax = list([
            super::symbol("lit"), super::symbol("clo"), Value::Nil,
            closure.parameters.clone(), closure.body.clone(),
        ]);
        Some(list([super::symbol(name), syntax, Value::Closure(closure.clone())]))
    }));
    let fuel = list(std::iter::repeat_n(Value::Nil, 128));
    let lookup_fuel = PUBLIC_LOOKUP_FUEL.with(Clone::clone);
    // Public get expands the installed let and fn macros. Reuse the
    // library dispatcher's guard for their live transitive dependencies.
    let library_matches = truth(evaluator.library.matches(evaluator.expansion_revision, &globe));
    let environment = list([globe, forms, library, lookup_fuel, library_matches]);
    let input = [form, Value::Nil, Value::Nil, environment, fuel, super::symbol("t")];
    let prepared = PUBLIC_PLAN?(evaluator, &input).ok()?;
    if let Value::Pair(result) = prepared {
        Some(result.borrow().0.clone())
    } else {
        None
    }
}

pub(in super::super) fn make_region(
    evaluator: &mut Evaluator,
    owner: Value,
    parameters: Value,
    body: Value,
    captures: Value,
    globe: Value,
) -> Option<(Value, Value, Value)> {
    let bridges = evaluator.public_region_bridges()?;
    let prefix_helper = region_prefix_helper(evaluator, &captures);
    let environment = list([
        globe,
        evaluator.globals.get("forms")?.clone(),
        Value::Nil,
        PUBLIC_LOOKUP_FUEL.with(Clone::clone),
        super::symbol("t"),
        bridges.clone(),
        prefix_helper.clone(),
    ]);
    let fuel = list(std::iter::repeat_n(Value::Nil, 512));
    let prepared = PUBLIC_REGION?(
        evaluator,
        &[parameters, body, captures.clone(), list([owner]), environment, fuel],
    ).ok()?;
    let Value::Pair(prepared) = prepared else { return None };
    let (body, callees) = prepared.borrow().clone();
    let body = accumulator::decorate(evaluator, &body).unwrap_or(body);
    let dispatched = !matches!(callees, Value::Nil);
    let parameters = if dispatched {
        super::entry(super::symbol("rbel-region-bridges"), captures)
    } else {
        captures
    };
    let factory = list([super::symbol("rbel-closure"), parameters, body]);
    let factory = if dispatched {
        let dispatcher = evaluator.globals.get("rbel/region-dispatch")?.clone();
        list([
            list([
                super::symbol("rbel-closure"),
                list([super::symbol("rbel-region-dispatch")]),
                factory,
            ]),
            list([super::symbol("quote"), dispatcher]),
        ])
    } else {
        factory
    };
    evaluator.runtime_form(region_prefix_scope(factory, prefix_helper)).ok().map(|factory| {
        (factory, callees, if dispatched { bridges } else { Value::Nil })
    })
}

pub(in super::super) fn same_syntax(expected: &Value, actual: &Value) -> bool {
    match (expected, actual) {
        (Value::Pair(expected), Value::Pair(actual)) => {
            let expected = expected.borrow();
            let actual = actual.borrow();
            same_syntax(&expected.0, &actual.0) && same_syntax(&expected.1, &actual.1)
        }
        (expected, actual) => identical(expected, actual),
    }
}

fn literal_at(mut form: Value, path: &str) -> Option<Value> {
    for step in path.bytes() {
        let Value::Pair(pair) = form else { return None };
        let fields = pair.borrow();
        form = if step == b'a' { fields.0.clone() } else { fields.1.clone() };
    }
    Some(form)
}

fn protected_body(evaluator: &Evaluator, name: &str) -> bool {
    matches!(evaluator.globals.get(name), Some(Value::Closure(closure)) if protected_syntax(&closure.body))
}

pub(in super::super) fn protect_dependencies(evaluator: &Evaluator) -> bool {
    use std::collections::HashSet;

    if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
        return false;
    }

    // User bindings live in globe. Generated code reads runtime bindings
    // and compiled syntax; live evaluation still receives the current globe.
    let globe = evaluator.globals.get("globe").cloned().unwrap_or(Value::Nil);
    let printer = evaluator.globals.get("rbel/printer-globe");
    // The output session cells are mutable data, not compiled syntax. None of
    // the generated routines reads their contents; framing runs in Bel.
    let session_cells = ["rbel/repl-output-fence", "rbel/repl-output-stream",
        "rbel/repl-output-leading", "rbel/repl-output-newline", "rbel/repl-output-fragments",
        "rbel/repl-code-streams", "rbel/repl-last-streams"];
    let mut pending: Vec<_> = evaluator.globals.iter()
        .filter(|(name, _)| !session_cells.contains(&name.as_ref()))
        .map(|(_, value)| value.clone()).collect();
    super::super::library::Library::protect_snapshot(&evaluator.globals, &mut pending);
    let mut pairs = HashSet::new();
    let mut closures = HashSet::new();
    while let Some(value) = pending.pop() {
        if identical(&value, &globe) || printer.is_some_and(|snapshot| identical(&value, snapshot)) {
            continue;
        }
        match value {
            Value::Pair(pair) if pairs.insert(Rc::as_ptr(&pair)) => {
                pair.compiled_syntax.set(true);
                let fields = pair.borrow();
                pending.extend([fields.0.clone(), fields.1.clone()]);
            }
            Value::Closure(closure) if closures.insert(Rc::as_ptr(&closure)) => {
                pending.extend([closure.parameters.clone(), closure.body.clone()]);
                let scope = &closure.lexical;
                pending.extend(scope.local_pair.iter().flatten().map(|(_, value)| value.clone()));
                pending.extend(scope.other_locals.values().cloned());
            }
            _ => {}
        }
    }
    true
}

#[cfg(rbel_startup_images)]
pub(in super::super) struct ShortCircuitMacros {
    pub(super) conjunction: Value,
    pub(super) conditional: Value,
}

#[cfg(rbel_startup_images)]
impl ShortCircuitMacros {
    pub(in super::super) fn certify(evaluator: &Evaluator) -> Option<Self> {
        // Another registered closure can already have a native plan of the same
        // arity. Verify the actual callable source and captures in this image.
        let and_body = "(if (id args nil) 't (id (cdr args) nil) (car args) (join 'if (join (car args) (join (join 'and (cdr args)) nil))))";
        let if_body = "(rbel-branch (id clauses nil) nil (rbel-branch (id (cdr clauses) nil) (car clauses) (join (cdr (lit . rbel-branch)) (join (car clauses) (join (car (cdr clauses)) (join (rbel-host-call bootstrap-expand-if (cdr (cdr clauses))) nil))))))";
        if !evaluator.library.canonical_host_if(&evaluator.globals) { return None; }
        let conjunction = evaluator.globals.get("and")?;
        let transformer = ordinary_macro_transformer(conjunction)?;
        let Value::Closure(expander) = evaluator.globals.get("bootstrap-expand-if")? else { return None; };
        for (closure, parameters, body) in [(&transformer, "args", and_body), (expander, "clauses", if_body)] {
            let plan = closure.aot.get()?;
            let expected = crate::Reader::new(body).read_one().ok()?;
            if plan.dependencies != evaluator.compiler_dependencies() || plan.arity != (0, 12)
                || closure.lexical.local_pair.iter().any(Option::is_some)
                || !closure.lexical.other_locals.is_empty()
                || !matches!(&closure.parameters, Value::Symbol(name) if name.as_ref() == parameters)
                || !same_syntax(&expected, &closure.body)
            { return None; }
        }
        Some(Self { conjunction: conjunction.clone(), conditional: evaluator.globals.get("if")?.clone() })
    }
}

fn ordinary_macro_transformer(descriptor: &Value) -> Option<Rc<super::Closure>> {
    let Value::Pair(head) = descriptor else { return None };
    let head = head.borrow();
    let (Value::Symbol(literal), Value::Pair(tag)) = &*head else { return None };
    if literal.as_ref() != "lit" { return None; }
    let tag = tag.borrow();
    let (Value::Symbol(kind), Value::Pair(last)) = &*tag else { return None };
    if kind.as_ref() != "mac" { return None; }
    let last = last.borrow();
    let (Value::Closure(closure), Value::Nil) = &*last else { return None };
    Some(closure.clone())
}

#[cfg(rbel_startup_images)]
pub(in super::super) struct ReplFieldBindings {
    pub(super) operator: Value,
    pub(super) binding: super::ImageLetMacros,
    pub(super) hidden: Rc<str>,
}

#[cfg(rbel_startup_images)]
impl ReplFieldBindings {
    pub(in super::super) fn certify(evaluator: &mut Evaluator) -> Option<Self> {
        fn matches_closure(closure: &super::Closure, parameters: &str, body: &str, locals: &[&str]) -> bool {
            let read = |source| crate::Reader::new(source).read_one().ok();
            let scope = &closure.lexical;
            let captures = scope.local_pair.iter().flatten().count() + scope.other_locals.len();
            captures == locals.len() && locals.iter().all(|name| scope.get(name).is_some())
                && read(parameters).is_some_and(|source| same_syntax(&source, &closure.parameters))
                && read(body).is_some_and(|source| same_syntax(&source, &closure.body))
                && protected_closure_source(closure)
        }
        if !canonical_private_if_and_quote(evaluator) { return None; }
        let binding = super::ImageLetMacros::certify(evaluator)?;
        if !protected_syntax(&binding.binding) || !protected_syntax(&binding.function)
            || !protected_macro_registry(evaluator.globals.get("bootstrap-primitives")?.clone(),
                &["join", "bootstrap-expand-let", "host-expand-pattern-fn"])
        { return None; }
        for name in ["bootstrap-expand-let", "host-expand-pattern-fn",
                     "bootstrap-expand-fn", "bootstrap-parameter-list-p"] {
            let Value::Closure(closure) = evaluator.globals.get(name)? else { return None };
            if !protected_closure_source(closure) { return None; }
        }
        let operator = evaluator.globals.get("rbel/repl-let")?;
        let expander = ordinary_macro_transformer(operator)?;
        let Value::Closure(fields) = evaluator.globals.get("rbel/repl-bind-fields")? else { return None };
        let Value::Closure(bind_field) = fields.lexical.get("bind-field")? else { return None };
        let Value::Closure(next_fields) = fields.lexical.get("next-fields")? else { return None };
        let Value::Closure(next_in_binder) = bind_field.lexical.get("next-fields")? else { return None };

        // These are the closures produced by the authored bootstrap templates.
        if !protected_syntax(operator) || !Rc::ptr_eq(next_fields, next_in_binder)
            || !matches_closure(&expander, "(names value body)", r#"
                ((lit prim join) (quote let)
                  ((lit prim join) (quote repl-fields)
                    ((lit prim join) value
                      ((lit prim join) (rbel/repl-bind-fields names (quote repl-fields) body) (quote nil)))))
            "#, &[])
            || !matches_closure(fields, "(names fields body)",
                "(if names (bind-field names fields body) body)", &["bind-field", "next-fields"])
            || !matches_closure(bind_field, "(names fields body)", r#"
                ((lit prim join) (quote let)
                  ((lit prim join) (car names)
                    ((lit prim join) ((lit prim join) (quote car) ((lit prim join) fields (quote nil)))
                      ((lit prim join) (rbel/repl-bind-fields (cdr names) (next-fields fields) body) (quote nil)))))
            "#, &["next-fields"])
            || !matches_closure(next_fields, "(fields)",
                "((lit prim join) (quote cdr) ((lit prim join) fields (quote nil)))", &[])
        { return None; }
        Some(Self { operator: operator.clone(), binding, hidden: Rc::from("repl-fields") })
    }
}

pub(in super::super) fn attach(evaluator: &mut Evaluator, include_repl: bool) -> bool {
    use super::super::super::Reader;

    if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
        return false;
    }
    // Attach the complete dependency group or leave all of it in the VM.
    let mut plan = Vec::with_capacity(NATIVE.len() + OPTIONAL_NATIVE.len() + MACRO_NATIVE.len());
    let mut literals = vec![Value::Nil; LITERALS];
    let entries = NATIVE.iter().map(|entry| (entry, false, false))
        .chain(OPTIONAL_NATIVE.iter().map(|entry| (entry, false, true)))
        .chain(MACRO_NATIVE.iter().map(|entry| (entry, true, true)));
    for (&(name, arity, params, body, code, bootstrap, refs, condition), ordinary_macro, optional) in entries {
        if !bootstrap && !include_repl {
            continue;
        }
        let closure = evaluator.globals.get(name).and_then(|value| match value {
            Value::Closure(closure) if !ordinary_macro => Some(closure.clone()),
            descriptor if ordinary_macro => ordinary_macro_transformer(descriptor),
            _ => None,
        });
        let Some(closure) = closure else {
            if optional { continue; }
            return false;
        };
        let Ok(expected_params) = Reader::new(params).read_one() else { return false };
        let Ok(expected_body) = Reader::new(body).read_one() else { return false };
        if !closure.lexical.local_pair.iter().all(Option::is_none)
            || !closure.lexical.other_locals.is_empty()
            || !same_syntax(&expected_params, &closure.parameters)
            || !same_syntax(&expected_body, &closure.body)
        {
            if optional { continue; }
            return false;
        }
        for &(index, path) in refs {
            let Some(literal) = literal_at(closure.body.clone(), path) else { return false };
            literals[index] = literal;
        }
        if let Some(code) = code {
            plan.push((closure, arity, code, condition, name, ordinary_macro, optional));
        }
    }
    for (name, expected) in [
        ("car", Primitive::Car), ("cdr", Primitive::Cdr), ("join", Primitive::Join),
        ("id", Primitive::Id), ("type", Primitive::Type), ("err", Primitive::Error),
        ("rbel/repl-host", Primitive::ReplHost),
    ] {
        if !matches!(evaluator.globals.get(name), Some(Value::Primitive(actual)) if *actual == expected) {
            return false;
        }
        if matches!(expected, Primitive::Id | Primitive::Car | Primitive::Cdr | Primitive::Join | Primitive::Type)
            && !matches!(evaluator.resolve_primitive(&super::symbol(name)),
                         Some(Value::Primitive(actual)) if actual == expected)
        {
            return false;
        }
    }
    for literal in ["o", "t"] {
        if !matches!(evaluator.globals.get(literal), Some(Value::Symbol(name)) if name.as_ref() == literal) {
            return false;
        }
    }
    protect_dependencies(evaluator);
    let dependencies = evaluator.compiler_dependencies();
    evaluator.compiled_literals = literals;
    for (closure, arity, code, condition, name, ordinary_macro, optional) in plan {
        // Optional plans are certified once under the same dependency epoch.
        // A refused optional proof leaves the rest of the native group intact.
        let source_protected = (!optional && name != "bootstrap-expand-if")
            || protected_closure_source(&closure);
        let descriptor_protected = !ordinary_macro || protected_syntax(&evaluator.globals[name]);
        let admitted = source_protected && descriptor_protected && condition.is_none_or(|check| check(evaluator));
        closure.aot.set(admitted.then_some(Plan { dependencies, arity, code }));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::super::Reader;
    use crate::eval::{proper_list, symbol, text_value};

    fn evaluator() -> Evaluator {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.load_repl().unwrap();
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            let Value::Closure(closure) = &evaluator.globals["rbel/evaluate-form"] else { unreachable!() };
            assert!(closure.aot.get().is_some(), "the real bundled application must attach");
        }
        evaluator
    }

    fn eval_example(evaluator: &mut Evaluator, form: Value, expectation: Value) -> Value {
        evaluator.runtime_call("rbel/evaluate-form", vec![symbol("example"), form, expectation]).unwrap()
    }


    #[test]
    fn compiled_whole_add_matches_reference_shape_and_identity() {
        if NATIVE.is_empty() || !CANONICAL_PRS_IMAGE_SOURCES
            || std::env::var_os("RBEL_AOT_DISABLE").is_some()
        {
            return;
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(plus) = e.globals["+"].clone() else { unreachable!() };
        let plan = plus.aot.get().expect("whole addition plan must attach");
        let integer = crate::eval::integer_value;
        let unit = e.globals["i1"].clone();
        for (left, right) in [(0, 0), (1, 0), (0, 1), (21, 4), (1000, 1)] {
            let arguments = [integer(left), integer(right)];
            let Some(Step::Done(fast)) = (plan.code)(&mut e, &arguments).unwrap() else {
                panic!("whole addition declined {left} + {right}");
            };
            let trust = e.trusted_bundled_dependencies.take();
            let reference = e.runtime_call("+", arguments.to_vec()).unwrap();
            e.trusted_bundled_dependencies = trust;
            assert!(same_syntax(&fast, &reference));
            for value in [fast, reference] {
                let parts = proper_list(value).unwrap();
                let real = proper_list(parts[2].clone()).unwrap();
                let imaginary = proper_list(parts[3].clone()).unwrap();
                assert!(identical(&real[2], &unit));
                assert!(identical(&imaginary[2], &unit));
                let mut digits = real[1].clone();
                for _ in 1..left + right {
                    digits = cdr(&digits).unwrap();
                }
                if left + right > 0 {
                    assert!(identical(&digits, &unit));
                }
            }
        }
        assert!((plan.code)(&mut e, &[integer(-2), integer(3)]).unwrap().is_none());
        assert!((plan.code)(&mut e, &[integer(4096), integer(1)]).unwrap().is_none());
    }

    #[test]
    fn compiled_identity_prefix_uses_identity_and_preserves_fallbacks() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(begins) = evaluator.globals["begins"].clone() else { unreachable!() };
        let enabled = !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none();
        assert_eq!(begins.aot.get().is_some(), enabled);
        let id = Value::Primitive(Primitive::Id);
        let item = Value::pair(symbol("a"), Value::Nil);
        for (input, prefix, expected) in [
            (list([item.clone(), symbol("b")]), list([item.clone(), symbol("b")]), "t"),
            (list([item.clone(), symbol("b")]), list([item, symbol("c")]), "nil"),
            (Reader::new("((a))").read_one().unwrap(), Reader::new("((a))").read_one().unwrap(), "nil"),
            (id.clone(), Value::Nil, "t"),
            (Value::Nil, list([symbol("a")]), "nil"),
            (symbol("atom"), symbol("improper"), "nil"),
        ] {
            let args = [input, prefix, id.clone()];
            if let Some(plan) = begins.aot.get() {
                assert!(matches!((plan.code)(&mut evaluator, &args).unwrap(), Some(Step::Done(_))));
            }
            crate::assert_value(&evaluator.runtime_call("begins", args.to_vec()).unwrap(), expected);
        }
        let input = list([symbol("a")]);
        for args in [
            [id.clone(), input.clone(), id.clone()],
            [input.clone(), symbol("improper"), id.clone()],
            [list(std::iter::repeat_n(symbol("a"), 10)),
             list(std::iter::repeat_n(symbol("a"), 10)), id.clone()],
            [input.clone(), input, evaluator.globals["="].clone()],
        ] {
            if let Some(plan) = begins.aot.get() {
                assert!((plan.code)(&mut evaluator, &args).unwrap().is_none());
            }
        }
        let args = [id.clone(), list([symbol("a")]), id];
        assert!(evaluator.runtime_call("begins", args.to_vec()).is_err());
        let replacement = evaluator.eval(
            Reader::new("(rbel-closure (value) t)").read_one().unwrap(), &super::super::Scope::default(), 0,
        ).unwrap();
        evaluator.globals.insert(Rc::from("no"), replacement);
        let args = vec![list([symbol("a")]), list([symbol("b")]), Value::Primitive(Primitive::Id)];
        crate::assert_value(&evaluator.runtime_call("begins", args).unwrap(), "t");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn compiled_identity_prefix_declines_changed_private_quote() {
        let mut seed = Evaluator::for_stdin_document().unwrap();
        let quote = seed.runtime_form(
            Reader::new("(rbel-closure (unused) (cdr (lit . changed)))").read_one().unwrap(),
        ).unwrap();
        seed.globals.insert("quote".into(), quote);
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let restore = || Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
        let mut tested = restore();
        tested.seal_trusted_bundled_dependencies();
        let Value::Closure(begins) = &tested.globals["begins"] else { unreachable!() };
        assert!(begins.aot.get().is_none());
        let args = vec![list([symbol("a")]), list([symbol("a")]), Value::Primitive(Primitive::Id)];
        let expected = restore().runtime_call("begins", args.clone());
        let actual = tested.runtime_call("begins", args);
        match (expected, actual) {
            (Ok(expected), Ok(actual)) => assert!(same_syntax(&expected, &actual)),
            (Err(expected), Err(actual)) => assert_eq!(expected, actual),
            _ => panic!("alternate image changed prefix evaluation"),
        }
    }

    #[test]
    fn compiled_symbol_tree_scan_preserves_order_and_falls_back_for_opaque_cells() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(scan) = evaluator.globals["host-pattern-contains"].clone() else { unreachable!() };
        let native = !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none();
        assert_eq!(scan.aot.get().is_some(), native);
        let needle = symbol("needle");
        let opaque = Value::Primitive(Primitive::Id);
        for (tree, expected) in [
            (Value::pair(needle.clone(), opaque.clone()), "t"),
            (Reader::new("((other) . (value . needle))").read_one().unwrap(), "t"),
            (Reader::new("((other) . (value . absent))").read_one().unwrap(), "nil"),
        ] {
            let args = [needle.clone(), tree];
            if let Some(plan) = scan.aot.get() {
                assert!(matches!((plan.code)(&mut evaluator, &args).unwrap(),
                                 Some(Step::Done(_))));
            }
            crate::assert_value(&evaluator.runtime_call("host-pattern-contains", args.to_vec()).unwrap(), expected);
        }
        let args = [needle.clone(), Value::pair(opaque, needle)];
        if let Some(plan) = scan.aot.get() {
            assert!((plan.code)(&mut evaluator, &args).unwrap().is_none());
        }
        assert!(evaluator.runtime_call("host-pattern-contains", args.to_vec()).is_err());
    }

    #[test]
    fn compiled_symbol_tree_scan_declines_cycles_and_exhausted_bounds() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(scan) = evaluator.globals["host-pattern-contains"].clone() else { unreachable!() };
        let needle = symbol("needle");
        let width = list(std::iter::repeat_n(symbol("other"), 140));
        let depth = (0..18).fold(Value::Nil, |left, _| Value::pair(left, Value::Nil));
        let cycle = Value::pair(symbol("other"), Value::Nil);
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        if let Some(plan) = scan.aot.get() {
            for tree in [&width, &depth, &cycle] {
                assert!((plan.code)(&mut evaluator, &[needle.clone(), tree.clone()]).unwrap().is_none());
            }
        }
        for tree in [width, depth] {
            let value = evaluator.runtime_call("host-pattern-contains", vec![needle.clone(), tree]).unwrap();
            assert!(matches!(value, Value::Nil));
        }
    }

    #[test]
    fn compiled_symbol_tree_scan_observes_live_and_restored_rebinding() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let original = evaluator.globals["host-pattern-contains"].clone();
        let changed = Reader::new("(rbel-closure (name tree) t)").read_one().unwrap();
        let changed = evaluator.runtime_form(changed).unwrap();
        evaluator.globals.insert("host-pattern-contains".into(), changed);
        let arguments = vec![symbol("needle"), list([symbol("other")])];
        let result = evaluator.call(original, arguments.clone(), &crate::eval::Scope::default(), 0).unwrap();
        crate::assert_value(&result, "t");

        let image = evaluator.encode_startup(&Value::Nil).unwrap();
        let mut restored = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
        restored.seal_trusted_bundled_dependencies();
        let Value::Closure(registered) = &restored.globals["host-pattern-contains"] else { unreachable!() };
        assert!(registered.aot.get().is_none());
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(restored.trusted_bundled_dependencies_current());
        }
        crate::assert_value(&restored.runtime_call("host-pattern-contains", arguments).unwrap(), "t");
    }

    #[test]
    fn bundled_compiler_attaches_before_loading_repl() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(reader) = &evaluator.globals["rbel/reader-form"] else { unreachable!() };
        assert!(reader.aot.get().is_some(), "the bundled reader must compile before the REPL loads");
        assert!(!evaluator.globals.contains_key("rbel/repl-split-lines"));
    }

    #[test]
    fn snapshot_protects_callable_syntax_and_reader_constants_while_templates_remain_mutable() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let evaluator = Evaluator::for_stdin_document().unwrap();
        let snapshot = &evaluator.globals["rbel/printer-globe"];
        for (name, protected) in [("i10", true), ("read", true), ("get", true), ("templates", false)] {
            let Value::Pair(value) = super::super::super::value_for(&symbol(name), snapshot.clone()).unwrap()
                else { panic!("expected a pair in {name}") };
            assert_eq!(value.compiled_syntax.get(), protected, "{name}");
        }
    }

    #[test]
    fn bootstrap_compilation_uses_live_dependencies_outside_the_repl() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(no) = &evaluator.globals["no"] else { unreachable!() };
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(no.aot.get().is_some());
        }
        assert!(identical(&evaluator.runtime_call("no", vec![Value::Nil]).unwrap(), &symbol("t")));

        let rebind = Reader::new("(rbel-bind 'id (rbel-closure (left right) nil))").read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        assert!(matches!(evaluator.runtime_call("no", vec![Value::Nil]).unwrap(), Value::Nil));
    }

    #[test]
    fn compiled_rest_transformer_preserves_operands_and_handles_large_calls() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(transformer) = &evaluator.globals["bootstrap-expand-if"] else { unreachable!() };
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert_eq!(transformer.aot.get().unwrap().arity, (0, 12));
        }
        let operand = Reader::new("(quote (a))").read_one().unwrap();
        let run = |evaluator: &mut Evaluator, args| evaluator.runtime_call("bootstrap-expand-if", args).unwrap();
        assert!(matches!(run(&mut evaluator, vec![]), Value::Nil));
        assert!(identical(&run(&mut evaluator, vec![operand.clone()]), &operand));
        let expanded = proper_list(run(&mut evaluator, vec![symbol("t"), operand.clone(), Value::Nil])).unwrap();
        assert!(identical(&expanded[2], &operand));

        let mut args = vec![Value::Nil; 12];
        args.push(operand.clone());
        let mut expanded = run(&mut evaluator, args);
        for _ in 0..6 {
            expanded = proper_list(expanded).unwrap().pop().unwrap();
        }
        assert!(identical(&expanded, &operand));
    }

    #[test]
    fn compiled_ordinary_macro_returns_fresh_expansions_and_shared_operands() {
        if MACRO_NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let descriptor = evaluator.globals["and"].clone();
        let transformer = ordinary_macro_transformer(&descriptor).unwrap();
        assert_eq!(transformer.aot.get().unwrap().arity, (0, 12));
        let scope = crate::eval::Scope::default();
        let payload = Reader::new("'a").read_one().unwrap();
        let call = |evaluator: &mut Evaluator, arguments| evaluator.call(
            Value::Closure(transformer.clone()), arguments, &scope, 0,
        ).unwrap();

        assert!(identical(&call(&mut evaluator, vec![payload.clone()]), &payload));
        let args = vec![payload.clone(), symbol("two"), symbol("three")];
        let first = call(&mut evaluator, args.clone());
        let second = call(&mut evaluator, args);
        assert!(!identical(&first, &second));
        let left = proper_list(first).unwrap();
        let right = proper_list(second).unwrap();
        assert!(identical(&left[1], &payload) && identical(&right[1], &payload));
        assert!(!identical(&left[2], &right[2]));
        let left_rest = cdr(&left[2]).unwrap();
        let right_rest = cdr(&right[2]).unwrap();
        assert!(!identical(&left_rest, &right_rest));
        Primitive::Xar.call(&mut evaluator, &[left_rest, symbol("mutated")]).unwrap();
        crate::assert_value(&right[2], "(and two three)");

        let extended: Vec<_> = std::iter::once(payload.clone())
            .chain(std::iter::repeat_n(symbol("extra"), 12)).collect();
        let expanded = proper_list(call(&mut evaluator, extended)).unwrap();
        assert!(identical(&expanded[1], &payload));

        let conditional = cdr(&transformer.body).unwrap();
        let result_branch = cdr(&conditional).unwrap();
        let replacement = Reader::new("'empty").read_one().unwrap();
        Primitive::Xar.call(&mut evaluator, &[result_branch, replacement]).unwrap();
        assert!(identical(&call(&mut evaluator, vec![]), &symbol("empty")));
    }

    #[test]
    fn compiled_ordinary_macro_obeys_caller_scope_and_operand_capture() {
        if MACRO_NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let custom_consumer = parse("((rbel-closure (if) (and 'left 'right))
                                        (rbel-closure (left right) (join left right)))");
        crate::assert_value(&evaluator.runtime_form(custom_consumer).unwrap(), "(left . right)");

        let operands = list([parse("(xar tally (join 'old (car tally)))"), parse("'result")]);
        let tally = list([Value::Nil]);
        let mut scope = crate::eval::Scope::default();
        scope.insert("arguments".into(), operands.clone());
        scope.insert("phase".into(), list([symbol("t")]));
        scope.insert("selected".into(), evaluator.globals["and"].clone());
        scope.insert("tally".into(), tally.clone());
        let choose = evaluator.eval(parse(
            "(rbel-closure nil
                (let change (if (car phase)
                    (let changed (xar arguments '(xar tally (join 'new (car tally))))
                      (xar phase nil)))
                  selected))",
        ), &scope, 0).unwrap();
        let syntax = Value::pair(list([choose]), operands);
        let Value::Pair(root) = &syntax else { unreachable!() };
        for expected in ["((old))", "((new old))"] {
            crate::assert_value(&evaluator.eval(syntax.clone(), &scope, 0).unwrap(), "result");
            crate::assert_value(&tally, expected);
            assert!(root.host_expansion.borrow().is_none());
        }
        assert!(matches!(
            evaluator.eval(parse("(and nil (xar tally 'unexpected))"), &scope, 0).unwrap(),
            Value::Nil
        ));
        crate::assert_value(&tally, "((new old))");
    }

    #[test]
    fn compiled_ordinary_or_tail_calls_live_builder_for_each_fresh_expansion() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let transformer = ordinary_macro_transformer(&evaluator.globals["or"]).unwrap();
        let compiled = !MACRO_NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none();
        assert_eq!(transformer.aot.get().map(|plan| plan.arity), compiled.then_some((0, 12)));
        let scope = crate::eval::Scope::default();
        let first = Reader::new("'first").read_one().unwrap();
        let second = Reader::new("'second").read_one().unwrap();
        let call = |evaluator: &mut Evaluator, args| evaluator.call(
            Value::Closure(transformer.clone()), args, &scope, 0,
        ).unwrap();
        assert!(matches!(call(&mut evaluator, vec![]), Value::Nil));
        assert!(identical(&call(&mut evaluator, vec![first.clone()]), &first));
        let args = vec![first.clone(), second.clone(), symbol("third")];
        if let Some(plan) = transformer.aot.get() {
            assert!(matches!((plan.code)(&mut evaluator, &[]).unwrap(), Some(Step::Done(Value::Nil))));
            let single = (plan.code)(&mut evaluator, std::slice::from_ref(&first)).unwrap();
            assert!(matches!(single, Some(Step::Done(value)) if identical(&value, &first)));
            let Some(Step::Call(builder, inputs)) = (plan.code)(&mut evaluator, &args).unwrap() else {
                panic!("expected a tail call into the template builder");
            };
            assert!(identical(&builder, &evaluator.globals["bootstrap-or-form"]));
            assert!(identical(&inputs[0], &first));
            crate::assert_value(&inputs[1], "(or (quote second) third)");
            let Some(Step::Call(_, next)) = (plan.code)(&mut evaluator, &args).unwrap() else {
                panic!("expected a second tail call");
            };
            assert!(!identical(&inputs[1], &next[1]));
            assert!(!identical(&cdr(&inputs[1]).unwrap(), &cdr(&next[1]).unwrap()));
        }
        let a = call(&mut evaluator, args.clone());
        let b = call(&mut evaluator, args);
        assert!(!identical(&a, &b));
        crate::assert_value(&a, "((fn (value next) (if value value (next))) (quote first) (fn nil (or (quote second) third)))");
        let a = proper_list(a).unwrap();
        let b = proper_list(b).unwrap();
        assert!(identical(&a[1], &first) && identical(&b[1], &first));
        assert!(!identical(&a[0], &b[0]) && !identical(&a[2], &b[2]));
        let a_rest = proper_list(a[2].clone()).unwrap().pop().unwrap();
        let b_rest = proper_list(b[2].clone()).unwrap().pop().unwrap();
        let a_args = cdr(&a_rest).unwrap();
        let b_args = cdr(&b_rest).unwrap();
        assert!(!identical(&a_args, &b_args) && identical(&car(&b_args).unwrap(), &second));
        Primitive::Xar.call(&mut evaluator, &[a_args, symbol("changed")]).unwrap();
        crate::assert_value(&b_rest, "(or (quote second) third)");

        let extended = std::iter::once(first.clone()).chain(std::iter::repeat_n(second.clone(), 12)).collect();
        assert!(identical(&proper_list(call(&mut evaluator, extended)).unwrap()[1], &first));
        let rebind = Reader::new(
            "(rbel-bind 'bootstrap-or-form (rbel-closure (head rest) (join head rest)))",
        ).read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        let rebound = call(&mut evaluator, vec![first.clone(), second]);
        crate::assert_value(&rebound, "((quote first) or (quote second))");
        assert!(identical(&car(&rebound).unwrap(), &first));
    }

    #[test]
    fn compiled_ordinary_or_preserves_source_mutation_and_caller_effects() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let override_if = parse(
            "((rbel-closure (if) (or nil 'fallback))
              (rbel-closure (test yes no) 'from-lexical-if))",
        );
        crate::assert_value(&evaluator.runtime_form(override_if).unwrap(), "from-lexical-if");
        let args = list([parse("(xar tally (join 'first (car tally)))"), parse("(xar tally (join 'later (car tally)))")]);
        let tally = list([Value::Nil]);
        let mut scope = crate::eval::Scope::default();
        scope.insert("arguments".into(), args.clone());
        scope.insert("tally".into(), tally.clone());
        scope.insert("selected".into(), evaluator.globals["or"].clone());
        let choose = evaluator.eval(parse(
            "(rbel-closure nil
                (let change
                  (xar arguments '(rbel-branch (xar tally (join 'false (car tally))) nil nil))
                  selected))",
        ), &scope, 0).unwrap();
        // The current invocation already captured its operand list when the operator rewrites it.
        // The next invocation sees the new operand.
        let syntax = Value::pair(list([choose]), args);
        crate::assert_value(&evaluator.eval(syntax.clone(), &scope, 0).unwrap(), "(first)");
        crate::assert_value(&tally, "((first))");
        let second_result = evaluator.eval(syntax, &scope, 0).unwrap();
        assert!(same_syntax(&second_result, &parse("(later false first)")),
            "value and tally: {}", evaluator.format_value(list([second_result, tally.clone()])).unwrap());
        crate::assert_value(&tally, "((later false first))");

        let transformer = ordinary_macro_transformer(&evaluator.globals["or"]).unwrap();
        let returned_value = cdr(&cdr(&transformer.body).unwrap()).unwrap();
        Primitive::Xar.call(&mut evaluator, &[returned_value, parse("'new-empty-value")]).unwrap();
        let expanded = evaluator.call(Value::Closure(transformer), vec![], &scope, 0).unwrap();
        crate::assert_value(&expanded, "new-empty-value");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn compiled_ordinary_or_requires_tracked_macro_dependencies() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let e = evaluator();
        assert!(canonical_private_if_and_quote(&e));
        let Some(Value::Closure(quote)) = super::super::super::library::Library::private_static_macro_target(
            &e.globals, "quote", "bootstrap-expand-quote",
        ) else { panic!("expected the bundled private quote"); };
        let registry = &e.globals["bootstrap-primitives"];
        for cell in [
            cdr(&e.globals["if"]).unwrap(),
            e.globals["quote"].clone(),
            quote.parameters.clone(),
            cdr(&quote.body).unwrap(),
            registry.clone(),
            car(registry).unwrap(),
        ] {
            let Value::Pair(pair) = cell else { panic!("expected a syntax or registry pair"); };
            assert!(pair.compiled_syntax.replace(false));
            assert!(!canonical_private_if_and_quote(&e));
            pair.compiled_syntax.set(true);
            assert!(canonical_private_if_and_quote(&e));
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn compiled_ordinary_or_uses_changed_private_quote_after_image_restore() {
        let parse = |source| Reader::new(source).read_one().unwrap();
        for change in ["descriptor", "registry", "capture"] {
            let mut seed = Evaluator::for_stdin_document().unwrap();
            let builder = seed.runtime_form(parse("(rbel-closure (first rest) rest)")).unwrap();
            let quote = match change {
                "descriptor" => seed.runtime_form(parse("(rbel-closure (x) (cdr (lit . changed)))")),
                "registry" => seed.runtime_form(parse(
                    "(rbel-closure (x) (cdr (lit . ((lit prim cdr) (lit . changed)))))",
                )),
                "capture" => seed.runtime_form(parse(
                    "((rbel-closure (captured)
                        (rbel-closure (value)
                          (join (lit prim cdr) (join (join (car (lit)) value) nil))))
                      nil)",
                )),
                _ => unreachable!(),
            }.unwrap();
            seed.globals.insert("bootstrap-or-form".into(), builder);
            if change == "descriptor" {
                seed.globals.insert("quote".into(), quote);
            } else {
                let registry = proper_list(seed.globals["bootstrap-primitives"].clone()).unwrap();
                let cell = registry.into_iter().find(|entry|
                    car(entry).is_ok_and(|name| identical(&name, &symbol("bootstrap-expand-quote")))).unwrap();
                Primitive::Xdr.call(&mut seed, &[cell, quote]).unwrap();
            }
            let image = seed.encode_startup(&Value::Nil).unwrap();
            let restore = || Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
            let mut reference = restore();
            let mut tested = restore();
            tested.seal_trusted_bundled_dependencies();
            if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                assert!(tested.trusted_bundled_dependencies_current());
            }
            let expand = |e: &mut Evaluator| {
                let transformer = ordinary_macro_transformer(&e.globals["or"]).unwrap();
                e.call(Value::Closure(transformer), vec![symbol("left"), symbol("right")],
                    &crate::eval::Scope::default(), 0).unwrap()
            };
            // The registry closure is the transformer of a static macro. In
            // that case its result is evaluated as syntax before returning.
            let expected = expand(&mut reference);
            let expected_source = if change == "capture" { "(or right)" } else { "(changed right)" };
            crate::assert_value(&expected, expected_source);
            let actual = expand(&mut tested);
            let Value::Symbol(head) = car(&actual).unwrap() else { panic!("unexpected expansion: {change}"); };
            assert!(same_syntax(&actual, &expected),
                "changed {change}: expected {expected_source}, got expansion headed by {head}");
            assert!(ordinary_macro_transformer(&tested.globals["or"]).unwrap().aot.get().is_none());
        }
    }

    #[test]
    fn compiled_ordinary_or_retains_raw_operands_for_a_rebound_macro_builder() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let transformer = ordinary_macro_transformer(&evaluator.globals["or"]).unwrap();
        evaluator.runtime_form(parse(
            "(rbel-bind 'bootstrap-or-form (list 'lit 'mac (rbel-closure (head rest) (list 'quote head))))",
        )).unwrap();
        let result = evaluator.call(
            Value::Closure(transformer), vec![symbol("first"), symbol("second")],
            &crate::eval::Scope::default(), 0,
        ).unwrap();
        crate::assert_value(&result, "(car args)");
    }

    #[test]
    fn compiled_ordinary_or_builds_the_suffix_thunk_after_the_first_operand() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(
            "(or ((rbel-closure nil (rbel-branch (rbel-bind 'fn nil) 'truthy 'truthy))) 'untaken)",
        ).read_one().unwrap();
        let error = evaluator.runtime_form(form).err().expect("suffix operator should fail");
        assert!(error.contains("expected a callable value"), "{error}");
    }

    #[test]
    fn compiled_ordinary_or_keeps_unsealed_and_near_depth_limit_calls_interpreted() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let scope = crate::eval::Scope::default();
        let args = vec![symbol("first"), symbol("second")];
        let transformer = ordinary_macro_transformer(&evaluator.globals["or"]).unwrap();
        let expected = evaluator.call(Value::Closure(transformer.clone()), args.clone(), &scope, 0).unwrap();
        let deep = evaluator.call(Value::Closure(transformer), args.clone(), &scope, 1900).unwrap();
        assert!(same_syntax(&deep, &expected));

        let image = evaluator.encode_startup(&Value::Nil).unwrap();
        let (mut restored, _) = Evaluator::decode_startup(crate::source::Document::stdin().unwrap(), &image).unwrap();
        restored.activate_bundled_compiler(false);
        assert!(!restored.trusted_bundled_dependencies_current());
        let transformer = ordinary_macro_transformer(&restored.globals["or"]).unwrap();
        if let Some(plan) = transformer.aot.get() {
            assert!((plan.code)(&mut restored, &args).unwrap().is_none());
        }
        let value = restored.call(Value::Closure(transformer), args, &scope, 0).unwrap();
        assert!(same_syntax(&value, &expected));
    }

    #[test]
    fn compiled_fresh_rest_preserves_element_identity_and_fresh_spines() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(constructor) = evaluator.globals["list"].clone() else { panic!() };
        let compiled = !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none();
        assert_eq!(constructor.aot.get().map(|plan| plan.arity), compiled.then_some((0, 12)));

        let parse = |source| Reader::new(source).read_one().unwrap();
        let input = parse("((a b) (c d) (e f))");
        let args = proper_list(input.clone()).unwrap();
        let result = evaluator.runtime_call("list", args.clone()).unwrap();
        let repeated = evaluator.runtime_call("list", args.clone()).unwrap();
        for result in [&result, &repeated] {
            assert!(!identical(result, &input));
            let fields = proper_list(result.clone()).unwrap();
            assert_eq!(fields.len(), args.len());
            for (actual, expected) in fields.iter().zip(&args) {
                assert!(identical(actual, expected));
            }
        }
        assert!(!identical(&result, &repeated));
        assert!(!identical(&cdr(&result).unwrap(), &cdr(&repeated).unwrap()));
        Primitive::Xar.call(&mut evaluator, &[result, symbol("changed")]).unwrap();
        crate::assert_value(&repeated, "((a b) (c d) (e f))");
        crate::assert_value(&input, "((a b) (c d) (e f))");

        let dependencies = evaluator.compiler_dependencies();
        Primitive::Xar.call(&mut evaluator, &[args[0].clone(), symbol("shared")]).unwrap();
        crate::assert_value(&repeated, "((shared b) (c d) (e f))");
        crate::assert_value(&input, "((shared b) (c d) (e f))");
        assert_eq!(evaluator.compiler_dependencies(), dependencies);

        let apply = parse("(apply list '(first second third))");
        crate::assert_value(&evaluator.runtime_form(apply).unwrap(), "(first second third)");
        let extended = std::iter::repeat_n(symbol("extra"), 13).collect();
        assert_eq!(proper_list(evaluator.runtime_call("list", extended).unwrap()).unwrap().len(), 13);
        assert!(matches!(evaluator.runtime_call("list", Vec::new()).unwrap(), Value::Nil));
    }

    #[test]
    fn compiled_fresh_rest_respects_append_changes_and_lexical_capture() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let constructor = evaluator.globals["list"].clone();
        let original = evaluator.runtime_call("list", vec![symbol("one"), symbol("two")]).unwrap();
        crate::assert_value(&original, "(one two)");
        evaluator.runtime_form(parse(
            "(rbel-bind 'append (rbel-closure (rest tail) (join 'global rest)))",
        )).unwrap();
        let result = evaluator.call(constructor, vec![symbol("one"), symbol("two")],
            &crate::eval::Scope::default(), 0).unwrap();
        crate::assert_value(&result, "(global one two)");

        let custom = parse(
            "((rbel-closure (append) ((rbel-closure args (append args nil)) 'one 'two))
              (rbel-closure (rest tail) (join 'captured rest)))",
        );
        crate::assert_value(&evaluator.runtime_form(custom).unwrap(), "(captured one two)");
    }

    #[test]
    fn compiled_fresh_rest_respects_constructor_source_edits() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(constructor) = evaluator.globals["list"].clone() else { panic!() };
        let parse = |source| Reader::new(source).read_one().unwrap();
        let before = evaluator.runtime_call("list", vec![symbol("one"), symbol("two")]).unwrap();
        crate::assert_value(&before, "(one two)");
        let shape = cdr(&cdr(&constructor.body).unwrap()).unwrap();
        Primitive::Xar.call(&mut evaluator, &[shape, parse("(quote (edited))")]).unwrap();
        let after = evaluator.runtime_call("list", vec![symbol("one"), symbol("two")]).unwrap();
        crate::assert_value(&after, "(one two edited)");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn compiled_fresh_rest_declines_an_alternate_image_append() {
        let mut seed = Evaluator::for_stdin_document().unwrap();
        let closure = Reader::new("(rbel-closure args (cdr (lit . alternate)))").read_one().unwrap();
        let append = seed.runtime_form(closure).unwrap();
        seed.globals.insert("append".into(), append);
        let encoded = seed.encode_startup(&Value::Nil).unwrap();
        let mut restored = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &encoded).unwrap();
        restored.seal_trusted_bundled_dependencies();
        let Value::Closure(constructor) = &restored.globals["list"] else { panic!() };
        assert!(constructor.aot.get().is_none());
        let result = restored.runtime_call("list", vec![symbol("one"), symbol("two")]).unwrap();
        crate::assert_value(&result, "alternate");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn compiled_fresh_rest_declines_unprotected_source_spines() {
        // An alternate image may share a private source cell with the mutable
        // public dictionary, which protect_dependencies deliberately skips.
        fn copy_source(value: &Value) -> Value {
            if let Value::Pair(pair) = value {
                let parts = pair.borrow();
                Value::pair(copy_source(&parts.0), copy_source(&parts.1))
            } else {
                value.clone()
            }
        }

        let parse = |text| Reader::new(text).read_one().unwrap();
        for (name, path, edit, expected) in [
            ("list", "", "join", Some("((one two))")),
            ("list", "d", "nil", Some("nil")),
            ("list", "dd", "'tail", Some("(one two . tail)")),
            // The shared ((cdr args)) is a proper one-entry association list.
            ("append", "dad", "unbound-edited-append", None),
        ] {
            let mut seed = Evaluator::for_stdin_document().unwrap();
            let Value::Closure(original) = &seed.globals[name] else { panic!() };
            let body = copy_source(&original.body);
            let closure = seed.runtime_form(list([
                symbol("rbel-closure"), original.parameters.clone(), body.clone(),
            ])).unwrap();
            let shared = literal_at(body, path).unwrap();
            seed.globals.insert(name.into(), closure);
            seed.globals.insert("globe".into(), shared);
            let bytes = seed.encode_startup(&Value::Nil).unwrap();
            let mut e = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &bytes).unwrap();
            e.seal_trusted_bundled_dependencies();

            let Value::Closure(live) = &e.globals[name] else { panic!() };
            let cell = literal_at(live.body.clone(), path).unwrap();
            assert!(identical(&cell, &e.globals["globe"]));
            let Value::Pair(pair) = &cell else { panic!() };
            assert!(!pair.compiled_syntax.get());
            assert!(live.aot.get().is_none(), "unprotected {name} cell {path}");
            let Value::Closure(constructor) = &e.globals["list"] else { panic!() };
            assert!(constructor.aot.get().is_none());
            let before = e.runtime_call("list", vec![symbol("one"), symbol("two")]).unwrap();
            crate::assert_value(&before, "(one two)");
            let dependencies = e.compiler_dependencies();
            Primitive::Xar.call(&mut e, &[cell, parse(edit)]).unwrap();
            assert_eq!(e.compiler_dependencies(), dependencies);
            let after = e.runtime_call("list", vec![symbol("one"), symbol("two")]);
            if let Some(expected) = expected {
                crate::assert_value(&after.unwrap(), expected);
            } else {
                assert!(matches!(after, Err(err) if err == "unbound symbol: unbound-edited-append"));
            }
        }
    }

    #[test]
    fn compiled_proper_uses_the_live_pair_predicate() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(proper) = &evaluator.globals["proper"] else { unreachable!() };
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(proper.aot.get().is_some());
        }
        let list = Reader::new("(a b)").read_one().unwrap();
        assert!(identical(&evaluator.runtime_call("proper", vec![list.clone()]).unwrap(), &symbol("t")));

        let rebind = Reader::new("(rbel-bind 'pair (rbel-closure (x) nil))").read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        assert!(matches!(evaluator.runtime_call("proper", vec![list]).unwrap(), Value::Nil));
    }

    #[test]
    fn compiled_literal_returns_fresh_membership_results_and_checks_dependencies() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(literal) = &evaluator.globals["literal"] else { unreachable!() };
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(literal.aot.get().is_some());
        }
        let classify = |evaluator: &mut Evaluator, form: Value| {
            evaluator.runtime_call("literal", vec![form]).unwrap()
        };
        let first = classify(&mut evaluator, symbol("t"));
        let next = classify(&mut evaluator, symbol("t"));
        crate::assert_value(&first, "(t nil o apply)");
        assert!(!identical(&first, &next));
        crate::assert_value(&classify(&mut evaluator, Value::Character('a')), "(char stream subprocess deadline)");
        crate::assert_value(&classify(&mut evaluator, text_value("abc")), "t");
        let ordinary = Reader::new("(a b)").read_one().unwrap();
        assert!(matches!(classify(&mut evaluator, ordinary), Value::Nil));

        let rebind = Reader::new("(rbel-bind 'mem (rbel-closure arguments nil))").read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        assert!(matches!(classify(&mut evaluator, symbol("t")), Value::Nil));
    }

    #[test]
    fn compiled_lookup_preserves_entries_and_falls_back_for_tree_keys() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(get) = &evaluator.globals["get"] else { unreachable!() };
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(get.aot.get().is_some());
        }
        let lookup = |evaluator: &mut Evaluator, args| evaluator.runtime_call("get", args);
        let entries = Reader::new("((a . first) (a . second) ((x) . tree))").read_one().unwrap();
        let first = car(&entries).unwrap();
        let actual = lookup(&mut evaluator, vec![symbol("a"), entries.clone()]).unwrap();
        assert!(identical(&first, &actual));
        let actual = lookup(&mut evaluator, vec![symbol("a"), entries.clone(), Value::Primitive(Primitive::Id)]).unwrap();
        assert!(identical(&first, &actual));
        assert!(matches!(lookup(&mut evaluator, vec![symbol("missing"), entries.clone()]).unwrap(), Value::Nil));

        let tree_key = Reader::new("(x)").read_one().unwrap();
        let tree_entry = car(&cdr(&cdr(&entries).unwrap()).unwrap()).unwrap();
        let actual = lookup(&mut evaluator, vec![tree_key, entries.clone()]).unwrap();
        assert!(identical(&tree_entry, &actual));

        let compare = Reader::new("(rbel-closure (left right) (id left (quote a)))").read_one().unwrap();
        let compare = evaluator.runtime_form(compare).unwrap();
        let actual = lookup(&mut evaluator, vec![symbol("other"), entries, compare]).unwrap();
        assert!(identical(&first, &actual));

        let malformed = Reader::new("((a . first) . malformed)").read_one().unwrap();
        assert_eq!(lookup(&mut evaluator, vec![symbol("missing"), malformed]).err().as_deref(), Some("expected a pair"));
    }

    #[test]
    fn compiled_tail_regions_keep_results_and_observe_live_dispatch() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            for name in ["ev", "mev"] {
                let Value::Closure(closure) = &evaluator.globals[name] else { unreachable!() };
                assert!(closure.aot.get().is_some(), "missing compiled plan for {name}");
            }
        }

        let form = Reader::new("((fn (x) (if x x 'fallback)) 'kept)").read_one().unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "kept");
        let rebind = Reader::new(
            "(rbel-bind 'vref (rbel-closure (v a s r m) (quote replaced)))",
        ).read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(symbol("test-variable")).unwrap(), "replaced");
    }

    #[test]
    fn public_name_index_preserves_cell_identity_and_observes_mutation() {
        let mut evaluator = Evaluator::bootstrap_core(super::super::Document::stdin().unwrap()).unwrap();
        let first = Value::pair(symbol("first"), symbol("one"));
        let second = Value::pair(symbol("first"), symbol("two"));
        let globe = list([first.clone(), second.clone()]);
        evaluator.globals.insert("globe".into(), globe.clone());
        assert!(identical(&evaluator.public_cell(&symbol("first"), &globe).unwrap(), &first));
        assert!(matches!(evaluator.public_cell(&symbol("second"), &globe), Some(Value::Nil)));
        Primitive::Xar.call(&mut evaluator, &[first.clone(), symbol("second")]).unwrap();
        assert!(identical(&evaluator.public_cell(&symbol("first"), &globe).unwrap(), &second));
        assert!(identical(&evaluator.public_cell(&symbol("second"), &globe).unwrap(), &first));
        Primitive::Xdr.call(&mut evaluator, &[globe.clone(), symbol("dotted")]).unwrap();
        assert!(evaluator.public_cell(&symbol("second"), &globe).is_none());
    }

    #[test]
    fn compiled_binding_scan_preserves_marker_identity_and_falls_back() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(binding) = &evaluator.globals["binding"] else { unreachable!() };
        let plan = binding.aot.get();
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(plan.is_some());
        }

        let frame = |marker, cell| list([list([marker, symbol("bind"), cell]), Value::Nil]);
        let marker = evaluator.globals["smark"].clone();
        let fake = Value::pair(Value::Nil, Value::Nil);
        assert!(!identical(&marker, &fake));
        let inner = Value::pair(symbol("name"), Value::Nil);
        let decoy = Value::pair(symbol("name"), symbol("decoy"));
        let stack = list([frame(fake.clone(), decoy.clone()), frame(marker, inner.clone())]);
        if let Some(plan) = plan {
            let found = (plan.code)(&mut evaluator, &[symbol("name"), stack.clone()]).unwrap();
            assert!(matches!(found, Some(Step::Done(cell)) if identical(&cell, &inner)));
            let no_marker = list([frame(fake, decoy)]);
            assert!(matches!((plan.code)(&mut evaluator, &[symbol("name"), no_marker]).unwrap(),
                Some(Step::Done(Value::Nil))));
            let long_stack = list(std::iter::repeat_n(list([symbol("ordinary"), Value::Nil]), 513));
            assert!((plan.code)(&mut evaluator, &[symbol("name"), long_stack]).unwrap().is_none());
        }
        let actual = evaluator.runtime_call("binding", vec![symbol("name"), stack]).unwrap();
        assert!(identical(&actual, &inner));
    }

    #[test]
    fn compiled_append_copies_prefixes_and_preserves_the_final_tail() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(append) = &evaluator.globals["append"] else { unreachable!() };
        let plan = append.aot.get();
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(plan.is_some());
        }

        let head = list([symbol("head")]);
        let prefix = list([head.clone(), symbol("next")]);
        let tail = Value::pair(symbol("end"), symbol("dotted"));
        let actual = evaluator.runtime_call("append", vec![prefix.clone(), tail.clone()]).unwrap();
        assert!(!identical(&actual, &prefix));
        assert!(identical(&car(&actual).unwrap(), &head));
        assert!(identical(&cdr(&cdr(&actual).unwrap()).unwrap(), &tail));
        assert!(identical(&evaluator.runtime_call("append", vec![tail.clone()]).unwrap(), &tail));
        assert!(matches!(evaluator.runtime_call("append", vec![]).unwrap(), Value::Nil));
        let invalid = evaluator.runtime_call("append", vec![symbol("invalid"), tail]);
        assert_eq!(invalid.err().as_deref(), Some("expected a pair"));

        let long = list(std::iter::repeat_n(symbol("item"), 13));
        if let Some(plan) = plan {
            assert!((plan.code)(&mut evaluator, &[long.clone(), Value::Nil]).unwrap().is_some());
        }
        let actual = evaluator.runtime_call("append", vec![long, Value::Nil]).unwrap();
        assert_eq!(proper_list(actual).unwrap().len(), 13);

        let rebind = Reader::new("(rbel-bind 'cons (rbel-closure args (quote replaced)))").read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        let actual = evaluator.runtime_call("append", vec![prefix, Value::Nil]).unwrap();
        crate::assert_value(&actual, "replaced");
    }

    #[test]
    fn compiled_append_scan_boundaries_count_prefix_cells_and_transitions() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(append) = &evaluator.globals["append"] else { unreachable!() };
        let Some(plan) = append.aot.get() else { return };
        assert_eq!(plan.arity, (0, 13));
        let prefix = |length| list(std::iter::repeat_n(symbol("item"), length));
        for length in [12, 13, 31, 511, 512] {
            let result = (plan.code)(&mut evaluator, &[prefix(length), symbol("tail")]).unwrap();
            let Some(Step::Done(mut result)) = result else { panic!("declined {length}") };
            for _ in 0..length { result = cdr(&result).unwrap(); }
            crate::assert_value(&result, "tail");
        }
        assert!((plan.code)(&mut evaluator, &[prefix(513), Value::Nil]).unwrap().is_none());
        // Moving to another prefix spends one scan step, including an empty first prefix.
        assert!((plan.code)(&mut evaluator, &[prefix(256), prefix(255), Value::Nil]).unwrap().is_some());
        assert!((plan.code)(&mut evaluator, &[prefix(256), prefix(256), Value::Nil]).unwrap().is_none());
        assert!((plan.code)(&mut evaluator, &[Value::Nil, prefix(511), Value::Nil]).unwrap().is_some());
        assert!((plan.code)(&mut evaluator, &[Value::Nil, prefix(512), Value::Nil]).unwrap().is_none());
        let mut arguments: Vec<_> = (0..12).map(|_| prefix(1)).collect();
        arguments.push(symbol("tail"));
        assert!((plan.code)(&mut evaluator, &arguments).unwrap().is_some());
        // Normal dispatch still uses the original body above the plan's 13-argument ceiling.
        arguments.insert(0, prefix(1));
        let mut actual = evaluator.runtime_call("append", arguments).unwrap();
        for _ in 0..13 { actual = cdr(&actual).unwrap(); }
        crate::assert_value(&actual, "tail");
    }

    #[test]
    fn compiled_append_large_prefixes_are_fresh_and_keep_opaque_tails() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(append) = &evaluator.globals["append"] else { unreachable!() };
        let Some(plan) = append.aot.get() else { return };
        let element = list([symbol("shared")]);
        let prefix = list(std::iter::repeat_n(element.clone(), 512));
        let tail = Value::pair(symbol("end"), symbol("dotted"));
        let invoke = |evaluator: &mut Evaluator| {
            let result = (plan.code)(evaluator, &[prefix.clone(), tail.clone()]).unwrap();
            let Some(Step::Done(value)) = result else { panic!("512 must be admitted") };
            value
        };
        let mut first = invoke(&mut evaluator);
        let mut second = invoke(&mut evaluator);
        let mut original = prefix.clone();
        for _ in 0..512 {
            assert!(!identical(&first, &original));
            assert!(!identical(&second, &original));
            assert!(!identical(&first, &second));
            assert!(identical(&car(&first).unwrap(), &element));
            assert!(identical(&car(&second).unwrap(), &element));
            first = cdr(&first).unwrap();
            second = cdr(&second).unwrap();
            original = cdr(&original).unwrap();
        }
        assert!(matches!(original, Value::Nil));
        assert!(identical(&first, &tail));
        assert!(identical(&second, &tail));
        // A cycle in the final tail is opaque; a cycle in a copied prefix declines.
        let cycle = Value::pair(symbol("cycle"), Value::Nil);
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        let result = (plan.code)(&mut evaluator, &[list([symbol("item")]), cycle.clone()]).unwrap();
        let Some(Step::Done(value)) = result else { panic!("tail need not be proper") };
        assert!(identical(&cdr(&value).unwrap(), &cycle));
        assert!((plan.code)(&mut evaluator, &[cycle.clone(), tail.clone()]).unwrap().is_none());
        assert!(identical(&cell.borrow().1, &cycle));
        cell.borrow_mut().1 = Value::Nil;
        let dotted = Value::pair(symbol("head"), symbol("invalid"));
        assert!((plan.code)(&mut evaluator, &[dotted.clone(), tail.clone()]).unwrap().is_none());
        assert_eq!(evaluator.runtime_call("append", vec![dotted, tail]).err().as_deref(), Some("expected a pair"));
        // A legitimate over-budget call still completes through the unchanged fallback.
        let long = list(std::iter::repeat_n(symbol("item"), 513));
        assert_eq!(proper_list(evaluator.runtime_call("append", vec![long, Value::Nil]).unwrap()).unwrap().len(), 513);
    }

    #[test]
    fn public_planner_declines_capability_calls() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for source in [
            r#"(rbel/capability "test" 41)"#,
            r#"(+ 1 (rbel/capability "test" 41))"#,
            r#"(let f rbel/capability (f "test" 41))"#,
            r#"(apply rbel/capability (list "test" 41))"#,
            r#"(map (fn (x) (rbel/capability "test" x)) '(1 2))"#,
        ] {
            let form = Reader::new(source).read_one().unwrap();
            assert!(make_public_plan(&mut evaluator, form).is_none(), "{source}");
        }
    }

    #[test]
    fn public_apply_or_preserves_values_and_observes_the_live_macro() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let read = |source| Reader::new(source).read_one().unwrap();
        for (source, expected) in [
            ("(apply or '())", "nil"),
            ("(apply or '(nil nil))", "nil"),
            ("(apply or '(nil ready later))", "ready"),
        ] {
            let form = read(source);
            if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                assert!(make_public_plan(&mut evaluator, form.clone()).is_some());
            }
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }

        let payload = read("(shared . tail)");
        let values = list([Value::Nil, payload.clone()]);
        let quoted = list([symbol("quote"), values.clone()]);
        let form = list([symbol("apply"), symbol("or"), quoted]);
        assert!(identical(&evaluator.evaluate_bel(form.clone()).unwrap(), &payload));
        Primitive::Xar.call(&mut evaluator, &[values, symbol("first")]).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form.clone()).unwrap(), "first");

        let effect = read("(apply or (do (set applied 'ran) '(nil ready)))");
        assert!(make_public_plan(&mut evaluator, effect.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(effect).unwrap(), "ready");
        crate::assert_value(&evaluator.evaluate_bel(symbol("applied")).unwrap(), "ran");

        evaluator.evaluate_bel(read("(mac or args '(quote replacement))")).unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "replacement");
    }

    #[test]
    fn public_local_assignment_compiles_only_the_fresh_spine() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let read = |source| Reader::new(source).read_one().unwrap();
        for (source, expected) in [
            ("(let x (list 'a 'b 'c) (set (cadr x) 'z) x)", "(a z c)"),
            ("(let x (list 'a 'b 'c) (set (car (cdr x)) (car x)) x)", "(a a c)"),
            ("(let x (list 'a 'b) (set (cdr x) '(z)) x)", "(a z)"),
        ] {
            let form = read(source);
            if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                assert!(make_public_plan(&mut evaluator, form.clone()).is_some(), "{source}");
            }
            let first = evaluator.evaluate_bel(form.clone()).unwrap();
            let second = evaluator.evaluate_bel(form).unwrap();
            crate::assert_value(&first, expected);
            crate::assert_value(&second, expected);
            assert!(!identical(&first, &second));
        }

        let aliased = read("(let x (list '(a b) 'c) (set (car (car x)) 'z) x)");
        assert!(make_public_plan(&mut evaluator, aliased.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(aliased).unwrap(), "((z b) c)");

        let shadowed = read("(let cadr (fn (xs) (car xs)) (let x (list 'a 'b) (set (cadr x) 'z) x))");
        assert!(make_public_plan(&mut evaluator, shadowed.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(shadowed).unwrap(), "(z b)");
    }

    #[test]
    fn compiled_find_preserves_items_and_leaves_effectful_callbacks_live() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let read = |source| Reader::new(source).read_one().unwrap();
        let predicate = read(r"(fn (item) (= (car item) \a))");
        let found = read(r#""apple""#);
        let items = list([read("\"pear\""), found.clone(), symbol("unvisited")]);
        let form = list([symbol("find"), predicate, list([symbol("quote"), items])]);
        if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(make_public_plan(&mut evaluator, form.clone()).is_some());
        }
        assert!(identical(&evaluator.evaluate_bel(form).unwrap(), &found));

        let captured = read("(let key 'second (find (fn (x) (id key x)) '(first second)))");
        crate::assert_value(&evaluator.evaluate_bel(captured).unwrap(), "second");

        let effect = read("(find (fn (item) (set find-seen item) item) '(nil ready skipped))");
        assert!(make_public_plan(&mut evaluator, effect.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(effect).unwrap(), "ready");
        crate::assert_value(&evaluator.evaluate_bel(symbol("find-seen")).unwrap(), "ready");

        let comparison = read(r#"(find (fn (item) (= (car item) \a)) '("pear" "apple"))"#);
        evaluator.evaluate_bel(read("(def = (left right) t)")).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(comparison).unwrap(), r#""pear""#);
    }

    #[test]
    fn compiled_let_patterns_preserve_the_dotted_tail_and_reference_errors() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let read = |source| Reader::new(source).read_one().unwrap();
        let tail = read("(remaining fields)");
        let value = Value::pair(read("(local port)"), tail.clone());
        let pattern = read("((host port) . tags)");
        let form = list([symbol("let"), pattern,
            list([symbol("quote"), value]), symbol("tags")]);
        if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(make_public_plan(&mut evaluator, form.clone()).is_some());
        }
        let reference = evaluator.globals["bootstrap-evaluator"].clone();
        let scope = crate::eval::Scope::default();
        let interpreted = evaluator.call(reference.clone(), vec![form.clone()], &scope, 0).unwrap();
        assert!(identical(&interpreted, &tail));
        assert!(identical(&evaluator.evaluate_bel(form).unwrap(), &tail));

        let optional = read("(let (a (o b 'default)) '(first) (list a b))");
        assert!(make_public_plan(&mut evaluator, optional.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(optional).unwrap(), "(first default)");

        let shadowed = read("(let car 'value (let (x) '(first) (list car x)))");
        assert!(make_public_plan(&mut evaluator, shadowed.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(shadowed).unwrap(), "(value first)");

        let malformed = read("(let (a b) '(first) (list a b))");
        let Err(reference_error) = evaluator.call(reference, vec![malformed.clone()], &scope, 0) else {
            panic!("reference should reject the incomplete pattern");
        };
        let Err(error) = evaluator.evaluate_bel(malformed) else { panic!("expected underargs") };
        assert!(reference_error.contains("underargs"), "{reference_error}");
        assert_eq!(error, format!("Bel evaluator: {reference_error}"));
    }

    #[test]
    fn compiled_map_stops_at_the_shortest_input_and_keeps_effects_live() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let read = |source| Reader::new(source).read_one().unwrap();
        for (source, expected) in [
            ("(map cons '(a b c) '(d e))", "((a . d) (b . e))"),
            ("(map (fn (a b c) (list a b c)) '(a b) '(c) '(d e))", "((a c d))"),
            ("(map (fn (x) x) '())", "nil"),
        ] {
            let form = read(source);
            if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                assert!(make_public_plan(&mut evaluator, form.clone()).is_some(), "{source}");
            }
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }

        let effect = read("(map (fn (item) (set map-seen item)) '(first last))");
        assert!(make_public_plan(&mut evaluator, effect.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(effect).unwrap(), "(first last)");
        crate::assert_value(&evaluator.evaluate_bel(symbol("map-seen")).unwrap(), "last");
    }

    #[test]
    fn public_plan_preserves_fresh_results_and_reads_rebound_functions() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let definition = Reader::new(
            "(def scan (xs tail) (if xs (scan (cdr xs) (join (car xs) tail)) tail))",
        ).read_one().unwrap();
        evaluator.evaluate_bel(definition).unwrap();
        let form = Reader::new("(scan '(a b) nil)").read_one().unwrap();
        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        let next = evaluator.evaluate_bel(form.clone()).unwrap();
        crate::assert_value(&first, "(b a)");
        crate::assert_value(&next, "(b a)");
        assert!(!identical(&first, &next));
        if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(matches!(&evaluator.public_plan, Some((source, Some(_), _)) if identical(source, &form)));
        }

        let replacement = Reader::new("(def scan (xs tail) (join 'replacement tail))").read_one().unwrap();
        evaluator.evaluate_bel(replacement).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "(replacement)");
    }

    #[test]
    fn public_plan_keeps_quoted_identity_and_observes_syntax_mutation() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new("(quote (first . tail))").read_one().unwrap();
        let payload = car(&cdr(&form).unwrap()).unwrap();
        let value = evaluator.evaluate_bel(form.clone()).unwrap();
        assert!(identical(&value, &payload));
        let replacement = list([symbol("replacement")]);
        Primitive::Xdr.call(&mut evaluator, &[form.clone(), list([replacement.clone()])]).unwrap();
        let value = evaluator.evaluate_bel(form).unwrap();
        assert!(identical(&value, &replacement));
    }

    #[test]
    fn public_plan_declines_non_tail_recursion_and_effects() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let definition = Reader::new(
            "(def collect (xs) (if xs (join (car xs) (collect (cdr xs))) nil))",
        ).read_one().unwrap();
        evaluator.evaluate_bel(definition).unwrap();
        let form = Reader::new("(collect '(a b))").read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "(a b)");

        let setup = Reader::new("(set seen nil)").read_one().unwrap();
        evaluator.evaluate_bel(setup).unwrap();
        let effect = Reader::new("(set seen (join 'once seen))").read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, effect.clone()).is_none());
        evaluator.evaluate_bel(effect).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(symbol("seen")).unwrap(), "(once)");
    }

    #[test]
    fn public_get_reuses_the_guarded_lookup_and_preserves_entry_identity() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let alias = Reader::new("(set lookup-key get)").read_one().unwrap();
        evaluator.evaluate_bel(alias).unwrap();
        let first = Value::pair(symbol("key"), Value::Nil);
        let entries = list([first.clone(), Value::pair(symbol("key"), symbol("second"))]);
        let quote = |value| list([symbol("quote"), value]);
        for comparator in [None, Some(symbol("id"))] {
            let form = list([
                symbol("lookup-key"), quote(symbol("key")), quote(entries.clone()),
            ].into_iter().chain(comparator));
            let actual = evaluator.evaluate_bel(form.clone()).unwrap();
            assert!(identical(&actual, &first));
            if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                let Some((source, Some(plan), _)) = &evaluator.public_plan else {
                    panic!("expected a compiled public get call");
                };
                assert!(identical(source, &form));
                assert!(identical(&car(plan).unwrap(), &evaluator.globals["get"]));
            }
        }
    }

    #[test]
    fn public_get_leaves_structural_equality_and_custom_comparators_live() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let run = |evaluator: &mut Evaluator, source| {
            evaluator.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap()
        };
        let tree = Reader::new("(get '(key) '(((key) . matched)))").read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, tree.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(tree).unwrap(), "((key) . matched)");

        run(&mut evaluator, "(set seen nil)");
        run(&mut evaluator, "(def compare (left right) (let recorded (set seen (join left seen)) (id left right)))");
        let custom = Reader::new(
            "(get 'second '((first . one) (second . two) (third . three)) compare)",
        ).read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, custom.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(custom).unwrap(), "(second . two)");
        crate::assert_value(&run(&mut evaluator, "seen"), "(second first)");
    }

    #[test]
    fn public_get_observes_rebinding_after_a_warm_call() {
        for (replacement, expected) in [
            ("(def find (predicate entries) 'overridden)", "overridden"),
            ("(def = (left right) t)", "(first . one)"),
            ("(mac let (name value body) '(quote replaced))", "replaced"),
        ] {
            let mut evaluator = Evaluator::for_stdin_document().unwrap();
            let form = Reader::new("(get 'second '((first . one) (second . two)))").read_one().unwrap();
            crate::assert_value(&evaluator.evaluate_bel(form.clone()).unwrap(), "(second . two)");
            let update = Reader::new(replacement).read_one().unwrap();
            evaluator.evaluate_bel(update).unwrap();
            assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }
    }

    #[test]
    fn public_nonlocal_exit_preserves_value_identity_and_cleanup() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let value = Value::pair(symbol("first"), symbol("tail"));
        let exit = list([symbol("throw"), list([symbol("quote"), value.clone()])]);
        let unreachable = Reader::new("(car 'unreachable)").read_one().unwrap();
        let form = list([symbol("catch"), exit, unreachable]);
        assert!(identical(&evaluator.evaluate_bel(form.clone()).unwrap(), &value));

        let protected = Reader::new(concat!(
            "(let unwound nil ",
            "  (list (catch (after (throw 'escaped) (set unwound t))) unwound))",
        )).read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, protected.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(protected).unwrap(), "(escaped t)");

        let change = Reader::new("(mac catch body '(quote replacement))").read_one().unwrap();
        evaluator.evaluate_bel(change).unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "replacement");
    }

    #[test]
    fn public_ccc_preserves_dynamic_nonlocal_transfer() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(concat!(
            "(ccc (fn (continuation) ",
            "  (dyn leave continuation (do (leave 'escaped) (car 'unreachable)))))",
        )).read_one().unwrap();
        if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(make_public_plan(&mut evaluator, form.clone()).is_some());
        }
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "escaped");
    }

    #[test]
    fn reader_keeps_plain_quote_source_site_and_unread_cursor() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let input = "'alpha (next)";
        let cursor = text_value(input);
        let site = Rc::new(crate::source::SourceSite { file: None, line: Some(17) });
        let Value::Pair(start) = &cursor else { unreachable!() };
        assert!(start.source.set(site.clone()).is_ok());
        let mut unread = cursor.clone();
        for _ in "'alpha".chars() {
            unread = cdr(&unread).unwrap();
        }

        let (status, result, rest) = crate::document_repl::reader_result(
            &mut evaluator, cursor, &crate::document_repl::reader_budget(),
        ).unwrap();
        assert_eq!(status, "ok");
        crate::assert_value(&result, "(quote alpha)");
        assert!(result.source_site().is_some_and(|actual| Rc::ptr_eq(actual, &site)));
        assert!(identical(&rest, &unread));
    }

    #[test]
    fn reverse_lookup_preserves_entry_identity_and_the_comparison_function() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for (source, expected) in [
            (r#"(let first (join 'first "01")
                    (id first (gets "01" (list first (join 'second "01")))))"#, "t"),
            (r#"(car (gets "01" '((first . "11") (second . "01")) (fn (key value) t)))"#, "first"),
            (r#"(let entry (join 'first "01")
                    (do (xdr entry "10") (id entry (gets "10" (list entry)))))"#, "t"),
            ("(car (gets '(a b) '((first a b))))", "first"),
            ("(car (gets nil '((first) (second))))", "first"),
            (r#"(gets "10" '((first . "01")))"#, "nil"),
        ] {
            let form = Reader::new(source).read_one().unwrap();
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }
    }

    #[test]
    fn location_frame_comparison_preserves_structural_markers_and_the_live_tail() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for source in [
            "(let tail '(place) (id (inwhere (list (list (join smark (join 'loc tail)) nil))) tail))",
            "(let tail '(place) (id (inwhere (list (list (join (join nil nil) (join 'loc tail)) nil))) tail))",
            "(no (inwhere (list (list (list smark 'bind 'place) nil))))",
            "(no (inwhere (list (list (list (join 'other nil) 'loc 'place) nil))))",
            "(no (inwhere nil))",
        ] {
            let form = Reader::new(source).read_one().unwrap();
            crate::assert_value(&evaluator.runtime_form(form).unwrap(), "t");
        }
    }

    #[test]
    fn public_reader_leaves_the_original_unread_queue_tail() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let prefix = "[cons _ 'b]";
        let text = text_value(&format!("{prefix} (next)"));
        let mut unread = text.clone();
        for _ in prefix.chars() {
            unread = cdr(&unread).unwrap();
        }
        let queue = list([text]);
        let form = list([symbol("read"), list([symbol("quote"), queue.clone()])]);
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());

        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        crate::assert_value(&first, "(fn (_) (cons _ (quote b)))");
        assert!(identical(&car(&queue).unwrap(), &unread));

        let second = evaluator.evaluate_bel(form).unwrap();
        crate::assert_value(&second, "(next)");
        assert!(matches!(car(&queue).unwrap(), Value::Nil));
    }

    #[test]
    fn public_reader_preserves_the_bracket_transformers_parameter_identity() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let read = |source| Reader::new(source).read_one().unwrap();
        let plain = read(r#"(read (list "(a)"))"#);
        let simple_bracket = read(r#"(read (list "[a]"))"#);
        let numeric_bracket = read(r#"(read (list "[a1]"))"#);
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(make_public_plan(&mut evaluator, plain).is_some());
            assert!(make_public_plan(&mut evaluator, simple_bracket.clone()).is_some());
        }
        let simple = evaluator.evaluate_bel(simple_bracket).unwrap();
        let numeric = evaluator.evaluate_bel(numeric_bracket).unwrap();
        let parameters = |form: &Value| car(&cdr(form).unwrap()).unwrap();
        let reference = parameters(&numeric);
        assert!(identical(&parameters(&simple), &reference));

        let queue = list([text_value("[[a]] tail")]);
        let form = list([symbol("read"), list([symbol("quote"), queue.clone()])]);
        let nested = evaluator.evaluate_bel(form).unwrap();
        crate::assert_value(&nested, "(fn (_) ((fn (_) (a))))");
        let body = car(&cdr(&cdr(&nested).unwrap()).unwrap()).unwrap();
        assert!(identical(&parameters(&nested), &reference));
        assert!(identical(&parameters(&car(&body).unwrap()), &reference));
        crate::assert_value(&car(&queue).unwrap(), r#"" tail""#);
    }

    #[test]
    fn public_reader_plan_observes_live_bracket_syntax() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(r#"(read (list "[cons _ 'b]"))"#).read_one().unwrap();
        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        crate::assert_value(&first, "(fn (_) (cons _ (quote b)))");

        let replacement = Reader::new(r"(syn \[ (source base share) (list 'replacement share))")
            .read_one().unwrap();
        evaluator.evaluate_bel(replacement).unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "replacement");
    }

    #[test]
    fn public_sort_keeps_ties_stable_and_observes_live_key_functions() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let first = list([symbol("a"), symbol("b")]);
        let second = list([symbol("c")]);
        let third = list([symbol("d"), symbol("e")]);
        let input = list([first.clone(), second.clone(), third.clone()]);
        let comparator = Reader::new("(of > len)").read_one().unwrap();
        let form = list([symbol("sort"), comparator, list([symbol("quote"), input.clone()])]);

        let result = evaluator.evaluate_bel(form.clone()).unwrap();
        assert!(!identical(&result, &input));
        let sorted = proper_list(result).unwrap();
        assert_eq!(sorted.len(), 3);
        assert!(sorted.iter().zip([&first, &third, &second])
            .all(|(item, expected)| identical(item, expected)));

        let replace = Reader::new("(def len (items) (lit num (+ nil (t)) (+ nil (t))))")
            .read_one().unwrap();
        evaluator.evaluate_bel(replace).unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(crate::eval::structurally_equal(&result, &input));
    }

    #[test]
    fn public_sort_keeps_effects_from_custom_comparators() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let set = Reader::new("(set comparisons nil)").read_one().unwrap();
        evaluator.evaluate_bel(set).unwrap();
        let form = Reader::new(concat!(
            "(sort (fn (left right) ",
            "        (do (set comparisons (cons (join left right) comparisons)) nil)) ",
            "      '(a b))",
        )).read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "(a b)");
        crate::assert_value(&evaluator.evaluate_bel(symbol("comparisons")).unwrap(), "((b . a))");
    }

    #[test]
    fn public_character_dedup_preserves_first_occurrences_and_explicit_comparisons() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for (source, expected) in [
            (r#"(dedup "AéAaé")"#, r#""Aéa""#),
            (r#"(dedup "abc" (fn (left right) t))"#, r#""a""#),
            ("(dedup '(a (a) a (a)))", "(a (a))"),
            ("(dedup nil)", "nil"),
        ] {
            let form = Reader::new(source).read_one().unwrap();
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }
    }

    #[test]
    fn public_tokens_preserves_whitespace_rules_and_live_break_predicates() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let tokens = |text: &str, delimiter: Option<Value>| {
            list([symbol("tokens"), list([symbol("quote"), text_value(text)])]
                .into_iter().chain(delimiter))
        };

        let default = tokens("  one\ttwo\r\n\u{a0}three  ", None);
        crate::assert_value(&evaluator.evaluate_bel(default).unwrap(), "(\"one\" \"two\" \"\u{a0}three\")");

        let explicit = tokens("one,two,,three", Some(Value::Character(',')));
        crate::assert_value(&evaluator.evaluate_bel(explicit).unwrap(), r#"("one" "two" "three")"#);

        let live = tokens("one,two", None);
        crate::assert_value(&evaluator.evaluate_bel(live.clone()).unwrap(), r#"("one,two")"#);
        let change = Reader::new(r#"(def whitec (character) (id character \,))"#).read_one().unwrap();
        evaluator.evaluate_bel(change).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(live).unwrap(), r#"("one" "two")"#);
    }

    #[test]
    fn public_random_repetition_produces_ten_draws_and_guards_live_coin() {
        if PUBLIC_PLAN.is_none() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return;
        }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let bound = "(lit num (+ (t t t t t t t t t t) (t)) (+ nil (t)))";
        let source = format!("(nof {bound} (rand {bound}))");
        let form = Reader::new(&source).read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_some());

        let draws = proper_list(evaluator.evaluate_bel(form.clone()).unwrap()).unwrap();
        assert_eq!(draws.len(), 10);
        let allowed: Vec<_> = (0..10).map(|n| {
            let numerator = if n == 0 { "nil".to_string() } else {
                format!("({})", vec!["t"; n].join(" "))
            };
            Reader::new(&format!("(lit num (+ {numerator} (t)) (+ nil (t)))"))
                .read_one().unwrap()
        }).collect();
        assert!(draws.iter().all(|draw| {
            allowed.iter().any(|value| crate::eval::structurally_equal(draw, value))
        }));

        let replace = Reader::new("(def coin () t)").read_one().unwrap();
        evaluator.evaluate_bel(replace).unwrap();
        assert!(make_public_plan(&mut evaluator, form).is_none());
    }

    #[test]
    fn public_repetition_keeps_the_order_and_identity_of_a_repeated_value() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let source = "(nof (lit num (+ (t t t) (t)) (+ nil (t))) '(a . b))";
        let form = Reader::new(source).read_one().unwrap();
        let draws = proper_list(evaluator.evaluate_bel(form).unwrap()).unwrap();

        assert_eq!(draws.len(), 3);
        crate::assert_value(&draws[0], "(a . b)");
        assert!(draws.iter().all(|value| identical(value, &draws[0])));
    }

    #[test]
    fn public_binary_parser_and_sampler_allocate_fresh_imaginary_parts() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let parse = Reader::new(r#"(parsenum "0" '(t t))"#).read_one().unwrap();
        let rand = Reader::new("(rand (lit num (+ (t) (t)) (+ nil (t))))")
            .read_one().unwrap();
        for form in [parse, rand] {
            let first = evaluator.evaluate_bel(form.clone()).unwrap();
            let second = evaluator.evaluate_bel(form).unwrap();
            let first = proper_list(first).unwrap();
            let second = proper_list(second).unwrap();
            assert!(!identical(&first[3], &second[3]));
        }
    }

    #[test]
    fn binary_number_parser_observes_live_numeric_constructor_after_warming() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(r#"(parsenum "0010" '(t t))"#).read_one().unwrap();
        let actual = evaluator.evaluate_bel(form.clone()).unwrap();
        crate::assert_value(&actual, "(lit num (+ (t t) (t)) (+ nil (t)))");

        let update = Reader::new("(def buildnum args 'replacement)").read_one().unwrap();
        evaluator.evaluate_bel(update).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "replacement");
    }

    #[test]
    fn public_rational_arithmetic_normalizes_results_and_preserves_live_operators() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(concat!(
            "(+ (lit num (+ (t) (t t t)) (+ nil (t))) ",
            "   (lit num (+ (t) (t t t t t t)) (+ nil (t))))",
        )).read_one().unwrap();
        if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(make_public_plan(&mut evaluator, form.clone()).is_some());
        }
        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        let second = evaluator.evaluate_bel(form.clone()).unwrap();
        crate::assert_value(&first, "(lit num (+ (t) (t t)) (+ nil (t)))");
        crate::assert_value(&second, "(lit num (+ (t) (t t)) (+ nil (t)))");
        let first = proper_list(first).unwrap();
        let second = proper_list(second).unwrap();
        assert!(!identical(&first[3], &second[3]));

        let replace = Reader::new("(def + (left right) 'replacement)").read_one().unwrap();
        evaluator.evaluate_bel(replace).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "replacement");
    }

    #[test]
    fn public_real_arithmetic_preserves_errors_and_signed_fallback() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let signed = Reader::new(concat!(
            "(+ (lit num (+ (t) (t t)) (+ nil (t))) ",
            "   (lit num (- (t) (t t)) (+ nil (t))))",
        )).read_one().unwrap();
        assert!(make_public_plan(&mut evaluator, signed.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(signed).unwrap(), "(lit num (+ nil (t)) (+ nil (t)))");

        let divide = Reader::new(concat!(
            "(/ (lit num (+ (t) (t)) (+ nil (t))) ",
            "   (lit num (+ nil (t)) (+ nil (t))))",
        )).read_one().unwrap();
        assert!(evaluator.evaluate_bel(divide).is_err());
    }

    #[test]
    fn rational_comparison_observes_live_comparison_table_after_warming() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(concat!(
            "(> (lit num (+ (t t t) (t t t t)) (+ nil (t))) ",
            "   (lit num (+ (t t) (t t t)) (+ nil (t))))",
        )).read_one().unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form.clone()).unwrap(), "t");

        let update = Reader::new("(set comfns (list (cons real (fn (left right) nil))))")
            .read_one().unwrap();
        evaluator.evaluate_bel(update).unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "nil");
    }

    #[test]
    fn public_library_preserves_aliases_tail_identity_and_live_dependencies() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let setup = Reader::new("(set build append)").read_one().unwrap();
        evaluator.evaluate_bel(setup).unwrap();
        let head = list([symbol("head")]);
        let tail = Value::pair(symbol("end"), symbol("dotted"));
        let quote = |value| list([symbol("quote"), value]);
        let form = list([
            symbol("build"), quote(list([head.clone()])), quote(tail.clone()),
        ]);
        let actual = evaluator.evaluate_bel(form.clone()).unwrap();
        assert!(identical(&car(&actual).unwrap(), &head));
        assert!(identical(&cdr(&actual).unwrap(), &tail));
        if PUBLIC_PLAN.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(matches!(&evaluator.public_plan, Some((source, Some(_), _)) if identical(source, &form)));
        }

        let replace = Reader::new("(def cons (head tail) 'overridden)").read_one().unwrap();
        evaluator.evaluate_bel(replace).unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "overridden");
    }

    #[test]
    fn public_library_does_not_replace_a_rebound_primitive() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new("(cons 'first 'last)").read_one().unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form.clone()).unwrap(), "(first . last)");
        let rebind = Reader::new("(def join (left right) 'replacement)").read_one().unwrap();
        evaluator.evaluate_bel(rebind).unwrap();
        assert!(make_public_plan(&mut evaluator, form.clone()).is_none());
        crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), "replacement");
    }

    #[test]
    fn compiled_marker_passes_future_arguments_and_defers_protection() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(marker) = &evaluator.globals["evmark"] else { unreachable!() };
        let plan = marker.aot.get();
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(plan.is_some());
        }

        let future = Reader::new("(fn (stack results machine) results)").read_one().unwrap();
        let future = evaluator.runtime_form(future).unwrap();
        let stack = list([symbol("stack")]);
        let results = list([symbol("kept")]);
        let machine = list([Value::Nil, evaluator.globals["globe"].clone()]);
        let args = [list([symbol("fut"), future.clone()]), Value::Nil, stack.clone(), results.clone(), machine.clone()];
        if let Some(plan) = plan {
            let Some(Step::Call(callable, passed)) = (plan.code)(&mut evaluator, &args).unwrap() else {
                panic!("expected a future tail call");
            };
            assert!(identical(&callable, &future));
            assert!(identical(&passed[0], &stack));
            assert!(identical(&passed[1], &results));
            assert!(identical(&passed[2], &machine));
        }
        assert!(identical(&evaluator.runtime_call("evmark", args.into()).unwrap(), &results));

        let protection = Reader::new("(prot (quote discarded))").read_one().unwrap();
        let args = [protection, Value::Nil, Value::Nil, results, machine];
        if let Some(plan) = plan {
            assert!((plan.code)(&mut evaluator, &args).unwrap().is_none());
        }
        crate::assert_value(&evaluator.runtime_call("evmark", args.into()).unwrap(), "kept");
    }

    #[test]
    fn public_plan_declines_speculative_lookup_on_a_cyclic_globe() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let define = Reader::new("(def target () 'kept)").read_one().unwrap();
        evaluator.evaluate_bel(define).unwrap();
        let globe = evaluator.globals["globe"].clone();
        let previous = cdr(&globe).unwrap();
        let binding = crate::eval::association(&symbol("target"), globe.clone()).unwrap();
        let cycle = Value::pair(Value::pair(symbol("unrelated"), Value::Nil), Value::Nil);
        Primitive::Xdr.call(&mut evaluator, &[cycle.clone(), cycle.clone()]).unwrap();
        let lookup = Value::pair(binding, cycle.clone());
        Primitive::Xdr.call(&mut evaluator, &[globe.clone(), lookup]).unwrap();

        let form = Reader::new("(target)").read_one().unwrap();
        let declined = make_public_plan(&mut evaluator, form.clone()).is_none();
        let actual = evaluator.evaluate_bel(form);
        Primitive::Xdr.call(&mut evaluator, &[globe, previous]).unwrap();
        Primitive::Xdr.call(&mut evaluator, &[cycle, Value::Nil]).unwrap();

        assert!(declined);
        crate::assert_value(&actual.unwrap(), "kept");
    }

    #[test]
    fn exhausted_empty_word_does_not_inspect_the_cursor() {
        let mut evaluator = evaluator();
        let result = evaluator.runtime_call("rbel/read-alphabetic-word",
            vec![symbol("unread"), Value::Nil, Value::Nil]).unwrap();
        crate::assert_value(&result, "nil");
    }

    #[test]
    fn compiled_fold_resumes_live_operands_after_callback_rebinding() {
        for (replacement, expected) in [
            ("(rbel-bind 'cdr (fn (xs) nil))", "nil"),
            ("(rbel-bind 'repl-fold (fn (f s xs) (list 'changed s xs)))",
             "(changed (b a) (c))"),
        ] {
            let mut evaluator = evaluator();
            let source = format!("(fn (s x) (let changed {replacement} (join x s)))");
            let mut reference = self::evaluator();
            if let Value::Closure(fold) = &reference.globals["repl-fold"] { fold.aot.set(None); }
            let cb = reference.runtime_form(Reader::new(&source).read_one().unwrap()).unwrap();
            let xs = Reader::new("(a b c)").read_one().unwrap();
            let reference_value = reference.runtime_call("repl-fold", vec![cb, Value::Nil, xs]).unwrap();
            let callback = evaluator.runtime_form(Reader::new(&source).read_one().unwrap()).unwrap();
            let items = Reader::new("(a b c)").read_one().unwrap();
            let result = evaluator.runtime_call("repl-fold", vec![callback, Value::Nil, items]).unwrap();
            assert!(crate::eval::structurally_equal(&reference_value, &result));
            crate::assert_value(&result, expected);
        }
    }

    #[test]
    fn compiled_quote_returns_the_payload_pair_it_was_given() {
        let mut evaluator = evaluator();
        let payload = Reader::new("(ready . tail)").read_one().unwrap();
        let form = list([symbol("quote"), payload.clone()]);
        let result = proper_list(eval_example(&mut evaluator, form, Value::Nil)).unwrap();
        assert!(identical(&result[0], &symbol("generated")));
        assert!(identical(&result[1], &payload));
    }

    #[test]
    fn declined_forms_match_the_reference_result() {
        let mut reference = evaluator();
        let mut evaluator = evaluator();
        // Compare the specialized application wrapper with its actual Bel
        // body. Keep independently checked evaluator and printer helpers live.
        let Value::Closure(wrapper) = &reference.globals["rbel/evaluate-form"] else { unreachable!() };
        wrapper.aot.set(None);
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert!(reference.has_bundled_compiler());
            let Value::Closure(compiled) = &evaluator.globals["rbel/evaluate-form"] else { unreachable!() };
            assert!(compiled.aot.get().is_some());
        }
        for (form, expectation) in [
            ("(quote . ready)", "nil"),
            ("(quote ready extra)", "nil"),
            ("'ready", "(equal another)"),
            ("'ready", "(different ready)"),
            ("'nil", "(equal nil)"),
            ("'(a b)", "(equal (a b))"),
            ("(id 'x 'x)", "(equal t)"),
            ("(not-bound 'x)", "nil"),
        ] {
            let form = Reader::new(form).read_one().unwrap();
            let expectation = Reader::new(expectation).read_one().unwrap();
            assert!(crate::eval::structurally_equal(
                &eval_example(&mut evaluator, form.clone(), expectation.clone()),
                &eval_example(&mut reference, form, expectation),
            ));
        }
    }

    #[test]
    fn source_fn_observes_empty_bodies_aliases_and_live_macro_bindings() {
        for (source, expected) in [
            ("((fn ()))", "nil"),
            ("(let seen nil (list ((fn () (set seen 'first) 'last)) seen))", "(last first)"),
            ("(let maker fn ((maker () 'aliased)))", "aliased"),
            ("(let scope 'scoped ((fn () scope)))", "scoped"),
            ("(let list 'listed ((fn () list)))", "listed"),
            ("(let fn (macro args '(quote lexical)) (fn unused))", "lexical"),
            ("(dyn fn (macro args '(quote dynamic)) (fn unused))", "dynamic"),
            ("(do (set fn (macro args '(quote global))) (fn unused))", "global"),
        ] {
            let mut evaluator = Evaluator::for_stdin_document().unwrap();
            let form = Reader::new(source).read_one().unwrap();
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }

        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let macro_value = evaluator.evaluate_bel(symbol("fn")).unwrap();
        let closure = proper_list(macro_value).unwrap()[2].clone();
        let mut body_slot = closure;
        for _ in 0..4 { body_slot = cdr(&body_slot).unwrap(); }
        let saved = car(&body_slot).unwrap();
        let replacement = Reader::new("(quote (quote mutated))").read_one().unwrap();
        Primitive::Xar.call(&mut evaluator, &[body_slot.clone(), replacement]).unwrap();
        let result = evaluator.evaluate_bel(Reader::new("(fn unused)").read_one().unwrap());
        Primitive::Xar.call(&mut evaluator, &[body_slot, saved]).unwrap();
        crate::assert_value(&result.unwrap(), "mutated");
    }

    #[test]
    fn user_effect_runs_once_and_runtime_rebinding_disables_compilation() {
        let mut evaluator = evaluator();
        let source = text_value(concat!(
            "```rbel example\n'probe => probe\n```\n",
            "```rbel code\n(set seen nil)\n(set seen (cons 'once seen))\n```\n",
            "```rbel example\nseen => (once)\n```\n",
        ));
        let result = evaluator.runtime_call("rbel/repl-submit", vec![Value::Nil, Value::Nil, source]).unwrap();
        let fields = proper_list(result).unwrap();
        assert!(identical(&fields[0], &symbol("t")));
        let lines: Vec<_> = proper_list(fields[3].clone()).unwrap().into_iter()
            .map(|line| crate::document_repl::fragments(line).unwrap()).collect();
        assert_eq!(lines.iter().filter(|line| line.as_str() == "✓").count(), 2);
        crate::assert_value(&evaluator.evaluate_bel(symbol("seen")).unwrap(), "(once)");
        let Value::Closure(evaluate) = &evaluator.globals["rbel/evaluate-form"] else { unreachable!() };
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert_eq!(evaluate.aot.get().unwrap().dependencies, evaluator.compiler_dependencies());
        }

        let rebind = Reader::new("(rbel-bind '= (fn (x y) nil))").read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        let form = Reader::new("'ready").read_one().unwrap();
        let expectation = Reader::new("(equal ready)").read_one().unwrap();
        let result = proper_list(eval_example(&mut evaluator, form, expectation)).unwrap();
        assert!(identical(&result[0], &symbol("mismatch")));
    }

    #[test]
    fn earlier_user_data_changes_keep_the_compiler_available() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return;
        }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.protect_bundled_compiler();
        let before = evaluator.expansion_revision;
        let setup = Reader::new("(set prior-user-value 'ready)").read_one().unwrap();
        evaluator.evaluate_bel(setup).unwrap();
        assert_ne!(evaluator.expansion_revision, before);
        evaluator.evaluate_source(crate::source::Source::Bundled("rbel.rbel.md")).unwrap();
        assert!(evaluator.has_bundled_compiler());
        evaluator.load_repl().unwrap();
        let Value::Closure(closure) = &evaluator.globals["rbel/evaluate-form"] else { unreachable!() };
        assert!(closure.aot.get().is_some());
    }

    #[test]
    fn bundled_setup_keeps_compilation_disabled_after_runtime_rebinding() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let rebind = Reader::new(
            "(rbel-bind 'rbel/repl-space (fn (c) (rbel/repl-host 'space c)))",
        ).read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        evaluator.evaluate_source(crate::source::Source::Bundled("rbel.rbel.md")).unwrap();
        assert!(!evaluator.has_bundled_compiler());
    }

    #[test]
    fn earlier_runtime_rebinding_keeps_the_reference_path() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let rebind = Reader::new("(rbel-bind '= (fn (x y) nil))").read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        evaluator.load_repl().unwrap();
        let Value::Closure(closure) = &evaluator.globals["rbel/evaluate-form"] else { unreachable!() };
        assert!(closure.aot.get().is_none());

        let form = Reader::new("'ready").read_one().unwrap();
        let expectation = Reader::new("(equal ready)").read_one().unwrap();
        let result = proper_list(eval_example(&mut evaluator, form, expectation)).unwrap();
        assert!(identical(&result[0], &symbol("mismatch")));
    }

    #[test]
    fn changing_the_live_quote_handler_invalidates_the_compiler() {
        let mut evaluator = evaluator();
        let form = Reader::new("'ready").read_one().unwrap();
        crate::assert_value(&evaluator.evaluate_bel(form.clone()).unwrap(), "ready");
        let form_registry = evaluator.globals["forms"].clone();
        let quote = crate::eval::association(&symbol("quote"), form_registry).unwrap();
        let handler = Reader::new("(fn (operands env stack results machine) 'replacement)").read_one().unwrap();
        let handler = evaluator.runtime_form(handler).unwrap();
        let before = evaluator.compiler_dependencies();
        evaluator.call(Value::Primitive(Primitive::Xdr), vec![quote, handler], &crate::eval::Scope::default(), 0).unwrap();
        if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert_ne!(before, evaluator.compiler_dependencies());
        }

        crate::assert_value(&evaluator.evaluate_bel(form.clone()).unwrap(), "replacement");
        let expectation = Reader::new("(equal replacement)").read_one().unwrap();
        let result = proper_list(eval_example(&mut evaluator, form, expectation)).unwrap();
        assert!(identical(&result[0], &symbol("checked")));
        assert!(identical(&result[1], &symbol("replacement")));
    }

    #[test]
    fn compiled_literal_uses_the_original_pair() {
        let mut evaluator = evaluator();
        let mut run = || {
            let outcome = evaluator.runtime_call("rbel/repl-example-result", vec![
                Value::Nil, Value::Nil, Value::Nil, Value::Nil, symbol("checked"), Value::Nil,
            ]).unwrap();
            let output = proper_list(outcome).unwrap()[1].clone();
            let line = proper_list(output).unwrap().remove(0);
            proper_list(line).unwrap().remove(0)
        };
        assert!(identical(&run(), &run()));
    }
    #[test]
    fn floor_and_mod_use_bounded_unary_arithmetic_with_source_sharing() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let mut run = |source| {
            let form = crate::document_repl::read_one(&mut evaluator, source).unwrap();
            evaluator.evaluate_bel(form).unwrap()
        };
        crate::assert_value(&run("(list (floor 0) (floor 7/20) (floor 7/2) (floor -7/2) (floor -4))"),
            "((lit num (+ nil (t)) (+ nil (t))) (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t t t) (t)) (+ nil (t))) (lit num (- (t t t t) (t)) (+ nil (t))) (lit num (- (t t t t) (t)) (+ nil (t))))");
        crate::assert_value(&run("(list (= (mod 7 20) 7) (= (mod 17 3) 2) (= (mod -17 3) 1) (= (mod 17 -3) -1) (= (mod 7/2 3/2) 1/2))"), "(t t t t t)");
        crate::assert_value(&run("(let x 7 (let y (floor x) (list (id (cadr (numr y)) (cadr (numr x))) (id (caddr (numr y)) i1) (id (numi y) srzero))))"), "(nil t t)");
        crate::assert_value(&run("(let y (floor -7/2) (id (cdr (cdr (cdr (cadr (numr y))))) i1))"), "t");
        crate::assert_value(&run("(let x 7 (let y (mod x 20) (list (id (cadr (numr y)) (cadr (numr x))) (id (cdr (cdr (cdr (cdr (cdr (cdr (cadr (numr y)))))))) i1) (id (caddr (numr y)) i1) (id (numi y) srzero))))"), "(nil t t nil)");
    }

    #[test]
    fn floor_and_mod_preserve_live_helpers_errors_and_mutated_syntax() {
        for (probe, replacement, expected) in [
            ("(floor 7/2)", "(def litnum args 'rebound)", "rebound"),
            ("(mod 7 20)", "(def mod args 'rebound)", "rebound"),
        ] {
            let mut evaluator = Evaluator::for_stdin_document().unwrap();
            let form = crate::document_repl::read_one(&mut evaluator, probe).unwrap();
            evaluator.evaluate_bel(form.clone()).unwrap();
            let update = crate::document_repl::read_one(&mut evaluator, replacement).unwrap();
            evaluator.evaluate_bel(update).unwrap();
            crate::assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
        }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let one = crate::document_repl::read_one(&mut evaluator, "1").unwrap();
        let zero = crate::document_repl::read_one(&mut evaluator, "0").unwrap();
        crate::assert_value(&evaluator.runtime_call("rbel/mod-real", vec![one, zero]).unwrap(), "nil");
        let invalid = crate::document_repl::read_one(&mut evaluator, "(floor 'oops)").unwrap();
        assert!(evaluator.evaluate_bel(invalid).is_err());
        let form = crate::document_repl::read_one(&mut evaluator, "(mod 7 20)").unwrap();
        evaluator.evaluate_bel(form.clone()).unwrap();
        let update = crate::document_repl::read_one(&mut evaluator,
            "(def / args (err 'observed-divide))").unwrap();
        evaluator.evaluate_bel(update).unwrap();
        assert!(evaluator.evaluate_bel(form).err().unwrap().contains("observed-divide"));

        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let argument = crate::document_repl::read_one(&mut evaluator, "7/2").unwrap();
        let callable = evaluator.evaluate_bel(symbol("floor")).unwrap();
        let globe = evaluator.globals["globe"].clone();
        let args = list([argument]);
        assert!(!matches!(evaluator.fast_library(&[callable.clone(), args.clone(), Value::Nil, globe.clone()]).unwrap(), Value::Nil));
        let mut body_cell = callable.clone();
        for _ in 0..4 { body_cell = cdr(&body_cell).unwrap(); }
        let body = Reader::new("(quote changed)").read_one().unwrap();
        evaluator.runtime_call("xar", vec![body_cell, body]).unwrap();
        crate::assert_value(&evaluator.fast_library(&[callable, args, Value::Nil, globe]).unwrap(), "nil");
    }

    #[test]
    fn checked_real_part_declines_cyclic_counts_before_unbounded_traversal() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let count = Value::pair(symbol("t"), Value::Nil);
        let Value::Pair(pair) = &count else { unreachable!() };
        pair.borrow_mut().1 = count.clone();
        let unit = list([symbol("t")]);
        let real = list([symbol("+"), count, unit.clone()]);
        let imaginary = list([symbol("+"), Value::Nil, unit]);
        let value = list([symbol("lit"), symbol("num"), real, imaginary]);
        let fuel = list(std::iter::repeat_n(Value::Nil, 16));
        let actual = evaluator.runtime_call("rbel/checked-real-part", vec![value, fuel]).unwrap();
        crate::assert_value(&actual, "nil");
    }

    #[test]
    fn compiled_word_special_preserves_punctuation_and_long_word_scanning() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for (text, expected) in [
            ("", "nil"), ("dungeon-crawler/conversation-ref", "nil"),
            ("name_with-dash/slash", "nil"), ("~prefix", "nil"),
            ("a|b", "t"), ("a:b", "t"), ("a!b", "t"), ("a.b", "t"),
            ("|first", "t"), ("last.", "t"), ("cwp://example", "t"),
        ] {
            let value = evaluator.runtime_call("rbel/word-special", vec![text_value(text)]).unwrap();
            crate::assert_value(&value, expected);
        }
        let long = text_value(&"a".repeat(4096));
        crate::assert_value(&evaluator.runtime_call("rbel/word-special", vec![long]).unwrap(), "nil");
    }

    #[test]
    fn compiled_word_special_observes_rebound_helper_and_mutated_source() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.runtime_call("rbel/word-special", vec![text_value("ordinary")]).unwrap();
        let update = Reader::new("(rbel-bind 'rbel/word-special (rbel-closure (cs) 'changed))").read_one().unwrap();
        evaluator.runtime_form(update).unwrap();
        crate::assert_value(&evaluator.runtime_call("rbel/word-special", vec![text_value("ordinary")]).unwrap(), "changed");

        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.runtime_call("rbel/word-special", vec![text_value("ordinary")]).unwrap();
        let Value::Closure(closure) = evaluator.globals["rbel/word-special"].clone() else { unreachable!() };
        evaluator.runtime_call("xar", vec![closure.body.clone(), symbol("quote")]).unwrap();
        evaluator.runtime_call("xdr", vec![closure.body.clone(), list([symbol("changed")])]).unwrap();
        crate::assert_value(&evaluator.runtime_call("rbel/word-special", vec![text_value("ordinary")]).unwrap(), "changed");
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn trusted_setup_reload_keeps_the_decoded_repl_compiler_tier() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut evaluator, _) = Evaluator::decode_startup(crate::source::Document::stdin().unwrap(),
            include_bytes!(concat!(env!("RBEL_STARTUP_IMAGES"), "/repl.rbs"))).unwrap();
        evaluator.activate_bundled_compiler(true);
        assert!(evaluator.bundled_compiler.as_ref().unwrap().repl);
        let source = text_value("```rbel code\n(load \"rbel.rbel.md\")\n```\n");
        let result = evaluator.runtime_call("rbel/repl-submit", vec![Value::Nil, Value::Nil, source]).unwrap();
        let result = proper_list(result).unwrap();
        crate::assert_value(&result[0], "t");
        assert!(evaluator.bundled_compiler.as_ref().unwrap().repl);
        for name in ["rbel/repl-read", "rbel/repl-validate-sections", "rbel/repl-run-section"] {
            let Value::Closure(closure) = &evaluator.globals[name] else { unreachable!() };
            assert_eq!(closure.aot.get().unwrap().dependencies, evaluator.compiler_dependencies(), "{name} must reattach");
        }
    }

    #[test]
    fn compiler_reattachment_retains_bootstrap_when_the_repl_group_declines() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = evaluator();
        let update = Reader::new("(def rbel/repl-finish-example (state source outcome) 'live-finisher)").read_one().unwrap();
        evaluator.runtime_form(update).unwrap();
        evaluator.activate_bundled_compiler(true);
        let compiler = evaluator.bundled_compiler.as_ref().unwrap();
        assert!(!compiler.repl);
        assert_eq!(compiler.dependencies, Some(evaluator.compiler_dependencies()));
        let Value::Closure(reader) = &evaluator.globals["rbel/reader-form"] else { unreachable!() };
        assert_eq!(reader.aot.get().unwrap().dependencies, evaluator.compiler_dependencies());
        crate::assert_value(&evaluator.runtime_call("rbel/repl-finish-example", vec![Value::Nil,Value::Nil,Value::Nil]).unwrap(), "live-finisher");
    }

    #[test]
    fn trusted_setup_reload_does_not_enable_an_unused_repl_tier() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        assert!(!evaluator.bundled_compiler.as_ref().unwrap().repl);
        evaluator.evaluate_source(crate::source::Source::Bundled("rbel.rbel.md")).unwrap();
        assert!(!evaluator.bundled_compiler.as_ref().unwrap().repl);
        let Value::Closure(reader) = &evaluator.globals["rbel/repl-read"] else { unreachable!() };
        assert!(reader.aot.get().is_none());
    }

    fn host_fn_plan(evaluator: &Evaluator) -> Plan {
        let Value::Closure(closure) = &evaluator.globals["host-expand-pattern-fn"] else {
            panic!("the unchanged private wrapper must remain a closure");
        };
        let plan = closure.aot.get().expect("optional plan attached to original wrapper");
        assert_eq!(plan.arity, (2, 2));
        assert_eq!(plan.dependencies, evaluator.compiler_dependencies());
        plan
    }

    fn host_fn_read(source: &str) -> Value {
        Reader::new(source).read_one().unwrap()
    }

    #[test]
    fn simple_host_fn_plan_attaches_before_and_after_repl_with_exact_source() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        host_fn_plan(&evaluator);
        assert!(evaluator.library.canonical_host_if(&evaluator.globals));
        evaluator.load_repl().unwrap();
        host_fn_plan(&evaluator);
        let Value::Closure(closure) = &evaluator.globals["host-expand-pattern-fn"] else { unreachable!() };
        let (_, _, parameters, body, _, bootstrap, _, _) = NATIVE.iter()
            .find(|entry| entry.0 == "host-expand-pattern-fn").unwrap();
        assert!(*bootstrap);
        assert!(same_syntax(&host_fn_read(parameters), &closure.parameters));
        assert!(same_syntax(&host_fn_read(body), &closure.body));
        // The exact canonical classifier and both expansion helpers are in the
        // same all-or-nothing attachment group, not an unchecked copied seal.
        for name in ["bootstrap-parameter-list-p", "bootstrap-expand-fn", "bootstrap-expand-if"] {
            let Value::Closure(helper) = &evaluator.globals[name] else { unreachable!() };
            assert_eq!(helper.aot.get().unwrap().dependencies, evaluator.compiler_dependencies());
            assert!(NATIVE.iter().any(|entry| entry.0 == name && entry.5));
        }
    }

    #[test]
    fn simple_host_fn_plan_preserves_original_identity_and_fresh_spines() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = evaluator();
        for source in ["nil", "(x)", "(x y)", "(x . rest)", "args"] {
            let parameters = host_fn_read(source);
            let body = host_fn_read("(cons x nil)");
            let arguments = [parameters.clone(), body.clone()];
            let plan = host_fn_plan(&evaluator);
            let Some(Step::Done(first)) = (plan.code)(&mut evaluator, &arguments).unwrap() else {
                panic!("simple parameters must admit: {source}");
            };
            let Some(Step::Done(second)) = (plan.code)(&mut evaluator, &arguments).unwrap() else { unreachable!() };
            assert!(!identical(&first, &second));
            assert!(!identical(&cdr(&first).unwrap(), &cdr(&second).unwrap()));
            assert!(!identical(&cdr(&cdr(&first).unwrap()).unwrap(), &cdr(&cdr(&second).unwrap()).unwrap()));
            let fields = proper_list(first.clone()).unwrap();
            assert_eq!(fields.len(), 3);
            assert!(identical(&fields[0], &symbol("rbel-closure")));
            assert!(identical(&fields[1], &parameters));
            assert!(identical(&fields[2], &body));
            let Value::Closure(original) = evaluator.globals["host-expand-pattern-fn"].clone() else { unreachable!() };
            original.aot.set(None);
            let reference = evaluator.runtime_call("host-expand-pattern-fn", arguments.to_vec()).unwrap();
            original.aot.set(Some(plan));
            assert!(same_syntax(&reference, &first));
        }
    }

    #[test]
    fn simple_host_fn_plan_declines_complex_opaque_and_bounded_inputs_without_mutation() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = evaluator();
        let plan = host_fn_plan(&evaluator);
        let body = host_fn_read("(cons x nil)");
        let Value::Closure(opaque_closure) = evaluator.globals["no"].clone() else { unreachable!() };
        let inputs = [host_fn_read("((x))"), host_fn_read("((o x 'default))"),
            host_fn_read("((t x symbol))"), list([Value::Nil]),
            list([Value::Character('x')]), Value::Character('x'),
            Value::Stream(0), Value::Primitive(Primitive::Id), Value::Closure(opaque_closure)];
        for parameters in inputs {
            assert!((plan.code)(&mut evaluator, &[parameters, body.clone()]).unwrap().is_none());
        }
        assert!((plan.code)(&mut evaluator, &[]).unwrap().is_none());
        assert!((plan.code)(&mut evaluator, &[Value::Nil]).unwrap().is_none());
        // Derive the boundary from the shared optimizer budget; original calls
        // handle longer inputs. 513 also exceeds the pending append budget.
        let limit = SIMPLE_FN_SCAN_FUEL.with(|fuel| proper_list(fuel.clone()).unwrap().len());
        assert!(limit <= 512);
        for (length, admitted) in [(limit, true), (limit + 1, false), (513, false)] {
            let parameters = list(std::iter::repeat_n(symbol("x"), length));
            let args = [parameters.clone(), body.clone()];
            assert_eq!((plan.code)(&mut evaluator, &args).unwrap().is_some(), admitted);
            let expanded = evaluator.runtime_call("host-expand-pattern-fn", args.to_vec()).unwrap();
            assert!(identical(&car(&cdr(&expanded).unwrap()).unwrap(), &parameters));
            assert!(identical(&car(&cdr(&cdr(&expanded).unwrap()).unwrap()).unwrap(), &body));
        }
        // Never invoke the nonterminating original classifier on this input.
        let cyclic = Value::pair(symbol("x"), Value::Nil);
        let Value::Pair(link) = &cyclic else { unreachable!() };
        link.borrow_mut().1 = cyclic.clone();
        assert!((plan.code)(&mut evaluator, &[cyclic.clone(), body]).unwrap().is_none());
        assert!(identical(&link.borrow().1, &cyclic));
        link.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn simple_host_fn_plan_declines_live_if_and_registry_on_reattachment() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let args = [host_fn_read("(x)"), symbol("x")];
        let mut evaluator = evaluator();
        let original_if = evaluator.globals["if"].clone();
        let old = host_fn_plan(&evaluator);
        let replacement = evaluator.globals["with"].clone();
        evaluator.globals.insert("if".into(), replacement);
        assert_ne!(old.dependencies, evaluator.compiler_dependencies());
        evaluator.activate_bundled_compiler(false);
        let plan = host_fn_plan(&evaluator);
        assert!(!evaluator.library.canonical_host_if(&evaluator.globals));
        assert!((plan.code)(&mut evaluator, &args).unwrap().is_none());
        evaluator.globals.insert("if".into(), original_if);
        evaluator.activate_bundled_compiler(false);
        let old = host_fn_plan(&evaluator);
        assert!((old.code)(&mut evaluator, &args).unwrap().is_some());
        let registry = evaluator.globals["bootstrap-primitives"].clone();
        let cell = proper_list(registry).unwrap().into_iter().find(|entry|
            car(entry).is_ok_and(|name| identical(&name, &symbol("bootstrap-expand-if"))))
            .expect("original registry entry");
        evaluator.runtime_call("xdr", vec![cell, Value::Primitive(Primitive::Id)]).unwrap();
        assert_ne!(old.dependencies, evaluator.compiler_dependencies(), "normal VM must reject old plan");
        evaluator.activate_bundled_compiler(false);
        let plan = host_fn_plan(&evaluator);
        assert!(!evaluator.library.canonical_host_if(&evaluator.globals));
        assert!((plan.code)(&mut evaluator, &args).unwrap().is_none());
    }

    #[test]
    fn simple_host_fn_plan_cannot_reattach_with_replaced_compiled_dependencies() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for name in ["bootstrap-expand-if", "bootstrap-parameter-list-p", "bootstrap-expand-fn"] {
            let mut evaluator = evaluator();
            let old = host_fn_plan(&evaluator);
            let replacement = evaluator.runtime_form(host_fn_read("(rbel-closure args 'rebound-helper)")).unwrap();
            evaluator.globals.insert(name.into(), replacement);
            evaluator.activate_bundled_compiler(false);
            let Value::Closure(wrapper) = &evaluator.globals["host-expand-pattern-fn"] else { unreachable!() };
            assert_ne!(old.dependencies, evaluator.compiler_dependencies());
            assert_ne!(wrapper.aot.get().unwrap().dependencies, evaluator.compiler_dependencies());
            if name == "bootstrap-expand-fn" {
                crate::assert_value(&evaluator.runtime_call("host-expand-pattern-fn", vec![host_fn_read("(x)"), symbol("x")]).unwrap(), "rebound-helper");
            }
        }
    }

    #[test]
    fn simple_host_fn_plan_declines_before_effectful_complex_helpers() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = evaluator();
        let collision = [host_fn_read("((x))"), symbol("rbel/arguments")];
        let initial = host_fn_plan(&evaluator);
        assert!((initial.code)(&mut evaluator, &collision).unwrap().is_none());
        let expansion = evaluator.runtime_call("host-expand-pattern-fn", collision.to_vec()).unwrap();
        assert!(identical(&car(&cdr(&expansion).unwrap()).unwrap(), &symbol("*rbel/arguments")));
        let bind = evaluator.runtime_form(host_fn_read("(rbel-closure (pattern value body) 'live-bound)")).unwrap();
        evaluator.globals.insert("host-pattern-bind".into(), bind);
        evaluator.globals.insert("host-fn-effect".into(), Value::Nil);
        let fresh = evaluator.runtime_form(host_fn_read("(rbel-closure (name tree) (rbel-branch (rbel-bind 'host-fn-effect 'visited) 'live-arguments 'live-arguments))")).unwrap();
        evaluator.globals.insert("host-fresh-name".into(), fresh);
        evaluator.activate_bundled_compiler(false);
        let plan = host_fn_plan(&evaluator);
        let args = [host_fn_read("((x))"), host_fn_read("(cons x nil)")];
        assert!((plan.code)(&mut evaluator, &args).unwrap().is_none());
        assert!(matches!(evaluator.globals["host-fn-effect"], Value::Nil));
        crate::assert_value(&evaluator.runtime_call("host-expand-pattern-fn", args.to_vec()).unwrap(), "(rbel-closure live-arguments live-bound)");
        assert!(identical(&evaluator.globals["host-fn-effect"], &symbol("visited")));
    }

fn reference_public_plan_cell(evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
    let mut v_0 = args[0].clone();
    let mut v_1 = args[1].clone();
    let mut v_2 = args[2].clone();
    loop {
        if !(!matches!(&v_1, Value::Nil)) {
            return Ok(Value::Nil);
        } else {
            if !(!matches!(&v_2, Value::Nil)) {
                return Err("public-plan-lookup-budget".into());
            } else {
                if identical(&v_0, &(car(&(car(&v_1)?))?)) {
                    return Ok(car(&v_1)?);
                } else {
                    (v_1, v_2) = (cdr(&v_1)?, cdr(&v_2)?);
                    continue;
                }
            }
        }
    }
}

    fn compiler_cell_install_globe(evaluator: &mut Evaluator, entries: &Value) {
        evaluator.runtime_call("rbel-bind", vec![symbol("globe"), entries.clone()]).unwrap();
    }
    fn compiler_cell_rows(length: usize, position: usize) -> (Value, Value) {
        let target = Value::pair(symbol("lookup-target"), list([symbol("original-payload")]));
        let entries = list((1..=length).map(|index| {
            if index == position { target.clone() }
            else { Value::pair(symbol(&format!("filler-{index}")), Value::Nil) }
        }));
        (entries, target)
    }
    fn compiler_cell_compare_original(evaluator: &mut Evaluator, key: Value, entries: Value, fuel: Value) {
        let args = [key, entries, fuel];
        let actual = public_plan_cell(evaluator, &args);
        let original = reference_public_plan_cell(evaluator, &args);
        match (actual, original) {
            (Ok(actual), Ok(original)) => assert!(identical(&actual, &original)),
            (Err(actual), Err(original)) => assert_eq!(actual, original),
            _ => panic!("indexed helper and original generated Bel disagree"),
        }
    }

    fn compiler_cell_compare_guarded_error(evaluator: &mut Evaluator, key: Value, entries: Value, fuel: Value, budget: bool) {
        let formatting = evaluator.formatting;
        evaluator.formatting = true;
        let args = [key, entries, fuel];
        let actual = public_plan_cell(evaluator, &args);
        let original = reference_public_plan_cell(evaluator, &args);
        evaluator.formatting = formatting;
        match (actual, original) {
            (Err(actual), Err(original)) => {
                assert_eq!(actual, original);
                if budget { assert_eq!(actual, "public-plan-lookup-budget"); }
            }
            _ => panic!("expected matching original bounded error Results"),
        }
    }

    #[test]
    fn compiler_cell_index_preserves_first_cell_positions_payload_and_permissive_rows() {
        let mut evaluator = evaluator();
        let first = Value::pair(symbol("target"), list([symbol("live-payload")]));
        let second = Value::pair(symbol("target"), symbol("duplicate"));
        let non_symbol = Value::pair(Value::Character('x'), symbol("character-payload"));
        let last = Value::pair(symbol("last"), symbol("last-payload"));
        let entries = list([first.clone(), Value::Nil, non_symbol.clone(), second, last.clone()]);
        compiler_cell_install_globe(&mut evaluator, &entries);
        assert!(identical(&evaluator.public_cell(&symbol("target"), &entries).unwrap(), &first));
        assert_eq!(evaluator.public_cells.as_ref().unwrap().extent, 5);
        assert!(identical(&evaluator.compiler_public_cell(&symbol("target"), &entries, 5).unwrap(), &first));
        assert!(evaluator.compiler_public_cell(&symbol("last"), &entries, 4).is_none());
        assert!(identical(&evaluator.compiler_public_cell(&symbol("last"), &entries, 5).unwrap(), &last));
        let returned = public_plan_cell(&mut evaluator, &[symbol("target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone)]).unwrap();
        assert!(identical(&returned, &first));
        assert!(identical(&cdr(&returned).unwrap(), &cdr(&first).unwrap()));
        compiler_cell_compare_original(&mut evaluator, Value::Character('x'), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
        compiler_cell_compare_original(&mut evaluator, symbol("missing"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
        for value in [entries, first, non_symbol, last] {
            let Value::Pair(pair) = value else { unreachable!() };
            assert!(!pair.compiled_syntax.get() && !pair.public_syntax.get(), "index reads must not protect user data");
        }
    }

    #[test]
    fn compiler_cell_index_cold_long_lookup_never_builds_and_ordinary_lookup_upgrades() {
        let mut evaluator = evaluator();
        let (entries, target) = compiler_cell_rows(600, 450);
        compiler_cell_install_globe(&mut evaluator, &entries);
        evaluator.public_cells = None;
        for _ in 0..4 {
            assert!(evaluator.compiler_public_cell(&symbol("lookup-target"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
            let actual = public_plan_cell(&mut evaluator, &[symbol("lookup-target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone)]).unwrap();
            assert!(identical(&actual, &target));
            assert!(evaluator.public_cells.is_none(), "no speculative512-node rescan or partial cache");
        }
        assert!(identical(&evaluator.public_cell(&symbol("lookup-target"), &entries).unwrap(), &target));
        assert_eq!(evaluator.public_cells.as_ref().unwrap().extent, 600);
        assert!(identical(&evaluator.compiler_public_cell(&symbol("lookup-target"), &entries, PUBLIC_LOOKUP_LIMIT).unwrap(), &target));
        assert!(evaluator.compiler_public_cell(&symbol("missing"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
    }

    #[test]
    fn compiler_cell_index_preserves_exact_last_hit_and_end_at_limit_miss() {
        let mut evaluator = evaluator();
        for (length, position) in [(PUBLIC_LOOKUP_LIMIT, PUBLIC_LOOKUP_LIMIT),
            (PUBLIC_LOOKUP_LIMIT + 1, PUBLIC_LOOKUP_LIMIT),
            (PUBLIC_LOOKUP_LIMIT + 1, PUBLIC_LOOKUP_LIMIT + 1)] {
            let (entries, target) = compiler_cell_rows(length, position);
            compiler_cell_install_globe(&mut evaluator, &entries);
            assert!(identical(&evaluator.public_cell(&symbol("lookup-target"), &entries).unwrap(), &target));
            assert_eq!(evaluator.compiler_public_cell(&symbol("lookup-target"), &entries, PUBLIC_LOOKUP_LIMIT).is_some(), position <= PUBLIC_LOOKUP_LIMIT);
            assert_eq!(evaluator.compiler_public_cell(&symbol("missing"), &entries, PUBLIC_LOOKUP_LIMIT).is_some(), length <= PUBLIC_LOOKUP_LIMIT);
            if position > PUBLIC_LOOKUP_LIMIT {
                compiler_cell_compare_guarded_error(&mut evaluator, symbol("lookup-target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone), true);
                let mut normal = self::evaluator();
                compiler_cell_compare_original(&mut normal, symbol("lookup-target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            } else {
                compiler_cell_compare_original(&mut evaluator, symbol("lookup-target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            }
            if length > PUBLIC_LOOKUP_LIMIT {
                compiler_cell_compare_guarded_error(&mut evaluator, symbol("missing"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone), true);
                let mut normal = self::evaluator();
                compiler_cell_compare_original(&mut normal, symbol("missing"), entries, PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            } else {
                compiler_cell_compare_original(&mut evaluator, symbol("missing"), entries, PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            }
        }
    }

    #[test]
    fn compiler_cell_index_invalidates_values_keys_spines_and_root_replacement() {
        let mut evaluator = evaluator();
        let first = Value::pair(symbol("first"), symbol("old-value"));
        let second = Value::pair(symbol("second"), symbol("other-value"));
        let entries = list([first.clone(), second.clone()]);
        compiler_cell_install_globe(&mut evaluator, &entries);
        evaluator.public_cell(&symbol("first"), &entries).unwrap();
        evaluator.runtime_call("xdr", vec![first.clone(), symbol("new-value")]).unwrap();
        assert!(evaluator.compiler_public_cell(&symbol("first"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
        assert!(identical(&evaluator.public_cell(&symbol("first"), &entries).unwrap(), &first));
        assert!(identical(&cdr(&evaluator.compiler_public_cell(&symbol("first"), &entries, PUBLIC_LOOKUP_LIMIT).unwrap()).unwrap(), &symbol("new-value")));
        evaluator.runtime_call("xar", vec![first.clone(), symbol("renamed")]).unwrap();
        assert!(evaluator.compiler_public_cell(&symbol("first"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
        assert!(matches!(evaluator.public_cell(&symbol("first"), &entries), Some(Value::Nil)));
        assert!(identical(&evaluator.compiler_public_cell(&symbol("renamed"), &entries, PUBLIC_LOOKUP_LIMIT).unwrap(), &first));
        evaluator.runtime_call("xdr", vec![entries.clone(), Value::Nil]).unwrap();
        assert!(evaluator.compiler_public_cell(&symbol("second"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
        assert!(matches!(evaluator.public_cell(&symbol("second"), &entries), Some(Value::Nil)));
        assert_eq!(evaluator.public_cells.as_ref().unwrap().extent, 1);
        // A direct private root replacement also invalidates identity, even if
        // expansion_revision has not changed (ordinary language bind increments it).
        let replacement = list([second.clone()]);
        let revision = evaluator.expansion_revision;
        evaluator.globals.insert("globe".into(), replacement.clone());
        assert_eq!(evaluator.expansion_revision, revision);
        assert!(evaluator.compiler_public_cell(&symbol("second"), &replacement, PUBLIC_LOOKUP_LIMIT).is_none());
        assert!(identical(&evaluator.public_cell(&symbol("second"), &replacement).unwrap(), &second));
        assert!(evaluator.compiler_public_cell(&symbol("renamed"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
    }

    #[test]
    fn compiler_cell_index_declines_malformed_cyclic_and_alternate_operands() {
        let mut evaluator = evaluator();
        let first = Value::pair(symbol("target"), symbol("kept"));
        let malformed = list([first.clone(), symbol("malformed-row")]);
        let improper = Value::pair(first.clone(), symbol("dotted-tail"));
        let cycle = Value::pair(first.clone(), Value::Nil);
        let Value::Pair(link) = &cycle else { unreachable!() };
        link.borrow_mut().1 = cycle.clone();
        for entries in [malformed, improper, cycle.clone(), Value::Stream(0)] {
            compiler_cell_install_globe(&mut evaluator, &entries);
            assert!(evaluator.public_cell(&symbol("target"), &entries).is_none());
            assert!(evaluator.compiler_public_cell(&symbol("target"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
            // Preserve positive-before-malformed behavior in the intentionally
            // corrupt current globe, without invoking an unrelated formatter.
            compiler_cell_compare_original(&mut evaluator, symbol("target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            // The original formatter itself loops on a cyclic current globe.
            // Its existing reentrant guard isolates the exact bounded Result.
            compiler_cell_compare_guarded_error(&mut evaluator, symbol("missing"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone), identical(&entries, &cycle));
            // Rebinding even the original globe leaves compiler epochs stale.
            // A fresh initialized evaluator keeps the normal formatter attached
            // while receiving this IDENTICAL malformed/cyclic alternate operand.
            let mut normal = self::evaluator();
            compiler_cell_compare_original(&mut normal, symbol("missing"), entries, PUBLIC_LOOKUP_FUEL.with(Clone::clone));
        }
        link.borrow_mut().1 = Value::Nil;
        let (entries, target) = compiler_cell_rows(480, 450);
        compiler_cell_install_globe(&mut evaluator, &entries);
        evaluator.public_cell(&symbol("lookup-target"), &entries).unwrap();
        let alternate = list(std::iter::repeat_n(Value::Nil, PUBLIC_LOOKUP_LIMIT));
        let shorter = list(std::iter::repeat_n(Value::Nil, 32));
        assert!(!PUBLIC_LOOKUP_FUEL.with(|fuel| identical(&alternate, fuel)));
        compiler_cell_compare_original(&mut evaluator, symbol("lookup-target"), entries.clone(), alternate);
        compiler_cell_compare_guarded_error(&mut evaluator, symbol("lookup-target"), entries.clone(), shorter.clone(), true);
        let mut normal = self::evaluator();
        compiler_cell_compare_original(&mut normal, symbol("lookup-target"), entries.clone(), shorter);
        let other_entries = list([target]);
        assert!(evaluator.compiler_public_cell(&symbol("lookup-target"), &other_entries, PUBLIC_LOOKUP_LIMIT).is_none());
        compiler_cell_compare_original(&mut evaluator, symbol("lookup-target"), other_entries, PUBLIC_LOOKUP_FUEL.with(Clone::clone));
    }

    fn reduce_plan(evaluator: &Evaluator) -> Plan {
        let Value::Closure(closure) = &evaluator.globals["reduce"] else { unreachable!() };
        let plan = closure.aot.get().expect("canonical reduce must attach");
        assert_eq!(plan.dependencies, evaluator.compiler_dependencies());
        plan
    }

    #[test]
    fn bounded_reduce_join_identity_freshness_and_interpreter_parity() {
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let tail = Value::pair(symbol("tail"), symbol("dotted"));
        for count in 0..=4 {
            let mut items = vec![symbol("a"); count];
            if count > 0 { items[count - 1] = tail.clone(); }
            let input = list(items);
            let args = vec![Value::Primitive(Primitive::Join), input];
            let Some(Step::Done(result)) = (plan.code)(&mut evaluator, &args).unwrap() else { panic!("declined {count}") };
            let Value::Closure(closure) = evaluator.globals["reduce"].clone() else { unreachable!() };
            closure.aot.set(None);
            let expected = evaluator.runtime_call("reduce", args.clone()).unwrap();
            closure.aot.set(Some(plan));
            assert!(same_syntax(&result, &expected));
            if count == 0 { assert!(matches!(result, Value::Nil)); continue; }
            let mut last = result.clone();
            for _ in 1..count { last = cdr(&last).unwrap(); }
            assert!(identical(&last, &tail));
            let Some(Step::Done(again)) = (plan.code)(&mut evaluator, &args).unwrap() else { unreachable!() };
            assert_eq!(identical(&result, &again), count == 1);
        }
    }

    #[test]
    fn bounded_reduce_join_declines_bound_malformed_cycles_and_nonjoin() {
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let cycle = Value::pair(symbol("a"), Value::Nil);
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
        for input in [list((0..5).map(|_| symbol("a"))), symbol("atom"),
                      Value::pair(symbol("a"), symbol("dotted")), cycle] {
            assert!((plan.code)(&mut evaluator, &[Value::Primitive(Primitive::Join), input]).unwrap().is_none());
        }
        assert!((plan.code)(&mut evaluator, &[Value::Primitive(Primitive::Car), Value::Nil]).unwrap().is_none());
        crate::assert_value(&evaluator.runtime_call("reduce", vec![Value::Primitive(Primitive::Join),
            list((0..5).map(|_| symbol("a")))]).unwrap(), "(a a a a . a)");
    }

    #[test]
    fn bounded_reduce_join_callback_order_and_once_only_error() {
        let mut evaluator = evaluator();
        let form = Reader::new("(let counter (join nil nil) (let result (reduce (fn (a b) (let ignored (xdr counter (join a (cdr counter))) (join a b))) '(a b c)) (list result (cdr counter))))").read_one().unwrap();
        crate::assert_value(&evaluator.runtime_form(form).unwrap(), "((a b . c) (a b))");
        // Capture a mutable cell without installing or changing any global.
        let setup = Reader::new("(let counter (join nil nil) (list counter (fn (a b) (let ignored (xdr counter (join a (cdr counter))) (err 'stop)))))").read_one().unwrap();
        let values = proper_list(evaluator.runtime_form(setup).unwrap()).unwrap();
        let error = evaluator.runtime_call("reduce", vec![values[1].clone(), list([symbol("a"), symbol("b"), symbol("c")])]).err().expect("callback must fail");
        assert!(error.contains("stop"));
        crate::assert_value(&cdr(&values[0]).unwrap(), "(b)");
    }

    #[test]
    fn bounded_reduce_join_if_descriptor_and_registry_optional_reattachment() {
        for registry in [false, true] {
            let mut evaluator = evaluator();
            reduce_plan(&evaluator);
            if registry {
                let old = evaluator.globals["bootstrap-primitives"].clone();
                let replacement = evaluator.globals["no"].clone();
                evaluator.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
                    Value::pair(Value::pair(symbol("bootstrap-expand-if"), replacement), old)]).unwrap();
            } else {
                evaluator.runtime_call("rbel-bind", vec![symbol("if"), Value::Nil]).unwrap();
            }
            assert!(!canonical_private_if(&evaluator));
            assert!(attach(&mut evaluator, true));
            let Value::Closure(reduce) = &evaluator.globals["reduce"] else { unreachable!() };
            assert!(reduce.aot.get().is_none());
            let Value::Closure(no) = &evaluator.globals["no"] else { unreachable!() };
            assert_eq!(no.aot.get().unwrap().dependencies, evaluator.compiler_dependencies());
        }
    }

    #[test]
    fn bounded_reduce_join_rebindings_invalidate_and_refuse_reattach() {
        for name in ["no", "pair", "bootstrap-expand-if", "join"] {
            let mut evaluator = evaluator();
            let plan = reduce_plan(&evaluator);
            evaluator.runtime_call("rbel-bind", vec![symbol(name), Value::Nil]).unwrap();
            assert_ne!(plan.dependencies, evaluator.compiler_dependencies());
            assert!(!attach(&mut evaluator, true), "{name}");
        }
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let registry = evaluator.globals["bootstrap-primitives"].clone();
        evaluator.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
            Value::pair(Value::pair(symbol("join"), evaluator.globals["no"].clone()), registry)]).unwrap();
        assert_ne!(plan.dependencies, evaluator.compiler_dependencies());
        assert!(!attach(&mut evaluator, true));
    }

}

#[cfg(all(test, rbel_startup_images))]
mod binary_equality_tests {
    use super::*;
    use crate::{Reader, eval::{Scope, symbol}};

    fn parse(source: &str) -> Value { Reader::new(source).read_one().unwrap() }
    fn enabled() -> bool {
        NATIVE.iter().any(|entry| entry.0 == "=" && entry.4.is_some())
            && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }
    fn attempt(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
        let code = NATIVE.iter().find(|entry| entry.0 == "=").unwrap().4.unwrap();
        code(e, args)
    }
    fn kernel(e: &mut Evaluator, left: Value, right: Value, fuel: usize) -> Result<Value> {
        e.runtime_call("bootstrap-binary-equal", vec![left, right, Value::Nil,
            list(std::iter::repeat_n(Value::Nil, fuel))])
    }
    fn kernel_evaluator() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let source = include_str!("../../areas/rbel/bootstrap-optimizer.bel");
        let tail = source.split_once("(def bootstrap-binary-equal ").unwrap().1;
        let definition = format!("(def bootstrap-binary-equal {tail}");
        let form = Reader::new(&definition).read_form(0).unwrap();
        e.runtime_form(form).unwrap();
        e
    }

    #[test]
    fn binary_equal_kernel_proper_dotted_atoms_and_fuel() {
        let mut e = kernel_evaluator();
        for (left, right, expected) in [
            ("nil", "nil", "(t)"), ("a", "a", "(t)"), ("a", "b", "(nil)"),
            ("(a (b . c))", "(a (b . c))", "(t)"),
            ("(a . b)", "(a . c)", "(nil)"),
            ("(a)", "a", "(nil)"), ("a", "(a)", "(nil)"),
        ] {
            crate::assert_value(&kernel(&mut e, parse(left), parse(right), 512).unwrap(), expected);
        }
        crate::assert_value(&kernel(&mut e, symbol("a"), symbol("b"), 0).unwrap(), "nil");
        let mut deep = Value::Nil;
        for _ in 0..300 { deep = Value::pair(deep, Value::Nil); }
        crate::assert_value(&kernel(&mut e, deep.clone(), deep, 512).unwrap(), "nil");
    }

    #[test]
    fn binary_equal_cycles_decline_without_identity_success_and_compare_cars_first() {
        let mut e = kernel_evaluator();
        let left = Value::pair(symbol("left"), Value::Nil);
        let right = Value::pair(symbol("right"), Value::Nil);
        let (Value::Pair(a), Value::Pair(b)) = (&left, &right) else { unreachable!() };
        a.borrow_mut().1 = left.clone();
        b.borrow_mut().1 = right.clone();
        crate::assert_value(&kernel(&mut e, left.clone(), left.clone(), 32).unwrap(), "nil");
        crate::assert_value(&kernel(&mut e, left.clone(), right.clone(), 32).unwrap(), "(nil)");
        a.borrow_mut().1 = Value::Nil;
        b.borrow_mut().1 = Value::Nil;
        a.borrow_mut().0 = left.clone();
        b.borrow_mut().0 = right.clone();
        a.borrow_mut().1 = symbol("first");
        b.borrow_mut().1 = symbol("second");
        crate::assert_value(&kernel(&mut e, left.clone(), right.clone(), 32).unwrap(), "nil");
        a.borrow_mut().0 = Value::Nil;
        b.borrow_mut().0 = Value::Nil;
    }

    #[test]
    fn binary_equal_optional_adapter_opaque_pairs_arity_and_data_identity() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert!(e.trusted_bundled_dependencies_current());
        let Value::Closure(equal) = &e.globals["="] else { unreachable!() };
        let plan = equal.aot.get().expect("original private equality must attach");
        assert_eq!(plan.arity, (2, 2));
        assert_eq!(plan.dependencies, e.compiler_dependencies());
        let payload = parse("(a . b)");
        let before = payload.clone();
        assert!(matches!(attempt(&mut e, &[payload.clone(), payload.clone()]).unwrap(), Some(Step::Done(_))));
        assert!(identical(&payload, &before));
        crate::assert_value(&payload, "(a . b)");
        for args in [vec![], vec![symbol("a")], vec![symbol("a"), symbol("a"), symbol("a")]] {
            assert!(attempt(&mut e, &args).unwrap().is_none());
            crate::assert_value(&e.runtime_call("=", args).unwrap(), "t");
        }
        let closure = e.runtime_form(parse("(fn () 'opaque)")).unwrap();
        for opaque in [closure, Value::Primitive(Primitive::Id)] {
            assert!(attempt(&mut e, &[opaque.clone(), opaque.clone()]).unwrap().is_none());
            assert_eq!(e.runtime_call("=", vec![opaque.clone(), opaque.clone()]).err().unwrap(), "expected a pair");
            assert!(matches!(attempt(&mut e, &[opaque, symbol("atom")]).unwrap(), Some(Step::Done(Value::Nil))));
        }
    }

    #[test]
    fn binary_equal_seal_never_renews_on_rebind_restore_or_generic_decode() {
        if !enabled() { return; }
        for name in ["and", "if", "quote", "fn", "apply", "atom", "map", "all", "some", "unrelated-probe"] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            assert!(e.trusted_bundled_dependencies_current());
            let original = e.globals.get(name).cloned();
            e.globals.insert(name.into(), Value::Nil);
            e.activate_bundled_compiler(false);
            assert!(attempt(&mut e, &[symbol("a"), symbol("a")]).unwrap().is_none(), "{name}");
            if let Some(original) = original { e.globals.insert(name.into(), original); }
            e.activate_bundled_compiler(false);
            assert!(!e.trusted_bundled_dependencies_current(), "{name}");
            assert!(attempt(&mut e, &[symbol("a"), symbol("a")]).unwrap().is_none());
            if name != "unrelated-probe" {
                let Value::Closure(reader) = &e.globals["rbel/reader-form"] else { unreachable!() };
                assert_eq!(reader.aot.get().unwrap().dependencies, e.compiler_dependencies(),
                    "unrelated reader plan lost after restoring {name}");
            }
        }
        let e = Evaluator::for_stdin_document().unwrap();
        let bytes = e.encode_startup(&Value::Nil).unwrap();
        let (mut decoded, _) = Evaluator::decode_startup(crate::source::Document::stdin().unwrap(), &bytes).unwrap();
        decoded.activate_bundled_compiler(false);
        assert!(decoded.trusted_bundled_dependencies.is_none());
        assert!(attempt(&mut decoded, &[symbol("a"), symbol("a")]).unwrap().is_none());
    }

    #[test]
    fn binary_equal_finite_depth_boundary_matches_original_or_records_divergence() {
        if !enabled() { return; }
        let mut candidate = Evaluator::for_stdin_document().unwrap();
        let mut original = Evaluator::for_stdin_document().unwrap();
        original.trusted_bundled_dependencies = None;
        for depth in [1, 8, 32, 64, 128, 255, 300, 400, 500, 511, 512, 600] {
            let mut tree = Value::Nil;
            for _ in 0..depth { tree = Value::pair(tree, Value::Nil); }
            let expected = original.runtime_call("=", vec![tree.clone(), tree.clone()]);
            let actual = candidate.runtime_call("=", vec![tree.clone(), tree]);
            let outcome = |result: &Result<Value>| match result {
                Ok(_) => "value".to_string(), Err(error) => format!("error: {error}"),
            };
            eprintln!("finite equality depth {depth}: original={}, candidate={}", outcome(&expected), outcome(&actual));
            match (expected, actual) {
                (Ok(expected), Ok(actual)) => {
                    crate::assert_value(&expected, "t");
                    crate::assert_value(&actual, "t");
                }
                (Err(expected), Err(actual)) => assert_eq!(expected, actual),
                _ => panic!("finite equality depth boundary diverged at {depth}; preserve observation before changing policy"),
            }
        }
    }

    #[test]
    fn binary_equal_long_text_matches_reference_around_fuel_boundary() {
        if !enabled() { return; }
        let mut candidate = Evaluator::for_stdin_document().unwrap();
        let mut original = Evaluator::for_stdin_document().unwrap();
        original.trusted_bundled_dependencies = None;
        for length in [200, 255, 256, 300, 400, 500, 511, 512, 600, 800] {
            let text = "x".repeat(length);
            let left = parse(&format!("\"{text}\""));
            for suffix in ["", "y"] {
                let right = parse(&format!("\"{text}{suffix}\""));
                let expected = original.runtime_call("=", vec![left.clone(), right.clone()]);
                let actual = candidate.runtime_call("=", vec![left.clone(), right]);
                match (expected, actual) {
                    (Ok(expected), Ok(actual)) => assert!(identical(&expected, &actual), "length {length}, suffix {suffix:?}"),
                    (Err(expected), Err(actual)) => assert_eq!(expected, actual),
                    _ => panic!("equality outcome changed for length {length}, suffix {suffix:?}"),
                }
            }
        }
    }

    #[test]
    fn binary_equal_bundled_macro_shapes_and_protected_descriptor_writes() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (name, tag) in [("and", "mac"), ("if", "static-mac"), ("quote", "static-mac"), ("fn", "static-mac"), ("apply", "mac")] {
            let fields = super::super::super::proper_list(e.globals[name].clone()).unwrap();
            crate::assert_value(&fields[0], "lit");
            crate::assert_value(&fields[1], tag);
            assert_eq!(fields.len(), 3);
            if name == "and" { assert!(matches!(&fields[2], Value::Closure(_))); }
        }
        let descriptor = e.globals["and"].clone();
        e.call(Value::Primitive(Primitive::Xdr), vec![descriptor, Value::Nil], &Scope::default(), 0).unwrap();
        assert!(!e.trusted_bundled_dependencies_current());
        assert!(attempt(&mut e, &[symbol("a"), symbol("a")]).unwrap().is_none());
    }
}

#[cfg(test)]
mod planner_decline_tests {
    use super::*;
    use crate::{Pair, Reader, eval::{Scope, symbol, proper_list}};

    fn parse(text: &str) -> Value { Reader::new(text).read_one().unwrap() }
    fn helper(name: &str) -> Option<PublicLowerer> {
        PLANNER_DECLINE_TEST_HELPERS.iter()
            .find_map(|&(key, code)| (key == name).then_some(code))
    }
    fn evaluator() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.load_repl().unwrap();
        e
    }
    fn current_cycle(e: &mut Evaluator) -> (Value, Rc<Pair>) {
        let previous = e.globals["globe"].clone();
        let row = Value::pair(symbol("target"), symbol("kept"));
        let cycle = Value::pair(row, Value::Nil);
        let Value::Pair(link) = &cycle else { unreachable!() };
        link.borrow_mut().1 = cycle.clone();
        let link = link.clone();
        e.runtime_call("rbel-bind", vec![symbol("globe"), cycle]).unwrap();
        e.public_cells = None;
        (previous, link)
    }
    fn restore(e: &mut Evaluator, previous: Value, link: Rc<Pair>) {
        e.globals.insert("globe".into(), previous);
        link.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn planner_decline_exact_cyclic_current_globe_shared_512_normal_formatter() {
        let Some(cell) = helper("public-plan-cell") else { return; };
        let mut e = evaluator();
        assert!(!e.formatting);
        assert!(e.has_printer_bindings());
        let (previous, link) = current_cycle(&mut e);
        let globe = e.globals["globe"].clone();
        let fuel = PUBLIC_LOOKUP_FUEL.with(Clone::clone);
        assert_eq!(proper_list(fuel.clone()).unwrap().len(), 512);
        eprintln!("PLANNER_DECLINE normal_lookup spine_cells=1 cyclic_current_globe=true key=missing shared_fuel=512 formatting=false");
        let result = cell(&mut e, &[symbol("missing"), globe, fuel]);
        restore(&mut e, previous, link);
        assert_eq!(result.err().as_deref(), Some("public-plan-lookup-budget"));
        assert!(!e.formatting);
    }

    #[test]
    fn planner_decline_lookup_success_absence_and_finite_budget_controls() {
        let Some(cell) = helper("public-plan-cell") else { return; };
        let mut e = evaluator();
        let target = Value::pair(symbol("target"), symbol("kept"));
        let entries = list([Value::pair(symbol("other"), Value::Nil), target.clone()]);
        let fuel = PUBLIC_LOOKUP_FUEL.with(Clone::clone);
        assert!(identical(&cell(&mut e, &[symbol("target"), entries.clone(), fuel.clone()]).unwrap(), &target));
        crate::assert_value(&cell(&mut e, &[symbol("missing"), entries.clone(), fuel]).unwrap(), "nil");
        let result = cell(&mut e, &[symbol("target"), entries, list([Value::Nil])]);
        assert_eq!(result.err().as_deref(), Some("public-plan-lookup-budget"));
    }

    #[test]
    fn planner_decline_nested_region_budgets_never_enter_cyclic_globe_printer() {
        let (Some(contains), Some(fresh)) = (helper("public-region-contains"), helper("public-region-fresh")) else { return; };
        let mut e = evaluator();
        assert!(!e.formatting);
        assert!(e.has_printer_bindings());
        let (previous, link) = current_cycle(&mut e);
        // Contains enters its recursive car arm before that nested call exhausts.
        let contains_result = contains(&mut e, &[symbol("needle"), parse("(left . right)"), list([Value::Nil])]);
        // Fresh first finds the name, then exhausts in its own recursive call.
        let fresh_result = fresh(&mut e, &[symbol("needle"), symbol("needle"), list([Value::Nil])]);
        restore(&mut e, previous, link);
        assert_eq!(contains_result.err().as_deref(), Some("public-region-budget"));
        assert_eq!(fresh_result.err().as_deref(), Some("public-region-budget"));
        assert!(!e.formatting);
        crate::assert_value(&contains(&mut e, &[symbol("needle"), parse("(left needle)"), PUBLIC_LOOKUP_FUEL.with(Clone::clone)]).unwrap(), "t");
        crate::assert_value(&contains(&mut e, &[symbol("needle"), parse("(quote needle)"), PUBLIC_LOOKUP_FUEL.with(Clone::clone)]).unwrap(), "nil");
        crate::assert_value(&fresh(&mut e, &[symbol("needle"), symbol("other"), PUBLIC_LOOKUP_FUEL.with(Clone::clone)]).unwrap(), "needle");
    }

    #[test]
    fn planner_decline_does_not_bypass_ordinary_user_error_formatting() {
        let mut e = evaluator();
        let value = parse("(ordinary error-payload)");
        let expected = e.format_value(value.clone()).unwrap();
        assert_eq!(e.error_text(value), expected);

        let hits = list([Value::Nil]);
        let mut scope = Scope::default();
        scope.insert("printer-hits".into(), hits.clone());
        let printer = e.eval(parse(
            "(fn (message) (let changed (xdr printer-hits (join message (cdr printer-hits))) \"formatted-user-error\"))",
        ), &scope, 0).unwrap();
        e.globals.insert("rbel/print-text".into(), printer);
        let user = e.runtime_form(parse("(err 'ordinary-user-error)"));
        assert_eq!(user.err().as_deref(), Some("formatted-user-error"));
        crate::assert_value(&cdr(&hits).unwrap(), "(ordinary-user-error)");
        assert!(!e.formatting);

        // Exercise a real generated ordinary static err arm as well. Its
        // source remains on the printer path, unlike the planner-only context.
        if let Some(code) = NATIVE.iter().find_map(|entry|
            (entry.0 == "bootstrap-expand-fn").then_some(entry.4).flatten())
        {
            let result = code(&mut e, &[Value::Character('x'), Value::Nil]);
            assert_eq!(result.err().as_deref(), Some("formatted-user-error"));
            crate::assert_value(&cdr(&hits).unwrap(), "(invalid-bootstrap-parameters ordinary-user-error)");
            assert!(!e.formatting);
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn compiler_callee_pair_budget_preserves_order_and_opaque_syntax() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let fuel = list(std::iter::repeat_n(Value::Nil, 512));
    let syntax = parse("((rbel-region-dispatch first context args)
                         (quote (rbel-region-dispatch hidden context args))
                         (lit opaque (rbel-region-dispatch hidden-too context args))
                         (rbel-region-dispatch second context args)
                         (rbel-region-dispatch first context args))");
    let result = public_region_callees(&mut evaluator, &[syntax, Value::Nil, fuel.clone()]).unwrap();
    assert!(same_syntax(&car(&result).unwrap(), &parse("(second first)")));
    for count in [511, 512, 513] {
        let spine = list(std::iter::repeat_n(super::symbol("ordinary"), count));
        let result = public_region_callees(&mut evaluator, &[spine, Value::Nil, fuel.clone()]).unwrap();
        assert_eq!(matches!(result, Value::Nil), count > 512);
        if count == 512 {
            assert!(matches!(cdr(&result).unwrap(), Value::Nil));
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn compact_region_pattern_preserves_optional_handoff_and_rest_identity() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let scope = super::Scope::default();
    let target = super::symbol("rbel-compiled-target");
    let helper = Value::Primitive(Primitive::RegionBindPrefix);
    let fuel = list(std::iter::repeat_n(Value::Nil, 512));
    let make = |evaluator: &mut Evaluator, pattern: Value, body: Value| {
        let compact = public_region_compact_bind(evaluator, &[pattern.clone(), body.clone(), fuel.clone(), helper.clone()]).unwrap();
        assert!(matches!(compact, Value::Pair(_)), "the compact prefix must be emitted");
        let ordinary = public_region_bind(evaluator, &[pattern, target.clone(), body, fuel.clone()]).unwrap();
        [ordinary, compact].map(|prepared| {
            let factory = list([super::symbol("rbel-closure"), target.clone(), car(&prepared).unwrap()]);
            evaluator.runtime_form(region_prefix_scope(factory, helper.clone())).unwrap()
        })
    };

    let optional = make(&mut evaluator, parse("(first second (o third first))"), super::symbol("third"));
    for (arguments, expected) in [
        (vec![super::symbol("one"), super::symbol("two")], "one"),
        (vec![super::symbol("one"), super::symbol("two"), super::symbol("three")], "three"),
    ] {
        for callable in &optional {
            crate::assert_value(&evaluator.call(callable.clone(), arguments.clone(), &scope, 0).unwrap(), expected);
        }
    }
    let log = list([Value::Nil]);
    evaluator.globals.insert("probe-prefix-formatter".into(), log.clone());
    let formatter = evaluator.runtime_form(parse(
        "(rbel-closure (message)
           ((rbel-closure (ignored) '(\\p)) (xar probe-prefix-formatter message)))",
    )).unwrap();
    evaluator.globals.insert("rbel/print-text".into(), formatter);
    for callable in optional {
        for (arguments, expected) in [
            (vec![super::symbol("one")], "underargs"),
            (vec![Value::Nil, Value::Nil, Value::Nil, Value::Nil], "overargs"),
        ] {
            assert_eq!(evaluator.call(callable.clone(), arguments, &scope, 0).err().unwrap(), "p");
            crate::assert_value(&car(&log).unwrap(), expected);
        }
    }

    let rest = make(&mut evaluator, parse("((first second . tail))"), super::symbol("tail"));
    let shared = parse("(shared tail)");
    let row = Value::pair(super::symbol("one"), Value::pair(super::symbol("two"), shared.clone()));
    for callable in rest {
        let returned = evaluator.call(callable, vec![row.clone()], &scope, 0).unwrap();
        assert!(identical(&returned, &shared));
    }

    let ordinary_and_compact = make(&mut evaluator, parse("((first second))"), super::symbol("first"));
    let closure = evaluator.runtime_form(parse("(rbel-closure nil nil)")).unwrap();
    evaluator.runtime_call("xar", vec![log.clone(), Value::Nil]).unwrap();
    for value in [closure, Value::Primitive(Primitive::Id)] {
        for callable in &ordinary_and_compact {
            let error = evaluator.call(callable.clone(), vec![value.clone()], &scope, 0).err().unwrap();
            assert_eq!(error, "expected a pair");
            assert!(matches!(car(&log).unwrap(), Value::Nil));
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn compact_region_pattern_leaves_fast_library_two_argument_fallback_alone() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let read = |source| crate::Reader::new(source).read_one().unwrap();
    for plan in ["(region-binding-prefix (bind t))", "(region-binding-prefix (unknown))"] {
        crate::assert_value(&evaluator.runtime_call("rbel/fast-library", vec![read(plan), read("(one two)")]).unwrap(), "nil");
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn compact_region_pattern_retains_payload_dispatch_order() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let read = |source| crate::Reader::new(source).read_one().unwrap();
    let pattern = read("(first second)");
    let payload = read("((rbel-region-dispatch first context args)
                          (quote (rbel-region-dispatch hidden context args))
                          (rbel-region-dispatch second context args)
                          (rbel-region-dispatch first context args))");
    let fuel = list(std::iter::repeat_n(Value::Nil, 512));
    let prepared = public_region_compact_bind(&mut evaluator, &[
        pattern.clone(), payload.clone(), fuel.clone(), Value::Primitive(Primitive::RegionBindPrefix),
    ]).unwrap();
    let result = public_region_callees(&mut evaluator, &[car(&prepared).unwrap(), Value::Nil, fuel.clone()]).unwrap();
    assert!(same_syntax(&car(&result).unwrap(), &read("(second first)")));
    crate::assert_value(&public_region_compact_bind(&mut evaluator, &[
        pattern, payload, fuel, Value::Nil,
    ]).unwrap(), "nil");
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn compact_region_pattern_declines_changed_quote_on_restore() {
    if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let read = |source| crate::Reader::new(source).read_one().unwrap();
    assert!(matches!(region_prefix_helper(&mut evaluator, &Value::Nil), Value::Primitive(Primitive::RegionBindPrefix)));
    assert!(matches!(region_prefix_helper(&mut evaluator, &read("(quote)")), Value::Nil));
    let source = evaluator.evaluate_bel(read("(fn (row) (let (first second) row second))")).unwrap();
    let globe = evaluator.globals["globe"].clone();
    let invocation = [source, list([read("(one two)")]), Value::Nil, globe];
    crate::assert_value(&evaluator.fast_library(&invocation).unwrap(), "(two)");
    crate::assert_value(&evaluator.fast_library(&invocation).unwrap(), "(two)");
    let changed = evaluator.runtime_form(read("(rbel-closure (value) (cdr (lit . replaced)))")).unwrap();
    let _ = evaluator.runtime_call("rbel-bind", vec![super::symbol("quote"), changed]).unwrap();
    assert!(matches!(region_prefix_helper(&mut evaluator, &Value::Nil), Value::Nil));
    crate::assert_value(&evaluator.fast_library(&invocation).unwrap(), "nil");
    let image = evaluator.encode_startup(&Value::Nil).unwrap();
    let mut restored = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
    restored.seal_trusted_bundled_dependencies();
    assert!(matches!(region_prefix_helper(&mut restored, &Value::Nil), Value::Nil));

    let prepared = public_region_compact_bind(&mut restored, &[
        read("(first second)"), super::symbol("second"), list(std::iter::repeat_n(Value::Nil, 512)),
        Value::Primitive(Primitive::RegionBindPrefix),
    ]).unwrap();
    let factory = list([
        super::symbol("rbel-closure"), super::symbol("rbel-compiled-target"), car(&prepared).unwrap(),
    ]);
    let callable = restored.runtime_form(region_prefix_scope(factory, Value::Primitive(Primitive::RegionBindPrefix))).unwrap();
    let returned = restored.call(callable, vec![super::symbol("one"), super::symbol("two")],
        &super::Scope::default(), 0).unwrap();
    crate::assert_value(&returned, "two");
}

#[cfg(all(test, rbel_startup_images))]
mod some_no_one_tests {
    use super::*;
    use crate::Reader;

    fn parse(text: &str) -> Value {
        Reader::new(text).read_one().unwrap()
    }

    #[test]
    fn some_no_one_admits_only_its_shape_and_returns_the_live_spine() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(some) = e.globals["some"].clone() else { panic!("private closure") };
        let no = e.globals["no"].clone();
        let atom = e.globals["atom"].clone();
        let use_aot = !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none();
        let plan = some.aot.get();
        assert_eq!(plan.is_some(), use_aot);

        for (text, matches_head) in [("(nil)", true), ("((a))", false)] {
            let input = parse(text);
            let args = [no.clone(), input.clone()];
            let expected = if matches_head { &input } else { &Value::Nil };
            if let Some(plan) = plan {
                let result = (plan.code)(&mut e, &args).unwrap();
                assert!(matches!(result, Some(Step::Done(value)) if identical(&value, expected)));
            }
            let actual = e.runtime_call("some", args.to_vec()).unwrap();
            assert!(identical(&actual, expected));
        }

        let hit = parse("(nil)");
        let longer = parse("(first tail)");
        let actual = e.runtime_call("some", vec![atom.clone(), longer]).unwrap();
        crate::assert_value(&actual, "(first tail)");
        let fallback = parse("((pair) tail)");
        let expected_tail = cdr(&fallback).unwrap();
        let actual = e.runtime_call("some", vec![atom.clone(), fallback]).unwrap();
        assert!(identical(&actual, &expected_tail));

        if let Some(plan) = plan {
            let cyclic = Value::pair(Value::Nil, Value::Nil);
            let Value::Pair(link) = &cyclic else { unreachable!() };
            link.borrow_mut().1 = cyclic.clone();
            for args in [
                vec![no.clone(), Value::Nil], vec![no.clone(), parse("(a b)")],
                vec![no.clone(), parse("(a . b)")], vec![no.clone(), cyclic.clone()],
                vec![no.clone(), atom.clone()], vec![atom, hit], vec![no],
            ] {
                assert!((plan.code)(&mut e, &args).unwrap().is_none());
            }
            link.borrow_mut().1 = Value::Nil;
        }
    }

    #[test]
    fn some_no_one_preserves_effects_rebindings_and_source_edits() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let original_no = e.globals["no"].clone();
        let factory = e.runtime_form(parse(
            "(rbel-closure (trail) (rbel-closure (x) (xdr trail (join x (cdr trail)))))",
        )).unwrap();
        let trail = parse("(before)");
        let callback = e.call(factory, vec![trail.clone()], &crate::eval::Scope::default(), 0).unwrap();
        let input = parse("(changed unused)");
        let result = e.runtime_call("some", vec![callback, input.clone()]).unwrap();
        assert!(identical(&result, &input));
        crate::assert_value(&trail, "(before changed)");

        e.runtime_form(parse("(rbel-bind 'no (rbel-closure (x) x))")).unwrap();
        let result = e.runtime_call("some", vec![original_no.clone(), parse("(nil)")]).unwrap();
        assert!(matches!(result, Value::Nil));

        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(some) = e.globals["some"].clone() else { panic!("private closure") };
        let original_no = e.globals["no"].clone();
        let arm_tail = cdr(&cdr(&cdr(&cdr(&some.body).unwrap()).unwrap()).unwrap()).unwrap();
        Primitive::Xar.call(&mut e, &[arm_tail, parse("(cdr (lit . edited))")]).unwrap();
        let result = e.runtime_call("some", vec![original_no, parse("(nil)")]).unwrap();
        crate::assert_value(&result, "edited");
    }

    #[test]
    fn some_no_one_declines_alternate_installed_predicate() {
        let mut seed = Evaluator::for_stdin_document().unwrap();
        let replacement = seed.runtime_form(parse("(rbel-closure (x) x)")).unwrap();
        seed.globals.insert("no".into(), replacement);
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut alternate = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
        alternate.seal_trusted_bundled_dependencies();
        let Value::Closure(some) = &alternate.globals["some"] else { panic!("private closure") };
        assert!(some.aot.get().is_none());
        let replacement = alternate.globals["no"].clone();
        let result = alternate.runtime_call("some", vec![replacement, parse("(nil)")]).unwrap();
        assert!(matches!(result, Value::Nil));
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn some_no_one_declines_unprotected_predicate_parameter_source() {
    let mut seed = Evaluator::for_stdin_document().unwrap();
    let Value::Closure(no) = seed.globals["no"].clone() else { panic!("private predicate") };
    let Value::Pair(parameters) = &no.parameters else { panic!("parameter spine") };
    parameters.compiled_syntax.set(false);
    // The live public globe is excluded from the compiler protection walk.
    seed.globals.insert("globe".into(), no.parameters.clone());
    let image = seed.encode_startup(&Value::Nil).unwrap();
    let mut alternate = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
    alternate.seal_trusted_bundled_dependencies();
    let Value::Closure(no) = &alternate.globals["no"] else { panic!("restored predicate") };
    assert!(protected_body(&alternate, "no"));
    assert!(!protected_closure_source(no));
    assert!(identical(&no.parameters, &alternate.globals["globe"]));
    if !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
        assert!(no.aot.get().is_some(), "the rest of the regular compiler still attaches");
    }
    let Value::Closure(some) = &alternate.globals["some"] else { panic!("restored private closure") };
    assert!(some.aot.get().is_none(), "private some must decline an unprotected predicate");
}
#[cfg(all(test, rbel_startup_images))]
#[test]
fn bounded_template_matches_ordinary_expansion_and_literal_identity() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    let read = |source: &str| crate::Reader::new(source).read_one().unwrap();
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() {
        assert!(e.fixed_quasiquote.is_none());
        assert!(e.runtime_call("bootstrap-expand-quasiquote", vec![read("(unquote a b)")]).is_err());
        return;
    }
    assert!(e.fixed_quasiquote.is_some());
    for source in ["nil", "leaf", "(outer (unquote (join a b)) . tail)", "(unquote shared)"] {
        let template = read(source);
        let expected_plan = e.fixed_quasiquote.take();
        let ordinary = e.runtime_call("bootstrap-expand-quasiquote", vec![template.clone()]).unwrap();
        e.fixed_quasiquote = expected_plan;
        let fast = e.runtime_call("bootstrap-expand-quasiquote", vec![template]).unwrap();
        assert!(crate::eval::structurally_equal(&ordinary, &fast));
        assert!(identical(&car(&ordinary).unwrap_or(Value::Nil), &car(&fast).unwrap_or(Value::Nil)));
    }
    let plan = e.fixed_quasiquote.as_ref().unwrap();
    let form = Value::pair(symbol("circular"), Value::Nil);
    let Value::Pair(pair) = &form else { unreachable!(); };
    pair.borrow_mut().1 = form.clone();
    assert!(plan.compile_small_template(&form).is_none());
    pair.borrow_mut().1 = Value::Nil;
    assert!(plan.compile_small_template(&read("(unquote a b)")).is_none());
    assert!(e.runtime_call("bootstrap-expand-quasiquote", vec![read("(unquote a b)")]).is_err());
}

#[cfg(all(test, rbel_startup_images))]
mod live_lookup_probe_tests {
    use super::*;

    #[test]
    fn compiled_lookup_reads_live_cells_and_keeps_the_reference_fallback() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(lookup) = &evaluator.globals["lookup"] else { unreachable!() };
        let plan = lookup.aot.get().expect("lookup compiler plan");
        let key = symbol("live-lookup-probe");
        let frame = |marker, cell| list([list([marker, symbol("bind"), cell]), Value::Nil]);
        let marker = evaluator.globals["smark"].clone();
        let in_stack = Value::pair(key.clone(), symbol("dynamic"));
        let decoy = Value::pair(key.clone(), symbol("decoy"));
        let local = Value::pair(key.clone(), symbol("lexical"));
        let global = Value::pair(key.clone(), symbol("global"));
        let valid = frame(marker, in_stack.clone());
        let fake = frame(Value::pair(Value::Nil, Value::Nil), decoy);
        let lexical = list([local.clone()]);
        let globe = list([global.clone()]);
        let run = |e: &mut Evaluator, stack, lexical| (plan.code)(e, &[key.clone(), lexical, stack, globe.clone()]).unwrap();
        assert!(matches!(run(&mut evaluator, list([fake.clone(), valid.clone()]), lexical.clone()),
                         Some(Step::Done(cell)) if identical(&cell, &in_stack)));
        assert!(matches!(run(&mut evaluator, list([fake]), lexical.clone()),
                         Some(Step::Done(cell)) if identical(&cell, &local)));
        assert!(matches!(run(&mut evaluator, Value::Nil, Value::Nil),
                         Some(Step::Done(cell)) if identical(&cell, &global)));
        assert!(run(&mut evaluator, list([valid.clone(), symbol("bad-frame")]), lexical.clone()).is_none());
        let opaque = list([Value::Primitive(Primitive::Id), Value::Nil]);
        assert!(run(&mut evaluator, list([valid, opaque]), lexical.clone()).is_none());
        let Value::Pair(cell) = &local else { unreachable!() };
        cell.borrow_mut().1 = symbol("new-value");
        assert!(matches!(run(&mut evaluator, Value::Nil, lexical),
                         Some(Step::Done(value)) if identical(&value, &local)));
    }
}

// These branches dispatch live evaluator operations. No closure handler or
// fast-library result is learned from a previous evaluation.
enum LiteralCall {
    Primitive(Value),
    Closure([Value; 3]),
}

fn literal_call(value: &Value) -> Option<LiteralCall> {
    if let Some([literal, tag, name]) = fixed_fields::<3>(value) {
        if named(&literal, "lit") && named(&tag, "prim") {
            return Some(LiteralCall::Primitive(name));
        }
    } else if let Some([literal, tag, env, params, body]) = fixed_fields::<5>(value) {
        if named(&literal, "lit") && named(&tag, "clo") {
            return Some(LiteralCall::Closure([env, params, body]));
        }
    }
    None
}

fn no_location(stack: &Value, smark: &Value) -> Option<bool> {
    // The bundled marker is (nil). Match the same first two items as
    // inwhere, including an independently allocated equal marker.
    let [head] = fixed_fields::<1>(smark)?;
    if !matches!(head, Value::Nil) { return None; }
    let top = pair_field(stack, true).ok()?;
    let expression = pair_field(&top, true).ok()?;
    match expression {
        Value::Nil => Some(true),
        Value::Pair(pair) => {
            let fields = pair.borrow();
            if matches!(&fields.0, Value::Closure(_) | Value::Primitive(_)) {
                return None;
            }
            let marker = fixed_fields::<1>(&fields.0).is_some_and(|[head]| matches!(head, Value::Nil));
            Some(!marker || !named(&pair_field(&fields.1, true).ok()?, "loc"))
        }
        _ => None,
    }
}

fn plain_environment(mut value: Value) -> bool {
    for _ in 0..256 {
        let Value::Pair(pair) = value else { return matches!(value, Value::Nil); };
        let (cell, tail) = pair.borrow().clone();
        if !matches!(cell, Value::Pair(_)) { return false; }
        value = tail;
    }
    matches!(value, Value::Nil)
}

fn plain_parameters(value: &Value, vmark: &Value, budget: &mut usize, depth: usize) -> bool {
    let (Some(next), Some(depth)) = (budget.checked_sub(1), depth.checked_sub(1)) else {
        return false;
    };
    *budget = next;
    match value {
        Value::Nil => true,
        Value::Symbol(name) => !matches!(name.as_ref(), "t" | "o" | "apply"),
        Value::Pair(pair) => {
            let fields = pair.borrow();
            if identical(&fields.0, vmark) { return true; }
            if named(&fields.0, "t")
                || matches!(&fields.0, Value::Pair(child) if named(&child.borrow().0, "o"))
            {
                return false;
            }
            plain_parameters(&fields.0, vmark, budget, depth)
                && plain_parameters(&fields.1, vmark, budget, depth)
        }
        _ => false,
    }
}

fn dispatch_step(e: &Evaluator, name: &str, args: Vec<Value>) -> Step {
    Step::Call(e.globals[name].clone(), args)
}

fn builtin_literal(
    evaluator: &Evaluator, call: LiteralCall, args: &[Value],
) -> Step {
    let [_, operands, _, stack, results, machine] = args else { unreachable!() };
    match call {
        LiteralCall::Primitive(name) => dispatch_step(evaluator, "applyprim",
            vec![name, operands.clone(), stack.clone(), results.clone(), machine.clone()]),
        LiteralCall::Closure([env, params, body]) => {
            if plain_environment(env.clone()) && plain_parameters(&params, &evaluator.globals["vmark"], &mut 256, 32) {
                dispatch_step(evaluator, "applyclo",
                    vec![params, operands.clone(), env, body, stack.clone(), results.clone(), machine.clone()])
            } else {
                dispatch_step(evaluator, "rbel/builtin-applylit", args.to_vec())
            }
        }
    }
}

fn try_dispatch_applyf(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    #[cfg(rbel_startup_images)]
    if let Some(action) = try_binding_template(e, args) {
        return Ok(Some(action));
    }
    if !e.trusted_bundled_dependencies_current() || args.len() != 6
        || literal_call(&args[0]).is_none()
    {
        return Ok(None);
    }
    Ok(Some(dispatch_step(e, "applylit", args.to_vec())))
}

fn try_dispatch_applylit(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [target, operands, lexical, stack, results, machine] = args else { return Ok(None); };
    let Some(call) = literal_call(target) else { return Ok(None); };
    if no_location(stack, &e.globals["smark"]) != Some(true) { return Ok(None); }
    let Ok(globe) = pair_field(machine, false).and_then(|tail| pair_field(&tail, true)) else {
        return Ok(None);
    };
    if matches!(call, LiteralCall::Closure(_)) {
        let Ok(pending) = pair_field(machine, true) else { return Ok(None); };
        if matches!(pending, Value::Nil) {
            let fast = e.fast_library(&[target.clone(), operands.clone(), stack.clone(), globe])?;
            if !matches!(fast, Value::Nil) {
                let head = pair_field(&fast, true)?;
                let tail = pair_field(&fast, false)?;
                // The live library was called once. Consume its actual result
                // here, including a control transfer or the original error.
                let step = if matches!(tail, Value::Nil) {
                    dispatch_step(e, "mev",
                        vec![stack.clone(), Value::pair(head, results.clone()), machine.clone()])
                } else if matches!(head, Value::Nil) {
                    dispatch_step(e, "sigerr",
                        vec![pair_field(&tail, true)?, stack.clone(), results.clone(), machine.clone()])
                } else {
                    dispatch_step(e, "applyf",
                        vec![head, pair_field(&tail, true)?, lexical.clone(), stack.clone(), results.clone(), machine.clone()])
                };
                return Ok(Some(step));
            }
        }
    }
    Ok(Some(builtin_literal(e, call, args)))
}

#[cfg(all(test, rbel_startup_images))]
mod literal_dispatch_probe_tests {
    use super::*;

    #[test]
    fn compiled_dispatch_preserves_live_handlers_and_leaves_location_calls_in_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(applyf) = &e.globals["applyf"] else { unreachable!() };
        let entry = applyf.aot.get().expect("applyf compiler plan");
        let Value::Closure(applylit) = &e.globals["applylit"] else { unreachable!() };
        let dispatch = applylit.aot.get().expect("applylit compiler plan");
        let prim = list([symbol("lit"), symbol("prim"), symbol("car")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let mut args = [prim, Value::Nil, Value::Nil, Value::Nil, Value::Nil, machine.clone()];
        let Some(Step::Call(target, arguments)) = (entry.code)(&mut e, &args).unwrap() else {
            panic!("expected live literal handoff");
        };
        assert!(identical(&target, &e.globals["applylit"]));
        assert!(identical(&arguments[5], &machine));
        let Some(Step::Call(target, arguments)) = (dispatch.code)(&mut e, &args).unwrap() else {
            panic!("expected live primitive handoff");
        };
        assert!(identical(&target, &e.globals["applyprim"]));
        assert!(identical(&arguments[4], &machine));

        let marker = list([Value::Nil]);
        assert!(!identical(&marker, &e.globals["smark"]));
        args[3] = list([list([list([marker, symbol("loc"), symbol("a")]), Value::Nil])]);
        assert!((dispatch.code)(&mut e, &args).unwrap().is_none());

        let params = list([symbol("x")]);
        let env = list([Value::pair(symbol("y"), symbol("outer"))]);
        let body = symbol("x");
        args[0] = list([symbol("lit"), symbol("clo"), env.clone(), params.clone(), body.clone()]);
        args[3] = Value::Nil;
        args[5] = list([list([symbol("pending")]), e.globals["globe"].clone()]);
        let Some(Step::Call(target, arguments)) = (dispatch.code)(&mut e, &args).unwrap() else {
            panic!("expected live closure handoff");
        };
        assert!(identical(&target, &e.globals["applyclo"]));
        assert!(identical(&arguments[0], &params));
        assert!(identical(&arguments[2], &env));
        assert!(identical(&arguments[3], &body));
        assert!(identical(&arguments[6], &args[5]));

        let typed = list([list([symbol("t"), symbol("x"), symbol("pair")])]);
        args[0] = list([symbol("lit"), symbol("clo"), env, typed, body]);
        let Some(Step::Call(target, _)) = (dispatch.code)(&mut e, &args).unwrap() else {
            panic!("expected fallback to canonical literal dispatcher");
        };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
    }
}

fn ordinary_call_operator(value: &Value) -> bool {
    match literal_call(value) {
        Some(LiteralCall::Closure(_)) => true,
        Some(LiteralCall::Primitive(name)) => !named(&name, "load"),
        None => false,
    }
}

fn try_call_source_adapter(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() || args.len() != 5 { return Ok(None); }
    let Ok(operator) = pair_field(&args[3], true) else { return Ok(None); };
    if !ordinary_call_operator(&operator) { return Ok(None); }
    Ok(Some(dispatch_step(e, "rbel/reference-evcall2", args.to_vec())))
}

fn call_future_syntax(e: &Evaluator) -> Option<(&Value, &Value)> {
    let params = e.compiled_literals.get(ARGUMENT_FUTURE_PARAMS)?;
    let body = e.compiled_literals.get(ARGUMENT_FUTURE_BODY)?;
    matches!((params, body), (Value::Pair(_), Value::Pair(_))).then_some((params, body))
}

fn try_call_setup(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [call, environment, stack, results, machine] = args else { return Ok(None); };
    let Ok(operator) = pair_field(results, true) else { return Ok(None); };
    if !ordinary_call_operator(&operator) { return Ok(None); }
    let Ok(returned) = pair_field(results, false) else { return Ok(None); };
    let Ok(operands) = pair_field(call, false) else { return Ok(None); };
    let Some((params, body)) = call_future_syntax(e) else { return Ok(None); };
    let mut pending = operands.clone();
    let mut expressions = Vec::new();
    for _ in 0..128 {
        let Value::Pair(cell) = pending else { break; };
        let (expression, tail) = cell.borrow().clone();
        expressions.push(list([expression, environment.clone()]));
        pending = tail;
    }
    if !matches!(pending, Value::Nil) { return Ok(None); }
    let mut scope = Scope::default();
    for (name, value) in [
        ("call", call.clone()), ("a", environment.clone()), ("s", stack.clone()),
        ("results", results.clone()), ("m", machine.clone()), ("op", operator),
        ("r", returned.clone()), ("es", operands),
    ] {
        scope.insert(Rc::from(name), value);
    }
    let future = Value::Closure(Rc::new(super::Closure {
        aot: std::cell::Cell::new(None),
        accumulator: None,
        parameters: params.clone(),
        body: body.clone(),
        program: super::Program::compile(body, e.syntax_revision)
            .map(std::cell::OnceCell::from).unwrap_or_default(),
        lexical: Rc::new(scope),
    }));
    let frame = list([list([e.globals["smark"].clone(), symbol("fut"), future]), Value::Nil]);
    let next = Value::list(expressions.into_iter(), Value::pair(frame, stack.clone()));
    Ok(Some(dispatch_step(e, "mev", vec![next, returned, machine.clone()])))
}

pub(super) fn try_argument_future(e: &Evaluator, closure: &Rc<super::Closure>, args: &[Value]) -> Option<Step> {
    let [stack, results, machine] = args else { return None; };
    let (params, body) = call_future_syntax(e)?;
    if !identical(&closure.body, body) || !identical(&closure.parameters, params)
        || !e.trusted_bundled_dependencies_current()
    {
        return None;
    }
    let scope = &closure.lexical;
    let mut operands = scope.get("es")?.clone();
    let mut tail = results.clone();
    let mut reversed = Vec::new();
    for _ in 0..128 {
        let Value::Pair(item) = operands else { break; };
        operands = item.borrow().1.clone();
        let Value::Pair(cell) = tail else { return None; };
        let (value, rest) = cell.borrow().clone();
        reversed.push(value);
        tail = rest;
    }
    if !matches!(operands, Value::Nil) { return None; }

    // All operands already ran. An unsuccessful shape check above returns
    // to the original future, never to the call that scheduled it.
    let args = list(reversed.into_iter().rev());
    let action = dispatch_step(e, "applyf", vec![
        scope.get("op")?.clone(), args, scope.get("a")?.clone(),
        stack.clone(), tail, machine.clone(),
    ]);
    Some(Step::AtSource { source: scope.get("call")?.clone(), action: Box::new(action) })
}

#[cfg(all(test, rbel_startup_images))]
mod argument_continuation_probe_tests {
    use super::*;

    #[test]
    fn compiled_future_reads_the_live_operand_spine_and_keeps_the_result_tail() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(reference) = &evaluator.globals["rbel/reference-evcall2"] else { unreachable!() };
        let plan = reference.aot.get().expect("reference call setup compiler plan");
        let operands = list([symbol("operand-1"), symbol("operand-2")]);
        let call = Value::pair(symbol("test"), operands.clone());
        let operator = list([symbol("lit"), symbol("prim"), symbol("car")]);
        let args = [call.clone(), Value::Nil, Value::Nil,
                    list([operator.clone()]), list([Value::Nil, evaluator.globals["globe"].clone()])];
        let Some(Step::Call(mev, state)) = (plan.code)(&mut evaluator, &args).unwrap() else {
            panic!("expected eager argument setup");
        };
        assert!(identical(&mev, &evaluator.globals["mev"]));
        let [first, second, future] = fixed_fields::<3>(&state[0]).unwrap();
        assert!(matches!(fixed_fields::<2>(&first).unwrap()[0], Value::Symbol(ref name) if name.as_ref() == "operand-1"));
        assert!(matches!(fixed_fields::<2>(&second).unwrap()[0], Value::Symbol(ref name) if name.as_ref() == "operand-2"));
        let [marker, _] = fixed_fields::<2>(&future).unwrap();
        let [_, _, Value::Closure(future)] = fixed_fields::<3>(&marker).unwrap() else { unreachable!() };
        let recorded_tail = list([symbol("unconsumed"), symbol("tail")]);
        let results = Value::pair(symbol("last-value"), recorded_tail.clone());
        let Value::Pair(operand_spine) = &operands else { unreachable!(); };
        operand_spine.borrow_mut().1 = Value::Nil;
        let live = [Value::Nil, results, args[4].clone()];
        let Some(Step::AtSource { source, action }) = try_argument_future(&evaluator, &future, &live) else {
            panic!("expected live argument completion");
        };
        assert!(identical(&source, &call));
        let Step::Call(applyf, args) = *action else { panic!("expected live apply"); };
        assert!(identical(&applyf, &evaluator.globals["applyf"]));
        assert!(identical(&args[0], &operator));
        assert!(matches!(fixed_fields::<1>(&args[1]).unwrap()[0], Value::Symbol(ref name) if name.as_ref() == "last-value"));
        assert!(identical(&args[4], &recorded_tail));
        operand_spine.borrow_mut().1 = symbol("dotted");
        assert!(try_argument_future(&evaluator, &future, &live).is_none());
    }
}

// A bounded lowering of the certified private backquote expansion group.
// This builds the expansion as syntax; it never evaluates an operand.
fn quote_syntax(value: Value) -> Value {
    list([symbol("quote"), value])
}

fn splice_operand(value: &Value) -> Option<Option<Value>> {
    let Value::Pair(pair) = value else {
        return if matches!(value, Value::Closure(_) | Value::Primitive(_)) { None } else { Some(None) };
    };
    let fields = pair.borrow();
    if named(&fields.0, "splice") {
        Some(Some(pair_field(&fields.1, true).ok()?))
    } else {
        Some(None)
    }
}

fn expand_quasiquote(
    value: &Value, nesting: usize, budget: &mut usize, depth: usize,
) -> Option<(Value, bool)> {
    *budget = budget.checked_sub(1)?;
    let depth = depth.checked_sub(1)?;
    let Value::Pair(pair) = value else {
        return match value {
            Value::Nil => Some((Value::Nil, false)),
            Value::Symbol(_) | Value::Character(_) => Some((quote_syntax(value.clone()), false)),
            _ => None,
        };
    };
    let (head, tail) = pair.borrow().clone();
    if let Value::Symbol(name) = &head {
        let op = name.as_ref();
        if matches!(op, "bquote" | "comma" | "comma-at") {
            let [operand] = fixed_fields::<1>(&tail)?;
            if nesting == 0 && op != "bquote" {
                let value = if op == "comma-at" { list([symbol("splice"), operand]) } else { operand };
                return Some((value, true));
            }
            let child_level = if op == "bquote" { nesting + 1 } else { nesting - 1 };
            let (sub, changed) = expand_quasiquote(&operand, child_level, budget, depth)?;
            if !changed { return Some((quote_syntax(value.clone()), false)); }
            let op = quote_syntax(head);
            let generated = if let Some(splice) = splice_operand(&sub)? {
                list([symbol("cons"), op, splice])
            } else {
                list([symbol("list"), op, sub])
            };
            return Some((generated, true));
        }
    }
    let (left, left_changed) = expand_quasiquote(&head, nesting, budget, depth)?;
    let (right, right_changed) = expand_quasiquote(&tail, nesting, budget, depth)?;
    if !left_changed && !right_changed {
        return Some((quote_syntax(value.clone()), false));
    }
    let expansion = match (splice_operand(&left)?, splice_operand(&right)?) {
        (None, None) => list([symbol("cons"), left, right]),
        (Some(left), None) => list([symbol("append"), list([symbol("spa"), left]), right]),
        (None, Some(right)) => list([symbol("apply"), symbol("cons"), left, list([symbol("spd"), right])]),
        (Some(left), Some(right)) => list([
            symbol("apply"), symbol("append"),
            list([symbol("spa"), left]), list([symbol("spd"), right]),
        ]),
    };
    Some((expansion, true))
}

fn try_full_quasiquote(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [value, Value::Nil] = args else { return Ok(None); };
    Ok(expand_quasiquote(value, 0, &mut 4096, 64)
        .map(|(expansion, changed)| Step::Done(list([expansion, Value::truth(changed)]))))
}

#[cfg(all(test, rbel_startup_images))]
mod full_quasiquote_probe_tests {
    use super::*;

    // All pairs from the input should remain shared where the interpreter
    // shares them. Independently constructed pairs must retain aliasing.
    fn matching_pairs(a: &Value, b: &Value, input: &Value) -> bool {
        use std::collections::{HashMap, HashSet};
        let mut sources = HashSet::new();
        let mut pending = vec![input.clone()];
        while let Some(Value::Pair(pair)) = pending.pop() {
            if !sources.insert(Rc::as_ptr(&pair)) { continue; }
            let fields = pair.borrow();
            for field in [&fields.0, &fields.1] {
                if matches!(field, Value::Pair(_)) { pending.push(field.clone()); }
            }
        }
        let mut left = HashMap::new();
        let mut right = HashMap::new();
        let mut pending = vec![(a.clone(), b.clone())];
        while let Some((a, b)) = pending.pop() {
            match (&a, &b) {
                (Value::Pair(a), Value::Pair(b)) => {
                    let (ap, bp) = (Rc::as_ptr(a), Rc::as_ptr(b));
                    if (sources.contains(&ap) || sources.contains(&bp)) && ap != bp {
                        return false;
                    }
                    if let Some(old) = left.insert(ap, bp) {
                        if old != bp { return false; }
                        continue;
                    }
                    if right.insert(bp, ap).is_some() { return false; }
                    let (a, b) = (a.borrow(), b.borrow());
                    pending.push((a.0.clone(), b.0.clone()));
                    pending.push((a.1.clone(), b.1.clone()));
                }
                _ if identical(&a, &b) => {}
                _ => return false,
            }
        }
        true
    }

    #[test]
    fn compiled_quasiquote_preserves_nested_splice_shapes_and_aliases() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(expander) = &e.globals["bqex"] else { unreachable!() };
        let plan = expander.aot.get().expect("canonical bqex compiler plan");
        for source in [
            "nil", "word", "(a b c)", "(a (comma x) (omega . (comma y)))",
            "((comma-at xs) . (comma-at ys))", "((comma v) . (comma-at right))",
            "((comma-at left) (comma v))", "(bquote (comma (comma x)))",
            "(bquote (comma (comma-at xs)))", "(bquote (comma-at (comma rest)))",
            "((comma (splice xs)) . (comma (splice ys)))",
        ] {
            let input = crate::Reader::new(source).read_one().unwrap();
            let args = [input.clone(), Value::Nil];
            let Some(Step::Done(fast)) = (plan.code)(&mut e, &args).unwrap() else {
                panic!("compiled bqex declined {source}");
            };
            let trusted = e.trusted_bundled_dependencies.take();
            let ordinary = e.runtime_call("bqex", args.to_vec()).unwrap();
            e.trusted_bundled_dependencies = trusted;
            assert!(same_syntax(&fast, &ordinary), "syntax mismatch for {source}");
            assert!(matching_pairs(&fast, &ordinary, &input), "alias mismatch for {source}");
        }
        let bad = crate::Reader::new("(comma a b)").read_one().unwrap();
        assert!((plan.code)(&mut e, &[bad, Value::Nil]).unwrap().is_none());
        assert!((plan.code)(&mut e, &[Value::Primitive(Primitive::Id), Value::Nil]).unwrap().is_none());
    }
}

#[cfg(rbel_startup_images)]
pub(in super::super) struct BindingTemplate {
    target: Value,
    single_init: Value,
    parallel_init: Value,
    variable_marker: Value,
}

#[cfg(rbel_startup_images)]
impl BindingTemplate {
    pub(in super::super) fn certify(e: &Evaluator) -> Option<Self> {
        let globe = e.globals.get("rbel/printer-globe")?.clone();
        let descriptor = super::super::value_for(&symbol("letu"), globe.clone())?;
        let [literal, macro_tag, target] = fixed_fields(&descriptor)?;
        if !named(&literal, "lit") || !named(&macro_tag, "mac") || !protected_syntax(&descriptor) {
            return None;
        }
        let expected = crate::Reader::new(
            "(lit clo nil (v . body) (if ((cor variable atom) v)
              (bquote (let (comma v) (uvar) (comma-at body)))
              (bquote (with (comma (fuse (fn (_) (list _ (quote (uvar)))) v)) (comma-at body)))))"
        ).read_one().ok()?;
        if !same_syntax(&target, &expected) { return None; }
        let [_, _, _, _, body] = fixed_fields(&target)?;
        let [_, _, single, parallel] = fixed_fields(&body)?;
        let [_, single] = fixed_fields(&single)?;
        let [_, _, single_init, _] = fixed_fields(&single)?;
        let [_, parallel] = fixed_fields(&parallel)?;
        let [_, bindings, _] = fixed_fields(&parallel)?;
        let [_, fusion] = fixed_fields(&bindings)?;
        let [_, callback, _] = fixed_fields(&fusion)?;
        let [_, _, constructor] = fixed_fields(&callback)?;
        let [_, _, quoted] = fixed_fields(&constructor)?;
        let [_, parallel_init] = fixed_fields(&quoted)?;
        let variable_marker = super::super::value_for(&symbol("vmark"), globe)?;
        Some(Self { target, single_init, parallel_init, variable_marker })
    }

    fn binding_name(&self, value: &Value) -> bool {
        matches!(value, Value::Symbol(name) if !matches!(name.as_ref(), "t" | "o" | "apply"))
            || matches!(value, Value::Pair(pair) if identical(&pair.borrow().0, &self.variable_marker))
    }

    fn materialize(&self, operands: &Value) -> Option<Value> {
        let Value::Pair(first) = operands else { return None; };
        let (bindings, body) = first.borrow().clone();
        let mut forms = Vec::new();
        let mut tail = body;
        while let Value::Pair(cell) = tail {
            if forms.len() == 64 { return None; }
            let (head, rest) = cell.borrow().clone();
            forms.push(head);
            tail = rest;
        }
        if !matches!(tail, Value::Nil) { return None; }

        if self.binding_name(&bindings) {
            let prefix = [symbol("let"), bindings, self.single_init.clone()];
            return Some(list(prefix.into_iter().chain(forms)));
        }
        let mut variables = Vec::new();
        let mut tail = bindings;
        while let Value::Pair(cell) = tail {
            if variables.len() == 32 { return None; }
            let (name, rest) = cell.borrow().clone();
            if !self.binding_name(&name) { return None; }
            variables.push(name);
            tail = rest;
        }
        if !matches!(tail, Value::Nil) || variables.is_empty() { return None; }
        let sequence = list(variables.into_iter().flat_map(|name| [name, self.parallel_init.clone()]));
        Some(list([symbol("with"), sequence].into_iter().chain(forms)))
    }
}

#[cfg(rbel_startup_images)]
fn try_binding_template(e: &mut Evaluator, args: &[Value]) -> Option<Step> {
    let [target, operands, _, stack, results, machine] = args else { return None; };
    let template = e.binding_template.as_ref()?;
    if !identical(target, &template.target) || no_location(stack, &e.globals["smark"]) != Some(true) {
        return None;
    }
    let Value::Nil = pair_field(machine, true).ok()? else { return None; };
    let globe = pair_field(&pair_field(machine, false).ok()?, true).ok()?;
    // Materialization uses only the borrowed syntax and builds no live
    // bindings. Decline to Bel before installing the returned expansion.
    let expansion = template.materialize(operands)?;
    if !e.binding_template_allowed(stack, &globe) { return None; }
    Some(dispatch_step(e, "mev", vec![stack.clone(), Value::pair(expansion, results.clone()), machine.clone()]))
}

#[cfg(all(test, rbel_startup_images))]
mod binding_template_probe_tests {
    use super::*;

    #[test]
    fn compiled_binding_template_keeps_initializer_aliases_and_dynamic_fallback() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let template = e.binding_template.as_ref().expect("trusted binding template");
        let target = template.target.clone();
        let single_init = template.single_init.clone();
        let parallel_init = template.parallel_init.clone();
        let marker = e.globals["smark"].clone();
        let body = list([symbol("quote"), symbol("body")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        for (bindings, parallel) in [(symbol("x"), false), (list([symbol("x"), symbol("y")]), true)] {
            let args = [target.clone(), list([bindings, body.clone()]), Value::Nil,
                        Value::Nil, Value::Nil, machine.clone()];
            let Some(Step::Call(mev, state)) = try_binding_template(&mut e, &args) else {
                panic!("expected canonical public binding template");
            };
            assert!(identical(&mev, &e.globals["mev"]));
            let fast = pair_field(&state[1], true).unwrap();
            let saved = e.binding_template.take();
            let ordinary = e.runtime_call("applyf", args.to_vec()).unwrap();
            e.binding_template = saved;
            assert!(same_syntax(&fast, &ordinary));
            if parallel {
                let [_, bindings, result_body] = fixed_fields::<3>(&fast).unwrap();
                let [_, first, _, second] = fixed_fields::<4>(&bindings).unwrap();
                assert!(identical(&first, &second) && identical(&first, &parallel_init));
                assert!(identical(&result_body, &body));
                let [_, bindings, _] = fixed_fields::<3>(&ordinary).unwrap();
                assert!(identical(&pair_field(&pair_field(&bindings, false).unwrap(), true).unwrap(),
                                  &parallel_init));
            } else {
                let [_, _, initializer, result_body] = fixed_fields::<4>(&fast).unwrap();
                let [_, _, ordinary_initializer, _] = fixed_fields::<4>(&ordinary).unwrap();
                assert!(identical(&initializer, &single_init) && identical(&initializer, &ordinary_initializer));
                assert!(identical(&result_body, &body));
            }
        }
        let stack = list([list([list([marker, symbol("bind"), Value::pair(symbol("atom"), symbol("replacement"))]), Value::Nil])]);
        assert!(try_binding_template(&mut e, &[target, list([symbol("x"), body]), Value::Nil,
                                               stack, Value::Nil, machine]).is_none());
    }
}
