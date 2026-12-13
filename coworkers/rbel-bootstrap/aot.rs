use super::{contains_compact_candidate, is_valid_compact, is_valid_compact_decimal, identical, list, pair_field, symbol, Evaluator, Primitive, Rc, Result, Scope, Step, Value};

#[cfg(rbel_startup_images)]
#[path = "counted.rs"]
pub(in crate::eval) mod counted;

#[path = "accumulator.rs"]
mod accumulator;
pub(in super::super) use accumulator::AccumulatorLoop;

#[cfg(rbel_startup_images)]
#[path = "right_insertion.rs"]
mod right_insertion;
#[cfg(rbel_startup_images)]
pub(in crate::eval) use right_insertion::RightInsertion;

#[cfg(rbel_startup_images)]
#[path = "rest_calls.rs"]
mod rest_calls;
#[cfg(rbel_startup_images)]
pub(in crate::eval) use rest_calls::RestCall;

#[cfg(rbel_startup_images)]
#[path = "predicate_loop.rs"]
mod predicate_loop;
#[cfg(rbel_startup_images)]
pub(in crate::eval) use predicate_loop::Queries;
#[cfg(rbel_startup_images)]
#[path = "private_case.rs"]
mod private_case;
#[cfg(rbel_startup_images)]
#[path = "direct_scope.rs"]
mod direct_scope;

#[cfg(rbel_startup_images)]
#[path = "group_scope.rs"]
pub(in crate::eval) mod group_scope;
#[cfg(rbel_startup_images)]
pub(in crate::eval) use direct_scope::certify_direct_scope;
#[cfg(rbel_startup_images)]
pub(in super::super) use private_case::PrivateCase;
#[cfg(rbel_startup_images)]
#[path = "handoff.rs"]
mod handoff;
#[cfg(rbel_startup_images)]
use handoff::Transfer;

pub(super) type Native = fn(&mut Evaluator, &[Value]) -> Result<Option<Step>>;
type PublicLowerer = fn(&mut Evaluator, &[Value]) -> Result<Value>;

#[derive(Clone, Copy)]
pub(in super::super) struct Plan {
    pub(super) dependencies: crate::eval::CompilerDependencies,
    pub(super) arity: (usize, usize),
    pub(super) code: Native,
}

// A closure can outlive its evaluator or be reattached by another one.
// Keep its plan and the original source proof together. A fresh evaluator
// can have identical local revisions even after the original code changed.
#[derive(Default)]
pub(in crate::eval) struct AttachedPlan {
    slot: std::cell::RefCell<(Option<Plan>, Option<Rc<crate::eval::PrivateSources>>)>,
}

impl AttachedPlan {
    fn attach(&self, plan: Option<Plan>, e: &Evaluator) {
        self.slot.replace((plan, plan.map(|_| e.private_sources.clone())));
    }

    #[inline]
    pub(in crate::eval) fn get(&self) -> Option<Plan> {
        let slot = self.slot.borrow();
        let plan = slot.0?;
        (slot.1.as_ref()?.revision.get() == plan.dependencies.2).then_some(plan)
    }

    // Distinct evaluators can have equal revision numbers but different
    // global bindings and literal pools. Only the attaching evaluator
    // may execute this plan or rely on it to skip an intermediate call.
    #[inline]
    pub(in crate::eval) fn for_evaluator(&self, e: &Evaluator) -> Option<Plan> {
        let slot = self.slot.borrow();
        let plan = slot.0?;
        let sources = slot.1.as_ref()?;
        (Rc::ptr_eq(&sources.owner, &e.private_sources.owner)
            && sources.revision.get() == plan.dependencies.2
            && plan.dependencies == e.compiler_dependencies()).then_some(plan)
    }

    #[cfg(test)]
    pub(in crate::eval) fn set(&self, plan: Option<Plan>) { self.slot.borrow_mut().0 = plan; }

    #[cfg(test)]
    pub(in crate::eval) fn take(&self) -> Option<Plan> { self.slot.borrow_mut().0.take() }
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
fn live_stack_cell(key: &Value, stack: Value, marker: &Value) -> Option<Value> {
    crate::eval::StackWalk::first_cell(key, stack, marker, 512)
}

fn try_binding(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }
    let [key, stack] = args else { return Ok(None); };
    Ok(live_stack_cell(key, stack.clone(), &evaluator.globals["smark"]).map(Step::Done))
}

// Borrow only during an identity comparison. No Bel operand may run
// while a field is borrowed. Keep the primitive's nil and error paths.
#[inline]
fn identical_head(key: &Value, row: &Value) -> Result<bool> {
    match row {
        Value::Pair(pair) => Ok(identical(key, &pair.borrow().0)),
        other => Ok(identical(key, &pair_field(other, true)?)),
    }
}

#[inline]
fn identical_nested_head(key: &Value, rows: &Value) -> Result<bool> {
    match rows {
        Value::Pair(pair) => identical_head(key, &pair.borrow().0),
        other => identical_head(key, &pair_field(other, true)?),
    }
}

pub(in crate::eval) fn live_association(key: &Value, mut entries: Value) -> Option<Value> {
    for _ in 0..512 {
        let Value::Pair(link) = entries else {
            return matches!(entries, Value::Nil).then_some(Value::Nil);
        };
        let fields = link.borrow();
        if identical_head(key, &fields.0).ok()? {
            return Some(fields.0.clone());
        }
        entries = fields.1.clone();
    }
    None
}

fn try_live_lookup(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !evaluator.trusted_bundled_dependencies_current() { return Ok(None); }
    let [key, lexical, stack, globe] = args else { return Ok(None); };
    Ok(live_lookup_cell(evaluator, key, lexical, stack, globe).map(Step::Done))
}

fn live_lookup_cell(
    evaluator: &mut Evaluator, key: &Value, lexical: &Value, stack: &Value, globe: &Value,
) -> Option<Value> {
    let dynamic = live_stack_cell(key, stack.clone(), &evaluator.globals["smark"])?;
    if !matches!(dynamic, Value::Nil) { return Some(dynamic); }
    let local = live_association(key, lexical.clone())?;
    if !matches!(local, Value::Nil) { return Some(local); }
    let global = evaluator.public_cell(key, globe).or_else(|| live_association(key, globe.clone()))?;
    if !matches!(global, Value::Nil) { return Some(global); }
    Some(match key {
        Value::Symbol(name) if name.as_ref() == "scope" => Value::pair(key.clone(), lexical.clone()),
        Value::Symbol(name) if name.as_ref() == "globe" => Value::pair(key.clone(), globe.clone()),
        _ => Value::Nil,
    })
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

pub(in crate::eval) fn whole_length(value: &Value, limit: usize) -> Option<usize> {
    signed_whole_length(value, limit, "+")
}

fn signed_whole_length(value: &Value, limit: usize, expected_sign: &str) -> Option<usize> {
    let [literal, kind, real, imaginary] = fixed_fields(value)?;
    if !named(&literal, "lit") || !named(&kind, "num") {
        return None;
    }
    let [sign, numerator, denominator] = fixed_fields(&real)?;
    let [imaginary_sign, imaginary_numerator, imaginary_denominator] = fixed_fields(&imaginary)?;
    if !named(&sign, expected_sign)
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
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    if !evaluator.library_definitions_current() { return None; }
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

const MAX_ADD_DIGITS: usize = 4096;

fn whole_sum(args: &[Value]) -> Option<usize> {
    // The right fold ends in zero. Even a single operand therefore
    // produces a fresh number with the same sharing as binary addition.
    match args {
        [only] => whole_length(only, MAX_ADD_DIGITS),
        [left, right] => whole_length(left, MAX_ADD_DIGITS).and_then(|left| {
            if let Some(right) = whole_length(right, MAX_ADD_DIGITS) {
                left.checked_add(right).filter(|&value| value <= MAX_ADD_DIGITS)
            } else {
                signed_whole_length(right, MAX_ADD_DIGITS, "-")
                    .filter(|&right| right > 0)
                    .and_then(|right| left.checked_sub(right))
            }
        }),
        _ => None,
    }
}

fn try_whole_add(evaluator: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    let Some(unit) = trusted_unit(evaluator) else { return Ok(None); };
    Ok(whole_sum(args).map(|total| Step::Done(build_whole(total, unit))))
}

// Never skip a static macro cache miss, even on protected syntax.
// A later edit from another evaluator can force VM fallback without
// advancing our expansion revision. The cached body is then observable.
#[cfg(rbel_startup_images)]
fn fold_wrapper_body(e: &Evaluator, form: &Value) -> Option<Value> {
    let Value::Pair(pair) = form else { return None };
    let cache = pair.host_expansion.borrow();
    let expansion = cache.as_ref()?;
    if expansion.revision != e.expansion_revision || expansion.immediate_call.is_some()
        || !identical(&expansion.callable, e.globals.get("fn")?)
    { return None; }
    let [_, parameters, body] = fixed_fields(form)?;
    let [tag, params, code] = fixed_fields(&expansion.form)?;
    if !named(&tag, "rbel-closure") || !identical(&params, &parameters) || !identical(&code, &body)
    { return None; }
    Some(body)
}

// Creating a composed function need not *call* it. Check the cache
// sites reached by the reduction and by applying the resulting wrappers
// separately. A skipped miss can change later fallback after a shared edit.
#[cfg(rbel_startup_images)]
fn fold_helpers_ready(e: &Evaluator, uses_default: bool) -> Option<()> {
    // Warming the helpers directly does not resolve the apply transformer.
    // A shared registry edit leaves this evaluator's resolutions intact.
    // Fresh fn and if forms in the or expansion also use the registry.
    let (revision, resolved) = &e.primitive_resolution;
    if *revision != e.expansion_revision || !resolved.contains_key("bootstrap-expand-apply")
        || !resolved.contains_key("join") || !resolved.contains_key("cdr")
    { return None; }
    if uses_default {
        // Interpreted expanders can fill additional static macro sites.
        // Another VM can replace their plans without editing any pairs.
        let transformer = ordinary_macro_transformer(e.globals.get("or")?)?;
        let Value::Closure(function) = resolved.get("host-expand-pattern-fn")? else { return None };
        let Value::Closure(branch) = resolved.get("bootstrap-expand-if")? else { return None };
        for helper in [&transformer, function, branch] {
            helper.aot.for_evaluator(e)?;
        }
    }
    let helper = |name: &str| match e.globals.get(name)? {
        Value::Closure(closure) => Some(closure),
        _ => None,
    };
    let conditional = e.globals.get("if")?;
    for name in ["reduce", "bootstrap-apply-arguments"] {
        let source = &helper(name)?.body;
        let Value::Pair(site) = source else { return None };
        let cache = site.host_expansion.borrow();
        let expansion = cache.as_ref()?;
        if expansion.revision != e.expansion_revision || !identical(&expansion.callable, conditional)
            || expansion.immediate_call.is_some()
        { return None; }
        let [_, test, yes, no] = fixed_fields(source)?;
        let [branch, condition, left, right] = fixed_fields(&expansion.form)?;
        if !named(&branch, "rbel-branch") || !identical(&test, &condition)
            || !identical(&yes, &left) || !identical(&no, &right)
        { return None; }
    }

    warm_template(e, "bootstrap-apply-form")?;
    if uses_default { warm_template(e, "bootstrap-or-form")?; }
    Some(())
}

#[cfg(rbel_startup_images)]
fn warm_template(e: &Evaluator, name: &str) -> Option<()> {
    // The authenticated bootstrap templates consist of binary joins,
    // variable holes and quoted leaves. Only the leaves expand macros.
    fn template(form: &Value, quote: &Value, revision: u64, fuel: &mut usize) -> Option<()> {
        *fuel = fuel.checked_sub(1)?;
        let Value::Pair(site) = form else { return Some(()) };
        let fields = site.borrow();
        let Value::Pair(args) = &fields.1 else { return None };
        let first = args.borrow();
        if named(&fields.0, "quote") {
            let cache = site.host_expansion.borrow();
            let expansion = cache.as_ref()?;
            let call = expansion.immediate_call.as_ref()?;
            let Value::Pair(literal) = &call.operand else { return None };
            let literal = literal.borrow();
            return (expansion.revision == revision && identical(&expansion.callable, quote)
                && call.target.get() == Some(Primitive::Cdr)
                && call.name.as_ref() == "cdr" && named(&literal.0, "lit")
                && identical(&literal.1, &first.0)).then_some(());
        }
        let Value::Pair(rest) = &first.1 else { return None };
        template(&first.0, quote, revision, fuel)?;
        let second = rest.borrow();
        template(&second.0, quote, revision, fuel)
    }
    // Template targets belong to the shared closure, so skipping a cold
    // fill here can change a later call through another evaluator.
    fn joins_ready(call: &super::TemplateCall, revision: u64) -> bool {
        call.target.get() == Some((revision, Primitive::Join))
            && [&call.left, &call.right].iter().all(|operand|
                operand.nested.as_ref().is_none_or(|child| joins_ready(child, revision)))
    }
    let Value::Closure(closure) = e.globals.get(name)? else { return None };
    let compiled = closure.program.get().filter(|p| p.revision == e.syntax_revision);
    if let Some(program) = compiled {
        let super::ControlForm::Template { call, .. } = &program.form else { return None };
        if !joins_ready(call, e.expansion_revision) { return None; }
    }
    template(&closure.body, e.globals.get("quote")?, e.expansion_revision, &mut 64)
}

#[cfg(rbel_startup_images)]
const PROJECTION_SITES: &[(&str, &[&str])] = &[
    ("applylit", &["dddadda", "dddaddda", "dddadddadddadadda",
                   "dddadddadddddadadda", "dddadddaddddddaddda"]),
    ("rbel/builtin-applylit", &["ddda", "dddadddadddadddddaa", "dddadddadddadddddaadda"]),
    ("okparms", &["", "dddddddddada"]),
    ("all", &[""]),
    ("begins", &["dda", "ddda"]),
    ("caris", &["dda"]),
    ("bootstrap-and", &["", "dddddadaddadda"]),
    ("future-frame", &["dadda"]),
    ("bootstrap-case-thunks", &[""]),
    ("bootstrap-case-select", &[""]),
];

#[cfg(rbel_startup_images)]
const PROJECTION_TEMPLATES: &[&str] = &[
    "bootstrap-or-form", "bootstrap-case-value", "bootstrap-case-tail",
    "bootstrap-case-arm", "bootstrap-case-function", "bootstrap-thunk-form",
];

// Some validators are ordinary VM functions with no native plan. Their
// parameters and bodies must be included in the existing compiled-write
// guard. Check only while sealing the authenticated, finite startup image.
#[cfg(rbel_startup_images)]
pub(in crate::eval) fn projection_sources_protected(e: &Evaluator) -> Option<Rc<super::Closure>> {
    if !(e.direct_scope && e.image_let.is_some() && canonical_private_if_and_quote(e)
        && PROJECTION_SITES.iter().map(|&(name, _)| name)
            .chain(PROJECTION_TEMPLATES.iter().copied())
            .all(|name| matches!(e.globals.get(name),
                Some(Value::Closure(helper)) if protected_closure_source(helper))))
    { return None; }
    let Value::Closure(quote) = super::super::library::Library::private_static_macro_target(
        &e.globals, "quote", "bootstrap-expand-quote",
    )? else { return None };
    Some(quote)
}

// A peer can share the descriptor itself, resolve its transformer
// through another registry, then replace this expansion at our revision.
// Sharing an owner path never certifies an expansion. The generated
// branch spine can be edited through an ordinary, unprotected alias.
// Reuse an exact successful comparison only between *all* syntax writes,
// and only for the same source, operator and live expansion root.
#[cfg(rbel_startup_images)]
#[derive(Default)]
pub(in crate::eval) struct ProjectionChecks(std::cell::RefCell<Vec<ProjectionCheck>>);

#[cfg(rbel_startup_images)]
#[derive(Default)]
struct ProjectionCheck {
    source: std::rc::Weak<crate::Pair>,
    expansion: std::rc::Weak<crate::Pair>,
    revision: u64,
    function: bool,
}

#[cfg(rbel_startup_images)]
impl ProjectionChecks {
    fn matches(&self, site: &Rc<crate::Pair>, operator: &str, form: &Value) -> Option<()> {
        let Value::Pair(root) = form else { return projection_expansion(site, operator, form) };
        let function = match operator {
            "if" => false,
            "fn" => true,
            _ => return None,
        };
        let revision = crate::SYNTAX_WRITES.get();
        if revision == u64::MAX { return projection_expansion(site, operator, form); }
        let mut slots = self.0.borrow_mut();
        if slots.is_empty() { slots.resize_with(64, ProjectionCheck::default); }
        let hash = (Rc::as_ptr(site) as usize as u64).wrapping_mul(0x9e3779b97f4a7c15);
        let slot = &mut slots[(hash >> 58) as usize];
        if slot.revision == revision && slot.source.as_ptr() == Rc::as_ptr(site)
            && slot.expansion.as_ptr() == Rc::as_ptr(root) && slot.function == function
        {
            return Some(());
        }
        projection_expansion(site, operator, form)?;
        slot.source = Rc::downgrade(site);
        slot.expansion = Rc::downgrade(root);
        slot.revision = revision;
        slot.function = function;
        Some(())
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn projection_checks_reject_changed_owners_results_and_unprotected_tails() {
    let mut peer = Evaluator::for_stdin_document().unwrap();
    let checks = ProjectionChecks::default();
    let parse = |text| crate::Reader::new(text).read_one().unwrap();
    for (op, input, output, edits) in [
        ("if", "(if q x r y z)", "(rbel-branch q x (rbel-branch r y z))",
         &["", "d", "dd", "ddd", "ddda", "dddad", "dddadd", "dddaddd"][..]),
        ("fn", "(fn arg body)", "(rbel-closure arg body)", &["", "d", "dd"][..]),
    ] {
        let Value::Pair(site) = parse(input) else { unreachable!() };
        let form = parse(output);
        let Value::Pair(root) = &form else { unreachable!() };
        let weak = Rc::downgrade(root);
        let check = || checks.matches(&site, op, &form).is_some();
        assert!(check() && check());
        assert!(checks.matches(&site, if op == "fn" { "if" } else { "fn" }, &form).is_none());
        assert!(checks.matches(&site, op, &parse("(other broken form)")).is_none());
        let Value::Pair(other) = parse("(other changed input)") else { unreachable!() };
        assert!(checks.matches(&other, op, &form).is_none());
        for path in edits {
            let link = literal_at(form.clone(), path).unwrap();
            let old = car(&link).unwrap();
            let epoch = crate::PROGRAM_WRITES.get();
            Primitive::Xar.call(&mut peer, &[link.clone(), symbol("edited")]).unwrap();
            assert_eq!(epoch, crate::PROGRAM_WRITES.get());
            assert!(!check());
            Primitive::Xar.call(&mut peer, &[link, old]).unwrap();
            assert!(check());
        }
        let alias = site.borrow().1.clone();
        let old = car(&alias).unwrap();
        Primitive::Xar.call(&mut peer, &[alias.clone(), symbol("edited")]).unwrap();
        assert!(!check());
        Primitive::Xar.call(&mut peer, &[alias, old]).unwrap();
        assert!(check());
        let before = crate::SYNTAX_WRITES.replace(u64::MAX);
        for slot in checks.0.borrow_mut().iter_mut() { slot.revision = u64::MAX; }
        root.borrow_mut().0 = symbol("changed");
        let stale = check();
        crate::SYNTAX_WRITES.set(before.saturating_add(1));
        assert!(!stale);
        drop(form);
        assert!(weak.upgrade().is_none());
    }
}

// Check the generated control structure against the sealed operands.
#[cfg(rbel_startup_images)]
fn projection_expansion(site: &crate::Pair, operator: &str, form: &Value) -> Option<()> {
    let mut operands = site.borrow().1.clone();
    if operator == "fn" {
        let [params, body] = fixed_fields(&operands)?;
        let [tag, actual, expression] = fixed_fields(form)?;
        return (named(&tag, "rbel-closure") && identical(&params, &actual)
            && identical(&body, &expression)).then_some(());
    }
    if operator != "if" { return None; }
    let mut result = form.clone();
    for _ in 0..16 {
        let Value::Pair(first) = operands else {
            return (matches!(operands, Value::Nil) && matches!(result, Value::Nil)).then_some(());
        };
        let first = first.borrow();
        let Value::Pair(next) = &first.1 else {
            return (matches!(first.1, Value::Nil) && identical(&first.0, &result)).then_some(());
        };
        let next = next.borrow();
        let [tag, test, yes, no] = fixed_fields(&result)?;
        if !named(&tag, "rbel-branch") || !identical(&test, &first.0) || !identical(&yes, &next.0) {
            return None;
        }
        operands = next.1.clone();
        result = no;
    }
    None
}

// Repeated projection checks follow a constant selector path from the
// actual owner. Cache only that destination, never a decision about its
// operator, expansion, arguments or target. All of those stay live below.
#[cfg(rbel_startup_images)]
#[derive(Default)]
pub(in crate::eval) struct ProjectionPaths(std::cell::RefCell<Vec<ProjectionPath>>);

#[cfg(rbel_startup_images)]
#[derive(Default)]
struct ProjectionPath {
    root: std::rc::Weak<crate::Pair>,
    site: std::rc::Weak<crate::Pair>,
    steps: [u8; 24],
    len: usize,
    revision: u64,
}

#[cfg(rbel_startup_images)]
impl ProjectionPaths {
    fn get(&self, body: &Value, path: &str) -> Option<Rc<crate::Pair>> {
        let Value::Pair(root) = body else { return None };
        let revision = crate::PROGRAM_WRITES.get();
        if !(4..=24).contains(&path.len()) || !root.restored || !root.compiled_syntax.get()
            || revision == u64::MAX
        {
            let Value::Pair(site) = literal_at(body.clone(), path)? else { return None };
            return Some(site);
        }
        let mut slots = self.0.borrow_mut();
        if slots.is_empty() { slots.resize_with(128, ProjectionPath::default); }
        // The address chooses a bucket only. Compare the exact bytes as
        // well, even when a caller reuses the same storage for a new path.
        let key = (Rc::as_ptr(root) as usize as u64) ^ (path.as_ptr() as usize as u64).rotate_left(7);
        let start = (key.wrapping_mul(0x9e3779b97f4a7c15) >> 59) as usize * 4;
        let bucket = &mut slots[start..start + 4];
        for slot in bucket.iter() {
            if slot.revision == revision && slot.root.as_ptr() == Rc::as_ptr(root)
                && slot.len == path.len() && &slot.steps[..slot.len] == path.as_bytes()
            {
                if let Some(site) = slot.site.upgrade() { return Some(site); }
            }
        }
        let mut protected = true;
        let result = walk_literal(body.clone(), path, |cell| {
            protected &= cell.restored && cell.compiled_syntax.get();
        })?;
        let Value::Pair(site) = result else { return None };
        if protected {
            let i = bucket.iter().position(|slot| slot.revision != revision || slot.root.strong_count() == 0)
                .unwrap_or_else(|| { bucket.rotate_right(1); 0 });
            let slot = &mut bucket[i];
            slot.root = Rc::downgrade(root);
            slot.site = Rc::downgrade(&site);
            slot.steps[..path.len()].copy_from_slice(path.as_bytes());
            slot.len = path.len();
            slot.revision = revision;
        }
        Some(site)
    }
}

#[cfg(all(test, rbel_startup_images))]
mod projection_paths {
    use super::*;

    fn image(e: &Evaluator, text: &str) -> Value {
        let body = crate::Reader::new(text).read_one().unwrap();
        let mut cursor = body.clone();
        while let Value::Pair(link) = cursor {
            link.compiled_syntax.set(true);
            cursor = link.borrow().1.clone();
        }
        let bytes = e.encode_startup(&body).unwrap();
        Evaluator::decode_startup(crate::source::Document::stdin().unwrap(), &bytes).unwrap().1
    }

    fn source(body: Value) -> super::super::Closure {
        super::super::Closure {
            parameters: Value::Nil, body, program: Default::default(), lexical: Default::default(),
            aot: Default::default(), accumulator: None,
        }
    }

    #[test]
    fn paths_follow_new_owners_aliases_and_malformed_links() {
        let e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let body = image(&e, "(entry a b (left) (right))");
        let other = image(&e, "(entry a b (other) (second))");
        let paths = &e.library.projection_paths;
        let compare = |root: &Value, path: &str| {
            match (paths.get(root, path), literal_at(root.clone(), path)) {
                (Some(actual), Some(Value::Pair(expected))) => assert!(Rc::ptr_eq(&actual, &expected)),
                (None, Some(Value::Pair(_))) | (Some(_), _) => panic!("wrong selected source"),
                _ => {}
            }
        };
        let mut path = String::from("ddda");
        for _ in 0..2 { compare(&body, &path); }
        assert!(paths.0.borrow().iter().any(|slot| slot.site.upgrade().is_some()));
        compare(&other, &path);
        path.replace_range(3.., "d");
        compare(&body, &path);
        path.replace_range(3.., "a");
        compare(&body, &path);
        let Value::Pair(root) = &body else { unreachable!() };
        let weak = Rc::downgrade(root);
        let third = literal_at(body.clone(), "dd").unwrap();
        let fourth = cdr(&third).unwrap();
        let replacement = list([symbol("new")]);
        Primitive::Xar.call(&mut peer, &[fourth, replacement.clone()]).unwrap();
        compare(&body, &path);
        let unmarked = list([replacement]);
        Primitive::Xdr.call(&mut peer, &[third.clone(), unmarked.clone()]).unwrap();
        for _ in 0..2 { compare(&body, &path); }
        let writes = crate::PROGRAM_WRITES.get();
        Primitive::Xar.call(&mut peer, &[unmarked, list([symbol("replaced")])]).unwrap();
        assert_eq!(writes, crate::PROGRAM_WRITES.get());
        compare(&body, &path);
        Primitive::Xdr.call(&mut peer, &[third.clone(), symbol("dotted")]).unwrap();
        compare(&body, &path);
        Primitive::Xdr.call(&mut peer, &[third.clone(), body.clone()]).unwrap();
        compare(&body, "dddddddd");
        Primitive::Xdr.call(&mut peer, &[third, Value::Nil]).unwrap();
        drop(body);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn cached_path_still_checks_both_branches_and_the_live_target() {
        let e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let owner = source(image(&e, "(entry a b (if value left right))"));
        let run = || warm_private_site(&e, &owner, "ddda").is_some();
        assert!(!run());
        let site = e.library.projection_paths.get(&owner.body, "ddda").unwrap();
        let branch = crate::Reader::new("(rbel-branch value left right)").read_one().unwrap();
        let install = |revision, callable, form| {
            site.host_expansion.replace(Some(crate::HostExpansion {
                revision, callable, form, immediate_call: None,
            }));
        };
        let good = |rev| install(rev, e.globals["if"].clone(), branch.clone());
        site.stable_expansion_shape.set(true);
        good(e.expansion_revision);
        assert!(run() && run());
        for (path, original) in [("dd", "left"), ("ddd", "right")] {
            let link = literal_at(branch.clone(), path).unwrap();
            Primitive::Xar.call(&mut peer, &[link.clone(), symbol("other")]).unwrap();
            assert!(!run());
            Primitive::Xar.call(&mut peer, &[link, symbol(original)]).unwrap();
            assert!(run());
        }
        good(e.expansion_revision + 1);
        assert!(!run());
        install(e.expansion_revision, Value::Nil, branch.clone());
        assert!(!run());
        install(e.expansion_revision, e.globals["if"].clone(), Value::Nil);
        assert!(!run());
        good(e.expansion_revision);
        assert!(run());
        site.stable_expansion_shape.set(false);
        assert!(!run());
    }

    #[test]
    fn saturated_source_marks_walk_the_current_links() {
        let e = Evaluator::for_stdin_document().unwrap();
        let body = image(&e, "(entry a b (old))");
        let paths = &e.library.projection_paths;
        let old = paths.get(&body, "ddda").unwrap();
        let Value::Pair(link) = literal_at(body.clone(), "ddd").unwrap() else { unreachable!() };
        let before = crate::PROGRAM_WRITES.replace(u64::MAX);
        for slot in paths.0.borrow_mut().iter_mut() { slot.revision = u64::MAX; }
        let new = list([symbol("replacement")]);
        link.borrow_mut().0 = new.clone();
        let answer = paths.get(&body, "ddda");
        crate::PROGRAM_WRITES.set(before.saturating_add(1));
        let answer = answer.unwrap();
        assert!(!Rc::ptr_eq(&answer, &old) && identical(&Value::Pair(answer), &new));
    }

    #[test]
    fn quote_rechecks_the_actual_warmed_primitive_on_every_visit() {
        let e = Evaluator::for_stdin_document().unwrap();
        let owner = source(image(&e, "(entry a b (quote item))"));
        let site = e.library.projection_paths.get(&owner.body, "ddda").unwrap();
        let run = || warm_private_site(&e, &owner, "ddda").is_some();
        site.host_expansion.replace(Some(crate::HostExpansion {
            revision: e.expansion_revision, callable: e.globals["quote"].clone(), form: Value::Nil,
            immediate_call: Some(Box::new(crate::ImmediateCall {
                name: Rc::from("cdr"), operand: Value::pair(symbol("lit"), symbol("item")),
                target: Default::default(),
            })),
        }));
        site.stable_expansion_shape.set(true);
        for (target, ok) in [(None, false), (Some(Primitive::Cdr), true),
                             (Some(Primitive::Car), false), (Some(Primitive::Cdr), true)] {
            site.host_expansion.borrow().as_ref().unwrap().immediate_call.as_ref().unwrap().target.set(target);
            assert_eq!(run(), ok);
        }
    }
}

#[cfg(rbel_startup_images)]
fn warm_private_site(e: &Evaluator, owner: &super::Closure, path: &str) -> Option<()> {
    let site = e.library.projection_paths.get(&owner.body, path)?;
    let Value::Symbol(operator) = &site.borrow().0 else { return None };
    let cache = site.host_expansion.borrow();
    let entry = cache.as_ref()?;
    if !site.stable_expansion_shape.get() || entry.revision != e.expansion_revision
        || !identical(&entry.callable, e.globals.get(operator)?)
    { return None; }
    match (&entry.immediate_call, operator.as_ref()) {
        (None, "if" | "fn") => e.library.projection_checks.matches(&site, operator, &entry.form),
        (Some(call), "quote") => {
            // Even a non-template quote can take try_immediate_expansion
            // during argument preparation and fill a previously cold target.
            if call.name.as_ref() != "cdr" || call.target.get() != Some(Primitive::Cdr) {
                return None;
            }
            let [_, operand] = fixed_fields(&Value::Pair(site.clone()))?;
            let Value::Pair(literal) = &call.operand else { return None };
            let literal = literal.borrow();
            (named(&literal.0, "lit") && identical(&literal.1, &operand)).then_some(())
        }
        _ => None,
    }
}

#[cfg(rbel_startup_images)]
fn warm_control_targets(e: &Evaluator, original_quote: &Rc<super::Closure>) -> Option<()> {
    if !e.private_controls_current() { return None; }
    let (revision, resolved) = &e.primitive_resolution;
    if *revision != e.expansion_revision
        || !matches!(resolved.get("join"), Some(Value::Primitive(Primitive::Join)))
        || !matches!(resolved.get("cdr"), Some(Value::Primitive(Primitive::Cdr)))
    { return None; }
    let Value::Closure(quote) = resolved.get("bootstrap-expand-quote")? else { return None };
    if !Rc::ptr_eq(quote, original_quote) { return None; }
    // These names are called directly in the private helpers. A
    // successful image let also skips its primitive descriptor. An
    // absent resolution stays absent, while a displaced one must replay.
    for (name, expected) in [("type", Primitive::Type), ("id", Primitive::Id), ("car", Primitive::Car)] {
        if resolved.get(name).is_some_and(|actual|
            !matches!(actual, Value::Primitive(primitive) if *primitive == expected)) {
            return None;
        }
    }
    for name in ["host-expand-pattern-fn", "bootstrap-expand-if", "bootstrap-expand-let"] {
        let expected = e.globals.get(name)?;
        let Value::Closure(helper) = expected else { return None };
        match resolved.get(name) {
            Some(actual) if identical(actual, expected) => {}
            None if name == "bootstrap-expand-let" && e.image_let.is_some() => {}
            _ => return None,
        }
        helper.aot.for_evaluator(e)?;
    }
    Some(())
}

// A pending operand can enter the private literal validator even for a
// closure with plain parameters. Missing one of its expansions is observable
// after a later edit in another evaluator. Check the canonical route before
// eliminating it, including the case and or templates it constructs.
#[cfg(rbel_startup_images)]
pub(in crate::eval) fn projection_control_ready(e: &Evaluator, original_quote: &Rc<super::Closure>) -> Option<()> {
    warm_control_targets(e, original_quote)?;
    ordinary_macro_transformer(e.globals.get("or")?)?.aot.for_evaluator(e)?;
    for name in ["ev", "mev", "evcall", "evcall2", "rbel/reference-evcall2", "vref",
                 "rbel/source-frame", "applym", "rbel/reference-canonical-applym",
                 "rbel/source-fn-handler", "applyf", "applylit", "applyclo"] {
        let Value::Closure(helper) = e.globals.get(name)? else { return None };
        helper.aot.for_evaluator(e)?;
    }

    // The other branches of applylit handle locations, concurrent runs
    // and extension dispatch. None can occur on the selected path.
    let ready = |target: &Value, path: &str| {
        let Value::Closure(owner) = target else { return None };
        warm_private_site(e, owner, path)
    };
    for &(name, paths) in PROJECTION_SITES {
        let target = e.globals.get(name)?;
        for path in paths { ready(target, path)?; }
    }
    let Value::Pair(handler) = live_association(&symbol("quote"), e.globals.get("forms")?.clone())? else { return None };
    ready(&handler.borrow().1, "")?;
    for &name in PROJECTION_TEMPLATES {
        warm_template(e, name)?;
    }
    Some(())
}

// A right fold of (fn (f g) (fn args (f (apply g args)))) need not
// construct any wrappers if its result is immediately called. Match the
// private closure itself so aliases and other uses of the fold work equally.
// The two admitted input forms agree on any nonempty rest argument.
#[cfg(rbel_startup_images)]
fn folds_applications(e: &Evaluator, closure: &super::Closure) -> bool {
    let Value::Symbol(input) = &closure.parameters else { return false };
    if matches!(input.as_ref(), "reduce" | "fn" | "or" | "apply" | "if")
        || closure.lexical.local_pair.iter().any(Option::is_some)
        || !closure.lexical.other_locals.is_empty()
        || closure.accumulator.is_some()
    { return false; }
    let Some([operator, combine, source]) = fixed_fields(&closure.body) else { return false };
    if !named(&operator, "reduce") { return false; }
    let uses_default = !named(&source, input);
    if uses_default {
        // The ordinary or transformer has no static expansion.
        if !matches!(&source, Value::Pair(pair) if pair.host_expansion.borrow().is_none()) { return false; }
        let Some([test, first, fallback]) = fixed_fields(&source) else { return false };
        let Some([make, identity]) = fixed_fields(&fallback) else { return false };
        if !named(&test, "or") || !named(&first, input)
            || !named(&make, "list") || !named(&identity, "idfn")
        { return false; }
    }
    thread_local! {
        static COMBINE: Value = crate::Reader::new("(fn (f g) (fn args (f (apply g args))))")
            .read_one().unwrap();
    }
    if !COMBINE.with(|expected| super::matches_syntax(&combine, expected, &mut 32)) { return false; }
    fold_wrapper_body(e, &combine).and_then(|inner| fold_wrapper_body(e, &inner)).is_some()
        && fold_helpers_ready(e, uses_default).is_some()
}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static APPLICATION_FOLDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REUSED_FOLD_PROOFS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// One machine run has one evaluator. Share only the proof about the
// operator's source and its warm macro sites. Components, arguments,
// continuations and the evaluator's own dependency guards stay live.
#[cfg(rbel_startup_images)]
#[derive(Default)]
pub(super) struct ApplicationFoldProof {
    operator: std::rc::Weak<super::Closure>,
    writes: u64,
    expansion: u64,
}

#[cfg(rbel_startup_images)]
impl ApplicationFoldProof {
    fn admits(&mut self, e: &Evaluator, operator: &Rc<super::Closure>) -> bool {
        if operator.aot.get().is_some() || operator.program.get().is_some() { return false; }
        let writes = crate::SYNTAX_WRITES.get();
        if self.operator.as_ptr() == Rc::as_ptr(operator)
            && self.writes == writes && writes != u64::MAX && self.expansion == e.expansion_revision
        {
            #[cfg(test)]
            REUSED_FOLD_PROOFS.with(|hits| hits.set(hits.get() + 1));
            return true;
        }
        if !folds_applications(e, operator) { return false; }
        self.operator = Rc::downgrade(operator);
        self.writes = writes;
        self.expansion = e.expansion_revision;
        true
    }
}

#[cfg(rbel_startup_images)]
#[inline(never)]
pub(super) fn try_application_fold(
    e: &Evaluator, closure: &Rc<super::Closure>, functions: &[Value], machine: &mut super::Machine,
    proof: &mut ApplicationFoldProof,
) -> Option<Step> {
    use super::{Continuation, Frame};

    let Frame { continuation: Continuation::Operator { operands, .. }, scope, depth } =
        machine.frames.last()? else { return None };
    // The embedded source digest covers the fold, control macros and apply
    // helpers. Both the local seal and the shared syntax epoch must be live.
    if *depth >= 1800 || !e.trusted_printer_image || !e.trusted_bundled_dependencies_current()
        || !e.library_definitions_current() || super::function_observer::active()
        || !functions.iter().all(|f| matches!(f, Value::Closure(_) | Value::Primitive(_)))
        || !proof.admits(e, closure)
    { return None; }
    // All components have already run as operands, in source order. Allow
    // only immediate inputs. An initializer could change apply before the
    // wrappers run, in which case the ordinary call must be left intact.
    let mut inputs = Vec::with_capacity(operands.len());
    for operand in operands {
        inputs.push(match operand {
            Value::Symbol(name) => e.lookup_symbol(scope, name).ok()?,
            Value::Pair(cell) if !named(&cell.borrow().0, "lit") => return None,
            value => value.clone(),
        });
    }
    let (inner, outer) = functions.split_last()?;
    let caller = machine.frames.pop()?;
    machine.scope = caller.scope;
    machine.depth = caller.depth;
    if functions.len() == 3 && matches!(inner, Value::Primitive(Primitive::Cdr)) {
        if let Some(result) = repeated_tail_add(e, closure, functions, &inputs, machine) {
            return Some(result);
        }
    }
    // The generated calls have exactly one pending argument each. Restore
    // the ordinary depths and keep every real call in the VM, including
    // error, effect and pending-add handling. No inputs remain to evaluate.
    for function in outer {
        machine.frames.push(Frame {
            continuation: Continuation::Arguments {
                callable: function.clone(), operands: vec![Value::Nil], index: 0,
            },
            scope: machine.scope.clone(), depth: machine.depth,
        });
        machine.depth += 1;
    }
    #[cfg(test)]
    APPLICATION_FOLDS.with(|hits| hits.set(hits.get() + 1));
    Some(Step::Call(inner.clone(), inputs))
}

// The next private call may be the same composition again. Admit a
// pure recursive branch with an exact nil test and a literal base. Each
// nonempty step takes the cdr and adds the same whole literal on return.
// Leave the whole continuation intact unless the entire spine is proved.
#[cfg(rbel_startup_images)]
fn repeated_tail_add(
    e: &Evaluator, operator: &Rc<super::Closure>, functions: &[Value], inputs: &[Value],
    machine: &mut super::Machine,
) -> Option<Step> {
    let [Value::Pair(first)] = inputs else { return None };
    if !matches!(first.borrow().1, Value::Pair(_)) || !e.private_controls_current() { return None; }
    let [Value::Closure(step), Value::Closure(recur), Value::Primitive(Primitive::Cdr)] = functions
        else { return None };
    let [Value::Symbol(x)] = fixed_fields(&recur.parameters)? else { return None };
    let [condition, test, initial, expression] = fixed_fields(&recur.body)?;
    let [predicate, input] = fixed_fields(&test)?;
    let [components, operand] = fixed_fields(&expression)?;
    let [compose, addition, again, tail] = fixed_fields(&components)?;
    let resolve = |name: &Value| {
        let Value::Symbol(key) = name else { return None };
        if key == &x { return None; }
        e.globals.get(key)
    };
    if !named(&condition, "if") || !named(&input, &x) || !named(&operand, &x)
        || !matches!(resolve(&compose)?, Value::Closure(c) if Rc::ptr_eq(operator, c))
        || !identical(resolve(&addition)?, &functions[0]) || !identical(resolve(&again)?, &functions[1])
        || !identical(resolve(&tail)?, &functions[2])
    { return None; }
    let Value::Closure(empty) = resolve(&predicate)? else { return None };
    let [Value::Symbol(p)] = fixed_fields(&empty.parameters)? else { return None };
    let [id, argument, nil] = fixed_fields(&empty.body)?;
    if !named(&id, "id") || !named(&argument, &p) || !matches!(nil,Value::Nil)
        || !matches!(e.globals.get("id")?, Value::Primitive(Primitive::Id)) { return None; }
    let [Value::Symbol(k)] = fixed_fields(&step.parameters)? else { return None };
    let [plus, left, right] = fixed_fields(&step.body)?;
    if !named(&plus, "+") { return None; }
    let literal = if named(&left, &k) { right } else if named(&right, &k) { left } else { return None };
    let Value::Closure(add) = e.globals.get("+")? else { return None };
    if !std::ptr::fn_addr_eq(add.aot.for_evaluator(e)?.code, try_whole_add as Native) { return None; }
    if [&x, &p, &k].into_iter().any(|name| matches!(name.as_ref(), "nil" | "t" | "if" | "id" | "lit" | "+" | "rbel-branch")) { return None; }
    for f in [recur, step, empty] {
        if f.accumulator.is_some() || f.program.get().is_some()
            || f.lexical.local_pair.iter().any(Option::is_some) || !f.lexical.other_locals.is_empty() {
            return None;
        }
    }
    if recur.aot.get().is_some() || step.aot.get().is_some() { return None; }
    empty.aot.for_evaluator(e)?;
    let Value::Pair(site) = &recur.body else { return None };
    let cache = site.host_expansion.borrow();
    let entry = cache.as_ref()?;
    if entry.revision != e.expansion_revision || entry.immediate_call.is_some()
        || !identical(&entry.callable, e.globals.get("if")?) { return None; }
    projection_expansion(site, "if", &entry.form)?;
    let unit = trusted_unit(e)?;
    let mut total = whole_length(&initial, MAX_ADD_DIGITS)?;
    let addend = whole_length(&literal, MAX_ADD_DIGITS)?;
    let mut rest = inputs[0].clone();
    let mut length = 0;
    while let Value::Pair(cell) = rest {
        length += 1;
        if machine.depth + length >= 1776 { return None; }
        total += addend;
        if total > MAX_ADD_DIGITS { return None; }
        rest = cell.borrow().1.clone();
    }
    if !matches!(rest,Value::Nil) { return None; }
    #[cfg(test)] {
        APPLICATION_FOLDS.set(APPLICATION_FOLDS.get() + length);
        FUSED_ADDS.set(FUSED_ADDS.get() + length - 1);
        RECURSIVE_ADDS.set(RECURSIVE_ADDS.get() + length);
    }
    Some(finish_additions(e, add, machine, total, unit))
}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static RECURSIVE_ADDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(all(test,rbel_startup_images))]
#[test]
fn recurrence_adds_preserve_zero_identity_cycles_and_arithmetic_rebinding() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
    let Value::Closure(target) = &e.globals["len"] else { unreachable!() };
    let [_,_,zero,_] = fixed_fields(&target.body).unwrap();
    let data = list(std::iter::repeat_n(symbol("item"), 101));
    for _ in 0..2 { e.runtime_call("len", vec![data.clone()]).unwrap(); }
    RECURSIVE_ADDS.set(0);
    assert!(identical(&e.runtime_call("len", vec![Value::Nil]).unwrap(), &zero));
    assert_eq!(RECURSIVE_ADDS.get(), 0);
    let result = e.runtime_call("len", vec![data.clone()]).unwrap();
    assert_eq!(whole_length(&result, 101), Some(101));
    assert_eq!(RECURSIVE_ADDS.replace(0), 101);
    let cycle = Value::pair(symbol("item"),Value::Nil);
    let Value::Pair(cell) = &cycle else { unreachable!() };
    cell.borrow_mut().1 = cycle.clone();
    let result = e.runtime_call("len", vec![cycle.clone()]);
    cell.borrow_mut().1 = Value::Nil;
    assert_eq!(result.err().as_deref(), Some("bootstrap evaluation depth exceeded"));
    assert_eq!(RECURSIVE_ADDS.get(), 0);
    let alternate = e.runtime_form(crate::Reader::new("(rbel-closure (x y) 'changed)").read_one().unwrap()).unwrap();
    e.globals.insert(Rc::from("+"), alternate);
    let result = e.runtime_call("len", vec![list([symbol("x"),symbol("y")])]).unwrap();
    assert!(named(&result, "changed"));
    assert_eq!(RECURSIVE_ADDS.get(), 0);
}

// Only cross a pending call whose next (and only) use of the returned value
// is the very same compiled addition. Read the live closure after the inner
// operand ran: it could have changed the body, its literals or a binding.
fn pending_addend(
    evaluator: &Evaluator, add: &Rc<super::Closure>, frame: &super::Frame, limit: usize,
) -> Option<usize> {
    let super::Continuation::Arguments { callable: Value::Closure(call), operands, index } =
        &frame.continuation else { return None };
    if frame.depth >= 1900 { return None; }
    if Rc::ptr_eq(add, call) {
        // A left operand has already run. An unevaluated right operand
        // must itself be a self-evaluating numeric literal.
        return match (operands.as_slice(), *index) {
            ([_, right], 0) => whole_length(right, limit),
            ([left, _], 1) => whole_length(left, limit),
            _ => None,
        };
    }
    // Inline a plain unary closure (fn (x) (+ x K)) or its mirror.
    // No names from the caller participate in the closure's lookup.
    if operands.len() != 1 || *index != 0 || call.aot.get().is_some()
        || call.accumulator.is_some() || call.program.get().is_some()
    { return None; }
    let [Value::Symbol(parameter)] = fixed_fields(&call.parameters)? else { return None };
    let [operator, left, right] = fixed_fields(&call.body)?;
    if !named(&operator, "+") || parameter.as_ref() == "+" { return None; }
    let Value::Closure(target) = call.lexical.get("+").or_else(|| evaluator.globals.get("+"))?
        else { return None };
    if !Rc::ptr_eq(target, add) { return None; }
    if named(&left, &parameter) {
        whole_length(&right, limit)
    } else if named(&right, &parameter) {
        whole_length(&left, limit)
    } else {
        None
    }
}

#[cfg(test)]
thread_local! {
    static FUSED_ADDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl Plan {
    #[inline]
    pub(super) fn execute(
        self, evaluator: &mut Evaluator, target: &Rc<super::Closure>, args: &[Value],
        machine: &mut super::Machine,
    ) -> Result<Option<Step>> {
        #[cfg(rbel_startup_images)]
        if let Some((scan, equality)) = PRIVATE_PREDICATE {
            if std::ptr::fn_addr_eq(self.code, scan) && machine.depth < 1700
                && predicate_loop::has_captures(args)
            {
                if let Some(value) = predicate_loop::run(evaluator, target, args, equality) {
                    return Ok(Some(Step::Done(value)));
                }
            }
        }
        // Deep calls must preserve the VM's individual depth checks.
        #[cfg(rbel_startup_images)]
        if machine.depth >= 1700 && std::ptr::fn_addr_eq(self.code, try_dispatch_applylit as Native) {
            return dispatch_applylit(evaluator, args, false);
        }
        // A cold private transformer can use a real nested machine.
        // Leave the original activation and depth checks in charge near the limit.
        #[cfg(rbel_startup_images)]
        if machine.depth >= 1700 && args.len() == 6
            && matches!(evaluator.globals.get("applyf"), Some(Value::Closure(f)) if Rc::ptr_eq(f, target))
        { return Ok(None); }
        if !std::ptr::fn_addr_eq(self.code, try_whole_add as Native)
            || machine.frames.is_empty() || super::function_observer::active()
            || !matches!(evaluator.globals.get("+"), Some(Value::Closure(add)) if Rc::ptr_eq(add, target))
        {
            #[cfg(rbel_startup_images)]
            if args.len() == 3 && machine.depth < 1800 {
                if let Some(entries) = HANDOFF {
                    if std::ptr::fn_addr_eq(self.code, entries.entry) {
                        if let Some(step) = entries.run(evaluator, target, args, machine)? {
                            return Ok(Some(step));
                        }
                    }
                }
            }
            return (self.code)(evaluator, args);
        }
        let Some(unit) = trusted_unit(evaluator) else { return Ok(None); };
        let Some(total) = whole_sum(args) else { return Ok(None); };
        Ok(Some(finish_additions(evaluator, target, machine, total, unit)))
    }
}

// The operands and canonical native + plan were checked by the caller.
// Unlike the proof for the completed calculation, each outer frame can
// still hold another operator or an unevaluated right operand.
fn finish_additions(
    evaluator: &Evaluator, target: &Rc<super::Closure>, machine: &mut super::Machine,
    mut total: usize, unit: Value,
) -> Step {
    // Keep intermediate whole numbers scalar until the first consumer
    // that could observe them. Leave that frame in place so Done restores
    // its scope and depth and passes it the usual fresh, shared-tail value.
    while let Some(frame) = machine.frames.last() {
        let Some(extra) = pending_addend(evaluator, target, frame, MAX_ADD_DIGITS - total)
            else { break };
        total += extra;
        machine.frames.pop();
        #[cfg(test)]
        FUSED_ADDS.with(|hits| hits.set(hits.get() + 1));
    }
    Step::Done(build_whole(total, unit))
}

#[inline]
fn car(value: &Value) -> Result<Value> { pair_field(value, true) }

#[inline]
fn cdr(value: &Value) -> Result<Value> { pair_field(value, false) }

// `get` with an atomic default key normally reduces to identity. When an
// entry key contains a compact number, defer to public equality.
// Replay malformed or cyclic input through the public evaluator.
fn compact_aware_atomic_get(key: &Value, entries: &Value) -> Result<Option<Step>> {
    let mut remaining = entries.clone();
    let mut seen = std::collections::HashSet::new();
    loop {
        match remaining {
            Value::Nil => return Ok(Some(Step::Done(Value::Nil))),
            Value::Pair(pair) => {
                if !seen.insert(Rc::as_ptr(&pair)) { return Err("rbel-region-declined".into()); }
                let (entry, tail) = pair.borrow().clone();
                let Ok(entry_key) = pair_field(&entry, true) else { return Err("rbel-region-declined".into()) };
                if is_valid_compact(&entry_key) || is_valid_compact_decimal(&entry_key) { return Err("rbel-region-declined".into()); }
                if identical(key, &entry_key) { return Ok(Some(Step::Done(entry))); }
                remaining = tail;
            }
            _ => return Err("rbel-region-declined".into()),
        }
    }
}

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

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    pub(super) static UNARY_READS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// The compiler accepts only a fixed, bounded tree of primitive reads on
// one parameter. Identify the actual installed entry, including through
// an alias. The same closure called through a different evaluator cannot
// borrow either the source certificate or the owner's constants.
#[cfg(rbel_startup_images)]
#[inline]
pub(super) fn unary_read(e: &Evaluator, closure: &super::Closure) -> Option<PublicLowerer> {
    let plan = closure.aot.for_evaluator(e)?;
    if plan.arity != (1, 1) || closure.accumulator.is_some() { return None; }
    let (_, read) = PRIVATE_READS.iter().find(|(code, _)| std::ptr::fn_addr_eq(*code, plan.code))?;
    if !e.trusted_bundled_dependencies_current() || !e.library_definitions_current()
        || !e.private_controls_current() || e.trace.is_some() || super::function_observer::active()
    { return None; }
    Some(*read)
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

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static SOURCE_TAIL_PROBE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

// Call only after matching a finite descriptor or closure source. Image aliases
// can share a cell with the public globe, which the dependency walk skips.
fn protected_syntax(value: &Value) -> bool {
    let Value::Pair(pair) = value else { return true };
    #[cfg(all(test, rbel_startup_images))]
    if SOURCE_TAIL_PROBE.get() == Some(Rc::as_ptr(pair) as usize) {
        SOURCE_TAIL_PROBE.set(None);
    }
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
#[derive(Clone, Copy)]
pub(in crate::eval) enum SuffixRead { Head, RowHead }

// Prove the forwarding closure against this evaluator's installed entry.
// Its parameter supplies the key and its capture supplies this exact list.
// A cached expansion, shadowed operator or displaced owner is not a read.
#[cfg(rbel_startup_images)]
pub(in crate::eval) fn suffix_read(e: &Evaluator, check: &Value, items: &Value) -> Option<SuffixRead> {
    let Value::Closure(f) = check else { return None };
    if !e.trusted_bundled_dependencies_current() || !e.private_controls_current()
        || !e.library_definitions_current() || e.trace.is_some() || e.compiled_character_check
        || super::function_observer::active() || f.program.get().is_some()
        || f.aot.get().is_some() || f.accumulator.is_some()
    { return None; }
    let [Value::Symbol(parameter)] = fixed_fields(&f.parameters)? else { return None };
    let Value::Pair(site) = &f.body else { return None };
    let [Value::Symbol(op), Value::Symbol(key), Value::Symbol(table)] =
        fixed_fields(&f.body)? else { return None };
    if parameter != key || key == table || key == op || site.host_expansion.borrow().is_some()
        || op.as_ref() == "lit" || op.starts_with("rbel-") || f.lexical.get(&op).is_some()
        || !identical(f.lexical.get(&table)?, items)
    { return None; }
    let (_, index, read) = SUFFIX_READS.iter().find(|(name, _, _)| *name == op.as_ref())?;
    let Value::Closure(target) = e.globals.get(&op)? else { return None };
    let plan = target.aot.for_evaluator(e)?;
    let expected = NATIVE.get(*index).filter(|entry| entry.0 == op.as_ref())?.4?;
    (target.accumulator.is_none() && plan.arity == (2, 2)
        && std::ptr::fn_addr_eq(plan.code, expected)).then_some(*read)
}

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

const PUBLIC_LOOKUP_LIMIT: usize = 576;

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
    let library_matches = truth(evaluator.library.matches(&globe));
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
    checked_traversal: bool,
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
        truth(checked_traversal),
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

// Called only after matching a finite bundled source. Mark the actual
// operand cells too, since an alias can edit an inlined helper at any depth.
fn watch_private_source(value: &Value, sources: &mut crate::eval::PrivateSources) {
    if let Value::Pair(pair) = value {
        sources.cells.push(Rc::downgrade(pair));
        let parts = pair.borrow();
        watch_private_source(&parts.0, sources);
        watch_private_source(&parts.1, sources);
    }
}

fn literal_at(form: Value, path: &str) -> Option<Value> {
    walk_literal(form, path, |_| {})
}

fn walk_literal(mut form: Value, path: &str, mut visit: impl FnMut(&crate::Pair)) -> Option<Value> {
    for step in path.bytes() {
        let Value::Pair(pair) = form else { return None };
        visit(&pair);
        let fields = pair.borrow();
        form = if step == b'a' { fields.0.clone() } else { fields.1.clone() };
    }
    Some(form)
}

fn protected_body(evaluator: &Evaluator, name: &str) -> bool {
    matches!(evaluator.globals.get(name), Some(Value::Closure(closure)) if protected_syntax(&closure.body))
}

pub(in super::super) fn protect_dependencies(evaluator: &Evaluator, data_root: Option<(&str, &Value)>) -> bool {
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
        // An explicitly identified data root is excluded only at this one
        // binding. Other roots and captured code can still protect an alias.
        .filter(|(name, value)| !data_root.is_some_and(|(data_name, data)|
            name.as_ref() == data_name && identical(value, data)))
        .map(|(_, value)| value.clone()).collect();
    super::super::library::Library::protect_snapshot(&evaluator.globals, &mut pending);
    let mut pairs = HashSet::new();
    let mut closures = HashSet::new();
    let mut controls = Vec::new();
    while let Some(value) = pending.pop() {
        if identical(&value, &globe) || printer.is_some_and(|snapshot| identical(&value, snapshot)) {
            continue;
        }
        match value {
            Value::Pair(pair) if pairs.insert(Rc::as_ptr(&pair)) => {
                pair.compiled_syntax.set(true);
                controls.push(Rc::downgrade(&pair));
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
    evaluator.private_sources.owner.protect(controls);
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
            let plan = closure.aot.for_evaluator(evaluator)?;
            let expected = crate::Reader::new(body).read_one().ok()?;
            if plan.arity != (0, 12)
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

pub(in super::super) fn attach(evaluator: &mut Evaluator, include_repl: bool, data_root: Option<(&str, &Value)>) -> bool {
    use super::super::super::Reader;

    if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
        return false;
    }
    // Attach the complete dependency group or leave all of it in the VM.
    let mut plan = Vec::with_capacity(NATIVE.len() + OPTIONAL_NATIVE.len() + MACRO_NATIVE.len());
    let mut literals = vec![Value::Nil; LITERALS];
    let mut sources = crate::eval::PrivateSources::default();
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
        watch_private_source(&closure.parameters, &mut sources);
        watch_private_source(&closure.body, &mut sources);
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
    protect_dependencies(evaluator, data_root);
    // Generated callers inline (list ...) as well as using the optional
    // fresh-rest entry. If either source body aliases mutable globe data,
    // leave the callers in Bel too. The unused data must stay unwatched.
    if !protected_body(evaluator, "list") || !protected_body(evaluator, "append") { return false; }

    #[cfg(rbel_startup_images)]
    {
        // Reattachment replaces the whole literal pool, even when the
        // public if handler already has a plan. Its pending function must
        // capture this handler's actual parameter and body cells.
        if protected_form_handler(evaluator, "quote", canonical_public_quote_source, Some(&mut sources)).is_none() {
            return false;
        }
        let Some(handler) = protected_form_handler(evaluator, "if", canonical_public_branch_source, Some(&mut sources))
            else { return false; };
        let Some(parameters) = literal_at(handler.body.clone(), BRANCH_FUTURE_PARAMETERS_PATH) else { return false; };
        let Some(body) = literal_at(handler.body.clone(), BRANCH_FUTURE_BODY_PATH) else { return false; };
        literals[BRANCH_FUTURE_PARAMETERS] = parameters;
        literals[BRANCH_FUTURE_BODY] = body;
    }
    for pair in sources.cells.iter().filter_map(std::rc::Weak::upgrade) {
        pair.private_source.set(true);
    }
    sources.owner = evaluator.private_sources.owner.clone();
    sources.revision.set(evaluator.private_sources.revision.get());
    evaluator.private_sources = sources.register();
    let dependencies = evaluator.compiler_dependencies();
    evaluator.compiled_literals = literals;
    // Reattachment can replace shared macro plans during another VM's run.
    #[cfg(rbel_startup_images)]
    crate::note_syntax_write();
    for (closure, arity, code, condition, name, ordinary_macro, optional) in plan {
        // Optional plans are certified once under the same dependency epoch.
        // A refused optional proof leaves the rest of the native group intact.
        let source_protected = (!optional && name != "bootstrap-expand-if")
            || protected_closure_source(&closure);
        let descriptor_protected = !ordinary_macro || protected_syntax(&evaluator.globals[name]);
        let admitted = source_protected && descriptor_protected && condition.is_none_or(|check| check(evaluator));
        closure.aot.attach(admitted.then_some(Plan { dependencies, arity, code }), evaluator);
    }
    true
}

#[cfg(all(test, rbel_startup_images))]
mod application_fold_tests {
    use super::*;
    use super::super::function_observer;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn hits() -> usize { APPLICATION_FOLDS.with(|hits| hits.replace(0)) }

    #[test]
    fn application_fold_keeps_recursive_calls_and_pending_adds() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let Value::Closure(target) = &e.globals["len"] else { unreachable!() };
        let [_, _, zero, _] = fixed_fields(&target.body).unwrap();
        hits();
        assert!(identical(&e.runtime_call("len", vec![Value::Nil]).unwrap(), &zero));
        assert_eq!(hits(), 0);
        for _ in 0..2 {
            let warm = e.runtime_call("len", vec![read("(item)")]).unwrap();
            assert_eq!(whole_length(&warm, 1), Some(1));
        }
        hits();
        let tail = list(std::iter::repeat_n(symbol("item"), 1139));
        let items = Value::pair(symbol("head"), tail.clone());
        FUSED_ADDS.with(|hits| hits.set(0));
        let first = e.runtime_call("len", vec![items.clone()]).unwrap();
        assert_eq!(hits(), 1140);
        assert_eq!(FUSED_ADDS.with(|hits| hits.get()), 1139);
        let second = e.runtime_call("len", vec![items.clone()]).unwrap();
        assert!(!identical(&first, &second));
        assert!(identical(&cdr(&items).unwrap(), &tail));
        assert_eq!(whole_length(&first, 1140), Some(1140));
        assert_eq!(whole_length(&second, 1140), Some(1140));
        let dotted = read("(a . bad)");
        assert_eq!(e.runtime_call("len", vec![dotted]).err().as_deref(), Some("expected a pair"));
    }

    #[test]
    fn application_fold_accepts_other_folds_and_keeps_aliases_and_call_order() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        let fold = e.runtime_form(read(
            "(rbel-closure paths (reduce (fn (f g) (fn args (f (apply g args)))) paths))"
        )).unwrap();
        let shared = read("(live)");
        scope.insert("pipeline".into(), fold);
        scope.insert("shared".into(), shared.clone());
        let trail = list([symbol("start")]);
        scope.insert("trail".into(), trail.clone());
        hits();
        // The innermost operation takes two arguments. Each other one takes
        // one, with the identity of the supplied pair preserved throughout.
        let call = read("((pipeline idfn cdr join) nil shared)");
        assert!(identical(&e.eval(call.clone(), &scope, 0).unwrap(), &shared));
        assert_eq!(hits(), 0, "warm both editable functions in the VM");
        assert!(identical(&e.eval(call.clone(), &scope, 0).unwrap(), &shared));
        hits();
        let result = e.eval(call, &scope, 0).unwrap();
        assert!(identical(&result, &shared));
        let result = e.eval(read(
            "((pipeline (fn (v) (xdr trail (join 'outer (cdr trail))))
                        (fn (v) (xdr trail (join 'inner (cdr trail))))) nil)"
        ), &scope, 0).unwrap();
        crate::assert_value(&trail, "(start outer inner)");
        assert!(identical(&result, &cdr(&trail).unwrap()));
        assert_eq!(hits(), if e.trusted_printer_image && e.trusted_bundled_dependencies_current() { 2 } else { 0 });
    }

    #[test]
    fn application_fold_proof_reuses_only_syntax_across_live_calls() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut scope = Scope::default();
        let left = read("((a))");
        let right = read("(b c)");
        scope.insert("left".into(), left.clone());
        scope.insert("right".into(), right.clone());
        let call = read("(join ((compose idfn car) left) ((compose idfn cdr) right))");
        e.eval(call.clone(), &scope, 0).unwrap();
        hits();
        REUSED_FOLD_PROOFS.set(0);
        let value = e.eval(call, &scope, 0).unwrap();
        assert_eq!(hits(), 2);
        assert_eq!(REUSED_FOLD_PROOFS.get(), 1);
        assert!(identical(&car(&value).unwrap(), &car(&left).unwrap()));
        assert!(identical(&cdr(&value).unwrap(), &cdr(&right).unwrap()));
    }

    #[test]
    fn application_fold_proof_expires_during_a_reentrant_capability() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let other = std::cell::RefCell::new(Evaluator::for_stdin_document().unwrap());
        let Value::Closure(fold) = &e.globals["compose"] else { unreachable!() };
        let [_, combine, _] = fixed_fields(&fold.body).unwrap();
        e.capabilities.insert("refill".into(), Rc::new(move |value| {
            assert_eq!(hits(), 1, "the first application used the fold");
            other.borrow_mut().runtime_form(combine.clone())?;
            Ok(value)
        }));
        let mut scope = Scope::default();
        scope.insert("items".into(), read("(a b c)"));
        let last = read("((compose idfn cdr) items)");
        for _ in 0..2 { e.eval(last.clone(), &scope, 0).unwrap(); }
        hits();
        REUSED_FOLD_PROOFS.set(0);
        let value = e.eval(read(r#"(join (rbel/capability "refill" ((compose idfn car) items))
                                        ((compose idfn cdr) items))"#), &scope, 0).unwrap();
        crate::assert_value(&value, "(a b c)");
        assert_eq!(REUSED_FOLD_PROOFS.get(), 0);
        assert_eq!(hits(), 0, "the second application must refill its fn site in the VM");
        crate::assert_value(&e.eval(last, &scope, 0).unwrap(), "(b c)");
        assert_eq!(hits(), 1, "fallback warmed the site again");
    }

    #[test]
    fn application_fold_proof_expires_on_shared_refills_and_edits() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut other = Evaluator::for_stdin_document().unwrap();
        let combine = read("(fn (f g) (fn args (f (apply g args))))");
        let body = list([symbol("reduce"), combine.clone(), symbol("fs")]);
        let Value::Closure(fold) = e.runtime_form(list([
            symbol("rbel-closure"), symbol("fs"), body.clone(),
        ])).unwrap() else { unreachable!() };
        let mut scope = Scope::default();
        scope.insert("pipeline".into(), Value::Closure(fold.clone()));
        for _ in 0..2 { e.eval(read("((pipeline idfn idfn) nil)"), &scope, 0).unwrap(); }
        let mut proof = ApplicationFoldProof::default();
        assert!(proof.admits(&e, &fold));
        let revision = e.expansion_revision;
        // A cache miss through another evaluator can overwrite the same
        // fn site without changing any Bel cells or our local revision.
        other.runtime_form(combine.clone()).unwrap();
        assert_eq!(e.expansion_revision, revision);
        assert!(!proof.admits(&e, &fold));
        e.runtime_form(combine).unwrap();
        assert!(proof.admits(&e, &fold));
        // The operator is ordinary user syntax outside the image seal.
        let tail = cdr(&body).unwrap();
        other.runtime_call("xdr", vec![body.clone(), body.clone()]).unwrap();
        assert_eq!(e.expansion_revision, revision);
        assert!(!proof.admits(&e, &fold));
        other.runtime_call("xdr", vec![body, tail]).unwrap();
        assert!(proof.admits(&e, &fold));
        drop(scope);
        drop(fold);
        assert!(proof.operator.upgrade().is_none());
    }

    #[test]
    fn application_fold_declines_captures_initializers_and_observed_calls() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        let shadow = e.runtime_form(read("(rbel-closure (g args) 'shadow)")).unwrap();
        scope.insert("apply".into(), shadow);
        hits();
        let result = e.eval(read(
            "(((rbel-closure fs (reduce (fn (f g) (fn args (f (apply g args)))) fs)) idfn cdr) nil)"
        ), &scope, 0).unwrap();
        crate::assert_value(&result, "shadow");
        let trail = read("(start)");
        scope.insert("trail".into(), trail.clone());
        let result = e.eval(read("((compose idfn car) (xdr trail (join 'once (cdr trail))))"), &scope, 0).unwrap();
        crate::assert_value(&trail, "(start once)");
        crate::assert_value(&result, "once");
        let escaped = e.runtime_form(read("(compose idfn cdr)")).unwrap();
        for _ in 0..2 {
            crate::assert_value(&e.call(escaped.clone(), vec![read("(a b)")], &scope, 0).unwrap(), "(b)");
        }
        let _observer = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        let result = e.runtime_form(read("((compose idfn cdr) nil)")).unwrap();
        function_observer::interactive_stop(&e).unwrap();
        assert!(matches!(result, Value::Nil));
        assert_eq!(hits(), 0);
    }

    #[test]
    fn application_fold_respects_cached_outer_and_inner_functions_after_shared_edits() {
        for outer in [true, false] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
            let mut other = Evaluator::for_stdin_document().unwrap();
            for _ in 0..2 { e.runtime_form(read("((compose idfn idfn) nil)")).unwrap(); }
            assert!(fold_helpers_ready(&e, false).is_some());
            let combine = read("(fn (f g) (fn args 'old))");
            let inner = literal_at(combine.clone(), "dda").unwrap();
            let (edited, replacement) = if outer {
                (combine.clone(), read("(fn args (f (apply g args)))"))
            } else {
                (inner, read("(f (apply g args))"))
            };
            // Warm both fn sites so only the stale expansion can block entry.
            // The other evaluator does not advance our local cache revision.
            e.runtime_form(edited.clone()).unwrap();
            e.runtime_form(if outer { replacement.clone() } else { combine.clone() }).unwrap();
            let cell = literal_at(edited, "dd").unwrap();
            other.runtime_call("xar", vec![cell, replacement]).unwrap();
            assert!(e.trusted_bundled_dependencies_current() && e.library_definitions_current());
            let body = list([symbol("reduce"), combine, symbol("fs")]);
            let fold = e.runtime_form(list([symbol("rbel-closure"), symbol("fs"), body])).unwrap();
            let mut scope = Scope::default();
            scope.insert("pipeline".into(), fold);
            hits();
            let call = read("((pipeline idfn idfn) nil)");
            crate::assert_value(&e.eval(call.clone(), &scope, 0).unwrap(), "old");
            crate::assert_value(&e.eval(call, &scope, 0).unwrap(), "old");
            assert_eq!(hits(), 0);
        }
    }

    #[test]
    fn application_fold_warms_again_before_shared_edits_to_restored_functions() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut other = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(fold) = &e.globals["compose"] else { unreachable!() };
        let [_, combine, _] = fixed_fields(&fold.body).unwrap();
        let [_, _, inner] = fixed_fields(&combine).unwrap();
        let cell = literal_at(inner, "dd").unwrap();
        let call = read("((compose idfn idfn) nil)");
        hits();
        for _ in 0..2 {
            // An unrelated write expires the expansion cache but leaves
            // the protected syntax intact. Refill the expansion first,
            // then resolve its template targets before folding again.
            e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
            assert_eq!(hits(), 0, "cold expansions");
            assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
            assert_eq!(hits(), 0, "cold targets");
            assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
            assert_eq!(hits(), 1);
        }
        // An edit through another evaluator disables the plan without
        // expiring the freshly cached expansion used by the ordinary VM.
        other.runtime_call("xar", vec![cell, read("'edited")]).unwrap();
        assert!(!e.library_definitions_current());
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        assert_eq!(hits(), 0);
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        crate::assert_value(&e.runtime_form(call).unwrap(), "edited");
        assert_eq!(hits(), 0);
    }

    const HELPERS: [&str; 4] = ["(reduce idfn '(x))", "(bootstrap-apply-arguments '(args))",
        "(bootstrap-apply-form 'g 'args)", "(bootstrap-or-form 'fs 'rest)"];

    fn warm_except(e: &mut Evaluator, missing: &str) {
        let Value::Closure(fold) = &e.globals["compose"] else { unreachable!() };
        let [_, combine, _] = fixed_fields(&fold.body).unwrap();
        let [_, _, inner] = fixed_fields(&combine).unwrap();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        e.runtime_form(combine).unwrap();
        e.runtime_form(inner).unwrap();
        for helper in HELPERS {
            if helper != missing {
                for _ in 0..2 { e.runtime_form(read(helper)).unwrap(); }
            }
        }
        if missing != "bootstrap-expand-apply" {
            e.resolve_primitive(&symbol("bootstrap-expand-apply")).unwrap();
        }
    }

    #[test]
    fn application_fold_requires_warm_conditional_and_template_sites() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let call = read("((compose idfn idfn) nil)");
        hits();
        for missing in HELPERS {
            warm_except(&mut e, missing);
            assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
            assert_eq!(hits(), 0, "missing {missing}");
            e.runtime_form(read(missing)).unwrap();
            assert!(fold_helpers_ready(&e, true).is_some());
            assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
            assert_eq!(hits(), 1, "warmed {missing}");
        }
    }

    #[test]
    fn application_fold_preserves_apply_resolution_across_a_shared_registry_edit() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut other = Evaluator::for_stdin_document().unwrap();
        let name = "bootstrap-expand-apply";
        let registry = super::super::proper_list(e.globals["bootstrap-primitives"].clone()).unwrap();
        let entry = registry.into_iter().find(|cell| car(cell).is_ok_and(|key| named(&key, name))).unwrap();
        let replacement = other.runtime_form(read("(rbel-closure (f args) '(quote changed-apply))")).unwrap();
        let call = read("((compose idfn idfn) nil)");
        warm_except(&mut e, name);
        assert_eq!(e.primitive_resolution.0, e.expansion_revision);
        assert!(!e.primitive_resolution.1.contains_key(name));
        hits();
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        assert_eq!(hits(), 0, "the VM must resolve apply despite hot helpers");
        assert!(e.primitive_resolution.1.contains_key(name));
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        assert_eq!(hits(), 1, "the resolved transformer permits folding");
        other.runtime_call("xdr", vec![entry, replacement]).unwrap();
        assert!(!e.library_definitions_current());
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        assert_eq!(hits(), 0, "the VM still uses the old resolution");
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        crate::assert_value(&e.runtime_form(call).unwrap(), "changed-apply");
    }

    #[test]
    fn application_fold_preserves_template_target_visible_to_another_evaluator() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut other = Evaluator::for_stdin_document().unwrap();
        // Share the quote descriptor and helper but give the second VM
        // a different primitive for the literal emitted by quote.
        let registry = Value::pair(Value::pair(symbol("cdr"), Value::Primitive(Primitive::Car)),
            other.globals["bootstrap-primitives"].clone());
        other.runtime_call("rbel-bind", vec![symbol("quote"), e.globals["quote"].clone()]).unwrap();
        other.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        for _ in 0..2 { e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap(); }
        assert_eq!(e.expansion_revision, other.expansion_revision);
        let call = read("((compose idfn idfn) nil)");
        hits();
        for _ in 0..2 { e.runtime_form(call.clone()).unwrap(); }
        assert_eq!(hits(), 0, "the second call resolves the quoted template leaves");
        e.runtime_form(call).unwrap();
        assert_eq!(hits(), 1);
        let build = |vm: &mut Evaluator| vm.call(e.globals["bootstrap-apply-form"].clone(),
            vec![symbol("g"), symbol("args")], &Scope::default(), 0).unwrap();
        crate::assert_value(&build(&mut other), "(rbel-host-call g args)");
        other.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        crate::assert_value(&car(&build(&mut other)).unwrap(), "lit");
    }

    #[test]
    fn application_fold_preserves_first_application_after_an_escaped_wrapper() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut other = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(helper) = &e.globals["bootstrap-apply-arguments"] else { unreachable!() };
        let cell = literal_at(helper.body.clone(), "dd").unwrap();
        let call = read("((compose idfn idfn) nil)");
        hits();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        let _escaped = e.runtime_form(read("(compose idfn idfn)")).unwrap();
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        assert_eq!(hits(), 0);
        // The other evaluator invalidates the plan but our cached conditional
        // must still return the original argument until a local write.
        other.runtime_call("xar", vec![cell, read("'nil")]).unwrap();
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        assert_eq!(e.runtime_form(call).err().as_deref(), Some("not enough bootstrap arguments"));
        assert_eq!(hits(), 0);
    }

    #[test]
    fn application_fold_preserves_or_expansion_after_shared_reattachment() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let mut other = Evaluator::for_stdin_document().unwrap();
        let call = read("((compose idfn idfn) nil)");
        let descriptor = e.globals["or"].clone();
        let transformer = ordinary_macro_transformer(&descriptor).unwrap();
        let test_slot = cdr(&transformer.body).unwrap();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        for _ in 0..3 { assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil)); }
        let Value::Closure(fold) = &e.globals["compose"] else { unreachable!() };
        let mut proof = ApplicationFoldProof::default();
        assert!(proof.admits(&e, fold));

        // Attaching the shared transformer in another VM changes its native
        // plan, without editing the source or advancing our local revision.
        other.runtime_call("rbel-bind", vec![symbol("or"), descriptor]).unwrap();
        other.activate_bundled_compiler(false);
        assert!(transformer.aot.get().is_none_or(|p| p.dependencies != e.compiler_dependencies()));
        assert!(e.trusted_bundled_dependencies_current() && e.library_definitions_current());
        assert!(!proof.admits(&e, fold));
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));

        // The interpreted transformer just cached its if. A shared edit
        // must respect that expansion until our own next revision.
        other.runtime_call("xar", vec![test_slot, symbol("t")]).unwrap();
        assert!(matches!(e.runtime_form(call.clone()).unwrap(), Value::Nil));
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        assert_eq!(e.runtime_form(call).err().as_deref(), Some("expected a callable value"));
    }

    #[test]
    fn application_fold_declines_local_rebindings_and_shared_operator_edits() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        hits();
        e.runtime_form(read("(rbel-bind 'apply (rbel-closure (g args) 'changed))")).unwrap();
        crate::assert_value(&e.runtime_form(read("((compose idfn car) nil)")).unwrap(), "changed");
        assert_eq!(hits(), 0);

        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut other = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(helper) = &e.globals["bootstrap-expand-apply"] else { unreachable!() };
        let body = helper.body.clone();
        // Even an edit through a second evaluator that preserves the value
        // invalidates the shared proof without moving the local epoch.
        other.runtime_call("xar", vec![body.clone(), car(&body).unwrap()]).unwrap();
        crate::assert_value(&e.runtime_form(read("((compose idfn cdr) nil)")).unwrap(), "nil");
        assert_eq!(hits(), 0);
    }
}

#[cfg(test)]
mod pending_add_tests {
    use super::*;
    use super::super::function_observer;
    use crate::eval::integer_value as num;

    fn enabled() -> bool {
        !NATIVE.is_empty() && CANONICAL_PRS_IMAGE_SOURCES
            && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }

    fn run(e: &mut Evaluator, form: Value, expected: usize) -> Value {
        FUSED_ADDS.with(|hits| hits.set(0));
        let value = e.runtime_form(form).unwrap();
        assert_eq!(FUSED_ADDS.with(|hits| hits.get()), expected);
        value
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn recurrence_passes_the_sum_to_only_ready_additions() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image || !e.trusted_bundled_dependencies_current() { return; }
        let xs = list(std::iter::repeat_n(symbol("item"), 64));
        let inner = list([symbol("len"), list([symbol("quote"), xs])]);
        for _ in 0..2 { e.runtime_form(inner.clone()).unwrap(); }
        for expr in [
            list([symbol("+"), inner.clone(), num(2)]),
            list([symbol("+"), num(2), inner.clone()]),
        ] {
            RECURSIVE_ADDS.set(0);
            let sum = run(&mut e, expr, 64);
            assert_eq!(whole_length(&sum, 66), Some(66));
            assert_eq!(RECURSIVE_ADDS.get(), 64);
        }

        // A right operand that has not run must keep its actual frame.
        let slot = list([symbol("before")]);
        let write = list([symbol("xar"), list([symbol("quote"), slot.clone()]), num(2)]);
        let revision = e.expansion_revision;
        RECURSIVE_ADDS.set(0);
        let result = run(&mut e, list([symbol("+"), inner, write]), 63);
        assert_eq!(RECURSIVE_ADDS.get(), 64);
        assert_eq!(e.expansion_revision, revision + 1);
        assert_eq!(whole_length(&result, 66), Some(66));
        assert_eq!(whole_length(&car(&slot).unwrap(), 2), Some(2));
    }

    #[test]
    fn repeated_unary_calls_share_only_the_unit() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let items = list(std::iter::repeat_n(symbol("item"), 1150));
        let form = list([symbol("len"), list([symbol("quote"), items])]);
        let first = run(&mut e, form.clone(), 1149);
        let second = run(&mut e, form, 1149);
        assert_eq!(whole_length(&first, 1150), Some(1150));
        assert!(!identical(&first, &second));
        let digits = |n| literal_at(n, "ddada").unwrap();
        let (mut a, mut b) = (digits(first), digits(second));
        for _ in 1..1150 {
            assert!(!identical(&a, &b));
            a = cdr(&a).unwrap();
            b = cdr(&b).unwrap();
        }
        assert!(identical(&a, &e.globals["i1"]) && identical(&a, &b));
    }

    #[test]
    fn nested_additions_in_both_positions_match_observed_execution() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let plus = symbol("+");
        let offset = list([symbol("rbel-closure"), list([symbol("v")]),
            list([plus.clone(), num(7), symbol("v")])]);
        let inner = list([plus.clone(), num(10), num(-2)]);
        let right = list([plus.clone(), num(4), inner]);
        let form = list([plus, list([offset, right]), num(3)]);
        let result = run(&mut e, form.clone(), 3);
        assert_eq!(whole_length(&result, 22), Some(22));
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        let observed = run(&mut e, form, 0);
        function_observer::interactive_stop(&e).unwrap();
        assert!(same_syntax(&observed, &result));
    }

    #[test]
    fn pending_add_rechecks_plus_body_shared_with_another_evaluator() {
        use super::super::{Continuation, Frame, Machine};
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut other = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(plus) = e.globals["+"].clone() else { unreachable!() };
        let plan = plus.aot.get().expect("whole addition plan must attach");
        let args = [num(2), num(3)];
        // The outer (+ 1 ...) is waiting for the inner (+ 2 3).
        let pending = || Machine {
            frames: vec![Frame {
                continuation: Continuation::Arguments {
                    callable: Value::Closure(plus.clone()), operands: vec![num(1), Value::Nil], index: 1,
                },
                scope: Rc::default(), depth: 0,
            }],
            operand_buffers: None, scope: Rc::default(), depth: 1,
        };
        let mut machine = pending();
        let Some(Step::Done(sum)) = plan.execute(&mut e, &plus, &args, &mut machine).unwrap()
            else { panic!("expected fused addition") };
        assert_eq!(whole_length(&sum, 6), Some(6));
        assert!(machine.frames.is_empty());

        other.runtime_call("xar", vec![plus.body.clone(), symbol("quote")]).unwrap();
        assert!(!e.trusted_bundled_dependencies_current());
        assert!(!e.library_definitions_current());
        assert!(trusted_unit(&e).is_none());
        let mut machine = pending();
        assert!(plan.execute(&mut e, &plus, &args, &mut machine).unwrap().is_none());
        assert_eq!(machine.frames.len(), 1);
    }

    #[test]
    fn live_operands_and_shadowed_calls_stop_fusion() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |s| crate::Reader::new(s).read_one().unwrap();
        let inner = list([symbol("+"), num(3), num(5)]);
        let effect = list([symbol("original")]);
        let write = list([symbol("xar"), list([symbol("quote"), effect.clone()]), num(2)]);
        let partial = list([symbol("+"), inner.clone(), num(4)]);
        let result = run(&mut e, list([symbol("+"), partial, write]), 1);
        assert_eq!(whole_length(&result, 14), Some(14));
        assert_eq!(whole_length(&car(&effect).unwrap(), 2), Some(2));

        let body = list([symbol("+"), symbol("x"), num(1)]);
        let wrapper = list([symbol("rbel-closure"), list([symbol("x")]), body.clone()]);
        let factory = list([symbol("rbel-closure"), list([symbol("+")]), wrapper.clone()]);
        let shadow = list([factory, read("(rbel-closure (x y) (quote shadow))")]);
        crate::assert_value(&run(&mut e, list([shadow, inner.clone()]), 0), "shadow");

        let parameter = list([symbol("rbel-closure"), list([symbol("+")]),
            list([symbol("+"), symbol("+"), num(1)])]);
        let error = e.runtime_form(list([parameter, inner.clone()])).err().unwrap();
        assert_eq!(error, "expected a callable value");

        // Replace the operator while its argument is being computed.
        let change = list([symbol("xar"), list([symbol("quote"), body]), read("(quote id)")]);
        let value = list([symbol("rbel-branch"), change, inner, Value::Nil]);
        assert!(matches!(run(&mut e, list([wrapper, value]), 0), Value::Nil));
    }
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
    fn assignment_recording_data_does_not_hide_compiled_code_mutations() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for entry in NATIVE.iter().chain(OPTIONAL_NATIVE).chain(MACRO_NATIVE) {
            assert!(!entry.2.contains("rbel/assignment-events") && !entry.3.contains("rbel/assignment-events"),
                "the recorder is mutable data, but {} uses it as a compiler input", entry.0);
        }

        // Ordinary runtime bindings remain protected; the exception is
        // available only to the test fixture that owns this data object.
        let mut ordinary = Evaluator::for_stdin_document().unwrap();
        let ordinary_data = Value::pair(Value::Nil, Value::Nil);
        ordinary.globals.insert(Rc::from("rbel/assignment-events"), ordinary_data.clone());
        ordinary.activate_bundled_compiler(false);
        let before = ordinary.compiler_dependencies();
        ordinary.runtime_call("xdr", vec![ordinary_data, list([symbol("warning")])]).unwrap();
        assert_ne!(before, ordinary.compiler_dependencies());

        let mut e = Evaluator::for_stdin_document().unwrap();
        let buffer = Value::pair(Value::Nil, Value::Nil);
        e.globals.insert(Rc::from("rbel/assignment-events"), buffer.clone());
        e.activate_bundled_compiler_for_test_data("rbel/assignment-events");
        let before = e.compiler_dependencies();
        e.runtime_call("xdr", vec![buffer, list([symbol("warning")])]).unwrap();
        assert_eq!(before, e.compiler_dependencies());

        // A fresh pair also reachable through another runtime binding must be
        // protected even when this particular binding is designated as data.
        let alias = Value::pair(Value::Nil, Value::Nil);
        e.globals.insert(Rc::from("rbel/assignment-events"), alias.clone());
        e.globals.insert(Rc::from("test/other-root"), alias.clone());
        e.activate_bundled_compiler_for_test_data("rbel/assignment-events");
        let before = e.compiler_dependencies();
        e.runtime_call("xdr", vec![alias, list([symbol("changed")])]).unwrap();
        assert_ne!(before, e.compiler_dependencies());

        // The excluded root may alias code. That code must still be protected
        // by its actual compiler dependency, regardless of the extra alias.
        let Value::Closure(closure) = &e.globals["rbel/reader-form"] else { unreachable!() };
        let code = closure.body.clone();
        e.globals.insert(Rc::from("rbel/assignment-events"), code.clone());
        e.activate_bundled_compiler_for_test_data("rbel/assignment-events");
        let before = e.compiler_dependencies();
        e.runtime_call("xdr", vec![code, Value::Nil]).unwrap();
        assert_ne!(before, e.compiler_dependencies());
    }


    #[test]
    fn dispatch_tail_macro_expansion_keeps_the_private_row_scope() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(dispatch) = e.globals["rbel/region-dispatch"].clone() else { unreachable!() };
        let name = "rbel/region-dispatch";
        let key = list([symbol("key")]);
        let row = list([key.clone(), e.globals["id"].clone(), Value::Nil, Value::Nil]);
        let args = vec![key, list([row.clone()]), Value::Nil];
        let transformer = e.runtime_form(Reader::new("(rbel-closure nil 'row)").read_one().unwrap()).unwrap();
        let descriptor = list([symbol("lit"), symbol("mac"), transformer]);
        e.runtime_call("xar", vec![cdr(&row).unwrap(), descriptor]).unwrap();

        // The macro returns the symbol row. Its expansion reads the dispatcher's let binding.
        let plan = dispatch.aot.take();
        let reference = e.runtime_call(name, args.clone()).unwrap();
        assert!(identical(&reference, &row));
        dispatch.aot.set(plan);
        if CANONICAL_PRS_IMAGE_SOURCES && !NATIVE.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            let plan = plan.expect("dispatcher must compile");
            assert_eq!(plan.dependencies, e.compiler_dependencies());
            assert!(e.trusted_bundled_dependencies_current());
            assert!((plan.code)(&mut e, &args).unwrap().is_none());
        }
        let result = e.runtime_call(name, args).unwrap();
        assert!(identical(&result, &reference));
    }

    // Edit the installed private primitive table
    // in place, then reattach. The actual macro must handle the next invocation.
    #[test]
    fn dispatch_tail_observes_apply_transformer_registry_edits() {
        if !CANONICAL_PRS_IMAGE_SOURCES || NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return;
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let name = "rbel/region-dispatch";
        let Value::Closure(dispatch) = e.globals[name].clone() else { unreachable!() };
        let plan = dispatch.aot.get().expect("dispatcher must compile");
        let key = list([symbol("key")]);
        let row = list([key.clone(), e.globals["id"].clone(), Value::Nil, Value::Nil]);
        let args = vec![key, list([row]), list([symbol("x"), symbol("x")])];
        assert!(matches!((plan.code)(&mut e, &args).unwrap(), Some(Step::Call(_, _))));
        let registry = proper_list(e.globals["bootstrap-primitives"].clone()).unwrap();
        let entry = registry.into_iter().find(|entry|
            car(entry).is_ok_and(|head| identical(&head, &symbol("bootstrap-expand-apply")))).unwrap();
        let replacement = e.runtime_form(Reader::new(
            "(rbel-closure (function arguments) '(quote changed-apply))"
        ).read_one().unwrap()).unwrap();
        e.runtime_call("xdr", vec![entry, replacement]).unwrap();
        assert_ne!(plan.dependencies, e.compiler_dependencies());
        e.activate_bundled_compiler(false);
        assert!(!e.trusted_bundled_dependencies_current());
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
        crate::assert_value(&e.runtime_call(name, args.clone()).unwrap(), "changed-apply");

        // With the embedded-image provenance guard, a synthetic altered image
        // cannot acquire the shortcut even if a test explicitly reseals it.
        #[cfg(rbel_startup_images)]
        {
            let image = e.encode_startup(&Value::Nil).unwrap();
            let mut restored = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
            restored.seal_trusted_bundled_dependencies();
            assert!(restored.trusted_bundled_dependencies_current());
            crate::assert_value(&restored.runtime_call(name, args).unwrap(), "changed-apply");
        }
    }

    #[test]
    fn compiled_dispatch_tail_reads_live_rows_and_keeps_guards() {
        if !CANONICAL_PRS_IMAGE_SOURCES || NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(dispatch) = &e.globals["rbel/region-dispatch"] else { unreachable!() };
        let plan = dispatch.aot.get().expect("dispatcher must compile");
        let key = list([symbol("key")]);
        let shared = list([symbol("shared")]);
        let row = list([key.clone(), e.globals["id"].clone(), symbol("third"), Value::Nil]);
        let mut args = [key, list([row.clone()]), list([shared.clone(), shared.clone()])];
        let Some(Step::Call(target, values)) = (plan.code)(&mut e, &args).unwrap() else { panic!() };
        assert!(identical(&target, &e.globals["id"]));
        assert_eq!(values.len(), 2);
        assert!(values.iter().all(|v| identical(v, &shared)));
        let join = e.globals["join"].clone();
        e.runtime_call("xar", vec![cdr(&row).unwrap(), join.clone()]).unwrap();
        let Some(Step::Call(target, _)) = (plan.code)(&mut e, &args).unwrap() else { panic!() };
        assert!(identical(&target, &join));
        for bad in [list([shared.clone()]), list([shared.clone(), shared.clone(), join]),
                    list([list([symbol("lit"), symbol("num"), symbol("foreign")]), shared])] {
            args[2] = bad;
            let Some(Step::Call(target, _)) = (plan.code)(&mut e, &args).unwrap() else { panic!() };
            assert!(identical(&target, &e.globals["err"]));
        }
        e.trusted_printer_image = false;
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
        e.trusted_printer_image = true;
        e.trusted_bundled_dependencies = None;
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
    }

    #[test]
    fn compiled_whole_add_matches_reference_shape_and_identity() {
        fn pairs(value: &Value, out: &mut Vec<Value>) {
            if let Value::Pair(pair) = value {
                out.push(value.clone());
                let fields = pair.borrow();
                pairs(&fields.0, out);
                pairs(&fields.1, out);
            }
        }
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
        assert_eq!(plan.arity, (1, 2));
        let binary = [(0, 0), (1, 0), (0, 1), (21, 4), (1000, 1), (1, -1), (2, -1), (32, -1), (32, -31), (32, -32)];
        let cases = binary.into_iter().map(|(x, y)| (x, Some(y)))
            .chain([0, 1, 2, 32].into_iter().map(|x| (x, None)));
        for (left, other) in cases {
            let mut arguments = vec![integer(left)];
            if let Some(right) = other { arguments.push(integer(right)); }
            let right = other.unwrap_or(0);
            let Some(Step::Done(fast)) = (plan.code)(&mut e, &arguments).unwrap() else {
                panic!("whole addition declined {left}, {other:?}");
            };
            let trust = e.trusted_bundled_dependencies.take();
            let reference = e.runtime_call("+", arguments.to_vec()).unwrap();
            e.trusted_bundled_dependencies = trust;
            assert!(same_syntax(&fast, &reference));
            if other.is_none() || right < 0 {
                let (mut fast_pairs, mut reference_pairs, mut input_pairs) = (Vec::new(), Vec::new(), Vec::new());
                pairs(&fast, &mut fast_pairs);
                pairs(&reference, &mut reference_pairs);
                for argument in &arguments { pairs(argument, &mut input_pairs); }
                assert_eq!(fast_pairs.len(), reference_pairs.len());
                for (i, (fast_pair, reference_pair)) in fast_pairs.iter().zip(&reference_pairs).enumerate() {
                    for input in &input_pairs {
                        assert_eq!(identical(fast_pair, input), identical(reference_pair, input));
                    }
                    for (fast_other, reference_other) in fast_pairs[..i].iter().zip(&reference_pairs[..i]) {
                        assert_eq!(identical(fast_pair, fast_other), identical(reference_pair, reference_other));
                    }
                }
            }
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
        for args in [vec![], vec![integer(-1)], vec![integer(4097)], vec![symbol("x")],
                     vec![integer(1), integer(2), integer(3)]] {
            assert!((plan.code)(&mut e, &args).unwrap().is_none());
        }
        assert!((plan.code)(&mut e, &[integer(-2), integer(3)]).unwrap().is_none());
        assert!((plan.code)(&mut e, &[integer(1), integer(-2)]).unwrap().is_none());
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
    #[cfg(rbel_startup_images)]
    fn compiled_printer_tree_observes_rebound_token_helper() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(traversal) = evaluator.globals["rbel/display-tree-item"].clone() else {
            panic!("display traversal must be a closure");
        };
        let plan = traversal.aot.get().expect("display traversal must have an attached native plan");
        assert_eq!(plan.dependencies, evaluator.compiler_dependencies());
        let args = [symbol("alpha"), Value::Nil, Value::Nil, Value::Nil, symbol("t")];
        let Some(Step::Done(before)) = (plan.code)(&mut evaluator, &args).unwrap() else {
            panic!("native display traversal must return a result");
        };

        let rebind = Reader::new(
            r#"(rbel-bind 'rbel/tree-token (rbel-closure (value fuel) "z"))"#)
            .read_one().unwrap();
        evaluator.runtime_form(rebind).unwrap();
        assert_ne!(plan.dependencies, evaluator.compiler_dependencies());
        let Some(Step::Done(after)) = (plan.code)(&mut evaluator, &args).unwrap() else {
            panic!("native display traversal must return the rebound result");
        };
        assert!(!same_syntax(&before, &after));
        assert!(same_syntax(
            &after, &list([text_value("z"), Value::Nil, Value::Nil])));
        assert!(same_syntax(
            &evaluator.runtime_call("rbel/display-tree-item", args.to_vec()).unwrap(),
            &after));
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

    #[cfg(rbel_startup_images)]
    #[test]
    fn private_body_edit_also_retires_the_overlapping_branch_program() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(branch) = e.globals["bootstrap-expand-if"].clone() else { unreachable!() };
        assert_eq!(branch.aot.get().unwrap().dependencies, e.compiler_dependencies());
        let program = branch.program.get().unwrap();
        assert!(matches!(e.runtime_call("bootstrap-expand-if", vec![]).unwrap(), Value::Nil));
        writer.runtime_call("xar", vec![branch.body.clone(), symbol("lit")]).unwrap();
        assert_eq!(program.revision, e.syntax_revision);
        let result = e.runtime_call("bootstrap-expand-if", vec![]).unwrap();
        assert!(identical(&result, &branch.body));

        let image = e.encode_startup(&branch.body).unwrap();
        let (mut restored, body) = Evaluator::decode_startup(crate::source::Document::stdin().unwrap(), &image).unwrap();
        let Value::Closure(branch) = &restored.globals["bootstrap-expand-if"] else { unreachable!() };
        assert!(branch.program.get().is_none());
        assert!(identical(&restored.runtime_call("bootstrap-expand-if", vec![]).unwrap(), &body));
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

    #[cfg(rbel_startup_images)]
    #[test]
    fn compiled_inspection_observes_private_body_writes_across_evaluators() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (local, operand) in [(true, false), (false, false), (true, true), (false, true)] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut other = Evaluator::for_stdin_document().unwrap();
            let Value::Closure(literal) = e.globals["literal"].clone() else { unreachable!() };
            let Value::Closure(ev) = &e.globals["ev"] else { unreachable!() };
            let before = ev.aot.get().unwrap().dependencies;
            assert!(e.trusted_bundled_dependencies_current());
            let call = list([symbol("unbound-inspection-operator")]);
            let stack = list([list([call.clone(), Value::Nil])]);
            let machine = list([Value::Nil, e.globals["globe"].clone()]);
            other.runtime_call("xdr", vec![list([symbol("data")]), list([symbol("t")])]).unwrap();
            assert_eq!(before, e.compiler_dependencies());
            assert!(matches!(e.runtime_call("literal", vec![call.clone()]).unwrap(), Value::Nil));

            let writer = if local { &mut e } else { &mut other };
            if operand {
                // Edit the first operand of the original (or ...) through its list spine.
                writer.runtime_call("xar", vec![cdr(&literal.body).unwrap(), symbol("t")]).unwrap();
            } else {
                writer.runtime_call("xdr", vec![literal.body.clone(), list([symbol("t")])]).unwrap();
            }
            assert_ne!(before, e.compiler_dependencies());
            let result = e.runtime_call("ev", vec![stack, Value::Nil, machine]).unwrap();
            assert!(identical(&result, &call));
            crate::assert_value(&e.runtime_call("literal", vec![call]).unwrap(), "t");
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn foreign_control_fill_follows_only_the_owner_across_reattachments() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut victim = Evaluator::for_stdin_document().unwrap();
        let mut independent = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let read = |s| Reader::new(s).read_one().unwrap();
        let owner = victim.private_sources.owner.clone();
        let Value::Closure(helper) = &victim.globals["okparms"] else { unreachable!() };
        let site = helper.body.clone();
        let Value::Pair(cell) = &site else { unreachable!() };
        let size = owner.sites.borrow().len();
        assert!(owner.sites.borrow().iter().any(|entry| entry.as_ptr() == Rc::as_ptr(cell)));
        victim.activate_bundled_compiler(false);
        assert!(Rc::ptr_eq(&owner, &victim.private_sources.owner));
        assert_eq!(size, owner.sites.borrow().len());
        let replacement = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
        let registry = Value::pair(Value::pair(symbol("bootstrap-expand-if"), replacement),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), victim.globals["if"].clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision <= victim.expansion_revision {
            peer.runtime_call("xar", vec![read("(data)"), symbol("other")]).unwrap();
        }
        assert!(matches!(peer.runtime_form(read("(if t a b)")).unwrap(), Value::Nil));
        assert!(victim.private_controls_current() && independent.private_controls_current());
        assert!(matches!(peer.runtime_form(site.clone()).unwrap(), Value::Nil));
        assert!(peer.private_controls_current() && independent.private_controls_current());
        assert!(!victim.private_controls_current());
        drop(peer);
        victim.activate_bundled_compiler(false);
        independent.activate_bundled_compiler(false);
        assert!(!victim.private_controls_current());
        assert!(independent.private_controls_current());
        assert!(victim.trusted_bundled_dependencies_current());
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn private_handler_edits_retire_initial_and_reattached_plans() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for reattach in [false, true] {
            for name in ["if", "rbel/reference-canonical-applym", "rbel/source-fn-handler"] {
                let mut e = Evaluator::for_stdin_document().unwrap();
                let mut other = Evaluator::for_stdin_document().unwrap();
                if reattach { e.activate_bundled_compiler(false); }
                let handler = if name == "if" {
                    cdr(&live_association(&symbol("if"), e.globals["forms"].clone()).unwrap()).unwrap()
                } else { e.globals[name].clone() };
                let Value::Closure(ref closure) = handler else { unreachable!() };
                let plan = closure.aot.for_evaluator(&e).expect("installed handler");
                assert_eq!(plan.dependencies, e.compiler_dependencies());
                let mut args = vec![Value::Nil; plan.arity.0];
                *args.last_mut().unwrap() = list([Value::Nil, e.globals["globe"].clone()]);
                other.runtime_call("xar", vec![closure.body.clone(), symbol("lit")]).unwrap();
                let result = e.call(handler.clone(), args, &Scope::default(), 0).unwrap();
                assert!(identical(&result, &closure.body), "{name}, reattach={reattach}");
                assert!(!e.trusted_bundled_dependencies_current());
                assert!(closure.aot.get().is_none());
            }
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn unrelated_private_body_edit_keeps_reduce_from_warming_its_conditional() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut a = Evaluator::for_stdin_document().unwrap();
        let mut b = Evaluator::for_stdin_document().unwrap();
        let read = |s| Reader::new(s).read_one().unwrap();
        a.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        let Value::Closure(reduce) = a.globals["reduce"].clone() else { unreachable!() };
        let before = reduce.aot.get().unwrap().dependencies;
        let Value::Closure(literal) = b.globals["literal"].clone() else { unreachable!() };
        b.runtime_call("xar", vec![literal.body.clone(), symbol("lit")]).unwrap();
        assert_eq!(a.compiler_dependencies(), before);

        // Compiled reduce never warms the VM's if. A subsequent shared edit
        // must reach the live alternative when the next call falls back.
        let xs = read("(x y)");
        a.runtime_call("reduce", vec![a.globals["join"].clone(), xs.clone()]).unwrap();
        let tail = literal_at(reduce.body.clone(), "ddd").unwrap();
        b.runtime_call("xar", vec![tail, read("'changed")]).unwrap();
        let result = a.runtime_call("reduce", vec![a.globals["id"].clone(), xs]).unwrap();
        crate::assert_value(&result, "changed");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn shared_private_body_edit_retires_both_attachments_and_escaped_plans() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut a = Evaluator::for_stdin_document().unwrap();
        let mut b = Evaluator::for_stdin_document().unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let shared = a.globals["literal"].clone();
        b.globals.insert("literal".into(), shared.clone());
        b.activate_bundled_compiler(false);
        let Value::Closure(literal) = &shared else { unreachable!() };
        let before = (a.compiler_dependencies(), b.compiler_dependencies());
        assert_eq!(literal.aot.get().unwrap().dependencies, before.1);
        writer.runtime_call("xdr", vec![literal.body.clone(), list([symbol("t")])]).unwrap();
        assert_ne!(a.compiler_dependencies(), before.0);
        assert_ne!(b.compiler_dependencies(), before.1);
        for vm in [&mut a, &mut b] {
            crate::assert_value(&vm.runtime_call("literal", vec![symbol("x")]).unwrap(), "t");
        }

        let escaped = Evaluator::for_stdin_document().unwrap().globals["literal"].clone();
        let Value::Closure(closure) = &escaped else { unreachable!() };
        let old = closure.aot.get().unwrap().dependencies;
        writer.runtime_call("xdr", vec![closure.body.clone(), list([symbol("t")])]).unwrap();
        let mut fresh = Evaluator::for_stdin_document().unwrap();
        assert_eq!(fresh.compiler_dependencies(), old);
        let result = fresh.call(escaped, vec![symbol("x")], &Scope::default(), 0).unwrap();
        crate::assert_value(&result, "t");
    }

    #[test]
    fn borrowed_inspection_keeps_live_operands_markers_and_errors() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(ev) = &e.globals["ev"] else { panic!() };
        let plan = ev.aot.get().expect("compiled ev");
        let lexical = list([Value::pair(symbol("x"), symbol("bound"))]);
        let rest = list([list([symbol("next"), lexical.clone()])]);
        let results = list([symbol("prior")]);
        let machine = list([list([symbol("scheduled")]), e.globals["globe"].clone()]);
        let step = |e: &mut Evaluator, expression: Value| {
            let stack = Value::pair(list([expression, lexical.clone()]), rest.clone());
            let args = [stack, results.clone(), machine.clone()];
            let Some(Step::Call(target, state)) = (plan.code)(e, &args)? else { panic!() };
            Ok::<_, String>((target, state))
        };
        let last = list([Value::Surrogate(0xd800)]);
        let text = Value::list(std::iter::repeat_n(Value::Character('a'), 8), last.clone());
        let marker = e.globals["vmark"].clone();
        for literal in [Value::Nil, symbol("o"), Value::Stream(2), text.clone(),
                        Value::pair(symbol("lit"), Value::Primitive(Primitive::Car))] {
            let (target, state) = step(&mut e, literal.clone()).unwrap();
            assert!(identical(&target, &e.globals["mev"]));
            assert!(identical(&state[0], &rest) && identical(&state[2], &machine));
            assert!(identical(&car(&state[1]).unwrap(), &literal));
            assert!(identical(&cdr(&state[1]).unwrap(), &results));
        }
        Primitive::Xar.call(&mut writer, &[last.clone(), symbol("x")]).unwrap();
        let (target, state) = step(&mut e, text.clone()).unwrap();
        assert!(identical(&target, &e.globals["evcall"]));
        let expected = [&text, &lexical, &rest, &results, &machine];
        assert_eq!(state.len(), expected.len());
        assert!(state.iter().zip(expected).all(|(x, y)| identical(x, y)));
        Primitive::Xdr.call(&mut writer, &[last.clone(), symbol("dot")]).unwrap();
        let (target, state) = step(&mut e, text.clone()).unwrap();
        assert!(identical(&target, &e.globals["sigerr"]) && named(&state[0], "malformed"));
        Primitive::Xar.call(&mut writer, &[text.clone(), marker]).unwrap();
        let (target, state) = step(&mut e, text.clone()).unwrap();
        assert!(identical(&target, &e.globals["vref"]) && identical(&state[0], &text));
        Primitive::Xdr.call(&mut writer, &[last, Value::Primitive(Primitive::Car)]).unwrap();
        for bad in [text, Value::Primitive(Primitive::Car)] {
            assert_eq!(step(&mut e, bad).err().as_deref(), Some("expected a pair"));
        }
        let bad_frame = Value::pair(symbol("t"), symbol("bad-tail"));
        let args = [list([bad_frame]), results.clone(), machine.clone()];
        assert_eq!((plan.code)(&mut e, &args).err().as_deref(), Some("expected a pair"));
    }

    #[test]
    fn borrowed_identity_rows_preserve_aliases_and_early_termination() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let key = list([symbol("key")]);
        let miss = Value::pair(list([symbol("key")]), symbol("equal-but-distinct"));
        let first = Value::pair(key.clone(), symbol("one"));
        let next = Value::pair(key.clone(), symbol("two"));
        let lookup = |e: &mut Evaluator, key: &Value, items: &Value|
            e.runtime_call("bootstrap-global-cell", vec![key.clone(), items.clone()]);
        for skip in 0..=12 {
            let tail = Value::pair(first.clone(), Value::pair(next.clone(), symbol("bad-tail")));
            let items = Value::list(std::iter::repeat_n(miss.clone(), skip), tail);
            assert!(identical(&lookup(&mut e, &key, &items).unwrap(), &first));
            Primitive::Xar.call(&mut peer, &[first.clone(), Value::Nil]).unwrap();
            assert!(identical(&lookup(&mut e, &key, &items).unwrap(), &next));
            Primitive::Xar.call(&mut peer, &[first.clone(), key.clone()]).unwrap();
            assert!(identical(&lookup(&mut e, &key, &items).unwrap(), &first));
            assert_eq!(lookup(&mut e, &symbol("missing"), &items).err().as_deref(), Some("expected a pair"));
        }
        // A successful test does not inspect the remainder, even on a cycle.
        let cycle = list([first.clone()]);
        Primitive::Xdr.call(&mut peer, &[cycle.clone(), cycle.clone()]).unwrap();
        let hit = lookup(&mut e, &key, &cycle);
        Primitive::Xdr.call(&mut peer, &[cycle, Value::Nil]).unwrap();
        assert!(identical(&hit.unwrap(), &first));

        let rows = list([Value::Nil, first.clone(), symbol("bad-row")]);
        assert!(matches!(lookup(&mut e, &Value::Nil, &rows), Ok(Value::Nil)));
        assert!(identical(&lookup(&mut e, &key, &rows).unwrap(), &first));
        for invalid in [rows, symbol("bad-input"), list([Value::Primitive(Primitive::Car)])] {
            assert_eq!(lookup(&mut e, &symbol("missing"), &invalid).err().as_deref(), Some("expected a pair"));
        }
    }

    #[test]
    fn borrowed_inspection_respects_rebound_predicates_and_shared_lookup_rows() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let key = list([symbol("key")]);
        let row = Value::pair(key.clone(), symbol("found"));
        let other = Value::pair(list([symbol("key")]), symbol("different"));
        let rows = Value::list(std::iter::repeat_n(other.clone(), 9), Value::pair(row.clone(), symbol("bad")));
        let lookup = |e: &mut Evaluator| e.runtime_call("bootstrap-global-cell", vec![key.clone(), rows.clone()]);
        assert!(identical(&lookup(&mut e).unwrap(), &row));
        Primitive::Xar.call(&mut e, &[row, Value::Nil]).unwrap();
        assert_eq!(lookup(&mut e).err().as_deref(), Some("expected a pair"));
        Primitive::Xar.call(&mut e, &[other.clone(), key.clone()]).unwrap();
        assert!(identical(&lookup(&mut e).unwrap(), &other));

        let call = list([symbol("unbound-inspection-operator")]);
        let stack = list([list([call.clone(), Value::Nil])]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let rebind = Reader::new("(rbel-bind 'literal (rbel-closure (x) t))").read_one().unwrap();
        e.runtime_form(rebind).unwrap();
        let result = e.runtime_call("ev", vec![stack, Value::Nil, machine]).unwrap();
        assert!(identical(&result, &call));
    }

    #[test]
    fn borrowed_heads_match_live_identity_nil_and_type_errors() {
        let key = list([symbol("k")]);
        let row = Value::pair(key.clone(), symbol("first"));
        let rows = list([row.clone(), Value::pair(key.clone(), symbol("second"))]);
        assert!(identical_nested_head(&key, &rows).unwrap());
        assert!(!identical_nested_head(&list([symbol("k")]), &rows).unwrap());
        assert!(identical(&live_association(&key, rows.clone()).unwrap(), &row));
        let Value::Pair(cell) = row else { unreachable!() };
        cell.borrow_mut().0 = symbol("changed");
        assert!(!identical_nested_head(&key, &rows).unwrap());
        assert!(identical_nested_head(&symbol("changed"), &rows).unwrap());
        for input in [Value::Nil, list([Value::Nil]), symbol("bad"), list([symbol("bad")])] {
            let expected = pair_field(&input, true).and_then(|v| pair_field(&v, true))
                .map(|v| identical(&Value::Nil, &v));
            assert_eq!(identical_nested_head(&Value::Nil, &input), expected);
        }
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
    fn borrowed_stack_lookup_tracks_shared_edits_and_rechecks_late_cells() {
        let mut reader = Evaluator::for_stdin_document().unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let marker = reader.globals["smark"].clone();
        let key = symbol("shared-stack-key");
        let inner = Value::pair(key.clone(), symbol("inner"));
        let outer = Value::pair(key.clone(), symbol("outer"));
        let local = Value::pair(key.clone(), symbol("local"));
        let lexical = list([local.clone()]);
        let payload = list([outer.clone()]);
        let stack = list([
            list([list([marker.clone(), symbol("bind"), inner.clone()])]),
            list([Value::pair(marker, Value::pair(symbol("bind"), payload.clone()))]),
        ]);
        let lookup = |e: &mut Evaluator| live_lookup_cell(e, &key, &lexical, &stack, &Value::Nil);
        assert!(identical(&lookup(&mut reader).unwrap(), &inner));
        Primitive::Xar.call(&mut writer, &[inner.clone(), symbol("other")]).unwrap();
        assert!(identical(&lookup(&mut reader).unwrap(), &outer));
        Primitive::Xar.call(&mut writer, &[outer.clone(), symbol("other")]).unwrap();
        assert!(identical(&lookup(&mut reader).unwrap(), &local));
        // Repeat the miss on the completed index. Then verify that a
        // single edit invalidates it before any other write can do so.
        assert!(identical(&lookup(&mut reader).unwrap(), &local));
        Primitive::Xar.call(&mut writer, &[inner.clone(), key.clone()]).unwrap();
        assert!(identical(&lookup(&mut reader).unwrap(), &inner));
        Primitive::Xar.call(&mut writer, &[payload.clone(), Value::Character('x')]).unwrap();
        assert!(lookup(&mut reader).is_none());
        Primitive::Xar.call(&mut writer, &[payload, outer]).unwrap();
        assert!(identical(&lookup(&mut reader).unwrap(), &inner));

        let tail = pair_field(&stack, false).unwrap();
        Primitive::Xdr.call(&mut writer, &[tail.clone(), symbol("dotted")]).unwrap();
        assert!(lookup(&mut reader).is_none());
        Primitive::Xdr.call(&mut writer, &[tail, Value::Nil]).unwrap();
        assert!(identical(&lookup(&mut reader).unwrap(), &inner));
    }

    #[test]
    fn borrowed_stack_lookup_checks_opaque_frames_cycles_and_limits() {
        let marker = list([Value::Nil]);
        let key = Value::Character('λ');
        let cell = Value::pair(key.clone(), Value::Nil);
        let first = list([list([marker.clone(), symbol("bind"), cell.clone()])]);
        let lookup = |tail| live_stack_cell(&key, Value::pair(first.clone(), tail), &marker);
        let ignored = list([
            Value::Nil, list([Value::Character('x')]), list([Value::Surrogate(0xd800)]),
            list([list([marker.clone(), symbol("bind")])]),
            list([list([marker.clone(), symbol("bind"), Value::Nil])]),
        ]);
        assert!(identical(&lookup(ignored).unwrap(), &cell));
        let opaque = Value::Primitive(Primitive::Id);
        assert!(lookup(list([list([opaque.clone()])])).is_none());
        assert!(lookup(list([list([Value::pair(marker.clone(), opaque)])])).is_none());
        assert!(lookup(symbol("dotted")).is_none());
        let tail = list(std::iter::repeat_n(first.clone(), 511));
        assert!(identical(&lookup(tail.clone()).unwrap(), &cell));
        assert!(lookup(Value::pair(first.clone(), tail)).is_none());
        let cycle = list([first.clone()]);
        let Value::Pair(link) = &cycle else { unreachable!() };
        // A frame may refer to the stack without cycling its spine.
        link.borrow_mut().1 = list([first.clone(), cycle.clone()]);
        assert!(identical(&lookup(cycle.clone()).unwrap(), &cell));
        // Make the back edge the next link's tail instead of its head.
        link.borrow_mut().1 = Value::pair(first.clone(), cycle.clone());
        assert!(lookup(cycle.clone()).is_none());
        link.borrow_mut().1 = Value::Nil;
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
        assert_eq!(plan.arity, (0, 128));
        let prefix = |length| list(std::iter::repeat_n(symbol("item"), length));
        for length in [12, 13, 31, 511, 512, 513, 2048] {
            let result = (plan.code)(&mut evaluator, &[prefix(length), symbol("tail")]).unwrap();
            let Some(Step::Done(mut result)) = result else { panic!("declined {length}") };
            for _ in 0..length { result = cdr(&result).unwrap(); }
            crate::assert_value(&result, "tail");
        }
        assert!((plan.code)(&mut evaluator, &[prefix(2049), Value::Nil]).unwrap().is_none());
        // Moving to another prefix spends one scan step, including an empty first prefix.
        assert!((plan.code)(&mut evaluator, &[prefix(1024), prefix(1023), Value::Nil]).unwrap().is_some());
        assert!((plan.code)(&mut evaluator, &[prefix(1024), prefix(1024), Value::Nil]).unwrap().is_none());
        assert!((plan.code)(&mut evaluator, &[Value::Nil, prefix(2047), Value::Nil]).unwrap().is_some());
        assert!((plan.code)(&mut evaluator, &[Value::Nil, prefix(2048), Value::Nil]).unwrap().is_none());
        let mut arguments: Vec<_> = (0..127).map(|_| prefix(1)).collect();
        arguments.push(symbol("tail"));
        assert!((plan.code)(&mut evaluator, &arguments).unwrap().is_some());
        // Normal dispatch still uses the original body above the plan's 128-argument ceiling.
        arguments.insert(0, prefix(1));
        let mut actual = evaluator.runtime_call("append", arguments).unwrap();
        for _ in 0..128 { actual = cdr(&actual).unwrap(); }
        crate::assert_value(&actual, "tail");
    }

    #[test]
    fn compiled_append_many_shared_prefixes_keep_only_final_tail() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(append) = &evaluator.globals["append"] else { unreachable!() };
        let Some(plan) = append.aot.get() else { return };
        let prefix = list(std::iter::repeat_n(symbol("t"), 10));
        let arguments = vec![prefix.clone(); 99];
        assert!((plan.arity.0..=plan.arity.1).contains(&arguments.len()));
        let Some(Step::Done(mut result)) = (plan.code)(&mut evaluator, &arguments).unwrap() else {
            panic!("99 prefixes should be admitted");
        };
        let source_cells: Vec<_> = {
            let mut cells = Vec::new();
            let mut cell = prefix.clone();
            while matches!(cell, Value::Pair(_)) {
                cells.push(cell.clone());
                cell = cdr(&cell).unwrap();
            }
            cells
        };
        for _ in 0..980 {
            assert!(!source_cells.iter().any(|source| identical(&result, source)));
            result = cdr(&result).unwrap();
        }
        assert!(identical(&result, &prefix));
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
        let long = list(std::iter::repeat_n(symbol("item"), 2049));
        assert_eq!(proper_list(evaluator.runtime_call("append", vec![long, Value::Nil]).unwrap()).unwrap().len(), 2049);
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
    fn region_declines_bel_global_get_alias_and_preserves_lookup() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.evaluate_bel(Reader::new("(set character-get-alias get)").read_one().unwrap()).unwrap();
        let function = "(fn (key) (character-get-alias key chars))";
        let closure = evaluator.evaluate_bel(Reader::new(function).read_one().unwrap()).unwrap();
        let globe = evaluator.globals["globe"].clone();
        assert!(matches!(evaluator.fast_library(&[closure, list([Value::Character('🛸')]), Value::Nil, globe]).unwrap(), Value::Nil));
        let source = format!("({function} (rbel/char-from-codepoint (rbel/integer/from-text \"128760\")))");
        assert!(matches!(evaluator.evaluate_bel(Reader::new(&source).read_one().unwrap()).unwrap(), Value::Pair(_)));
    }

    #[test]
    fn quoted_callable_character_lookup_declines_region_and_returns_row() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let function = "(fn () (let f '(lit clo nil nil (get (rbel/char-from-codepoint (rbel/integer/from-text \"128512\")) chars)) (f)))";
        let closure = evaluator.evaluate_bel(Reader::new(function).read_one().unwrap()).unwrap();
        let globe = evaluator.globals["globe"].clone();
        assert!(matches!(evaluator.fast_library(&[closure, Value::Nil, Value::Nil, globe]).unwrap(), Value::Nil));
        let source = format!("({function})");
        assert!(matches!(evaluator.evaluate_bel(Reader::new(&source).read_one().unwrap()).unwrap(), Value::Pair(_)));
    }

    #[test]
    fn nested_user_global_lookup_returns_row_and_reports_plan() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for source in ["(set character-store (list get chars))", "(def character-indirect (key) ((car character-store) key (cadr character-store)))"] {
            evaluator.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        }
        assert!(evaluator.globals.get("character-store").is_none());
        let form = list([symbol("character-indirect"), list([symbol("quote"), Value::Character('🪐')])]);
        let result = evaluator.evaluate_bel(form.clone()).unwrap();
        let planned = matches!(&evaluator.public_plan, Some((source, Some(_), _)) if identical(source, &form));
        eprintln!("indirect user-global public plan: {planned}");
        assert!(matches!(result, Value::Pair(_)));
    }

    #[test]
    fn nested_compiled_character_lookup_returns_character() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.evaluate_bel(Reader::new("(set lookup-key get)").read_one().unwrap()).unwrap();
        let quote = |value| list([symbol("quote"), value]);
        let key = Value::Character('🛸');
        let inner = list([symbol("lookup-key"), quote(key.clone()), quote(evaluator.globals["chars"].clone())]);
        let form = list([symbol("car"), inner]);
        let result = evaluator.evaluate_bel(form.clone()).unwrap();
        let Some((source, Some(_), _)) = &evaluator.public_plan else { panic!("expected admitted nested public plan") };
        assert!(identical(source, &form));
        assert!(identical(&result, &key));
    }

    #[test]
    fn nested_aliased_character_lookup_reports_public_plan() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        for source in ["(set lookup-key get)", "(def lookup-nested (key table) (lookup-key key table))"] {
            evaluator.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        }
        let table = evaluator.globals["chars"].clone();
        let quote = |value| list([symbol("quote"), value]);
        let form = list([symbol("lookup-nested"), quote(Value::Character('🚁')), quote(table)]);
        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        let planned = matches!(&evaluator.public_plan, Some((source, Some(_), _)) if identical(source, &form));
        eprintln!("nested public plan: {planned}");
        assert!(matches!(first, Value::Pair(_)));
        assert!(identical(&first, &evaluator.evaluate_bel(form).unwrap()));
    }

    #[test]
    fn public_aliased_character_lookup_declines_compiled_plan_before_execution() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.evaluate_bel(Reader::new("(set lookup-key get)").read_one().unwrap()).unwrap();
        let table = evaluator.globals["chars"].clone();
        let quote = |value| list([symbol("quote"), value]);
        let form = list([symbol("lookup-key"), quote(Value::Character('🚀')), quote(table)]);
        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        let Some((source, Some(plan), _)) = &evaluator.public_plan else { panic!("expected a compiled public get call") };
        assert!(identical(source, &form));
        assert!(identical(&car(plan).unwrap(), &evaluator.globals["get"]));
        assert!(matches!(first, Value::Pair(_)), "aliased lookup returned no character row");
        let second = evaluator.evaluate_bel(form).unwrap();
        assert!(identical(&first, &second));
    }

    #[test]
    fn reverse_character_lookup_materializes_and_reuses_entry() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.evaluate_bel(Reader::new("(set lookup-bits gets)").read_one().unwrap()).unwrap();
        let table = evaluator.globals["chars"].clone();
        let bits = text_value("11110000100111111001100010000000");
        let quote = |value| list([symbol("quote"), value]);
        let form = list([symbol("lookup-bits"), quote(bits), quote(table)]);
        let first = evaluator.evaluate_bel(form.clone()).unwrap();
        assert!(matches!(&first, Value::Pair(pair) if identical(&pair.borrow().0, &Value::Character('😀'))), "reverse lookup must materialize the expected entry");
        let second = evaluator.evaluate_bel(form).unwrap();
        assert!(identical(&first, &second));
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
    fn borrowed_stack_location_checks_live_marker_structure_and_dotted_tags() {
        let marker = list([Value::Nil]);
        let equal = list([Value::Nil]);
        let top = |expr| list([list([expr])]);
        let stack = top(list([equal.clone(), symbol("loc")]));
        assert_eq!(no_location(&stack, &marker), Some(false));
        let Value::Pair(pair) = &equal else { unreachable!() };
        pair.borrow_mut().1 = symbol("tail");
        assert_eq!(no_location(&stack, &marker), Some(true));
        pair.borrow_mut().1 = Value::Nil;
        assert_eq!(no_location(&stack, &marker), Some(false));
        assert_eq!(no_location(&top(Value::pair(equal, symbol("tail"))), &marker), None);
        assert_eq!(no_location(&top(Value::Primitive(Primitive::Car)), &marker), None);
        assert_eq!(no_location(&list([Value::Nil]), &marker), Some(true));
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
    fn short_decimal_parser_preserves_values_and_fresh_numbers() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let callable = e.evaluate_bel(symbol("parsenum")).unwrap();
        let globe = e.globals["globe"].clone();
        let base = e.globals["i10"].clone();
        for (text, count) in [("0", 0), ("1", 1), ("009", 9), ("10", 10), ("99", 99), ("100", 100), ("999", 999)] {
            let args = list([text_value(text), base.clone()]);
            let call = [callable.clone(), args, Value::Nil, globe.clone()];
            let first = e.fast_library(&call).unwrap();
            let second = e.fast_library(&call).unwrap();
            let first = proper_list(first).expect("decimal path admitted")[0].clone();
            let second = proper_list(second).expect("decimal path admitted")[0].clone();
            let fields = proper_list(first).unwrap();
            let real = proper_list(fields[2].clone()).unwrap();
            assert!(identical(&real[0], &symbol("+")), "{text}");
            assert_eq!(proper_list(real[1].clone()).unwrap().len(), count, "{text}");
            let second_fields = proper_list(second).unwrap();
            assert!(!identical(&fields[3], &second_fields[3]), "fresh imaginary {text}");
            if count > 1 {
                let second_real = proper_list(second_fields[2].clone()).unwrap();
                assert!(!identical(&real[1], &second_real[1]), "fresh numerator {text}");
                let mut tail = real[1].clone();
                for _ in 1..count { tail = cdr(&tail).unwrap(); }
                assert!(identical(&tail, &e.globals["i1"]), "shared i1 tail {text}");
            }
        }
        for text in ["", "-1", "+1", "12x", "12.3", "1000"] {
            assert!(matches!(e.runtime_call("rbel/binary-number-word", vec![text_value(text), base.clone()]).unwrap(), Value::Nil), "decline {text}");
        }
        let cycle = Value::pair(Value::Character('9'), Value::Nil);
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
        assert!(matches!(e.runtime_call("rbel/binary-number-word", vec![cycle.clone(), base.clone()]).unwrap(), Value::Nil));
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
        let Value::Pair(base_cell) = &base else { unreachable!() };
        let saved_tail = base_cell.borrow().1.clone();
        base_cell.borrow_mut().1 = Value::Nil;
        assert!(matches!(e.runtime_call("rbel/binary-number-word", vec![text_value("2"), base.clone()]).unwrap(), Value::Nil), "mutated decimal base must decline");
        base_cell.borrow_mut().1 = saved_tail;
        e.evaluate_bel(Reader::new("(def digit args nil)").read_one().unwrap()).unwrap();
        let call = [callable, list([text_value("9"), base]), Value::Nil, globe];
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "rebound dependency must decline");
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
    fn whole_count_preserves_the_live_spine_and_declines_invalid_digits() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let mut check = |digits: &Value| {
            let unit = list([symbol("t")]);
            let real = list([symbol("+"), digits.clone(), unit.clone()]);
            let zero = list([symbol("+"), Value::Nil, unit]);
            let value = list([symbol("lit"), symbol("num"), real, zero]);
            evaluator.runtime_call("rbel/whole-count", vec![value]).unwrap()
        };
        crate::assert_value(&check(&Value::Nil), "(nil)");
        let digits = list([symbol("t"), symbol("t")]);
        assert!(identical(&car(&check(&digits)).unwrap(), &digits));
        let Value::Pair(last) = cdr(&digits).unwrap() else { unreachable!() };
        last.borrow_mut().0 = symbol("other");
        crate::assert_value(&check(&digits), "nil");
        last.borrow_mut().0 = symbol("t");
        last.borrow_mut().1 = symbol("dotted");
        crate::assert_value(&check(&digits), "nil");
        last.borrow_mut().1 = digits.clone();
        let cyclic = check(&digits);
        last.borrow_mut().1 = Value::Nil;
        crate::assert_value(&cyclic, "nil");
        assert!(identical(&car(&check(&digits)).unwrap(), &digits));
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

fn reference_public_plan_cell(_evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
    let v_0 = args[0].clone();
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
    fn compiler_cell_index_observes_shared_writes_but_ignores_unrelated_pairs() {
        let mut owner = evaluator();
        let mut other = evaluator();
        let first = Value::pair(symbol("first"), symbol("value"));
        let entries = list([first.clone()]);
        compiler_cell_install_globe(&mut owner, &entries);
        assert!(identical(&owner.public_cell(&symbol("first"), &entries).unwrap(), &first));
        let unrelated = Value::pair(symbol("data"), Value::Nil);
        owner.runtime_call("xdr", vec![unrelated, symbol("changed")]).unwrap();
        assert!(identical(&owner.compiler_public_cell(&symbol("first"), &entries, PUBLIC_LOOKUP_LIMIT).unwrap(), &first));
        other.runtime_call("xar", vec![first.clone(), symbol("renamed")]).unwrap();
        assert!(owner.compiler_public_cell(&symbol("first"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
        assert!(matches!(owner.public_cell(&symbol("first"), &entries), Some(Value::Nil)));
        assert!(identical(&owner.compiler_public_cell(&symbol("renamed"), &entries, PUBLIC_LOOKUP_LIMIT).unwrap(), &first));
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
            assert!(attach(&mut evaluator, true, None));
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
            assert!(!attach(&mut evaluator, true, None), "{name}");
        }
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let registry = evaluator.globals["bootstrap-primitives"].clone();
        evaluator.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
            Value::pair(Value::pair(symbol("join"), evaluator.globals["no"].clone()), registry)]).unwrap();
        assert_ne!(plan.dependencies, evaluator.compiler_dependencies());
        assert!(!attach(&mut evaluator, true, None));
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
        assert_eq!(proper_list(fuel.clone()).unwrap().len(), PUBLIC_LOOKUP_LIMIT);
        eprintln!("PLANNER_DECLINE normal_lookup spine_cells=1 cyclic_current_globe=true key=missing shared_fuel={PUBLIC_LOOKUP_LIMIT} formatting=false");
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
fn escaped_native_plan_uses_the_receivers_globals_at_equal_revisions() {
    if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut owner = Evaluator::for_stdin_document().unwrap();
    owner.runtime_call("rbel-bind", vec![symbol("unrelated"), Value::Nil]).unwrap();
    owner.activate_bundled_compiler(false);
    let function = owner.globals["no"].clone();
    let Value::Closure(no) = &function else { unreachable!() };
    let deps = no.aot.get().expect("canonical reattachment").dependencies;
    let mut differences = Vec::new();
    for mode in ["owner", "unrelated", "rebound", "missing"] {
        let mut peer = Evaluator::for_stdin_document().unwrap();
        if mode == "rebound" {
            peer.runtime_call("rbel-bind", vec![symbol("id"), Value::Primitive(Primitive::Join)]).unwrap();
        } else {
            peer.runtime_call("rbel-bind", vec![symbol("other"), Value::Nil]).unwrap();
            if mode == "missing" { peer.globals.values.remove("id"); }
        }
        let vm = if mode == "owner" { &mut owner } else { &mut peer };
        assert_eq!(vm.compiler_dependencies(), deps);
        let invoke = |vm: &mut Evaluator| {
            let value = vm.call(function.clone(), vec![symbol("value")], &Scope::default(), 0);
            match value {
                Ok(Value::Nil) => "nil".to_string(),
                Ok(value) if same_syntax(&value, &crate::Reader::new("(value)").read_one().unwrap()) =>
                    "(value)".to_string(),
                Ok(_) => panic!("unexpected result"),
                Err(err) => err,
            }
        };
        let actual = invoke(vm);
        let plan = no.aot.take();
        let ordinary = invoke(vm);
        no.aot.set(plan);
        let expected = match mode {
            "rebound" => "(value)", "missing" => "unbound symbol: id", _ => "nil",
        };
        assert_eq!(ordinary, expected);
        if actual != ordinary { differences.push(mode); }
    }
    assert!(differences.is_empty(), "foreign plans ran in {differences:?}");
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
    // A named generated helper itself can still have a plan when
    // an alternate image aliases its parameters to an excluded root.
    let mut peer = Evaluator::for_stdin_document().unwrap();
    peer.runtime_call("xar", vec![no.parameters.clone(), Value::Nil]).unwrap();
    assert!(no.aot.get().is_none());
    assert_eq!(alternate.runtime_call("no", vec![Value::Nil]).err().as_deref(),
        Some("bootstrap parameter must be a symbol"));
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
mod direct_control_liveness {
    use super::*;
    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    #[test]
    fn private_function_reuses_only_exclusive_wrappers_and_always_captures_again() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(owner) = &e.globals["mem"] else { unreachable!() };
        let Value::Pair(site) = literal_at(owner.body.clone(), "dddada").unwrap() else { unreachable!() };
        assert!(site.restored && site.compiled_syntax.get() && named(&site.borrow().0,"fn"));
        let next = |e: &mut Evaluator| {
            e.runtime_call("xar", vec![read("(temporary)"), symbol("updated")]).unwrap();
            let value = e.runtime_form(Value::Pair(site.clone())).unwrap();
            let slot = site.host_expansion.borrow();
            assert_eq!(slot.as_ref().unwrap().revision, e.expansion_revision);
            assert!(matches!(&value, Value::Closure(_)));
            value
        };
        let current = || site.host_expansion.borrow().as_ref().unwrap().form.clone();
        let first = next(&mut e);
        let held = current();
        let second = next(&mut e);
        assert!(!identical(&first, &second) && !identical(&held, &current()));
        let interior = cdr(&current()).unwrap();
        next(&mut e);
        assert!(!identical(&interior, &cdr(&current()).unwrap()));
        let weak = {
            let Value::Pair(root) = current() else {unreachable!()};
            Rc::downgrade(&root)
        };
        next(&mut e);
        assert!(weak.upgrade().is_none());
        // The previous wrapper is now exclusive. A failed trial must
        // restore its revision and retain both operand identities.
        let address = || {
            let Value::Pair(root) = current() else {unreachable!()};
            Rc::as_ptr(&root)
        };
        let revision = e.expansion_revision;
        let original = address();
        e.runtime_call("xar", vec![read("(temporary)"), symbol("updated")]).unwrap();
        let trial: Option<()> = e.with_expansion_history(|e| {
            let _ = e.runtime_form(Value::Pair(site.clone())).unwrap();
            assert_eq!(original, address());
            assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, e.expansion_revision);
            None
        });
        assert!(trial.is_none());
        assert_eq!(original, address());
        assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, revision);
    }

    #[test]
    fn private_control_retains_lexical_bindings_lazy_branches_and_test_failures() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (expr, expected) in [
            ("((fn (x) ((fn (y) (if y x absent)) t)) (cdr (lit . captured)))", "captured"),
            ("(if nil unknown nil unknown t (cdr (lit . selected)) unknown)", "selected"),
            ("(if (car (cdr (lit . bad))) t nil)", "expected a pair"),
            ("(if t unknown nil)", "unbound symbol: unknown"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let off = e.binding_template.take();
            let run = |e: &mut Evaluator| match e.runtime_form(read(expr)) {
                Ok(Value::Symbol(value)) => value.to_string(),
                Ok(_) => panic!("unexpected value for {expr}"),
                Err(message) => message,
            };
            assert_eq!(run(&mut e), expected, "{expr}");
            e.binding_template = off;
            assert_eq!(run(&mut e), expected, "{expr}");
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod direct_control_tests {
    use super::*;
    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    #[test]
    fn direct_controls_follow_lexical_shadow_and_generic_parameter_patterns() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        crate::assert_value(&e.runtime_form(read(
            "((rbel-closure (if) (if (cdr (lit . shadow)) nil)) join)")).unwrap(), "(shadow)");
        crate::assert_value(&e.runtime_form(read(
            "((rbel-closure (fn) (fn (cdr (lit . ordinary)) nil)) join)")).unwrap(), "(ordinary)");
        crate::assert_value(&e.runtime_form(read(
            "((fn ((x y)) (if y x nil)) (cdr (lit . (left right))))")).unwrap(), "left");
        let Value::Pair(syntax) = read("(if t (lit . kept) nil)") else { unreachable!() };
        let operands = bounded_operand_spine(syntax.borrow().1.clone()).unwrap();
        let mut machine = super::super::Machine {
            frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 1700,
        };
        let operator = e.globals["if"].clone();
        assert!(direct_control(&mut e, &mut machine, "if", &syntax, &operator, &operands).is_none());
        assert!(syntax.host_expansion.borrow().is_none());
        machine.depth = 0;
        let Value::Closure(c) = e.globals["bootstrap-expand-if"].clone() else { unreachable!() };
        let original = c.aot.take();
        assert!(direct_control(&mut e, &mut machine, "if", &syntax, &operator, &operands).is_none());
        assert!(syntax.host_expansion.borrow().is_none());
        c.aot.set(original);
        assert!(matches!(direct_control(&mut e, &mut machine, "if", &syntax, &operator, &operands),
            Some(Step::Eval(_))));
        assert!(syntax.host_expansion.borrow().is_some());
    }

    #[test]
    fn direct_controls_keep_live_expander_lookup_across_registry_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (key, expression) in [("bootstrap-expand-if", "(if t (lit . left) nil)"),
                                  ("host-expand-pattern-fn", "(fn (x) x)")] {
            for filled in [false, true] {
                let mut e = Evaluator::for_stdin_document().unwrap();
                let mut peer = Evaluator::for_stdin_document().unwrap();
                let changed = peer.runtime_form(read(
                    "(rbel-closure args (cdr (lit . (lit . changed))))")).unwrap();
                e.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
                if filled { e.runtime_form(read(expression)).unwrap(); }
                let row = live_association(&symbol(key), e.globals["bootstrap-primitives"].clone()).unwrap();
                let revision = e.expansion_revision;
                peer.runtime_call("xdr", vec![row, changed]).unwrap();
                assert_eq!(revision, e.expansion_revision);
                let answer = e.runtime_form(read(expression)).unwrap();
                if !filled { crate::assert_value(&answer, "(lit . changed)"); }
                else if key == "bootstrap-expand-if" { crate::assert_value(&answer, "(lit . left)"); }
                else { assert!(matches!(answer, Value::Closure(_))); }
            }
        }
    }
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

// A literal has one of two fixed arities. Read the discriminant before
// visiting the payload and borrow each link once. Restrict the visitor
// to classification or copying the live fields for a later dispatch.
enum CallFields<'a> {
    Primitive(&'a Value),
    Closure(&'a Value, &'a Value, &'a Value),
}

fn inspect_call<T>(value: &Value, visit: impl FnOnce(CallFields<'_>) -> T) -> Option<T> {
    let Value::Pair(root) = value else { return None };
    let root = root.borrow();
    if !named(&root.0, "lit") { return None; }
    let Value::Pair(tag) = &root.1 else { return None };
    let tag = tag.borrow();
    let Value::Pair(first) = &tag.1 else { return None };
    let first = first.borrow();
    if named(&tag.0, "prim") && matches!(first.1, Value::Nil) {
        return Some(visit(CallFields::Primitive(&first.0)));
    }
    if !named(&tag.0, "clo") { return None; }
    let Value::Pair(params) = &first.1 else { return None };
    let params = params.borrow();
    let Value::Pair(body) = &params.1 else { return None };
    let body = body.borrow();
    if !matches!(body.1, Value::Nil) { return None; }
    Some(visit(CallFields::Closure(&first.0, &params.0, &body.0)))
}

fn literal_call(value: &Value) -> Option<LiteralCall> {
    inspect_call(value, |fields| match fields {
        CallFields::Primitive(name) => LiteralCall::Primitive(name.clone()),
        CallFields::Closure(env, params, body) =>
            LiteralCall::Closure([env.clone(), params.clone(), body.clone()]),
    })
}

pub(in crate::eval) fn no_location(stack: &Value, smark: &Value) -> Option<bool> {
    // The bundled marker is (nil). Match the same first two items as
    // inwhere, including an independently allocated equal marker.
    let is_marker = |v: &Value| {
        matches!(v, Value::Pair(pair) if matches!(&*pair.borrow(), (Value::Nil, Value::Nil)))
    };
    if !is_marker(smark) { return None; }
    let Value::Pair(link) = stack else { return matches!(stack, Value::Nil).then_some(true); };
    let link = link.borrow();
    let Value::Pair(frame) = &link.0 else { return matches!(link.0, Value::Nil).then_some(true); };
    let frame = frame.borrow();
    match &frame.0 {
        Value::Nil => Some(true),
        Value::Pair(pair) => {
            let fields = pair.borrow();
            if matches!(&fields.0, Value::Closure(_) | Value::Primitive(_)) { return None; }
            if !is_marker(&fields.0) { return Some(true); }
            match &fields.1 {
                Value::Nil => Some(true),
                Value::Pair(kind) => Some(!named(&kind.borrow().0, "loc")),
                _ => None,
            }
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

fn ordinary_parameter_symbol(value: &Value) -> bool {
    matches!(value, Value::Symbol(name) if !matches!(name.as_ref(), "t" | "o" | "apply" | "lit" | "nil"))
}

// Leave evaluation of the predicate in its original scope in typecheck.
fn simple_typed_parameter(pattern: &Value) -> bool {
    let Some([tag, variable, predicate]) = fixed_fields::<3>(pattern) else { return false };
    named(&tag, "t") && ordinary_parameter_symbol(&variable) && ordinary_parameter_symbol(&predicate)
}

fn leading_typed_parameters(pattern: &Value) -> bool {
    let Value::Pair(cell) = pattern else { return false };
    let (head, mut tail) = cell.borrow().clone();
    if !simple_typed_parameter(&head) { return false; }
    for _ in 0..128 {
        let Value::Pair(cell) = tail else { return matches!(tail, Value::Nil) };
        let fields = cell.borrow();
        if !ordinary_parameter_symbol(&fields.0) { return false; }
        tail = fields.1.clone();
    }
    false
}

// Only trailing optional symbols with implicit nil defaults can be bound
// without evaluating a default expression. Return the required prefix length.
pub(in crate::eval) fn simple_optional_names(pattern: &Value) -> Option<(Vec<Value>, usize)> {
    let mut cursor = pattern.clone();
    let mut names = Vec::new();
    let mut required = 0;
    for _ in 0..128 {
        let Value::Pair(pair) = cursor else { return None };
        let (head, tail) = pair.borrow().clone();
        if let Some([tag, name]) = fixed_fields::<2>(&head) {
            let Value::Symbol(symbol_name) = &name else { return None };
            if !named(&tag, "o") || matches!(symbol_name.as_ref(), "t" | "o" | "apply") {
                return None;
            }
            names.push(name);
            if matches!(tail, Value::Nil) { return Some((names, required)); }
            cursor = tail;
            continue;
        }
        if names.len() != required { return None; } // A required parameter after an optional.
        let Value::Symbol(symbol_name) = &head else { return None };
        // A parameter-list suffix headed by `lit` is a literal pattern,
        // not an ordinary parameter; let the reference evaluator reject it.
        if matches!(symbol_name.as_ref(), "t" | "o" | "apply" | "lit") { return None; }
        names.push(head);
        required += 1;
        cursor = tail;
    }
    None
}

fn dispatch_step(e: &Evaluator, name: &str, args: Vec<Value>) -> Step {
    Step::Call(e.globals[name].clone(), args)
}

// Lower one selected arm of a verified list traversal. Retain the actual
// caller's syntax for both operands. The deferred operand remains opaque.
#[cfg(rbel_startup_images)]
struct ListArm {
    operator: Value,
    rest: Value,
    selected: Value,
    call: Value,
    deferred: Value,
    preceding: [Value; 6],
}

#[cfg(rbel_startup_images)]
impl ListArm {
    fn compile(params: &Value, body: &Value) -> Option<Self> {
        let Value::Pair(pair) = params else { return None };
        let (operator, rest) = pair.borrow().clone();
        for formal in [&operator, &rest] {
            let Value::Symbol(name) = formal else { return None };
            if matches!(name.as_ref(), "t" | "o" | "apply" | "lit" | "quote" | "if"
                        | "no" | "some" | "car" | "cdr" | "cons") { return None; }
        }
        if identical(&operator, &rest) { return None; }
        let [branch, empty, _, any_missing, _, one_list, selected, _] = fixed_fields(body)?;
        let [no, a] = fixed_fields(&empty)?;
        let [some, predicate, b] = fixed_fields(&any_missing)?;
        let [test, tail] = fixed_fields(&one_list)?;
        let [drop, c] = fixed_fields(&tail)?;
        if !named(&branch, "if") || !named(&no, "no") || !named(&some, "some")
            || !identical(&predicate, &no) || !identical(&test, &no) || !named(&drop, "cdr")
            || ![a, b, c].iter().all(|operand| identical(operand, &rest))
        { return None; }
        let [cons, call, deferred] = fixed_fields(&selected)?;
        let [callback, item] = fixed_fields(&call)?;
        let [first, input] = fixed_fields(&item)?;
        let [head, d] = fixed_fields(&input)?;
        if !named(&cons, "cons") || !identical(&callback, &operator)
            || !named(&first, "car") || !named(&head, "car") || !identical(&d, &rest)
        { return None; }
        Some(Self { operator, rest, selected, call, deferred,
            preceding: [empty, any_missing, tail, one_list, input, item] })
    }
}

// Compiled activations sometimes cross the private dispatcher solely to
// keep its expansion history. With both sites warm the empty scheduler
// returns the new result immediately. On any miss use the actual primitive
// call and its unmodified arguments at this exact pending-write revision.
#[cfg(rbel_startup_images)]
pub(in crate::eval) fn activation_primitive(
    e: &mut Evaluator, name: Value, arguments: Vec<Value>, globe: &Value,
) -> Option<Value> {
    if let Some(value) = complete_primitive(e, &name, &arguments, globe) {
        #[cfg(test)]
        EMPTY_RETURNS.set(EMPTY_RETURNS.get() + 1);
        return Some(value);
    }
    let machine = list([Value::Nil, globe.clone()]);
    e.runtime_call("applyprim", vec![name, list(arguments), Value::Nil, Value::Nil, machine]).ok()
}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static EMPTY_RETURNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(rbel_startup_images)]
fn complete_primitive(
    e: &mut Evaluator, key: &Value, args: &[Value], globe: &Value,
) -> Option<Value> {
    let Value::Symbol(name) = key else { return None };
    if !matches!(name.as_ref(), "list" | "=" | "id")
        || !e.stable_embedded_printer_spelling() || !e.library_definitions_current()
        || !e.private_controls_current() || !identical(globe, e.globals.get("globe")?)
        || e.compiled_character_check || e.trace.is_some() || super::function_observer::active()
    { return None; }

    // applylit certifies the exact dispatcher file. The constructor seal
    // includes both actual applyprim sites and the original source graph.
    // HANDOFF verifies the empty-stack, empty-queue branch of mev.
    e.binding_template.as_ref()?.controls.as_ref()?;
    let dispatcher = |name: &str, n: usize| {
        let Value::Closure(c) = e.globals.get(name)? else { return None };
        let plan = c.aot.for_evaluator(e)?;
        (c.accumulator.is_none() && (plan.arity.0..=plan.arity.1).contains(&n)).then_some(plan.code)
    };
    if !std::ptr::fn_addr_eq(dispatcher("applylit", 6)?, try_dispatch_applylit as Native)
        || !std::ptr::fn_addr_eq(dispatcher("mev", 3)?, HANDOFF?.entry)
    { return None; }
    dispatcher("reduce", 2)?;
    dispatcher("get", 3)?;
    warm_dispatch_path(e)?;

    // The source calls get with id, without consulting or populating the
    // resolution cache for ordinary (lit prim ...) invocations.
    let row = live_association(key, e.globals.get("bootstrap-primitives")?.clone())?;
    let target = cdr(&row).ok()?;
    match (name.as_ref(), &target, args) {
        ("id", Value::Primitive(Primitive::Id), [_, _]) => Primitive::Id.call(e, args).ok(),
        ("=", Value::Primitive(Primitive::CompactEqual), [a, b]) => {
            use super::CompactComparison::*;
            match super::compare_compact_aware(a, b) {
                Equal | NumericEqual => Some(Value::truth(true)),
                Different | NumericDifferent => Some(Value::Nil),
                ResourceLimit | Replay => None,
            }
        }
        ("list", Value::Closure(c), _) if identical(&target, e.globals.get("list")?) => {
            let plan = c.aot.for_evaluator(e)?;
            if c.accumulator.is_some() || plan.arity != (0, 12) || args.len() > plan.arity.1 {
                return None;
            }
            let Step::Done(value) = (plan.code)(e, args).ok()?? else { return None };
            Some(value)
        }
        _ => None,
    }
}

#[cfg(all(test, rbel_startup_images))]
mod activation_primitive_tests {
    use super::*;

    fn read(source: &str) -> Value { crate::Reader::new(source).read_one().unwrap() }

    fn ready() -> Option<(Evaluator, Value)> {
        if HANDOFF.is_none() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return None; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return None; }
        let globe = e.globals["globe"].clone();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        let values = vec![symbol("key"),symbol("key")];
        EMPTY_RETURNS.set(0);
        crate::assert_value(&activation_primitive(&mut e, symbol("id"), values.clone(), &globe).unwrap(), "t");
        assert_eq!(EMPTY_RETURNS.get(), 0, "cold controls run through applyprim");
        crate::assert_value(&activation_primitive(&mut e, symbol("id"), values, &globe).unwrap(), "t");
        assert_eq!(EMPTY_RETURNS.replace(0), 1);
        Some((e, globe))
    }

    #[test]
    fn activation_primitive_keeps_live_items_fresh_results_and_exact_equal() {
        let Some((mut e, globe)) = ready() else { return };
        let item = read("(held)");
        let values = vec![item.clone(), item.clone()];
        let a = activation_primitive(&mut e, symbol("list"), values.clone(), &globe).unwrap();
        let b = activation_primitive(&mut e, symbol("list"), values, &globe).unwrap();
        assert!(!identical(&a, &b) && !identical(&cdr(&a).unwrap(), &cdr(&b).unwrap()));
        assert_eq!(EMPTY_RETURNS.replace(0), 2);
        for result in [&a, &b] {
            let [left, right] = fixed_fields(result).unwrap();
            assert!(identical(&left, &item) && identical(&right, &item));
        }
        crate::assert_value(&activation_primitive(&mut e, symbol("="), vec![a.clone(), b], &globe).unwrap(), "t");
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![item, symbol("changed")]).unwrap();
        crate::assert_value(&a, "((changed) (changed))");
        let probe = vec![a.clone(), read("((held) (held))")];
        crate::assert_value(&activation_primitive(&mut e, symbol("="), probe, &globe).unwrap(), "nil");
    }

    #[test]
    fn activation_primitive_preserves_pending_site_history_and_observer_fallback() {
        let Some((mut e, globe)) = ready() else { return };
        let Value::Closure(dispatch) = &e.globals["applyprim"] else { unreachable!() };
        let Value::Pair(branch) = literal_at(dispatch.body.clone(), "ddda").unwrap() else { unreachable!() };
        let revision = e.expansion_revision;
        let site = || branch.host_expansion.borrow().as_ref().unwrap().revision;
        assert_eq!(site(), revision);
        let values = || vec![symbol("a"),symbol("b")];
        e.isolated_expansions(|e| e.at_pending_writes(2, |e| {
            let first = activation_primitive(e, symbol("list"), values(), &globe)?;
            crate::assert_value(&first, "(a b)");
            assert_eq!(site(), revision + 2);
            assert_eq!(EMPTY_RETURNS.get(), 0);
            let second = activation_primitive(e, symbol("list"), values(), &globe)?;
            assert!(!identical(&first, &second));
            assert_eq!(EMPTY_RETURNS.replace(0), 1);
            Some(())
        })).unwrap();
        assert_eq!(e.expansion_revision, revision);
        assert_eq!(site(), revision);
        assert!(complete_primitive(&mut e, &symbol("xdr"), &values(), &globe).is_none());
        assert!(complete_primitive(&mut e, &symbol("id"), &values(), &Value::Nil).is_none());
        use crate::eval::base::function_observer;
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(complete_primitive(&mut e, &symbol("id"), &values(), &globe).is_none());
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        assert!(complete_primitive(&mut e, &symbol("id"), &values(), &globe).is_some());
    }

    #[test]
    fn activation_primitive_declines_live_registry_replacement() {
        let Some((mut e, globe)) = ready() else { return };
        let row = live_association(&symbol("id"), e.globals["bootstrap-primitives"].clone()).unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xdr", vec![row, Value::Primitive(Primitive::Join)]).unwrap();
        let args = vec![symbol("fresh"), Value::Nil];
        assert!(complete_primitive(&mut e, &symbol("id"), &args, &globe).is_none());
        let result = activation_primitive(&mut e, symbol("id"), args, &globe).unwrap();
        crate::assert_value(&result, "(fresh)");
        assert_eq!(EMPTY_RETURNS.get(), 0);
    }
}

#[cfg(rbel_startup_images)]
fn warm_dispatch_path(e: &Evaluator) -> Option<()> {
    let helper = |name: &str| match e.globals.get(name)? {
        Value::Closure(closure) => Some(closure),
        _ => None,
    };
    for name in ["applyclo", "mev", "ev", "evmark", "if2", "evcall", "evcall2",
                 "rbel/reference-evcall2", "applyf", "applylit", "get", "reduce"] {
        helper(name)?.aot.for_evaluator(e)?;
    }

    // The selected car and cdr operations take the successful primitive
    // branch. A cold private if must run for real.
    let image = e.image_let.as_ref()?;
    if !identical(e.globals.get("let")?, &image.binding)
        || !identical(e.globals.get("fn")?, &image.function)
    { return None; }
    let primitive = helper("applyprim")?;
    let (revision, bindings) = &e.primitive_resolution;
    if *revision != e.expansion_revision { return None; }
    for name in ["bootstrap-expand-if", "host-expand-pattern-fn", "bootstrap-expand-let"] {
        let expected = e.globals.get(name)?;
        if bindings.get(name).is_some_and(|v| !identical(v, expected)) { return None; }
    }
    for path in ["", "dddadda"] {
        let binding = e.library.projection_paths.get(&primitive.body, path)?;
        let site = e.library.projection_paths.get(&Value::Pair(binding.clone()), "ddda")?;
        if !binding.restored || !site.restored || super::Program::may_compile(&site) { return None; }
        let cache = site.host_expansion.borrow();
        let entry = cache.as_ref()?;
        if !site.stable_expansion_shape.get() || entry.revision != e.expansion_revision
            || !identical(&entry.callable, e.globals.get("if")?) || entry.immediate_call.is_some()
        { return None; }
        e.library.projection_checks.matches(&site, "if", &entry.form)?;
    }
    for (name, expected) in [("id", Primitive::Id), ("join", Primitive::Join),
                            ("rbel/primitive-result", Primitive::PrimitiveResult),
                            ("car", Primitive::Car), ("cdr", Primitive::Cdr)] {
        // Private selectors are direct primitives. A missing resolution
        // stays missing. Do not cross a displaced warm registry target.
        if !matches!(e.globals.get(name)?, Value::Primitive(actual) if *actual == expected)
            || bindings.get(name).is_some_and(|v| !matches!(v, Value::Primitive(p) if *p == expected))
        {
            return None;
        }
    }
    Some(())
}

#[cfg(rbel_startup_images)]
fn warm_selector_path(e: &Evaluator) -> Option<()> {
    warm_dispatch_path(e)?;
    for (name, expected) in [("car", Primitive::Car), ("cdr", Primitive::Cdr)] {
        let cell = live_association(&symbol(name), e.globals.get("bootstrap-primitives")?.clone())?;
        if !matches!(cdr(&cell).ok()?, Value::Primitive(actual) if actual == expected) { return None; }
    }
    Some(())
}

// The warm public map arm evaluates its first callback with a real
// recursive operand and cons future still on the stack. A callback may
// edit the tail, rebind the recursive operator or capture this stack.
// Never choose the next suffix before that callback returns.
#[cfg(rbel_startup_images)]
#[inline(never)]
fn resume_map_item(
    e: &Evaluator, target: &Value, params: &Value, body: &Value, operands: &Value,
    stack: &Value, results: &Value, machine: &Value,
) -> Option<Step> {
    let [callback, Value::Pair(input)] = fixed_fields(operands)? else { return None };
    let [Value::Nil, globe] = fixed_fields(machine)? else { return None };
    let arm = ListArm::compile(params, body)?;
    let (forms, cons) = e.map_operators(target, &globe, stack, &arm.operator, &arm.rest)?;
    if !ordinary_call_operator(&callback) || !ordinary_call_operator(&cons)
        || no_location(stack, e.globals.get("smark")?) != Some(true)
    { return None; }
    let private = e.globals.get("forms")?;
    for name in ["no", "some", "car", "cdr", "cons"] {
        let name = symbol(name);
        if !matches!(live_association(&name, private.clone())?, Value::Nil)
            || !matches!(live_association(&name, forms.clone())?, Value::Nil)
            || matches!(e.compiler_public_cell(&name, &globe, usize::MAX)?, Value::Nil)
        { return None; }
    }
    if !matches!(live_association(&arm.operator, private.clone())?, Value::Nil)
        || !matches!(live_association(&arm.operator, forms)?, Value::Nil)
    { return None; }
    let branch = live_association(&symbol("if"), private.clone())?;
    let Value::Closure(branch) = cdr(&branch).ok()? else { return None };
    if !std::ptr::fn_addr_eq(branch.aot.for_evaluator(e)?.code, try_start_public_branch as Native) {
        return None;
    }
    warm_selector_path(e)?;

    let ListArm { selected, call, deferred, preceding, .. } = arm;
    let raw = cdr(&selected).ok()?;
    let (future_params, future_body) = call_future_syntax(e)?;
    let bound = bind_plain_parameters(params, operands, Value::Nil, e.globals.get("vmark")?)?;
    let setup = [selected, bound.clone(), stack.clone(), Value::pair(cons.clone(), results.clone()),
                 list([Value::Nil, globe.clone()])];
    let scope = argument_future_scope(&setup, cons, results.clone(), raw);
    let future = compiled_future_frame(e, future_params, future_body, scope);
    let pending = Value::pair(list([deferred, bound.clone()]), Value::pair(future, stack.clone()));
    let item = input.borrow().0.clone();
    let action = dispatch_step(e, "applyf", vec![
        callback, list([item]), bound, pending, results.clone(), list([Value::Nil, globe]),
    ]);
    #[cfg(test)]
    MAP_ITEMS.with(|hits| hits.set(hits.get() + 1));
    // The ordinary machine coalesces adjacent source restorations.
    // Preserve the transfers in evaluation order, including an unlocated
    // callback following a located selector.
    let mut next = Step::AtSource { source: call, action: Box::new(action) };
    for source in preceding.into_iter().rev() {
        if source.source_site().is_some() {
            next = Step::AtSource { source, action: Box::new(next) };
        }
    }
    Some(next)
}

#[cfg(all(test, rbel_startup_images))]
thread_local! { static MAP_ITEMS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

#[cfg(all(test, rbel_startup_images))]
mod map_continuation_tests {
    use super::*;
    use super::super::function_observer;
    use crate::Reader;

    fn read(text: &str) -> Value { Reader::new(text).read_one().unwrap() }
    fn hits() -> usize { MAP_ITEMS.with(|n| n.replace(0)) }
    fn target(e: &mut Evaluator, name: &str) -> Value {
        let globe = e.globals["globe"].clone();
        cdr(&e.public_cell(&symbol(name), &globe).unwrap()).unwrap()
    }
    fn arguments(e: &mut Evaluator, input: Value, callback: Value) -> [Value; 6] {
        [target(e, "map"), list([callback, input]), Value::Nil, Value::Nil, Value::Nil,
            list([Value::Nil, e.globals["globe"].clone()])]
    }
    fn evaluate(e: &mut Evaluator, args: &[Value; 6]) -> Result<Value> {
        e.runtime_call("applyf", args.to_vec())
    }
    fn warm() -> Option<(Evaluator, [Value; 6])> {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return None; }
        let callback = read(r#"(lit clo ((saved lit num foreign integer (foreign-integer "9007199254740993"))) (x) x)"#);
        let args = arguments(&mut e, read("(a b c)"), callback);
        for _ in 0..2 { crate::assert_value(&evaluate(&mut e, &args).unwrap(), "(a b c)"); }
        hits();
        crate::assert_value(&evaluate(&mut e, &args).unwrap(), "(a b c)");
        assert_eq!(hits(), 3);
        Some((e, args))
    }
    fn resume(e: &Evaluator, args: &[Value; 6]) -> Option<Step> {
        let [_, _, _, params, body] = fixed_fields(&args[0])?;
        resume_map_item(e, &args[0], &params, &body, &args[1], &args[3], &args[4], &args[5])
    }

    // This callback enters a real public library call. Record just the
    // predicate scans starting at its captured row pointer, so lookups
    // performed elsewhere cannot satisfy this check.
    #[test]
    fn map_continuation_keeps_nested_predicate_visits_and_suffix_identity() {
        if PRIVATE_PREDICATE.is_none() { return; }
        let Some((mut e, _)) = warm() else { return };
        let rows = read("(a b z)");
        let Value::Pair(head) = &rows else { unreachable!() };
        let last = cdr(&cdr(&rows).unwrap()).unwrap();
        let env = list([Value::pair(symbol("rows"), rows.clone()),
            read(r#"(opaque lit num foreign integer (foreign-integer "9007199254740993"))"#)]);
        let callback = list([symbol("lit"), symbol("clo"), env, read("(x)"), read("(mem x rows)")]);
        let args = arguments(&mut e, read("(a z missing)"), callback);
        for _ in 0..2 {
            assert!(identical(&e.runtime_call("mem", vec![symbol("z"), rows.clone()]).unwrap(), &last));
        }
        let _ = evaluate(&mut e, &args).unwrap();
        hits();
        predicate_loop::TRACKED.set(Rc::as_ptr(head) as usize);
        predicate_loop::VISITS.set(0);
        let result = evaluate(&mut e, &args).unwrap();
        let scans = predicate_loop::VISITS.replace(0);
        predicate_loop::TRACKED.set(0);
        let count = hits();
        eprintln!("NESTED map callbacks={count} mem visits={scans:#08x}");
        let [first, tail, absent] = fixed_fields(&result).unwrap();
        assert!(identical(&first, &rows));
        assert!(identical(&tail, &last));
        assert!(matches!(absent, Value::Nil));
        assert_eq!(count, 3);
        // The public optional-parameter mem may run as ordinary Bel.
        // Its answers, including pointer identity, are the contract above.
        // Check the pointer-sensitive counter at the actual private entry.
        predicate_loop::TRACKED.set(Rc::as_ptr(head) as usize);
        let direct = e.runtime_call("mem", vec![symbol("z"), rows.clone()]).unwrap();
        assert!(identical(&direct, &last));
        assert_eq!(predicate_loop::VISITS.replace(0), 3);
        predicate_loop::TRACKED.set(0);
        let mem = target(&mut e, "mem");
        let contains = target(&mut e, "in");
        eprintln!("NESTED public host routes mem={:?} in={:?}",
            e.mixed_route(&mem), e.mixed_route(&contains));

        // 'in' passes a fresh rest list to the private mem. Track that list
        // by the first captured value, since each callback owns a new spine.
        let env = list([read("(alpha . probe-alpha)"), read("(beta . probe-beta)"),
            read("(omega . probe-omega)"),
            read(r#"(opaque lit num foreign integer (foreign-integer "9007199254740993"))"#)]);
        let callback = list([symbol("lit"), symbol("clo"), env, read("(x)"), read("(in x alpha beta omega)")]);
        let args = arguments(&mut e, read("(probe-alpha probe-omega missing)"), callback);
        let _ = evaluate(&mut e, &args).unwrap();
        hits();
        predicate_loop::TRACKED.set(usize::MAX);
        predicate_loop::VISITS.set(0);
        let result = evaluate(&mut e, &args).unwrap();
        let scans = predicate_loop::VISITS.replace(0);
        predicate_loop::TRACKED.set(0);
        let count = hits();
        eprintln!("NESTED map callbacks={count} in visits={scans:#08x}");
        let [first, tail, absent] = fixed_fields(&result).unwrap();
        crate::assert_value(&first, "(probe-alpha probe-beta probe-omega)");
        crate::assert_value(&tail, "(probe-omega)");
        assert!(!identical(&cdr(&cdr(&first).unwrap()).unwrap(), &tail));
        assert!(matches!(absent, Value::Nil));
        assert_eq!(count, 3);
        assert_eq!(scans, 0x010303);
    }

    #[test]
    fn map_continuation_keeps_the_live_argument_spine_future_and_result_tail() {
        let Some((mut e, mut args)) = warm() else { return };
        args[3] = read("(((old-call) nil))");
        args[4] = read("(prior)");
        let [f, input] = fixed_fields(&args[1]).unwrap();
        let [_, _, _, _, body] = fixed_fields(&args[0]).unwrap();
        let selected = literal_at(body, "dddddda").unwrap();
        let [call, recursive] = fixed_fields(&cdr(&selected).unwrap()).unwrap();
        let mut action = try_dispatch_applylit(&mut e, &args).unwrap().unwrap();
        let mut actual = Vec::new();
        while let Step::AtSource { source, action: next } = action {
            actual.push(source);
            action = *next;
        }
        let expected = ListArm::compile(&read("(f . ls)"), &fixed_fields::<5>(&args[0]).unwrap()[4]).unwrap();
        let mut expected: Vec<_> = expected.preceding.into_iter().filter(|v|v.source_site().is_some()).collect();
        expected.push(call);
        assert_eq!(actual.len(), expected.len());
        assert!(actual.iter().zip(&expected).all(|(a,b)| identical(a,b)));
        let Step::Call(operator, passed) = action else { unreachable!() };
        assert!(identical(&operator, &e.globals["applyf"]));
        assert!(identical(&passed[0], &f));
        assert!(identical(&car(&passed[1]).unwrap(), &car(&input).unwrap()));
        assert!(identical(&passed[4], &args[4]));
        let [ls, callback] = fixed_fields(&passed[2]).unwrap();
        assert!(identical(&cdr(&ls).unwrap(), &cdr(&args[1]).unwrap()));
        assert!(identical(&cdr(&callback).unwrap(), &f));
        let [expression, env] = fixed_fields(&car(&passed[3]).unwrap()).unwrap();
        assert!(identical(&expression, &recursive));
        assert!(identical(&env, &passed[2]));
        let pending = cdr(&passed[3]).unwrap();
        assert!(identical(&cdr(&pending).unwrap(), &args[3]));
        let [marker, label, Value::Closure(future)] =
            fixed_fields(&car(&car(&pending).unwrap()).unwrap()).unwrap() else { unreachable!() };
        assert!(identical(&marker, &e.globals["smark"]) && named(&label, "fut"));
        let scope = &future.lexical;
        let cons = target(&mut e, "cons");
        for (key, expected) in [("call", &selected), ("a", &env), ("s", &args[3]),
                                ("r", &args[4]), ("op", &cons)] {
            assert!(identical(scope.get(key).unwrap(), expected));
        }
        assert!(identical(scope.get("es").unwrap(), &cdr(&selected).unwrap()));
        assert!(identical(&cdr(scope.get("results").unwrap()).unwrap(), &args[4]));
        assert!(!identical(scope.get("m").unwrap(), &passed[5]));
        assert!(!identical(&args[5], &passed[5]));
    }

    #[test]
    fn map_continuation_visits_the_changed_input_and_shares_live_predicate_suffixes() {
        if PRIVATE_PREDICATE.is_none() { return; }
        let Some((mut e, _)) = warm() else { return };
        let input = read("(first old)");
        let old = cdr(&input).unwrap();
        let new = read("(later final)");
        let last = cdr(&new).unwrap();
        let env = list([Value::pair(symbol("rows"), input.clone()),
            Value::pair(symbol("replacement"), new.clone()),
            read(r#"(opaque lit num foreign integer (foreign-integer "9007199254740993"))"#)]);
        let body = read("(if (id x 'first) (xdr (mem x rows) replacement) (mem x rows))");
        let callback = list([symbol("lit"), symbol("clo"), env, read("(x)"), body]);
        let args = arguments(&mut e, input.clone(), callback);
        for _ in 0..2 {
            assert!(identical(&e.runtime_call("mem", vec![symbol("first"), input.clone()]).unwrap(), &input));
        }
        assert!(resume(&e, &args).is_some());
        hits();
        let writes = e.expansion_revision;
        let result = evaluate(&mut e, &args).unwrap();
        assert!(hits() > 0);
        // Only the first item writes. It edits the input through the exact
        // pointer returned by mem. The callback's next argument must come
        // from the new tail, and last stays shared even after the result.
        assert_eq!(e.expansion_revision, writes + 1);
        let [written, second, third] = fixed_fields(&result).unwrap();
        assert!(identical(&written, &new));
        assert!(identical(&second, &new));
        assert!(identical(&third, &last));
        assert!(identical(&cdr(&input).unwrap(), &second));
        e.runtime_call("xar", vec![third, symbol("changed")]).unwrap();
        crate::assert_value(&old, "(old)");
        crate::assert_value(&input, "(first later changed)");
    }

    #[test]
    fn map_continuation_and_predicate_decline_displaced_branch_together() {
        if PRIVATE_PREDICATE.is_none() { return; }
        for offset in [0, 1] {
            let Some((mut e, args)) = warm() else { return };
            for _ in 0..5 {
                e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
            }
            let rows = read("(a b c)");
            let probe = || vec![symbol("a"), rows.clone()];
            for _ in 0..2 {
                assert!(identical(&e.runtime_call("mem", probe()).unwrap(), &rows));
                crate::assert_value(&evaluate(&mut e, &args).unwrap(), "(a b c)");
            }
            assert!(resume(&e, &args).is_some());
            super::direct_traversal_controls::replace_conditional(&e, "some", offset);
            assert!(!e.private_controls_current());
            assert!(resume(&e, &args).is_none());
            for _ in 0..offset {
                e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
            }
            assert!(resume(&e, &args).is_none());
            assert!(matches!(e.runtime_call("mem", probe()).unwrap(), Value::Nil));
        }
    }

    #[test]
    fn map_continuation_observes_an_edited_tail_after_one_real_callback() {
        let Some((mut e, _)) = warm() else { return };
        let input = read("(first old)");
        let log = read("(seen)");
        let env = list([Value::pair(symbol("items"), input.clone()), Value::pair(symbol("log"), log.clone()),
                        read(r#"(unused lit num foreign integer (foreign-integer "9007199254740993"))"#)]);
        let body = read("(do (xdr log (join x (cdr log))) (if (id x 'first) (xdr items '(new)) nil) x)");
        let callback = list([symbol("lit"), symbol("clo"), env, read("(x)"), body]);
        let args = arguments(&mut e, input.clone(), callback);
        assert!(resume(&e, &args).is_some());
        hits();
        crate::assert_value(&evaluate(&mut e, &args).unwrap(), "(first new)");
        assert!(hits() > 0);
        crate::assert_value(&log, "(seen new first)");
        crate::assert_value(&input, "(first new)");
    }

    #[test]
    fn map_continuation_declines_pending_dynamic_cold_and_foreign_conditions() {
        let Some((e, args)) = warm() else { return };
        let mut changed = args.clone();
        changed[5] = list([read("(pending)"), e.globals["globe"].clone()]);
        assert!(resume(&e, &changed).is_none());
        changed = args.clone();
        for key in ["f", "ls", "some", "cons", "cdr", "car", "no"] {
            changed[3] = list([list([list([e.globals["smark"].clone(), symbol("bind"),
                Value::pair(symbol(key), Value::Nil)]), Value::Nil])]);
            assert!(resume(&e, &changed).is_none());
        }
        changed[3] = list([list([list([e.globals["smark"].clone(), symbol("loc"), symbol("where")]), Value::Nil])]);
        assert!(resume(&e, &changed).is_none());
        let [f, input] = fixed_fields(&args[1]).unwrap();
        changed = args.clone();
        for supplied in [list([f.clone(), Value::Nil]), list([f.clone(), input.clone(), Value::Nil]),
                         list([read("(lit mac m)"), input])] {
            changed[1] = supplied;
            assert!(resume(&e, &changed).is_none());
        }
        for path in ["ddda", "dddaddaddda"] {
            let Value::Closure(owner) = &e.globals["applyprim"] else { unreachable!() };
            let Value::Pair(site) = literal_at(owner.body.clone(), path).unwrap() else { unreachable!() };
            let entry = site.host_expansion.take().unwrap();
            assert!(resume(&e, &args).is_none());
            assert!(site.host_expansion.borrow().is_none());
            site.host_expansion.replace(Some(entry));
            assert!(resume(&e, &args).is_some());
        }
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(resume(&e, &args).is_none());
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        assert!(resume(&e, &args).is_some());
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let [_, _, _, _, body] = fixed_fields(&args[0]).unwrap();
        let saved = car(&body).unwrap();
        peer.runtime_call("xar", vec![body.clone(), symbol("other")]).unwrap();
        assert!(resume(&e, &args).is_none());
        peer.runtime_call("xar", vec![body, saved]).unwrap();
        assert!(resume(&e, &args).is_none());
    }

    #[test]
    fn map_continuation_binds_renamed_formals_and_preserves_original_operands() {
        let params = read("(visit . sources)");
        let body = read("(if (no sources) nil (some no sources) nil (no (cdr sources)) (cons (visit (car (car sources))) (continue sources)) fallback)");
        let plan = ListArm::compile(&params, &body).expect("structural branch");
        assert!(named(&plan.operator, "visit"));
        assert!(named(&plan.rest, "sources"));
        let [_, _, _, _, _, _, selected, _] = fixed_fields(&body).unwrap();
        let [_, call, deferred] = fixed_fields(&selected).unwrap();
        assert!(identical(&plan.selected, &selected));
        assert!(identical(&plan.call, &call));
        assert!(identical(&plan.deferred, &deferred));
        for params in ["(visit . visit)", "(car . sources)", "(visit . missing)", "(visit sources)"] {
            assert!(ListArm::compile(&read(params), &body).is_none());
        }
    }

    #[test]
    fn map_continuation_rebinds_only_future_operators_and_declines_cold_targets() {
        for key in ["map", "cons"] {
            let Some((mut e, _)) = warm() else { return };
            let globe = e.globals["globe"].clone();
            let binding = e.public_cell(&symbol(key), &globe).unwrap();
            let env = list([Value::pair(symbol("binding"), binding),
                read("(replacement lit clo nil (a b) (quote (changed)))"),
                read(r#"(opaque lit num foreign integer (foreign-integer "9007199254740993"))"#)]);
            let callback = list([symbol("lit"), symbol("clo"), env, read("(x)"),
                read("(xdr binding replacement)")]);
            let args = arguments(&mut e, read("(first second)"), callback);
            assert!(resume(&e, &args).is_some());
            hits();
            let answer = evaluate(&mut e, &args).unwrap_or_else(|error| panic!("{key} {error}"));
            crate::assert_value(&car(&answer).unwrap(), "(lit clo nil (a b) (quote (changed)))");
            crate::assert_value(&cdr(&answer).unwrap(), "(changed)");
            assert_eq!(hits(), 1);
        }
        let Some((mut e, args)) = warm() else { return };
        let original = e.primitive_resolution.clone();
        for name in ["car", "cdr", "join", "id", "bootstrap-expand-if"] {
            e.primitive_resolution.1.insert(Rc::from(name), symbol("other"));
            assert!(resume(&e, &args).is_none());
            e.primitive_resolution = original.clone();
            assert!(resume(&e, &args).is_some());
        }
        e.primitive_resolution.0 = e.expansion_revision.wrapping_add(1);
        assert!(resume(&e, &args).is_none());
        e.primitive_resolution = original;
        let Some(Step::Call(target, _)) = dispatch_applylit(&mut e, &args, false).unwrap()
            else { panic!("deep entry must use the normal closure binder") };
        assert!(identical(&target, &e.globals["applyclo"]));
    }
}

fn builtin_literal(
    evaluator: &Evaluator, call: LiteralCall, args: &[Value],
) -> Step {
    let [_, operands, _, stack, results, machine] = args else { unreachable!() };
    match call {
        LiteralCall::Primitive(name) => dispatch_step(evaluator, "applyprim",
            vec![name, operands.clone(), stack.clone(), results.clone(), machine.clone()]),
        LiteralCall::Closure([env, params, body]) => {
            if plain_environment(env.clone())
                && (plain_parameters(&params, &evaluator.globals["vmark"], &mut 256, 32)
                    || simple_optional_names(&params).is_some()
                    || (matches!(fixed_fields::<2>(machine), Some([Value::Nil, _]))
                        && leading_typed_parameters(&params)))
            {
                dispatch_step(evaluator, "applyclo",
                    vec![params, operands.clone(), env, body, stack.clone(), results.clone(), machine.clone()])
            } else {
                dispatch_step(evaluator, "rbel/builtin-applylit", args.to_vec())
            }
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static TEMPLATE_PROBE: std::cell::RefCell<Option<(Value, usize)>> = const { std::cell::RefCell::new(None) };
}

// The constructor is certified against this exact source before use.
// A binding prefix invokes its own quoted constructor first. The final
// case clause, in contrast, doesn't evaluate a quote at all.
#[cfg(rbel_startup_images)]
fn constructor_quotes(e: &Evaluator, args: &[Value]) -> Option<[Option<Value>; 2]> {
    let plan = e.binding_template.as_ref()?;
    let target = &args[0];
    let [_, _, _, _, body] = fixed_fields(target)?;
    let quote = |source: &Value| {
        let [op, operand] = fixed_fields(source)?;
        named(&op, "bquote").then_some(operand)
    };
    let binding = |variable: &Value| {
        let [_, _, _, _, source] = fixed_fields(&plan.target)?;
        let [_, _, one, many] = fixed_fields(&source)?;
        quote(if plan.binding_name(variable) { &one } else { &many })
    };
    if identical(target, &plan.target) {
        return Some([Some(binding(&pair_field(&args[1], true).ok()?)?), None]);
    }
    if plan.case.as_ref().is_some_and(|case| identical(target, &case.target)) {
        let rest = cdr(&args[1]).ok()?;
        if matches!(rest, Value::Nil) || matches!(cdr(&rest).ok()?, Value::Nil) {
            return Some([None, None]);
        }
        let [_, _, _, branch] = fixed_fields(&body)?;
        let [_, _, _, source] = fixed_fields(&branch)?;
        return Some([Some(quote(&source)?), None]);
    }
    if let Some([op, variables, source]) = fixed_fields(&body) {
        if !named(&op, "letu") { return None; }
        return Some([Some(binding(&variables)?), Some(quote(&source)?)]);
    }
    Some([Some(quote(&body)?), None])
}

// The verified backquote transformer destructures a fixed pattern.
// Its initializer is compiled by bqex without invoking any user code.
// The pattern compiler still publishes shared controls. Preserve the
// actual operands and run the same VM continuation at each site.
#[cfg(rbel_startup_images)]
#[path = "binding_controls.rs"]
mod binding_controls;

#[cfg(rbel_startup_images)]
struct ConstructorSites {
    predicate: Option<binding_controls::TestPlan>,
    compiled_at: u64,
    sites: Vec<ConstructorSite>,
    targets: Vec<(Value, Value)>,
    quote_operator: Value,
    quote_tag: Value,
}

#[cfg(rbel_startup_images)]
struct ConstructorSite {
    syntax: Rc<crate::Pair>,
    callable: Value,
    operands: Vec<Value>,
    quote: bool,
    repeated: bool,
    frame: bool,
}

#[cfg(rbel_startup_images)]
impl ConstructorSites {
    fn compile(e: &Evaluator) -> Option<Self> {
        if !canonical_identity_prefix_context(e) || e.image_let.is_none()
            || !protected_macro_registry(e.globals.get("bootstrap-primitives")?.clone(), &["bquote"])
        { return None; }
        let registry = e.globals.get("bootstrap-primitives")?;
        let lookup = |key| cdr(&live_association(&symbol(key), registry.clone())?).ok();
        let mut targets = Vec::new();
        for key in ["bootstrap-expand-let", "host-expand-pattern-fn", "bootstrap-expand-if"] {
            let target = lookup(key)?;
            if !identical(&target, e.globals.get(key)?) { return None; }
            targets.push((symbol(key), target));
        }
        for (name, expected) in [("car", Primitive::Car), ("cdr", Primitive::Cdr),
                                 ("id", Primitive::Id), ("type", Primitive::Type),
                                 ("join", Primitive::Join)] {
            if !matches!(lookup(name)?, Value::Primitive(actual) if actual == expected)
                || !protected_macro_registry(registry.clone(), &[name])
            { return None; }
        }
        targets.push((symbol("cdr"), Value::Primitive(Primitive::Cdr)));
        // canonical_private_quote_source checked the exact three joins,
        // both literals, empty capture and protected source above.
        let Value::Closure(quote) = lookup("bootstrap-expand-quote")? else { return None };
        let [_, quote_operator, tail] = fixed_fields(&quote.body)?;
        let [_, argument, _] = fixed_fields(&tail)?;
        let [_, head, _] = fixed_fields(&argument)?;
        let [_, literal] = fixed_fields(&head)?;
        let [quote_tag] = fixed_fields(&literal)?;
        targets.push((symbol("bootstrap-expand-quote"), Value::Closure(quote)));
        let Value::Closure(transformer) = lookup("bquote")? else { return None };
        let expected = crate::Reader::new(
            "(let (sub change) (bqex e nil) (if change sub (list 'quote e)))"
        ).read_one().ok()?;
        if !same_syntax(&expected, &transformer.body) || !protected_closure_source(&transformer)
        { return None; }

        // ((sub change)) visits the non-optional list route and the
        // two symbol bindings. Repeated argument-position quotes also
        // resolve the immediate operand on their second visit.
        let frame = ordinary_macro_transformer(e.globals.get("fu")?)?;
        let form = protected_form_handler(e, "quote", canonical_public_quote_source, None)?;
        let mut sites = Vec::new();
        for (name, paths) in [
            // A source macro schedules a future before calling its
            // registered primitive and traversing the public quote form.
            ("rbel/apply-source-macro", &[""][..]),
            ("fu", &["da", "ddada"]),
            ("future-frame", &["dadda"]),
            ("applyprim", &["ddda", "dddaddaddda"]),
            ("host-expand-pattern-fn", &["", "dddaddada", "dddadddada"]),
            ("host-fresh-name", &[""]),
            ("host-pattern-bind", &["", "dddadda", "dddddadda", "ddada", "ddaddda"]),
            ("host-pattern-list", &["dddaddaddada", "dddaddda", "dddadddadadadda",
                "dddadddadaddadda", "dddadddadddada", "dddadddadddaddada",
                "dddadddadddaddaddada", "dddadddadddaddaddda",
                "dddadddadddaddadddada",
                "dddadddadddadddaddada", "dddadddadddadddda"]),
            ("host-pattern-let", &["dada"]),
            ("bquote", &["ddda"]),
            ("forms.quote", &[""]),
        ] {
            let owner = if name == "bquote" {
                &transformer
            } else if name == "fu" {
                &frame
            } else if name == "forms.quote" {
                &form
            } else {
                let Value::Closure(c) = e.globals.get(name)? else { return None };
                c
            };
            if !protected_closure_source(owner) { return None; }
            for &path in paths {
                let Value::Pair(syntax) = literal_at(owner.body.clone(), path)? else { return None };
                let (Value::Symbol(op), args) = syntax.borrow().clone() else { return None };
                let quote = op.as_ref() == "quote";
                if !quote && op.as_ref() != "if" { return None; }
                let callable = e.globals.get(&op)?.clone();
                let operands = bounded_operand_spine(args)?;
                if (quote && operands.len() != 1) || (!quote && operands.len() > 12) { return None; }
                let repeated = name != "host-expand-pattern-fn"
                    && !(name == "host-pattern-list" && path == "dddadddadaddadda");
                let frame = matches!(name, "fu" | "future-frame");
                sites.push(ConstructorSite { syntax, callable, operands, quote,
                    repeated: repeated && !frame, frame });
            }
        }
        Some(Self { compiled_at: crate::PROGRAM_WRITES.get(), sites, targets, quote_operator, quote_tag,
            predicate: binding_controls::TestPlan::compile(e) })
    }

    fn publish(&self, e: &mut Evaluator, twice: bool, binding: bool, case: bool,
        roots: &ConstructorRoots, stack: &Value, machine: &Value) -> Option<()> {
        let attached = |name| {
            let Value::Closure(c) = e.globals.get(name)? else { return None };
            c.aot.for_evaluator(e)
        };
        for name in ["bqex", "host-pattern-contains", "bootstrap-expand-let", "host-expand-pattern-fn"] {
            attached(name)?;
        }
        let branch = attached("bootstrap-expand-if")?;
        let revision = e.expansion_revision;
        let ready = |entry: &ConstructorSite| {
            entry.syntax.stable_expansion_shape.get() && entry.syntax.host_expansion.borrow()
                .as_ref().is_some_and(|c| c.revision == revision && identical(&c.callable, &entry.callable))
        };
        // A shared registry edit need not change this owner's resolution
        // revision. Do not cross a live cached substitution, including a
        // narrower public region helper the ordinary call could reach.
        let (at, bindings) = &e.primitive_resolution;
        if *at == revision {
            for (name, expected) in [("car", Primitive::Car), ("id", Primitive::Id),
                                     ("type", Primitive::Type), ("join", Primitive::Join)] {
                if bindings.get(name).is_some_and(|value|
                    !matches!(value, Value::Primitive(actual) if *actual == expected))
                { return None; }
            }
            for (key, expected) in &self.targets {
                let Value::Symbol(name) = key else { return None; };
                if bindings.get(name).is_some_and(|value| !identical(value, expected)) { return None; }
            }
        }
        // The binding and fresh-name initializers use join even if all
        // static controls are already warm. A lone bquote does not.
        let join = if (binding || twice || case) && (*at != revision || !bindings.contains_key("join")) {
            let key = symbol("join");
            let row = live_association(&key, e.globals.get("bootstrap-primitives")?.clone())?;
            if !matches!(cdr(&row).ok()?, Value::Primitive(Primitive::Join)) { return None; }
            Some(key)
        } else { None };
        let warm = self.sites.iter().all(|entry| ready(entry) && (!entry.quote
            || entry.syntax.host_expansion.borrow().as_ref().and_then(|c| c.immediate_call.as_ref())
                .is_some_and(|call| call.target.get() == Some(Primitive::Cdr))));
        e.with_expansion_history(|e| {
            roots.prepare(e, stack, machine, self)?;
            if let Some(key) = join {
                if !matches!(e.resolve_primitive(&key)?, Value::Primitive(Primitive::Join)) {
                    return None;
                }
            }
            if warm { return Some(()); }
            for (key, expected) in &self.targets {
                if !identical(&e.resolve_primitive(key)?, expected) { return None; }
            }
            let mut machine = super::Machine {
                frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 0,
            };
            for entry in &self.sites {
                let site = &entry.syntax;
                let warm = ready(entry);
                if !warm {
                    let op = if entry.quote { "quote" } else { "if" };
                    let value = if let Some(previous) = self.retained_control(site, &entry.callable,
                        op, &entry.operands)
                    {
                        previous
                    } else if entry.quote {
                        // Keep the source operator shared, and allocate the
                        // three new joins of the verified quote transformer.
                        list([self.quote_operator.clone(),
                            Value::pair(self.quote_tag.clone(), entry.operands[0].clone())])
                    } else {
                        let Step::Done(value) = (branch.code)(e, &entry.operands).ok()?? else { return None };
                        projection_expansion(site, "if", &value)?;
                        value
                    };
                    let continuation = super::Continuation::Expansion {
                        syntax: site.clone(), callable: entry.callable.clone(), starting_revision: revision,
                    };
                    let _ = e.resume(&mut machine, continuation, value).ok()?;
                }
                if entry.quote && (entry.repeated || twice || warm || (entry.frame && binding)) {
                    let actual = e.try_immediate_expansion(&Value::Pair(site.clone()), &machine.scope, &mut None)
                        .ok()??;
                    if !identical(&actual, &entry.operands[0]) { return None; }
                }
            }
            (revision == e.expansion_revision && e.private_controls_current()).then_some(())
        })
    }
}


// A cold static call still owns the expansion it installs. Compile the
// exact three primitive joins of the authenticated quote source. The
// result shares the operator literal with the transformer and the input
// with its caller. No operand is inspected or copied.
#[cfg(rbel_startup_images)]
fn literal_constructor(e: &Evaluator, callable: &Value, depth: usize) -> Option<Rc<ConstructorSites>> {
    if depth >= 1700 || !identical(callable, e.globals.get("quote")?)
        || !e.private_controls_current() || !e.stable_embedded_printer_spelling()
        || !e.library_definitions_current() || e.trace.is_some() || super::function_observer::active()
    { return None; }
    let plan = e.binding_template.as_ref()?.controls.clone()?;
    if plan.compiled_at == u64::MAX || plan.compiled_at != crate::PROGRAM_WRITES.get() {
        return None;
    }
    let (_, original) = plan.targets.iter().find(|(name, _)| named(name, "bootstrap-expand-quote"))?;
    let Value::Closure(quote) = original else { return None };
    if quote.program.get().is_some() || quote.accumulator.is_some() || quote.aot.get().is_some()
        || !matches!(e.globals.get("join"), Some(Value::Primitive(Primitive::Join)))
        || !matches!(e.globals.get("car"), Some(Value::Primitive(Primitive::Car)))
    { return None; }
    Some(plan)
}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static QUOTE_REUSE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(rbel_startup_images)]
impl ConstructorSites {
    // A literal wrapper, unlike its operand, belongs to this one
    // expansion site. Reuse it only when the ordinary cdr is already
    // resolved and every generated link is private. Resume still installs
    // the actual revision and a fresh, cold immediate target.
    fn site_literal(&self, e: &Evaluator, site: &crate::Pair,
        callable: &Value, argument: &Value) -> Value {
        if e.primitive_resolution.0 == e.expansion_revision
            && matches!(e.primitive_resolution.1.get("cdr"), Some(Value::Primitive(Primitive::Cdr)))
        {
            if let Some(form) = self.retained_control(site, callable, "quote", std::slice::from_ref(argument)) {
                #[cfg(test)]
                QUOTE_REUSE.set(QUOTE_REUSE.get() + 1);
                return form;
            }
        }
        self.literal(argument)
    }

    fn literal(&self, argument: &Value) -> Value {
        list([self.quote_operator.clone(), Value::pair(self.quote_tag.clone(), argument.clone())])
    }
}

#[cfg(rbel_startup_images)]
pub(super) fn literal_expansion(
    e: &mut Evaluator, site: &crate::Pair, callable: &Value, transformer: &Value, args: &[Value],
    depth: usize,
) -> Option<Value> {
    let [argument] = args else { return None };
    let plan = literal_constructor(e, callable, depth)?;
    let [literal, kind, key] = fixed_fields(transformer)?;
    if !named(&literal, "lit") || !named(&kind, "prim") || !named(&key, "bootstrap-expand-quote") {
        return None;
    }
    let (_, original) = plan.targets.iter().find(|(name, _)| identical(name, &key))?;
    if !identical(&e.resolve_primitive(&key)?, original) { return None; }
    Some(plan.site_literal(e, site, callable, argument))
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn linked_quote_reuses_only_unobserved_wrappers_and_restores_prior_targets() {
    if !has_generated_native_entries() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut e = Evaluator::for_stdin_document().unwrap();
    let payload = list([symbol("held")]);
    let form = list([symbol("quote"), payload.clone()]);
    let Value::Pair(site) = &form else { unreachable!() };
    let expansion = || site.host_expansion.borrow().as_ref().unwrap().form.clone();
    let run = |e: &mut Evaluator| {
        assert!(matches!(e.resolve_primitive(&symbol("cdr")), Some(Value::Primitive(Primitive::Cdr))));
        let result = e.runtime_form(form.clone()).unwrap();
        assert!(identical(&result, &payload));
        assert!(site.host_expansion.borrow().as_ref().unwrap().immediate_call.as_ref()
            .unwrap().target.get().is_none());
    };
    let advance = |e: &mut Evaluator| {
        e.runtime_call("xar", vec![list([Value::Nil]), symbol("unrelated")]).unwrap();
    };
    QUOTE_REUSE.set(0);
    run(&mut e);
    assert!(identical(&e.try_immediate_expansion(&form, &Scope::default(), &mut None)
        .unwrap().unwrap(), &payload));
    let rollback: Option<()> = e.isolated_expansions(|e| e.at_pending_writes(2, |e| {
        run(e);
        Some(())
    }));
    assert!(rollback.is_some());
    assert_eq!(QUOTE_REUSE.get(), 1);
    assert!(site.host_expansion.borrow().as_ref().unwrap().immediate_call.as_ref()
        .unwrap().target.get() == Some(Primitive::Cdr));

    // A held interior operand and a weak tail both require fresh identities.
    let [_, held] = fixed_fields(&expansion()).unwrap();
    advance(&mut e);
    run(&mut e);
    let [_, actual] = fixed_fields(&expansion()).unwrap();
    assert!(!identical(&actual, &held));
    drop(actual);
    let Value::Pair(tail) = cdr(&expansion()).unwrap() else { unreachable!() };
    let weak = Rc::downgrade(&tail);
    drop(tail);
    advance(&mut e);
    run(&mut e);
    assert!(weak.upgrade().is_none());
    let Value::Pair(root) = expansion() else { unreachable!() };
    root.compiled_syntax.set(true);
    drop(root);
    advance(&mut e);
    run(&mut e);
    assert_eq!(QUOTE_REUSE.get(), 1);
    advance(&mut e);
    run(&mut e);
    assert_eq!(QUOTE_REUSE.get(), 2);
}

// Preserve the original public binder when a declared default is
// present. The certified optional pattern has only a quoted default.
// Project the last bound slot, then consume the constructor only if
// the real pass/destructure result is the value used by its template.
#[cfg(rbel_startup_images)]
struct ProjectedBinding {
    function: Value,
    arguments: Value,
    expected: Value,
}

#[cfg(rbel_startup_images)]
impl ProjectedBinding {
    fn select(target: &Value, arguments: &Value, names: &[Value]) -> Option<Self> {
        let [literal, tag, Value::Nil, parameters, _] = fixed_fields(target)? else { return None; };
        let args = bounded_operand_spine(arguments.clone())?;
        let mut last = None;
        for (index, parameter) in names.iter().enumerate() {
            if matches!(parameter, Value::Symbol(_)) {
                if last.is_some() || index >= args.len() { return None; }
                continue;
            }
            let [kind, name @ Value::Symbol(_), default] = fixed_fields(parameter)? else { return None; };
            let [quote, value] = fixed_fields(&default)?;
            if !named(&kind, "o") || !named(&quote, "quote") { return None; }
            last = Some((name, args.get(index).cloned().unwrap_or(value)));
        }
        let (name, expected) = last?;
        let function = list([literal, tag, Value::Nil, parameters, name]);
        Some(Self { function, arguments: arguments.clone(), expected })
    }
}

// The binding branch calls a live higher-order predicate, and the
// parallel arm also runs a map initializer. These public expressions
// can heat shared private macros through apply. Let the evaluator run
// them in the original parameter values. A miss leaves the original
// public stack, result tail and scheduler in charge.
#[cfg(rbel_startup_images)]
struct ConstructorRoots {
    entry: Option<Value>,
    optional: Option<ProjectedBinding>,
    test: Option<BindingTest>,
    helpers: Vec<Value>,
}

#[cfg(rbel_startup_images)]
struct BindingTest {
    projected: Option<Vec<Value>>,
    source: Value,
    environment: Value,
    single: bool,
    sequence: Option<(Value, Vec<Value>, Value)>,
}

#[cfg(rbel_startup_images)]
impl ConstructorRoots {
    fn prepare(&self, e: &mut Evaluator, stack: &Value, machine: &Value,
               sites: &ConstructorSites) -> Option<()> {
        let context = e.constructor_context(stack)?;
        e.prepare_constructor_roots(self.entry.as_slice(), &context)?;
        if let Some(optional) = &self.optional {
            let projected = match &sites.predicate {
                Some(plan) => plan.optional(e,sites,optional,machine)?,
                None => false,
            };
            if !projected {
                let bound = e.runtime_call("applylit", vec![optional.function.clone(), optional.arguments.clone(),
                    Value::Nil, Value::Nil, Value::Nil, machine.clone()]).ok()?;
                if !identical(&bound, &optional.expected) { return None; }
            }
        }
        if let Some(test) = &self.test {
            let evaluate = |e: &mut Evaluator, source: &Value| {
                let code = list([list([source.clone(), test.environment.clone()])]);
                e.runtime_call("mev", vec![code, Value::Nil, machine.clone()]).ok()
            };
            if let Some((plan, roots)) = sites.predicate.as_ref().zip(test.projected.as_ref())
                .filter(|(plan, _)| plan.ready(e).is_some())
            {
                e.prepare_constructor_roots(roots, &context)?;
                plan.publish(e, sites, test.single)?;
            } else {
                let condition = evaluate(e, &test.source)?;
                if matches!(condition, Value::Nil) == test.single { return None; }
            }
            if let Some((callback, names, initializer)) = &test.sequence {
                // The verified fuse body pairs each binder with the same
                // quoted expression. Run the actual public callback in order,
                // keeping the compiler's private programs and literal targets
                // live. Its transient concatenation cannot escape.
                e.run_binding_initializer(&context, callback, names, initializer)?;
            }
        }
        e.prepare_constructor_roots(&self.helpers, &context)
    }
}

// Rebuild the closures visited by the verified binding and backquote
// forms, retaining the original parameters, captures and body identities.
// Their public compiler runs before the first evaluation. A cached plan
// on a later revision, including a negative plan, skips that lookup.
#[cfg(rbel_startup_images)]
fn constructor_roots(e: &Evaluator, args: &[Value], binding: bool, twice: bool, case: bool) -> Option<ConstructorRoots> {
    let [target, operands, _, _, _, _] = args else { return None; };
    if super::contains_compact_candidate(operands) { return None; }
    bounded_operand_spine(operands.clone())?;
    let [_, _, _, params, body] = fixed_fields(target)?;
    let mut roots = Vec::new();
    let closure = |lexical, params, body| {
        list([symbol("lit"), symbol("clo"), lexical, params, body])
    };
    let capture = |key: &str, value, tail| Value::pair(Value::pair(symbol(key), value), tail);
    let (entry, optional) = match bounded_operand_spine(params) {
        Some(names) if names.iter().all(|name| matches!(name, Value::Symbol(_))) =>
            (Some(target.clone()), None),
        Some(names) => (None, Some(ProjectedBinding::select(target, operands, &names)?)),
        None => (None, None),
    };
    let mut test = None;
    let helper = |name| e.constructor_helper(name);
    let mut continuation = None;
    if binding || twice {
        let binding_args = if binding { operands.clone() } else { cdr(&body).ok()? };
        let variables = car(&binding_args).ok()?;
        let template = e.binding_template.as_ref()?;
        let [_, _, _, _, branch] = fixed_fields(&template.target)?;
        let [_, guard, _, parallel] = fixed_fields(&branch)?;
        let single = template.binding_name(&variables);
        // Any optional validation has its own real applylit call before
        // this predicate. Its result does not change the binder or the
        // constructor's predicate captures. Leave marker-bearing inputs
        // and nested optional bindings on the ordinary predicate.
        let projected = if matches!(variables, Value::Symbol(_))
            || (optional.is_none() && !single && bounded_operand_spine(variables.clone())?.iter()
                .all(|name| matches!(name, Value::Symbol(_))))
        {
            let variable = helper("variable")?;
            let [_, _, environment, _, reducer] = fixed_fields(&helper("cor")?)?;
            let [reduce, callback, _] = fixed_fields(&reducer)?;
            let [operator, parameters, form] = fixed_fields(&callback)?;
            if !named(&reduce, "reduce") || !named(&operator, "fn") { return None; }
            let fs = list([variable.clone(), helper("atom")?]);
            let mut calls = vec![closure(capture("fs", fs, environment), parameters, form), variable];
            if single { calls.push(helper("literal")?); }
            Some(calls)
        } else { None };
        let locals = capture("v", variables.clone(), Value::Nil);
        let locals = capture("body", cdr(&binding_args).ok()?, locals);
        let mut sequence = None;
        if !single {
            let [_, with] = fixed_fields(&parallel)?;
            let [_, bindings, _] = fixed_fields(&with)?;
            let [_, fuse] = fixed_fields(&bindings)?;
            let [_, callback, _] = fixed_fields(&fuse)?;
            let [_, parameters, form] = fixed_fields(&callback)?;
            let names = bounded_operand_spine(variables.clone())?;
            sequence = Some((closure(locals.clone(), parameters, form), names, template.parallel_init.clone()));
            if twice {
                let [_, _, quoted] = fixed_fields(&body)?;
                let [_, _, _, mut params, _] = fixed_fields(target)?;
                let mut values = operands.clone();
                let mut captured = Value::Nil;
                for _ in 0..32 {
                    let Value::Pair(cell) = &params else { break; };
                    let (name, rest) = cell.borrow().clone();
                    let Value::Symbol(name) = name else { return None; };
                    captured = capture(&name, car(&values).ok()?, captured);
                    values = cdr(&values).ok()?;
                    params = rest;
                }
                match params {
                    Value::Symbol(name) => captured = capture(&name, values, captured),
                    Value::Nil if matches!(values, Value::Nil) => {}
                    _ => return None,
                }
                // With constructs a fresh formal spine. Do not mark the
                // caller's original variable list as that spine.
                let formals = list(bounded_operand_spine(variables)?);
                continuation = Some(closure(captured, formals, quoted));
            }
        }
        test = Some(BindingTest { projected, source: guard, environment: locals, single, sequence });
    }
    if case { roots.push(helper("uvar")?); }
    roots.push(helper("spa")?);
    if twice { roots.push(helper("uvar")?); }
    roots.extend(continuation);
    Some(ConstructorRoots { entry, optional, test, helpers: roots })
}

// A cold static call has published the real expansion. Enter its
// first instruction in the restored scope. Drop the syntax borrow before
// any test. Preserve the normal branch and closure entry paths, including
// their effects, errors, frames and program installation.
#[cfg(rbel_startup_images)]
pub(super) fn enter_expanded_control(e: &mut Evaluator, machine: &mut super::Machine,
    step: Step) -> Result<Step> {
    if let Step::Eval(Value::Pair(pair)) = &step {
        if pair.stable_expansion_shape.get() { return Ok(step); }
        let fields = pair.borrow();
        if named(&fields.0, "rbel-branch") {
            if let Some(branch) = super::ControlForm::decode_branch(&fields.1) {
                drop(fields);
                return e.start_control(branch, machine);
            }
        } else if named(&fields.0, "rbel-closure") {
            if let Some([params, body]) = fixed_fields(&fields.1) {
                drop(fields);
                return Ok(e.start_closure(machine, params, body));
            }
        }
    }
    Ok(step)
}

// A private static operator has already been resolved and all source
// arguments have been captured. Dispatch the authenticated primitive
// transformer in the current machine and retain its actual continuation.
// A shadowed operator, moved program or generic parameter pattern still
// goes through the ordinary call.
#[cfg(rbel_startup_images)]
pub(super) fn direct_control(e: &mut Evaluator, machine: &mut super::Machine, name: &str,
    source: &Rc<crate::Pair>, callable: &Value, operands: &[Value]) -> Option<Step> {
    if machine.depth >= 1700 || !e.private_controls_current() || !e.stable_embedded_printer_spelling()
        || !e.library_definitions_current() || e.trace.is_some() || super::function_observer::active()
        || !identical(callable, e.globals.get(name)?)
    { return None; }
    let helper = match (name, operands.len()) {
        ("if", 0..=12) => "bootstrap-expand-if",
        ("fn", 2) => "host-expand-pattern-fn",
        _ => return None,
    };
    // Preserve even an unstable hit before considering a fresh transfer.
    if source.host_expansion.borrow().as_ref().is_some_and(|old|
        old.revision == e.expansion_revision && identical(&old.callable, callable))
    { return None; }
    let sites = e.binding_template.as_ref()?.controls.clone()?;
    let (key, target) = sites.targets.iter().find(|(key, _)| named(key, helper))?;
    let Value::Closure(c) = target else { return None };
    let plan = c.aot.for_evaluator(e)?;
    if c.accumulator.is_some() || !(plan.arity.0..=plan.arity.1).contains(&operands.len()) { return None; }
    // The original static descriptor would perform precisely this
    // lookup first, including on a later decline by the parameter scan.
    if !identical(&e.resolve_primitive(key)?, target) { return None; }

    // ImageLetMacros certified the installed simple-fn helper when
    // these controls were attached. Check the current argument even on
    // a previously simple hit. An edited dotted tail, pattern or cycle
    // must still reach the classifier with the original operand.
    fn simple(params: &Value, fuel: usize) -> bool {
        match params {
            Value::Nil | Value::Symbol(_) => true,
            Value::Pair(link) if fuel != 0 => {
                let fields = link.borrow();
                matches!(fields.0, Value::Symbol(_)) && simple(&fields.1, fuel - 1)
            }
            _ => false,
        }
    }
    let reusable = if name == "if" { operands.len() >= 2 } else {
        CANONICAL_SIMPLE_FN_SOURCE && e.image_let.is_some()
            && e.library.canonical_host_if(&e.globals) && simple(&operands[0], 12)
    };
    let retained = if reusable && source.restored && source.compiled_syntax.get() {
        sites.retained_control(source, callable, name, operands)
    } else { None };
    let value = if let Some(form) = retained { form } else {
        let Step::Done(form) = (plan.code)(e, operands).ok()?? else { return None };
        form
    };
    let continuation = super::Continuation::Expansion {
        syntax: source.clone(), callable: callable.clone(), starting_revision: e.expansion_revision,
    };
    e.resume(machine, continuation, value).ok()
}

#[cfg(rbel_startup_images)]
fn publish_constructor_quotes(e: &mut Evaluator, args: &[Value]) -> Option<()> {
    if !e.private_controls_current() || !e.stable_embedded_printer_spelling()
        || !e.library_definitions_current() || e.trace.is_some() || e.compiled_character_check
        || super::function_observer::active()
    { return None; }
    let quotes = constructor_quotes(e, args)?;
    // The final unquoted case arm uses a different primitive path.
    if quotes[0].is_none() { return None; }
    let template = e.binding_template.as_ref()?;
    let binding = identical(&template.target, &args[0]);
    let plan = template.controls.clone()?;
    let case = template.case.as_ref().is_some_and(|case| identical(&case.target, &args[0]));
    let twice = quotes[1].is_some();
    let roots = constructor_roots(e, args, binding, twice, case)?;
    let [Value::Nil, _] = fixed_fields(&args[5])? else { return None; };
    plan.publish(e, twice, binding, case, &roots, &args[3], &args[5])
}

fn try_dispatch_applyf(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    #[cfg(rbel_startup_images)]
    if let Some(action) = try_binding_template(e, args) {
        if publish_constructor_quotes(e, args).is_some() {
            #[cfg(test)]
            TEMPLATE_PROBE.with_borrow_mut(|watch| {
                if let Some((target, hits)) = watch {
                    if identical(target, &args[0]) { *hits += 1; }
                }
            });
            return Ok(Some(action));
        }
    }
    if !e.trusted_bundled_dependencies_current() || args.len() != 6
        || inspect_call(&args[0], |_| ()).is_none()
    {
        return Ok(None);
    }
    Ok(Some(dispatch_step(e, "applylit", args.to_vec())))
}

fn try_dispatch_applylit(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    dispatch_applylit(e, args, true)
}

fn dispatch_applylit(e: &mut Evaluator, args: &[Value], shallow: bool) -> Result<Option<Step>> {
    #[cfg(not(rbel_startup_images))]
    let _ = shallow;
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [target, operands, lexical, stack, results, machine] = args else { return Ok(None); };
    let Some(call) = literal_call(target) else { return Ok(None); };
    if no_location(stack, &e.globals["smark"]) != Some(true) { return Ok(None); }
    let Ok(globe) = pair_field(machine, false).and_then(|tail| pair_field(&tail, true)) else {
        return Ok(None);
    };
    if matches!(call, LiteralCall::Closure(_)) {
        let Ok(pending) = pair_field(machine, true) else { return Ok(None); };
        if !matches!(pending, Value::Nil) && e.character_guard.as_ref().is_some_and(|guard|
            guard.pending_eligible(&[target.clone(), operands.clone(), stack.clone(), globe.clone()])) {
            // Let the Bel applylit install its stepped completion frame.
            return Ok(None);
        }
        if matches!(pending, Value::Nil) {
            // The successful result is pushed by a live cons. Fall back
            // before entering the library, since a bridge may have effects.
            #[cfg(rbel_startup_images)]
            if !e.list_controls_current() { return Ok(None); }
            let fast = Primitive::FastLibrary.call(e, &[target.clone(), operands.clone(), stack.clone(), globe])?;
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
            #[cfg(rbel_startup_images)]
            if shallow {
                if let LiteralCall::Closure([Value::Nil, params @ Value::Pair(pair), body]) = &call {
                    if matches!(pair.borrow().1, Value::Symbol(_)) {
                        if let Some(step) = resume_map_item(e, target, params, body, operands, stack, results, machine) {
                            return Ok(Some(step));
                        }
                    }
                }
            }
        }
    }
    Ok(Some(builtin_literal(e, call, args)))
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn compiled_bounded_pair_fold_preserves_fresh_spines_and_operand_aliases() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut e = Evaluator::for_stdin_document().unwrap();
    let Value::Closure(helper) = e.globals["bootstrap-expand-if"].clone() else { unreachable!() };
    let plan = helper.aot.for_evaluator(&e).unwrap();
    let item = list([symbol("held")]);
    let other = list([symbol("alias")]);
    for n in 0..=13 {
        let args = (0..n).map(|i| if i % 2 == 0 { item.clone() } else { other.clone() }).collect::<Vec<_>>();
        let Value::Pair(source) = Value::pair(symbol("if"), list(args.iter().cloned())) else { unreachable!() };
        let first = e.runtime_call("bootstrap-expand-if", args.clone()).unwrap();
        let next = e.runtime_call("bootstrap-expand-if", args.clone()).unwrap();
        helper.aot.take();
        let ordinary = e.runtime_call("bootstrap-expand-if", args).unwrap();
        helper.aot.set(Some(plan));
        assert!(same_syntax(&first, &ordinary));
        assert!(projection_expansion(&source, "if", &first).is_some());
        if n >= 2 { assert!(!identical(&first, &next)); }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod literal_dispatch_probe_tests {
    use super::*;

    #[test]
    fn leading_type_handoff_keeps_the_live_predicate_and_declines_mutated_patterns() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let parse = |text| crate::Reader::new(text).read_one().unwrap();
        for text in [
            "((t x))", "((t x nil))", "((t x symbol extra))", "((t t symbol))",
            "((t x symbol) . rest)", "((t x symbol) (o y))", "((t x symbol) lit)",
            "((t x (fn (_) t)))", "((t (x y) symbol))",
        ] {
            assert!(!leading_typed_parameters(&parse(text)), "{}", text);
        }
        let params = parse("((t x symbol) y)");
        let args = parse("(input tail)");
        let body = parse("(list x y)");
        let source = list([symbol("lit"), symbol("clo"), Value::Nil, params.clone(), body.clone()]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let invocation = [source, args.clone(), Value::Nil, Value::Nil, Value::Nil, machine.clone()];
        let Some(Step::Call(target, actual)) = try_dispatch_applylit(&mut e, &invocation).unwrap()
            else { panic!("expected a literal handoff") };
        assert!(identical(&target, &e.globals["applyclo"]));
        assert!(identical(&actual[0], &params) && identical(&actual[1], &args));
        assert!(identical(&actual[3], &body) && identical(&actual[6], &machine));
        let Some(Step::Call(check, state)) = try_plain_closure_binding(&mut e, &actual).unwrap()
            else { panic!("expected a typed parameter") };
        assert!(identical(&check, &e.globals["typecheck"]));
        assert!(identical(&state[0], &cdr(&car(&params).unwrap()).unwrap()));
        assert!(identical(&state[1], &car(&args).unwrap()));
        assert!(!identical(&state[5], &machine));
        let [suffix, enter] = fixed_fields::<2>(&state[3]).unwrap();
        for (frame, name, original) in [(suffix, "arg", &args), (enter, "body", &body)] {
            let [mark, _] = fixed_fields::<2>(&frame).unwrap();
            let [_, _, Value::Closure(future)] = fixed_fields::<3>(&mark).unwrap() else { unreachable!() };
            assert!(identical(future.lexical.get(name).unwrap(), original));
        }
        let mut queued = actual.clone();
        queued[6] = list([symbol("queued"), e.globals["globe"].clone()]);
        assert!(try_plain_closure_binding(&mut e, &queued).unwrap().is_none());

        let mut pending = invocation.clone();
        pending[5] = list([list([symbol("queued")]), e.globals["globe"].clone()]);
        let Step::Call(target, _) = builtin_literal(&e, literal_call(&pending[0]).unwrap(), &pending)
            else { unreachable!() };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));

        let Value::Pair(last) = cdr(&params).unwrap() else { unreachable!() };
        last.borrow_mut().1 = params.clone();
        assert!(!leading_typed_parameters(&params));
        last.borrow_mut().1 = Value::Nil;
        let Value::Pair(slot) = cdr(&cdr(&car(&params).unwrap()).unwrap()).unwrap() else { unreachable!() };
        slot.borrow_mut().0 = Value::Nil;
        let Some(Step::Call(target, _)) = try_dispatch_applylit(&mut e, &invocation).unwrap()
            else { panic!("expected the original validator") };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
        slot.borrow_mut().0 = symbol("symbol");
        e.runtime_form(parse("(rbel-bind 'oktoparm (rbel-closure (pattern) nil))")).unwrap();
        assert!(try_dispatch_applylit(&mut e, &invocation).unwrap().is_none());
    }

    #[test]
    fn typed_traversal_dispatch_leaves_queued_threads_in_control() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let count = crate::document_repl::read_one(&mut e, "32").unwrap();
        let table = e.evaluate_bel(symbol("chars")).unwrap();
        let source = e.evaluate_bel(symbol("first")).unwrap();
        let globe = e.globals["globe"].clone();
        let mut call = [source, list([count, table]), Value::Nil, Value::Nil, Value::Nil,
            list([Value::Nil, globe.clone()])];
        let Some(Step::Call(target, _)) = try_dispatch_applylit(&mut e, &call).unwrap()
            else { panic!("expected a typed traversal") };
        assert!(identical(&target, &e.globals["mev"]));
        call[5] = list([list([symbol("queued")]), globe]);
        let Some(Step::Call(target, _)) = try_dispatch_applylit(&mut e, &call).unwrap()
            else { panic!("expected the original typed call") };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
    }

    #[test]
    fn leading_type_handoff_preserves_errors_and_predicate_effects() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (text, expected) in [
            ("(let f (fn ((t x symbol) y) (list x y)) (f 'a 'b))", "(a b)"),
            ("(eif e ((fn ((t x symbol)) x) '(a)) e nil)", "mistype"),
            ("(eif e ((fn ((t x symbol) y) x) 'a) e nil)", "underargs"),
            ("(eif e ((fn ((t x symbol)) x) 'a 'b) e nil)", "overargs"),
            ("(let seen (list nil) (let p (fn (x) (xdr seen (join x (cdr seen)))) (list ((fn ((t v p)) v) 'a) seen)))", "(a (nil a))"),
            ("(dyn symbol (fn (arg) nil) (eif e ((fn ((t x symbol)) x) 'a) e nil))", "mistype"),
            ("(let seen (list nil) (let p (fn (x) (xdr seen (join x (cdr seen))))
                (list ((fn ((t v p) (o y) (o z)) (list v y z)) 'a 'b) seen)))",
             "((a b nil) (nil a))"),
        ] {
            let result = e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
            crate::assert_value(&result, expected);
        }
    }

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

#[cfg(test)]
#[test]
fn borrowed_call_fields_preserve_exact_shape_and_payload_aliases() {
    fn compare(value: &Value) {
        let expected = if let Some([literal, tag, name]) = fixed_fields::<3>(value) {
            (named(&literal, "lit") && named(&tag, "prim")).then_some(LiteralCall::Primitive(name))
        } else if let Some([literal, tag, env, params, body]) = fixed_fields::<5>(value) {
            (named(&literal, "lit") && named(&tag, "clo"))
                .then_some(LiteralCall::Closure([env, params, body]))
        } else { None };
        assert_eq!(ordinary_call_operator(value), match &expected {
            Some(LiteralCall::Primitive(name)) => !named(name, "load"),
            Some(LiteralCall::Closure(_)) => true,
            None => false,
        });
        assert_eq!(inspect_call(value, |_| ()).is_some(), expected.is_some());
        match (literal_call(value), expected) {
            (Some(LiteralCall::Primitive(actual)), Some(LiteralCall::Primitive(old))) =>
                assert!(identical(&actual, &old)),
            (Some(LiteralCall::Closure(actual)), Some(LiteralCall::Closure(old))) =>
                assert!(actual.iter().zip(&old).all(|(a, b)| identical(a, b))),
            (None, None) => {}
            _ => panic!("literal classification changed"),
        }
    }
    for literal in [symbol("lit"), symbol("other")] {
        for tag in ["clo", "prim", "mac", "static-mac"] {
            for name in [symbol("load"), symbol("car"), list([symbol("cell")])] {
                for n in 0..=5 {
                    let mut items = vec![literal.clone(), symbol(tag)];
                    for _ in 0..n { items.push(name.clone()); }
                    compare(&list(items.clone()));
                    compare(&Value::list(items.into_iter(), symbol("dotted")));
                }
            }
        }
    }
    let descriptor = list([symbol("lit"), symbol("clo"), Value::Nil, Value::Nil, list([symbol("old")])]);
    let link = (0..4).fold(descriptor.clone(), |v, _| cdr(&v).unwrap());
    let Some(LiteralCall::Closure([_, _, old])) = literal_call(&descriptor) else { unreachable!() };
    let mut peer = Evaluator::for_stdin_document().unwrap();
    let replacement = list([symbol("new")]);
    Primitive::Xar.call(&mut peer, &[link.clone(), replacement.clone()]).unwrap();
    let Some(LiteralCall::Closure([_, _, new])) = literal_call(&descriptor) else { unreachable!() };
    assert!(identical(&new, &replacement) && !identical(&old, &new));
    Primitive::Xdr.call(&mut peer, &[link.clone(), descriptor.clone()]).unwrap();
    compare(&descriptor);
    Primitive::Xdr.call(&mut peer, &[link, Value::Nil]).unwrap();
    compare(&descriptor);
}

fn ordinary_call_operator(value: &Value) -> bool {
    inspect_call(value, |fields| match fields {
        CallFields::Closure(..) => true,
        CallFields::Primitive(name) => !named(name, "load"),
    }).unwrap_or(false)
}

fn try_call_source_adapter(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [call, environment, stack, results, machine] = args else { return Ok(None); };
    let Ok(operator) = pair_field(results, true) else { return Ok(None); };
    if ordinary_call_operator(&operator) {
        return Ok(Some(dispatch_step(e, "rbel/reference-evcall2", args.to_vec())));
    }
    let Some([literal, tag, _]) = fixed_fields(&operator) else { return Ok(None); };
    if !named(&literal, "lit") || !named(&tag, "mac")
        || !matches!(fixed_fields::<2>(machine), Some([Value::Nil, _]))
    {
        return Ok(None);
    }
    let Some(Value::Closure(source_frame)) = e.globals.get("rbel/source-frame") else { return Ok(None); };
    let Some(plan) = source_frame.aot.for_evaluator(e) else { return Ok(None); };
    if !std::ptr::fn_addr_eq(plan.code, try_source_frame as Native) {
        return Ok(None);
    }
    let site = if call.source_site().is_some() {
        call.clone()
    } else {
        let Some(cell) = live_stack_cell(&e.globals["rbel/source-mark"], stack.clone(), &e.globals["smark"])
        else { return Ok(None); };
        let Ok(value) = pair_field(&cell, false) else { return Ok(None); };
        value
    };
    let Some(stack) = compiled_source_frame(e, site, stack) else { return Ok(None); };
    Ok(Some(dispatch_step(e, "rbel/reference-evcall2", vec![
        call.clone(), environment.clone(), stack, results.clone(), machine.clone(),
    ])))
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
    if !ordinary_call_operator(&operator) {
        let Some([literal, tag, _]) = fixed_fields(&operator) else { return Ok(None); };
        if !named(&literal, "lit") || !named(&tag, "mac")
            || !matches!(fixed_fields::<2>(machine), Some([Value::Nil, _]))
        {
            return Ok(None);
        }
        let Ok(operands) = pair_field(call, false) else { return Ok(None); };
        let Ok(tail) = pair_field(results, false) else { return Ok(None); };
        let action = dispatch_step(e, "applym", vec![
            operator, operands, environment.clone(), stack.clone(), tail, machine.clone(),
        ]);
        return Ok(Some(Step::AtSource { source: call.clone(), action: Box::new(action) }));
    }
    let Ok(returned) = pair_field(results, false) else { return Ok(None); };
    let Ok(operands) = pair_field(call, false) else { return Ok(None); };
    #[cfg(rbel_startup_images)]
    if let Some(step) = try_leaf_call_operands(e, args, &operator, &returned) {
        return Ok(Some(step));
    }
    let Some(next) = schedule_operands(e, args, operator, &returned, operands) else { return Ok(None); };
    Ok(Some(dispatch_step(e, "mev", vec![next, returned, machine.clone()])))
}

fn schedule_operands(
    e: &Evaluator, args: &[Value], operator: Value, returned: &Value, operands: Value,
) -> Option<Value> {
    let [_, environment, stack, _, _] = args else { return None };
    let (params, body) = call_future_syntax(e)?;
    let mut pending = operands.clone();
    let mut expressions = Vec::new();
    for _ in 0..128 {
        let Value::Pair(cell) = pending else { break; };
        let (expression, tail) = cell.borrow().clone();
        expressions.push(list([expression, environment.clone()]));
        pending = tail;
    }
    if !matches!(pending, Value::Nil) { return None; }
    let scope = argument_future_scope(args, operator, returned.clone(), operands);
    let frame = compiled_future_frame(e, params, body, scope);
    let next = Value::list(expressions.into_iter(), Value::pair(frame, stack.clone()));
    Some(next)
}

// Captured names are private lexical keys, never Bel values. Share
// only those strings. Every invocation still owns its cells and scope.
fn capture<const N: usize>(
    names: &'static std::thread::LocalKey<[Rc<str>; N]>, fields: [Value; N],
) -> Scope {
    let mut scope = Scope::default();
    names.with(|names| {
        scope.other_locals.reserve(N.saturating_sub(2));
        for (name, value) in names.iter().zip(fields) {
            scope.insert(name.clone(), value);
        }
    });
    scope
}

fn argument_future_scope(args: &[Value], operator: Value, returned: Value, operands: Value) -> Scope {
    let [call, environment, stack, results, machine] = args else { unreachable!() };
    thread_local! {
        static NAMES: [Rc<str>; 8] = ["call", "a", "s", "results", "m", "op", "r", "es"].map(Rc::from);
    }
    capture(&NAMES, [
        call.clone(), environment.clone(), stack.clone(), results.clone(), machine.clone(),
        operator, returned, operands,
    ])
}

// The scheduler creates a fresh, idle machine for each invocation. A
// checked binding can consume the globe alone. Materialize the actual
// two-field value before it can be captured, returned or handed to Bel.
enum FutureInput<'a> {
    Current(&'a Value),
    #[cfg(rbel_startup_images)]
    Idle(&'a Value),
}

impl FutureInput<'_> {
    #[cfg(rbel_startup_images)]
    fn globe(&self) -> Option<Value> {
        match self {
            Self::Current(input) => match fixed_fields(input)? {
                [Value::Nil, globe] => Some(globe),
                _ => None,
            },
            Self::Idle(globe) => Some((*globe).clone()),
        }
    }

    fn materialize(self) -> Value {
        match self {
            Self::Current(input) => input.clone(),
            #[cfg(rbel_startup_images)]
            Self::Idle(globe) => list([Value::Nil, globe.clone()]),
        }
    }
}

pub(super) fn try_argument_future(e: &Evaluator, closure: &Rc<super::Closure>, args: &[Value]) -> Option<Step> {
    let [stack, results, machine] = args else { return None; };
    argument_return(e, closure, stack, results, FutureInput::Current(machine))
}

fn argument_return(
    e: &Evaluator, closure: &Rc<super::Closure>, stack: &Value, results: &Value, input: FutureInput<'_>,
) -> Option<Step> {
    let (params, body) = call_future_syntax(e)?;
    if !identical(&closure.body, body) || !identical(&closure.parameters, params)
        || !e.trusted_bundled_dependencies_current()
    {
        return None;
    }
    let scope = &closure.lexical;
    #[cfg(rbel_startup_images)]
    if scope.fresh_scope_call {
        if let Some(step) = input.globe().and_then(|globe|
            direct_scope::resume(e, scope, stack, results, &globe)) {
            return Some(step);
        }
    }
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
        stack.clone(), tail, input.materialize(),
    ]);
    Some(Step::AtSource { source: scope.get("call")?.clone(), action: Box::new(action) })
}

#[cfg(all(test, rbel_startup_images))]
mod publication_dispatch_probes {
    use super::*;

    fn observe_dispatch(disabled: bool, frame: bool) {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let mut owner = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        for _ in 0..3 {
            owner.runtime_call("xar", vec![read("(data)"), symbol("updated")]).unwrap();
        }
        let saved = if disabled { owner.binding_template.take() } else { None };
        for _ in 0..2 {
            crate::assert_value(&owner.evaluate_bel(read("(atomic (quote first))")).unwrap(), "first");
        }
        if disabled { owner.binding_template = saved; }

        // The exported alias is an existing runtime value, not a new
        // closure reconstructed from its body or the internal site.
        let (descriptor, helper, key, alternate) = if frame {
            ("quote", "(car (cdr (cdr fu)))", "cdr",
             "(rbel-closure (value)
                (rbel-branch (id (cdr value) (cdr (lit . future-frame)))
                    (cdr (lit . alternate)) (cdr value)))")
        } else {
            ("if", "applyprim", "bootstrap-expand-if",
             "(rbel-closure clauses
                (rbel-branch (id (car clauses) (cdr (lit . primitive)))
                    nil (rbel-host-call bootstrap-expand-if clauses)))")
        };
        let operator = owner.runtime_form(read(descriptor)).unwrap();
        let helper = owner.runtime_form(read(helper)).unwrap();
        let alternate = peer.runtime_form(read(alternate)).unwrap();
        let registry = peer.runtime_form(read("bootstrap-primitives")).unwrap();
        let registry = Value::pair(Value::pair(symbol(key), alternate), registry);
        peer.runtime_call("rbel-bind", vec![symbol(descriptor), operator]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("inspect-dispatch"), helper]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision < owner.expansion_revision {
            peer.runtime_call("xar", vec![read("(data)"), symbol("updated")]).unwrap();
        }
        assert_eq!(peer.expansion_revision, owner.expansion_revision);
        if frame {
            let result = peer.runtime_call("inspect-dispatch", vec![read("(x)"), symbol("x")]).unwrap();
            crate::assert_value(&result, "(future-frame (fn (x) x))");
        } else {
            let globe = peer.runtime_form(read("globe")).unwrap();
            let result = peer.runtime_call("inspect-dispatch", vec![symbol("car"), read("((second))"),
                Value::Nil, Value::Nil, list([Value::Nil, globe])]).unwrap();
            crate::assert_value(&result, "second");
        }
    }

    #[test]
    fn live_primitive_dispatch_ordinary() { observe_dispatch(true, false); }

    #[test]
    fn live_primitive_dispatch_compiled() { observe_dispatch(false, false); }

    #[test]
    fn live_frame_dispatch_ordinary() { observe_dispatch(true, true); }

    #[test]
    fn live_frame_dispatch_compiled() { observe_dispatch(false, true); }
}

#[cfg(all(test, rbel_startup_images))]
mod constructor_storage_tests {
    use super::*;

    fn setup() -> (Evaluator, Rc<ConstructorSites>, Vec<Value>) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let binding = e.binding_template.as_ref().unwrap();
        let sites = binding.controls.as_ref().unwrap().clone();
        let args = vec![binding.target.clone(), list([symbol("v"), symbol("body")]),
            Value::Nil, Value::Nil, Value::Nil, list([Value::Nil, e.globals["globe"].clone()])];
        e.runtime_call("xar", vec![list([Value::Nil]), symbol("data")]).unwrap();
        for _ in 0..2 { e.runtime_call("applyf", args.clone()).unwrap(); }
        (e, sites, args)
    }

    #[test]
    fn constructor_rejects_shared_observed_and_changed_wrapper_cells() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, sites, args) = setup();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let branch = sites.sites.iter().find(|v| !v.quote && v.operands.len() >= 3).unwrap();
        let quote = sites.sites.iter().find(|v| v.quote).unwrap();
        let available = |v: &ConstructorSite| sites.retained_control(&v.syntax, &v.callable,
            if v.quote { "quote" } else { "if" }, &v.operands).is_some();
        let form = |v: &ConstructorSite| v.syntax.host_expansion.borrow().as_ref().unwrap().form.clone();

        for entry in [branch, quote] {
            assert!(available(entry));
            let root = form(entry);
            assert!(!available(entry));
            let inner = cdr(&root).unwrap();
            drop(root);
            assert!(!available(entry));
            let Value::Pair(cell) = inner else { unreachable!() };
            let observed = Rc::downgrade(&cell);
            drop(cell);
            assert!(!available(entry));
            drop(observed);
            assert!(available(entry));
        }
        let operand = car(&cdr(&form(quote)).unwrap()).unwrap();
        assert!(!available(quote));
        peer.runtime_call("xar", vec![operand, symbol("changed")]).unwrap();
        assert!(!available(quote));
        let tail = cdr(&form(branch)).unwrap();
        let original = cdr(&tail).unwrap();
        peer.runtime_call("xdr", vec![tail.clone(), tail.clone()]).unwrap();
        assert!(!available(branch));
        peer.runtime_call("xdr", vec![tail.clone(), original]).unwrap();
        let Value::Pair(cell) = tail else { unreachable!() };
        cell.compiled_syntax.set(true);
        drop(cell);
        assert!(!available(branch));

        e.runtime_call("xar", vec![list([Value::Nil]), symbol("next")]).unwrap();
        e.runtime_call("applyf", args).unwrap();
        assert!(available(branch) && available(quote));
    }

    #[test]
    fn constructor_retained_quote_resets_pending_target_and_rolls_back() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, sites, _) = setup();
        let plan = sites.predicate.as_ref().unwrap();
        let Value::Closure(c) = &e.globals["applyf"] else { unreachable!() };
        let Value::Pair(site) = literal_at(c.body.clone(), "dadda").unwrap() else { unreachable!() };
        let state = || {
            let cache = site.host_expansion.borrow();
            let entry = cache.as_ref().unwrap();
            let Value::Pair(form) = &entry.form else { unreachable!() };
            (entry.revision, entry.immediate_call.as_ref().unwrap().target.get().map(|target| target == Primitive::Cdr), Rc::as_ptr(form))
        };
        let before = state();
        assert_eq!(before.1, Some(true));
        e.isolated_expansions(|e| e.at_pending_writes(1, |e| {
            plan.ready(e)?;
            plan.publish(e, &sites, true)?;
            assert_eq!(state(), (before.0 + 1, None, before.2));
            plan.publish(e, &sites, true)?;
            assert_eq!(state(), (before.0 + 1, Some(true), before.2));
            Some(())
        })).unwrap();
        assert_eq!(state(), before);
    }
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
#[test]
fn constructor_peer_sees_only_completed_template_targets() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let read = |text| crate::Reader::new(text).read_one().unwrap();
    for (source, parallel) in [("(v x)", false), ("((v w) x)", true)] {
        for (helper, arity, visits) in [
            ("bootstrap-or-form", 2, if parallel { 2 } else { 1 }),
            ("bootstrap-case-arm", 3, if parallel { 4 } else { 0 }),
            ("bootstrap-case-function", 1, if parallel { 1 } else { 0 }),
        ] {
            for warm in [false, true] {
                for ordinary in [true, false] {
                    let mut owner = Evaluator::for_stdin_document().unwrap();
                    let mut peer = Evaluator::for_stdin_document().unwrap();
                    if ordinary { owner.binding_template = None; }
                    let args = vec![symbol("item"); arity];
                    for _ in 0..3 {
                        owner.runtime_call("xar", vec![read("(data)"), symbol("written")]).unwrap();
                    }
                    if warm { owner.runtime_call(helper, args.clone()).unwrap(); }
                    let globe = owner.globals["rbel/printer-globe"].clone();
                    let descriptor = super::super::value_for(&symbol("letu"), globe).unwrap();
                    let [_, _, target] = fixed_fields(&descriptor).unwrap();
                    let machine = list([Value::Nil, owner.globals["globe"].clone()]);
                    let saved = TEMPLATE_PROBE.replace(Some((target.clone(), 0)));
                    owner.runtime_call("applyf", vec![target, read(source), Value::Nil,
                        Value::Nil, Value::Nil, machine]).unwrap();
                    let (_, hits) = TEMPLATE_PROBE.replace(saved).unwrap();
                    assert_eq!(hits, usize::from(!ordinary));

                    // A different registry at the same revision can still
                    // use a join previously resolved by the owner. The first
                    // visit fills the quotes, the next the template target.
                    let quote = owner.runtime_form(read("quote")).unwrap();
                    let template = owner.runtime_form(read(helper)).unwrap();
                    let registry = peer.runtime_form(read("bootstrap-primitives")).unwrap();
                    let row = Value::pair(symbol("join"), Value::Primitive(Primitive::Id));
                    peer.runtime_call("rbel-bind", vec![symbol("quote"), quote]).unwrap();
                    peer.runtime_call("rbel-bind", vec![symbol("shared-template"), template]).unwrap();
                    peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
                        Value::pair(row, registry)]).unwrap();
                    assert_eq!(peer.expansion_revision, owner.expansion_revision);
                    let result = peer.runtime_call("shared-template", args).unwrap();
                    assert_eq!(matches!(result, Value::Pair(_)), visits + usize::from(warm) >= 2,
                        "{source} {helper} warm={warm} ordinary={ordinary}");
                }
            }
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn constructor_optional_matches_live_validation_and_commits_once() {
    if !has_generated_native_entries() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    use super::ExpansionChange::*;

    let mut e = Evaluator::for_stdin_document().unwrap();
    let globe = e.globals["rbel/printer-globe"].clone();
    let descriptor = super::super::value_for(&symbol("drain"), globe).unwrap();
    let [_, _, target] = fixed_fields(&descriptor).unwrap();
    let [_, _, _, params, _] = fixed_fields(&target).unwrap();
    let names = bounded_operand_spine(params).unwrap();
    let machine = list([Value::Nil, e.globals["globe"].clone()]);
    let sites = e.binding_template.as_ref().unwrap().controls.clone().unwrap();
    let plan = sites.predicate.as_ref().unwrap();
    let held = list([symbol("held")]);
    for (i, supplied) in [false, true, true, false].into_iter().enumerate() {
        if i == 2 {
            e.runtime_call("xar", vec![held.clone(), symbol("updated")]).unwrap();
        }
        let args = if supplied { list([held.clone(), held.clone()]) } else { list([held.clone()]) };
        let binding = ProjectedBinding::select(&target, &args, &names).unwrap();
        let check = |e: &mut Evaluator, projected| e.isolated_expansions(|e| {
            if projected {
                assert!(plan.optional(e, &sites, &binding, &machine)?);
            } else {
                let bound = e.runtime_call("applylit", vec![binding.function.clone(), args.clone(),
                    Value::Nil, Value::Nil, Value::Nil, machine.clone()]).unwrap();
                assert!(identical(&bound, &binding.expected));
            }
            let mut visits = Vec::new();
            for event in &e.library.expansion_history.as_ref()?.0 {
                let (kind, site) = match event {
                    Site(site, _, _) => (0, site),
                    Immediate(site) => (1, site),
                    Template(call, _) => {
                        let Value::Pair(site) = &call.source else { return None };
                        (2, site)
                    }
                };
                if site.restored { visits.push((kind, Rc::as_ptr(site))); }
            }
            Some((visits, e.primitive_resolution.1.clone()))
        }).unwrap();
        let (reference, targets) = check(&mut e, false);
        let (actual, resolved) = check(&mut e, true);
        assert_eq!(reference, actual, "binding {i}");
        assert_eq!(targets.len(), resolved.len());
        for (name, value) in targets { assert!(identical(&value, &resolved[&name])); }
        let before = binding_controls::OPTIONAL_PASSES.get();
        e.runtime_call("applyf", vec![target.clone(), args, Value::Nil,
            Value::Nil, Value::Nil, machine.clone()]).unwrap();
        assert_eq!(binding_controls::OPTIONAL_PASSES.get(), before + 1);
    }
}

#[cfg(all(test, rbel_startup_images))]
mod full_quasiquote_probe_tests {
    use super::*;

    #[test]
    fn source_templates_publish_cold_and_reuse_real_controls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut declined = Vec::new();
        for (name, text) in [
            ("letu", "(v x)"),
            ("case", "(value a (quote first) b (quote second) (quote default))"),
            ("zap", "(append (cdr cell) (quote (tail)))"),
            ("bind", "(lock (quote t) (quote body))"),
            ("atomic", "((quote body))"),
            ("push", "((quote insertion) cell)"),
            ("pull", "((quote removal) cell (quote comparison))"),
            ("from", "((quote name) (quote body))"),
            ("to", "((quote name) (quote body))"),
            ("withfile", "(stream (quote name) (quote in) (quote body))"),
            ("accum", "(collect (quote body))"),
            ("poll", "((quote expr) (quote predicate))"),
            ("drain", "((quote expr))"),
            ("rfn", "(recur (x) (quote return))"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let globe = e.globals["rbel/printer-globe"].clone();
            let descriptor = super::super::super::value_for(&symbol(name), globe).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let operands = crate::Reader::new(text).read_one().unwrap();
            let anchors = list([target.clone(), operands.clone()]);
            let args = [target.clone(), operands, Value::Nil, Value::Nil, Value::Nil,
                        list([Value::Nil, e.globals["globe"].clone()])];
            let apply = |e: &mut Evaluator| {
                let saved = TEMPLATE_PROBE.replace(Some((target.clone(), 0)));
                let result = e.runtime_call("applyf", args.to_vec()).unwrap();
                let (_, hits) = TEMPLATE_PROBE.replace(saved).unwrap();
                (result, hits)
            };
            e.runtime_call("xar", vec![list([symbol("data")]), symbol("updated")]).unwrap();
            let revision = e.expansion_revision;
            let (cold, first) = apply(&mut e);
            assert_eq!(first, 1, "missed a cold {name}");
            assert_eq!(e.expansion_revision, revision);
            let (warm, second) = apply(&mut e);
            assert_eq!(e.expansion_revision, revision);
            assert!(matching_pairs(&warm, &cold, &anchors),
                    "warm identity for {name}");
            if second != 1 { declined.push(name); }
            e.runtime_call("xar", vec![list([Value::Nil]), symbol("again")]).unwrap();
            let (next, third) = apply(&mut e);
            assert_eq!(third, 1, "missed a new revision for {name}");
            assert!(same_syntax(&next, &cold));
        }
        assert!(declined.is_empty(), "missed warm templates {declined:?}");
    }

    #[test]
    fn source_templates_publication_respects_rollback_and_unselected_branches() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let registry = e.globals["bootstrap-primitives"].clone();
        let row = live_association(&symbol("bquote"), registry).unwrap();
        let Value::Closure(bquote) = cdr(&row).unwrap() else { unreachable!() };
        let Value::Pair(site) = literal_at(bquote.body.clone(), "ddda").unwrap() else { unreachable!() };
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let globe = e.globals["rbel/printer-globe"].clone();
        let call = |name, inputs| {
            let descriptor = super::super::super::value_for(&symbol(name), globe.clone()).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            vec![target, read(inputs), Value::Nil, Value::Nil, Value::Nil, machine.clone()]
        };
        let args = call("atomic", "((quote body))");
        e.runtime_call("xar", vec![read("(data)"), symbol("new")]).unwrap();
        let revision = e.expansion_revision;
        let warm = || site.host_expansion.borrow().as_ref().is_some_and(|x| x.revision == revision);
        assert!(!warm());
        let short = call("case", "(value (quote default))");
        let answer = e.runtime_call("applyf", short).unwrap();
        crate::assert_value(&answer, "(quote default)");
        assert!(!warm());
        e.isolated_expansions(|e| {
            let answer = e.runtime_call("applyf", args.clone()).ok()?;
            crate::assert_value(&answer, "(bind lock t (quote body))");
            assert!(warm());
            Some(())
        }).unwrap();
        assert!(!warm());
        let result = e.runtime_call("applyf", args).unwrap();
        crate::assert_value(&result, "(bind lock t (quote body))");
        assert!(warm());
        let cache = site.host_expansion.borrow();
        let entry = cache.as_ref().unwrap();
        assert!(identical(&entry.callable, &e.globals["if"]));
        assert!(projection_expansion(&site, "if", &entry.form).is_some());
    }

    // All pairs from the input should remain shared where the interpreter
    // shares them. Independently constructed pairs must retain aliasing.
    pub(super) fn matching_pairs(a: &Value, b: &Value, input: &Value) -> bool {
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

    fn shared_transformer_first_call(disabled: bool) {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let mut owner = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        for _ in 0..2 {
            owner.runtime_call("xar", vec![read("(data)"), symbol("updated")]).unwrap();
        }
        let saved = if disabled { owner.binding_template.take() } else { None };
        let result = owner.evaluate_bel(read("(atomic (quote first))")).unwrap();
        if disabled { owner.binding_template = saved; }
        crate::assert_value(&result, "first");

        // No body, syntax or cache access. Transfer the opaque registered
        // transformer through the runtime and keep every other conditional.
        let descriptor = owner.runtime_form(read("if")).unwrap();
        let bquote = owner.runtime_form(read(
            "(cdr (get (cdr (lit . bquote)) bootstrap-primitives id))")).unwrap();
        let alternate = peer.runtime_form(read(
            "(rbel-closure clauses
               (rbel-branch (id (car clauses) (cdr (lit . change)))
                   nil (rbel-host-call bootstrap-expand-if clauses)))")).unwrap();
        let registry = peer.runtime_form(read("bootstrap-primitives")).unwrap();
        let registry = Value::pair(Value::pair(symbol("bootstrap-expand-if"), alternate), registry);
        let registry = Value::pair(Value::pair(symbol("bquote"), bquote), registry);
        peer.runtime_call("rbel-bind", vec![symbol("if"), descriptor]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision < owner.expansion_revision {
            peer.runtime_call("xar", vec![read("(data)"), symbol("updated")]).unwrap();
        }
        assert_eq!(peer.expansion_revision, owner.expansion_revision);
        let result = peer.evaluate_bel(read("(bquote (comma (quote second)))")).unwrap();
        crate::assert_value(&result, "second");
    }

    #[test]
    fn shared_public_transformer_ordinary() { shared_transformer_first_call(true); }

    #[test]
    fn shared_public_transformer_compiled() { shared_transformer_first_call(false); }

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
#[path = "source_constructor.rs"]
mod source_constructor;

#[cfg(rbel_startup_images)]
pub(in super::super) struct BindingTemplate {
    target: Value,
    single_init: Value,
    parallel_init: Value,
    variable_marker: Value,
    case: Option<QuotedMacro>,
    zap: Option<QuotedMacro>,
    source_templates: std::collections::HashMap<usize, SourceTemplate>,
    controls: Option<Rc<ConstructorSites>>,
    constructors: Option<source_constructor::Index>,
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
        let variable_marker = super::super::value_for(&symbol("vmark"), globe.clone())?;
        let case = QuotedMacro::certify(&globe, "case",
            "(lit clo nil (expr . args)
              (if (no (cdr args)) (car args)
                (let v (uvar)
                  (bquote (let (comma v) (comma expr)
                      (if (= (comma v) (quote (comma (car args))))
                          (comma (cadr args))
                          (case (comma v) (comma-at (cddr args)))))))))",
            &["expr", "args", "v"]);
        let zap = QuotedMacro::certify(&globe, "zap",
            "(lit clo nil (op place . args)
              (letu (vo vc vl va)
                (bquote (atomic (with ((comma vo) (comma op) ((comma vc) (comma vl))
                                       (where (comma place)) (comma va) (list (comma-at args)))
                                  (case (comma vl)
                                    a (xar (comma vc) (apply (comma vo) (car (comma vc)) (comma va)))
                                    d (xdr (comma vc) (apply (comma vo) (cdr (comma vc)) (comma va)))
                                    (err (quote bad-place))))))))",
            &["op", "place", "args", "vo", "vc", "vl", "va"]);
        let source_templates = SOURCE_MACRO_TEMPLATES.iter().filter_map(|(name, expected)| {
            let template = SourceTemplate::certify(&globe, name, expected)?;
            Some((source_template_address(&template.target)?, template))
        }).collect();
        // Only inspect these graphs while sealing the authenticated image.
        // Live calls are limited to the already checked sites and operands.
        let controls = ConstructorSites::compile(e).map(Rc::new);
        let constructors = controls.as_ref().and_then(|_| source_constructor::Index::collect(e, &globe));
        Some(Self { target, single_init, parallel_init, variable_marker, case, zap, source_templates, controls, constructors })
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
    let (expansion, from_source) = if identical(target, &template.target) {
        (template.materialize(operands)?, false)
    } else if let Some(case) = template.case.as_ref().filter(|plan| identical(target, &plan.target)) {
        (case.case(operands, &template.variable_marker)?, false)
    } else if let Some(zap) = template.zap.as_ref().filter(|plan| identical(target, &plan.target)) {
        (zap.zap(operands, &template.variable_marker)?, false)
    } else {
        let Some(source) = template.source_templates.get(&source_template_address(target)?) else {
            return source_constructor::enter(e, args);
        };
        (source.materialize(operands.clone(), &template.variable_marker)?, true)
    };
    if no_location(stack, &e.globals["smark"]) != Some(true) { return None; }
    let Value::Nil = pair_field(machine, true).ok()? else { return None; };
    let globe = pair_field(&pair_field(machine, false).ok()?, true).ok()?;
    // Materialization uses only the borrowed syntax and builds no live
    // bindings. Decline to Bel before installing the returned expansion.
    if !e.binding_template_allowed(stack, &globe, from_source) { return None; }
    Some(dispatch_step(e, "mev", vec![stack.clone(), Value::pair(expansion, results.clone()), machine.clone()]))
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn constructor_binding_preserves_the_shared_public_application_test() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let read = |text| crate::Reader::new(text).read_one().unwrap();
    for (program, expected) in [
        ("(letu v (quote body))", "ok"),
        ("(while nil (quote body))", "ok"),
        ("(atomic (quote body))", "(lit . diverted)"),
    ] {
        for warm in [false, true] {
            for ordinary in [true, false] {
                let mut owner = Evaluator::for_stdin_document().unwrap();
                let mut peer = Evaluator::for_stdin_document().unwrap();
                if ordinary { owner.binding_template = None; }
                if warm {
                    for _ in 0..2 { owner.evaluate_bel(read(program)).unwrap(); }
                }
                for _ in 0..3 {
                    owner.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
                }
                owner.evaluate_bel(read(program)).unwrap();

                // Share opaque runtime values. Only an unresolved application
                // predicate should see the other evaluator's transformer.
                let conditional = owner.runtime_form(read("if")).unwrap();
                let applyf = owner.runtime_form(read("applyf")).unwrap();
                let alternate = peer.runtime_form(read(
                    "(rbel-closure clauses
                       (rbel-branch (id (type (car clauses)) (cdr (lit . pair)))
                         (rbel-branch (id (car (car clauses)) (cdr (lit . id)))
                           (rbel-branch (id (car (cdr (car clauses))) (cdr (lit . f)))
                             (cdr (lit . (lit . diverted)))
                             (rbel-host-call bootstrap-expand-if clauses))
                           (rbel-host-call bootstrap-expand-if clauses))
                         (rbel-host-call bootstrap-expand-if clauses)))")).unwrap();
                let registry = peer.runtime_form(read("bootstrap-primitives")).unwrap();
                let row = Value::pair(symbol("bootstrap-expand-if"), alternate);
                peer.runtime_call("rbel-bind", vec![symbol("if"), conditional]).unwrap();
                peer.runtime_call("rbel-bind", vec![symbol("inspect-applyf"), applyf]).unwrap();
                peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
                    Value::pair(row, registry)]).unwrap();
                while peer.expansion_revision < owner.expansion_revision {
                    peer.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
                }
                assert_eq!(peer.expansion_revision, owner.expansion_revision);
                let answer = peer.runtime_call("inspect-applyf", vec![read("(lit prim car)"),
                    read("((ok))"), Value::Nil, Value::Nil, Value::Nil,
                    list([Value::Nil, peer.globals["globe"].clone()])]).unwrap();
                assert!(same_syntax(&answer, &read(expected)), "{program} warm={warm} ordinary={ordinary}");
            }
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod binding_template_probe_tests {
    use super::*;

    #[test]
    fn compiled_templates_observe_real_constructor_calls() {
        use super::super::function_observer;
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["rbel/printer-globe"].clone();
        let descriptor = super::super::super::value_for(&symbol("atomic"), globe).unwrap();
        let [_, _, target] = fixed_fields(&descriptor).unwrap();
        let operands = crate::Reader::new("((quote body))").read_one().unwrap();
        let args = [target, operands, Value::Nil, Value::Nil, Value::Nil,
                    list([Value::Nil, e.globals["globe"].clone()])];
        let observe = |e: &mut Evaluator| {
            let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
            function_observer::interactive_start(e, Value::Nil).unwrap();
            function_observer::refresh(e);
            let result = e.runtime_call("applyf", args.to_vec()).unwrap();
            let output = function_observer::interactive_stop(e).unwrap();
            crate::assert_value(&result, "(bind lock t (quote body))");
            output.lines().skip(2).map(|line| line.split('\t').take(4)
                .collect::<Vec<_>>().join("\t")).collect::<Vec<_>>()
        };
        let compiled = observe(&mut e);
        let saved = e.binding_template.take();
        let ordinary = observe(&mut e);
        e.binding_template = saved;
        assert!(ordinary.iter().any(|row| row == "function\tspa\t1\t1"), "{ordinary:?}");
        assert_eq!(compiled, ordinary);
        assert!(try_binding_template(&mut e, &args).is_some());
    }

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

#[cfg(rbel_startup_images)]
enum SyntaxConstruction {
    Constant(Value),
    Slot(usize),
    First(Box<Self>),
    Rest(Box<Self>),
    Pair(Box<Self>, Box<Self>),
    Append(Box<Self>, Box<Self>),
    Splice(Box<Self>),
}

#[cfg(rbel_startup_images)]
impl SyntaxConstruction {
    fn compile(value: &Value, names: &[&str], depth: usize) -> Option<Self> {
        let depth = depth.checked_sub(1)?;
        if let Value::Symbol(name) = value {
            return names.iter().position(|slot| name.as_ref() == *slot).map(Self::Slot);
        }
        if matches!(value, Value::Nil) { return Some(Self::Constant(Value::Nil)); }
        let Value::Pair(pair) = value else { return None; };
        let fields = pair.borrow();
        let Value::Symbol(name) = &fields.0 else { return None; };
        if let Some([value]) = fixed_fields(&fields.1) {
            if name.as_ref() == "quote" { return Some(Self::Constant(value)); }
            let operand = Box::new(Self::compile(&value, names, depth)?);
            return Some(match name.as_ref() {
                "car" => Self::First(operand),
                "cdr" => Self::Rest(operand),
                "cadr" => Self::First(Box::new(Self::Rest(operand))),
                "cddr" => Self::Rest(Box::new(Self::Rest(operand))),
                "spa" => Self::Splice(operand),
                _ => return None,
            });
        }
        let [a, b] = fixed_fields(&fields.1)?;
        let a = Box::new(Self::compile(&a, names, depth)?);
        let b = Box::new(Self::compile(&b, names, depth)?);
        match name.as_ref() {
            "cons" => Some(Self::Pair(a, b)),
            "append" => Some(Self::Append(a, b)),
            _ => None,
        }
    }

    fn build(&self, slots: &[Value]) -> Option<Value> {
        match self {
            Self::Constant(value) => Some(value.clone()),
            Self::Slot(index) => slots.get(*index).cloned(),
            Self::First(value) => pair_field(&value.build(slots)?, true).ok(),
            Self::Rest(value) => pair_field(&value.build(slots)?, false).ok(),
            Self::Pair(a, b) => Some(Value::pair(a.build(slots)?, b.build(slots)?)),
            Self::Splice(value) => {
                let value = value.build(slots)?;
                matches!(&value, Value::Nil | Value::Pair(_)).then_some(value)
            }
            Self::Append(a, b) => {
                let prefix = bounded_operand_spine(a.build(slots)?)?;
                Some(Value::list(prefix.into_iter(), b.build(slots)?))
            }
        }
    }
}

#[cfg(rbel_startup_images)]
fn bounded_operand_spine(mut value: Value) -> Option<Vec<Value>> {
    let mut output = Vec::new();
    while let Value::Pair(pair) = value {
        if output.len() == 128 { return None; }
        let (head, tail) = pair.borrow().clone();
        output.push(head);
        value = tail;
    }
    matches!(value, Value::Nil).then_some(output)
}

#[cfg(rbel_startup_images)]
struct QuotedMacro {
    target: Value,
    constructor: SyntaxConstruction,
}

#[cfg(rbel_startup_images)]
impl QuotedMacro {
    fn certify(globe: &Value, name: &str, expected: &str, slots: &[&str]) -> Option<Self> {
        let descriptor = super::super::value_for(&symbol(name), globe.clone())?;
        let [literal, tag, target] = fixed_fields(&descriptor)?;
        if !named(&literal, "lit") || !named(&tag, "mac") || !protected_syntax(&descriptor) {
            return None;
        }
        let expected = crate::Reader::new(expected).read_one().ok()?;
        if !same_syntax(&expected, &target) { return None; }
        let [_, _, _, _, source] = fixed_fields(&target)?;
        let quoted = if name == "case" {
            let [_, _, _, branch] = fixed_fields(&source)?;
            let [_, _, _, quoted] = fixed_fields(&branch)?;
            quoted
        } else {
            let [_, _, quoted] = fixed_fields(&source)?;
            quoted
        };
        let [_, template] = fixed_fields(&quoted)?;
        let (builder, changed) = expand_quasiquote(&template, 0, &mut 4096, 64)?;
        if !changed { return None; }
        Some(Self { target, constructor: SyntaxConstruction::compile(&builder, slots, 256)? })
    }

    fn case(&self, operands: &Value, marker: &Value) -> Option<Value> {
        let Value::Pair(first) = operands else { return None; };
        let (expression, clauses) = first.borrow().clone();
        let checked = bounded_operand_spine(clauses.clone())?;
        if checked.len() <= 1 {
            return Some(checked.into_iter().next().unwrap_or(Value::Nil));
        }
        self.constructor.build(&[expression, clauses, Value::pair(marker.clone(), Value::Nil)])
    }

    fn zap(&self, operands: &Value, marker: &Value) -> Option<Value> {
        let Value::Pair(first) = operands else { return None; };
        let (operator, rest) = first.borrow().clone();
        let Value::Pair(second) = rest else { return None; };
        let (place, extras) = second.borrow().clone();
        self.constructor.build(&[operator, place, extras,
            Value::pair(marker.clone(), Value::Nil), Value::pair(marker.clone(), Value::Nil),
            Value::pair(marker.clone(), Value::Nil), Value::pair(marker.clone(), Value::Nil)])
    }
}

#[cfg(all(test, rbel_startup_images))]
mod quoted_templates_probe_tests {
    use super::*;

    #[test]
    fn compiled_templates_observe_aliased_constructor_helpers() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name, operands, helper, replacement, expected) in [
            ("atomic", "((quote body))", "spa", "(quote (edited))", "(bind lock t edited)"),
            ("push", "((quote inserted) destination)", "uvar", "(quote alias)",
             "(let alias (quote inserted) (zap (fn (_) (cons alias _)) destination))"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let globe = e.globals["rbel/printer-globe"].clone();
            let descriptor = super::super::super::value_for(&symbol(name), globe.clone()).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let source = super::super::super::value_for(&symbol(helper), globe).unwrap();
            let body_cell = literal_at(source, "dddd").unwrap();
            let read = |source| crate::Reader::new(source).read_one().unwrap();
            let args = [target, read(operands), Value::Nil, Value::Nil, Value::Nil,
                        list([Value::Nil, e.globals["globe"].clone()])];
            assert!(try_binding_template(&mut e, &args).is_some());
            let saved = e.binding_template.take();
            let old = e.runtime_call("applyf", args.to_vec()).unwrap();
            e.binding_template = saved;
            let mut peer = Evaluator::for_stdin_document().unwrap();
            peer.runtime_call("xar", vec![body_cell, read(replacement)]).unwrap();
            let actual = e.runtime_call("applyf", args.to_vec()).unwrap();
            let _saved = e.binding_template.take();
            let normal = e.runtime_call("applyf", args.to_vec()).unwrap();
            assert!(same_syntax(&normal, &read(expected)), "ordinary {helper}");
            assert!(!same_syntax(&old, &normal));
            assert!(same_syntax(&actual, &normal), "compiled {helper}");
        }
    }

    #[test]
    fn quoted_template_compiler_matches_the_live_macro_transformers() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let binding = evaluator.binding_template.as_ref().expect("trusted syntax compiler");
        let cases = [
            (binding.case.as_ref().expect("case syntax plan").target.clone(),
             "(value a (quote first) b (quote second) (quote default))"),
            (binding.zap.as_ref().expect("zap syntax plan").target.clone(),
             "(append (cdr cell) (quote (tail)))"),
        ];
        let machine = list([Value::Nil, evaluator.globals["globe"].clone()]);
        for (target, program) in cases {
            let operands = crate::Reader::new(program).read_one().unwrap();
            let anchors = list([target.clone(), operands.clone()]);
            let args = [target, operands, Value::Nil, Value::Nil, Value::Nil, machine.clone()];
            let Some(Step::Call(mev, state)) = try_binding_template(&mut evaluator, &args) else {
                panic!("compiled syntax declined {program}");
            };
            assert!(identical(&mev, &evaluator.globals["mev"]));
            let actual = pair_field(&state[1], true).unwrap();
            let saved = evaluator.binding_template.take();
            let ordinary = evaluator.runtime_call("applyf", args.to_vec()).unwrap();
            evaluator.binding_template = saved;
            assert!(same_syntax(&actual, &ordinary), "wrong expansion for {program}");
            assert!(full_quasiquote_probe_tests::matching_pairs(&actual, &ordinary, &anchors),
                    "wrong expansion identities for {program}");
        }
    }

    #[test]
    fn source_template_first_fill_can_be_observed_by_a_later_peer() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        for disabled in [true, false] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let globe = e.globals["rbel/printer-globe"].clone();
            let descriptor = super::super::super::value_for(&symbol("atomic"), globe).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let args = [target, read("((quote body))"), Value::Nil, Value::Nil, Value::Nil,
                        list([Value::Nil, e.globals["globe"].clone()])];
            let nil = peer.runtime_form(read("(rbel-closure ignored nil)")).unwrap();
            let changed = Value::pair(Value::pair(symbol("bootstrap-expand-if"), nil),
                peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol("if"), e.globals["if"].clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), changed]).unwrap();
            while e.expansion_revision < peer.expansion_revision {
                e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            }
            assert_eq!(peer.expansion_revision, e.expansion_revision);
            assert!(e.library_definitions_current() && e.private_controls_current());
            let saved = if disabled { e.binding_template.take() } else { None };
            let result = e.runtime_call("applyf", args.to_vec()).unwrap();
            if disabled { e.binding_template = saved; }
            crate::assert_value(&result, "(bind lock t (quote body))");
            assert_eq!(peer.expansion_revision, e.expansion_revision);

            // Only now does the peer receive that underlying shared source.
            let primitive = live_association(&symbol("bquote"), e.globals["bootstrap-primitives"].clone()).unwrap();
            let Value::Closure(transformer) = cdr(&primitive).unwrap() else { unreachable!() };
            let site = literal_at(transformer.body.clone(), "ddda").unwrap();
            let mut scope = Scope::default();
            let result = read("(held branch)");
            scope.insert("change".into(), symbol("t"));
            scope.insert("sub".into(), result.clone());
            let actual = peer.eval(site, &scope, 0).unwrap();
            assert!(identical(&actual, &result), "disabled={disabled}");
        }
    }
}

fn public_binding(e: &mut Evaluator, name: &Value, entries: &Value) -> Value {
    e.public_cell(name, entries)
        .unwrap_or_else(|| super::binding_before_cycle(name, entries.clone()))
}

fn try_symbol_call_prefix(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() {
        return Ok(None);
    }
    Ok(symbol_call_prefix(e, args))
}

fn ordinary_call_name(e: &mut Evaluator, call: &Value, globe: &Value) -> Option<(Value, Value)> {
    let name = pair_field(call, true).ok()?;
    if !matches!(&name, Value::Symbol(_) | Value::Pair(_))
        || matches!(&name, Value::Symbol(operator) if matches!(operator.as_ref(), "t" | "o" | "apply"))
    {
        return None;
    }

    // evcall checks the public form registry even after ev has consulted its
    // own forms. A registered handler still gets the original raw operands.
    let forms = public_binding(e, &symbol("forms"), globe);
    let forms = pair_field(&forms, false).ok()?;
    if !matches!(public_binding(e, &name, &forms), Value::Nil) {
        return None;
    }

    Some((name, forms))
}

fn symbol_call_prefix(e: &mut Evaluator, args: &[Value]) -> Option<Step> {
    let [call, lexical, stack, results, machine] = args else { return None };
    let [Value::Nil, globe] = fixed_fields(machine)? else { return None };
    let (name, forms) = ordinary_call_name(e, call, &globe)?;
    let fields = [call, lexical, stack, results];
    if matches!(&name, Value::Pair(_)) {
        return computed_prefix(e, fields, name, &forms, &globe, machine);
    }
    let cell = live_lookup_cell(e, &name, lexical, stack, &globe)?;
    if matches!(cell, Value::Nil) { return None; }
    let operator = pair_field(&cell, false).ok()?;
    Some(resolved_prefix(e, fields, &name, operator, &forms, &globe))
}

// A computed operator can capture its incoming machine. Pass the real
// one through the immediate application or its original operator future.
fn computed_prefix(
    e: &mut Evaluator, [call, lexical, stack, results]: [&Value; 4], name: Value,
    forms: &Value, globe: &Value, machine: &Value,
) -> Option<Step> {
    #[cfg(not(rbel_startup_images))]
    let _ = (forms, globe);
    #[cfg(rbel_startup_images)]
    if let Some(step) = try_immediate_public_function(e, &name, call, lexical, stack, results, machine, forms, globe) {
        return Some(step);
    }
    prepare_computed_operator(e, name, call, lexical, stack, results, machine)
}

#[cfg(rbel_startup_images)]
fn scope_operator(e: &Evaluator, name: &Value) -> bool {
    e.direct_scope && matches!(name, Value::Symbol(key) if matches!(key.as_ref(), "let" | "withs" | "do"))
}

// The original operator future places neither a location nor a binding
// above the caller. It resumes with the actual lookup result and a fresh
// idle machine. A binding initializer may already have performed writes.
fn resolved_prefix(
    e: &mut Evaluator, fields: [&Value; 4], name: &Value, operator: Value, forms: &Value, globe: &Value,
) -> Step {
    #[cfg(not(rbel_startup_images))]
    let _ = (name, forms);
    #[cfg(rbel_startup_images)]
    if scope_operator(e, name) {
        if let Some(step) = direct_scope::enter(e, fields, &operator, forms, globe, None) {
            return step;
        }
    }
    let [call, lexical, stack, results] = fields;
    let returned = Value::pair(operator, results.clone());
    let next_machine = list([Value::Nil, globe.clone()]);
    dispatch_step(e, "evcall2", vec![
        call.clone(), lexical.clone(), stack.clone(), returned, next_machine,
    ])
}

#[cfg(all(test, rbel_startup_images))]
mod symbol_call_prefix_tests {
    use super::*;

    #[test]
    fn compiled_symbol_call_prefix_reads_the_live_operator_cell() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(wrapper) = &e.globals["evcall"] else { unreachable!() };
        let plan = wrapper.aot.get().expect("canonical symbol call prefix");
        let expression = crate::Reader::new("(prefix-probe (tick))").read_one().unwrap();
        let cell = Value::pair(symbol("prefix-probe"), symbol("first"));
        let lexical = list([cell.clone()]);
        let results = list([symbol("prior-result")]);
        let globe = e.globals["globe"].clone();
        let machine = list([Value::Nil, globe.clone()]);
        let args = [expression.clone(), lexical.clone(), Value::Nil, results.clone(), machine.clone()];
        let replacement = list([symbol("lit"), symbol("mac"), symbol("probe-transformer")]);
        for (index, value) in [symbol("first"), replacement].into_iter().enumerate() {
            let Value::Pair(cell) = &cell else { unreachable!() };
            cell.borrow_mut().1 = value.clone();
            let Some(Step::Call(target, returned)) = (plan.code)(&mut e, &args).unwrap() else {
                panic!("ordinary symbol lookup declined at iteration {index}");
            };
            assert!(identical(&target, &e.globals["evcall2"]));
            assert!(identical(&returned[0], &expression));
            assert!(identical(&returned[1], &lexical));
            assert!(identical(&pair_field(&returned[3], true).unwrap(), &value));
            assert!(identical(&pair_field(&returned[3], false).unwrap(), &results));
            assert!(same_syntax(&returned[4], &machine));
            assert!(!identical(&returned[4], &machine));
        }

        let mut scheduled = args.clone();
        scheduled[4] = list([list([symbol("another-thread")]), globe]);
        assert!((plan.code)(&mut e, &scheduled).unwrap().is_none());
        let mut absent = args;
        absent[1] = Value::Nil;
        assert!((plan.code)(&mut e, &absent).unwrap().is_none());
    }
}

pub(in crate::eval) const SOURCE_MACRO_TEMPLATES: &[(&str, &str)] = &[
    ("bind", "(lit clo nil (var expr . body) (bquote (dyn (comma var) (comma expr) (do (comma-at body)))))"),
    ("atomic", "(lit clo nil body (bquote (bind lock t (comma-at body))))"),
    ("push", "(lit clo nil (x place) (letu v (bquote (let (comma v) (comma x) (zap (fn (_) (cons (comma v) _)) (comma place))))))"),
    ("pull", "(lit clo nil (x place . rest) (letu v (bquote (let (comma v) (comma x) (zap (fn (_) (rem (comma v) _ (comma-at rest))) (comma place))))))"),
    ("from", "(lit clo nil (name . body) (letu v (bquote (withfile (comma v) (comma name) (quote in) (bind ins (comma v) (comma-at body))))))"),
    ("to", "(lit clo nil (name . body) (letu v (bquote (withfile (comma v) (comma name) (quote out) (bind outs (comma v) (comma-at body))))))"),
    ("withfile", "(lit clo nil (var name dir . body) (bquote (let (comma var) (open (comma name) (comma dir)) (after (do (comma-at body)) (close (comma var))))))"),
    ("accum", "(lit clo nil (var . body) (letu v (bquote (withs ((comma v) nil (comma var) (fn (_) (push _ (comma v)))) (comma-at body) (rev (comma v))))))"),
    ("poll", "(lit clo nil (expr f) (letu (vr ve vf) (bquote ((rfn (comma vr) ((comma ve) (comma vf)) (if ((comma vf) (comma ve)) (comma ve) ((comma vr) (comma expr) (comma vf)))) (comma expr) (comma f)))))"),
    ("drain", "(lit clo nil (expr (o f (quote no))) (letu v (bquote (accum (comma v) (poll (comma expr) (cor (comma f) (compose no (comma v))))))))"),
    ("rfn", "(lit clo nil (name . rest) (bquote (yc (fn ((comma name)) (fn (comma-at rest))))))"),
];

#[cfg(rbel_startup_images)]
enum TemplateParameter {
    Required,
    Optional(Value),
    Rest,
}

#[cfg(rbel_startup_images)]
struct SourceTemplate {
    target: Value,
    parameters: Vec<TemplateParameter>,
    temporaries: usize,
    constructor: SyntaxConstruction,
}

#[cfg(rbel_startup_images)]
impl SourceTemplate {
    fn certify(globe: &Value, name: &str, expected: &str) -> Option<Self> {
        let descriptor = super::super::value_for(&symbol(name), globe.clone())?;
        let [literal, tag, target] = fixed_fields(&descriptor)?;
        if !named(&literal, "lit") || !named(&tag, "mac") {
            return None;
        }
        if !same_syntax(&crate::Reader::new(expected).read_one().ok()?, &target)
            || !protected_syntax(&descriptor)
        {
            return None;
        }
        let [_, _, _, mut pattern, source] = fixed_fields(&target)?;
        let mut names = Vec::new();
        let mut parameters = Vec::new();
        for _ in 0..32 {
            match pattern {
                Value::Nil => break,
                Value::Symbol(ref name) => {
                    names.push(name.clone());
                    parameters.push(TemplateParameter::Rest);
                    pattern = Value::Nil;
                    break;
                }
                Value::Pair(ref pair) => {
                    let (parameter, tail) = pair.borrow().clone();
                    let (name, parameter) = match parameter {
                        Value::Symbol(name) => (name, TemplateParameter::Required),
                        _ => {
                            let [tag, Value::Symbol(name), default] = fixed_fields(&parameter)? else {
                                return None;
                            };
                            let [quote, value] = fixed_fields(&default)?;
                            if !named(&tag, "o") || !named(&quote, "quote") {
                                return None;
                            }
                            (name, TemplateParameter::Optional(value))
                        }
                    };
                    names.push(name);
                    parameters.push(parameter);
                    pattern = tail;
                }
                _ => return None,
            }
        }
        if !matches!(pattern, Value::Nil) {
            return None;
        }
        let quoted = if let Some([tag, bindings, quoted]) = fixed_fields(&source) {
            if !named(&tag, "letu") {
                return None;
            }
            let variables = if matches!(&bindings, Value::Symbol(_)) {
                vec![bindings]
            } else {
                bounded_operand_spine(bindings)?
            };
            for variable in variables {
                let Value::Symbol(name) = variable else { return None };
                names.push(name);
            }
            quoted
        } else {
            source
        };
        let [tag, template] = fixed_fields(&quoted)?;
        if !named(&tag, "bquote") {
            return None;
        }
        for (index, name) in names.iter().enumerate() {
            if names[..index].contains(name) {
                return None;
            }
        }
        let (builder, _) = expand_quasiquote(&template, 0, &mut 4096, 64)?;
        let slots: Vec<_> = names.iter().map(|name| name.as_ref()).collect();
        let constructor = SyntaxConstruction::compile(&builder, &slots, 256)?;
        let temporaries = names.len() - parameters.len();
        Some(Self { target, parameters, temporaries, constructor })
    }

    fn materialize(&self, mut operands: Value, marker: &Value) -> Option<Value> {
        let mut slots = Vec::with_capacity(self.parameters.len() + self.temporaries);
        for parameter in &self.parameters {
            if matches!(parameter, TemplateParameter::Rest) {
                slots.push(operands.clone());
                operands = Value::Nil;
                break;
            }
            match operands {
                Value::Pair(ref pair) => {
                    let (value, tail) = pair.borrow().clone();
                    slots.push(value);
                    operands = tail;
                }
                Value::Nil => {
                    let TemplateParameter::Optional(value) = parameter else { return None };
                    slots.push(value.clone());
                }
                _ => return None,
            }
        }
        if !matches!(operands, Value::Nil) {
            return None;
        }
        slots.extend((0..self.temporaries).map(|_| Value::pair(marker.clone(), Value::Nil)));
        self.constructor.build(&slots)
    }
}

#[cfg(rbel_startup_images)]
fn source_template_address(value: &Value) -> Option<usize> {
    let Value::Pair(pair) = value else { return None };
    Some(Rc::as_ptr(pair) as usize)
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn constructor_preserves_shared_map_near_the_stack_limit() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let read = |text| crate::Reader::new(text).read_one().unwrap();
    for (depth, nested) in [(448, true), (449, true), (508, false), (512, false)] {
        let run = |optimized: bool| {
            let mut owner = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            if !optimized { owner.binding_template = None; }
            let image = owner.globals["rbel/printer-globe"].clone();
            let descriptor = super::super::value_for(&symbol("atomic"), image).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let future = owner.runtime_form(read(
                "(rbel-closure (s r m) (mev s (join (join (lit . held) (car r)) (cdr r)) m))")).unwrap();
            let mut stack = Value::Nil;
            for i in (0usize..depth).rev() {
                let marker = owner.globals["smark"].clone();
                let mark = if nested && (i == 2 || i == 4) {
                    list([marker, symbol("fut"), future.clone()])
                } else {
                    let slot = ["lock", "ins", "outs", "err"][i % 4];
                    let value = if i == 0 { symbol("t") } else { Value::Nil };
                    list([marker, symbol("bind"), Value::pair(symbol(slot), value)])
                };
                stack = Value::pair(list([mark, Value::Nil]), stack);
            }
            for _ in 0..3 {
                owner.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
            }
            let saved = TEMPLATE_PROBE.replace(Some((target.clone(), 0)));
            let machine = list([Value::Nil, owner.globals["globe"].clone()]);
            let result = owner.runtime_call("applyf", vec![
                target, read("(x)"), Value::Nil, stack, Value::Nil, machine]).unwrap();
            let (_, hits) = TEMPLATE_PROBE.replace(saved).unwrap();
            assert_eq!(hits, usize::from(optimized && depth <= 448));
            if nested {
                // Each live future prepends the whole literal pair.
                let held = read("(lit . held)");
                assert!(same_syntax(&car(&result).unwrap(), &held));
                assert!(same_syntax(&car(&cdr(&result).unwrap()).unwrap(), &held));
            }

            // With little stack left the public call falls through to
            // Bel, warming map's real conditional on the shared source.
            let alternate = peer.runtime_form(read(
                "(rbel-closure clauses (cdr (lit . (lit . other))))")).unwrap();
            let row = Value::pair(symbol("bootstrap-expand-if"), alternate);
            let registry = Value::pair(row, peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol("if"), owner.globals["if"].clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("inspect"), owner.globals["map"].clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            assert_eq!(peer.expansion_revision, owner.expansion_revision);
            (result, peer.runtime_call("inspect", vec![Value::Nil]).unwrap())
        };
        let (ordinary, expected) = run(false);
        let (optimized, actual) = run(true);
        if depth >= 508 { assert!(matches!(expected, Value::Nil)); }
        assert!(same_syntax(&ordinary, &optimized), "public depth={depth}");
        assert!(same_syntax(&expected, &actual), "shared map depth={depth}");
    }
}

#[cfg(all(test, rbel_startup_images))]
mod constructor_resolution_tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn inputs(e: &Evaluator, name: &str, text: &str) -> [Value; 6] {
        let globe = e.globals["rbel/printer-globe"].clone();
        let descriptor = super::super::super::value_for(&symbol(name), globe).unwrap();
        let [_, _, target] = fixed_fields(&descriptor).unwrap();
        [target, read(text), Value::Nil, Value::Nil, Value::Nil,
         list([Value::Nil, e.globals["globe"].clone()])]
    }

    #[test]
    fn constructor_resolutions_match_the_ordinary_public_call() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name, operands) in [
            ("letu", "(v x)"), ("letu", "((a b) x)"), ("letu", "(v)"),
            ("case", "(value a first b second default)"), ("case", "(value a first)"),
            ("case", "(value default)"), ("case", "(value)"),
            ("zap", "(append (cdr cell) (quote (tail)))"),
            ("bind", "(lock t body)"), ("atomic", "(body)"), ("atomic", "nil"),
            ("push", "(insertion cell)"), ("pull", "(removal cell comparison)"),
            ("from", "(name body)"), ("to", "(name body)"), ("withfile", "(stream name in body)"),
            ("accum", "(collect body)"), ("poll", "(expr predicate)"),
            ("drain", "(expr)"), ("drain", "(expr predicate)"), ("rfn", "(recur (x) result)"),
        ] {
            let history = |ordinary: bool, warm: bool| {
                let mut e = Evaluator::for_stdin_document().unwrap();
                if ordinary { e.binding_template = None; }
                let args = inputs(&e, name, operands);
                if warm { for _ in 0..2 { e.runtime_call("applyf", args.to_vec()).unwrap(); } }
                let mut events = Vec::new();
                for write in [true, false, false, true] {
                    if write { e.runtime_call("xar", vec![read("(data)"), symbol("written")]).unwrap(); }
                    e.runtime_call("applyf", args.to_vec()).unwrap();
                    let (at, targets) = &e.primitive_resolution;
                    events.push(targets.keys().filter(|_| *at == e.expansion_revision)
                        .cloned().collect::<std::collections::BTreeSet<_>>());
                }
                events
            };
            for warm in [false, true] {
                assert_eq!(history(true, warm), history(false, warm), "{name} {operands} warm={warm}");
            }
        }
    }

    #[test]
    fn constructor_publication_retains_real_results_after_a_peer_registry_edit() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name, operands) in [("push", "(x cell)"), ("atomic", "(body)"), ("case", "(x default)")] {
            let run = |ordinary: bool, warm: bool| {
                let mut e = Evaluator::for_stdin_document().unwrap();
                if ordinary { e.binding_template = None; }
                let mut peer = Evaluator::for_stdin_document().unwrap();
                let args = inputs(&e, name, operands);
                if warm { e.runtime_call("applyf", args.to_vec()).unwrap(); }
                e.runtime_call("xar", vec![read("(data)"), symbol("written")]).unwrap();
                e.runtime_call("applyf", args.to_vec()).unwrap();
                let revision = e.expansion_revision;
                let registry = e.globals["bootstrap-primitives"].clone();
                for (key, alternate) in [("join", Primitive::Id), ("car", Primitive::Cdr),
                                         ("id", Primitive::Join), ("type", Primitive::Car)] {
                    let row = live_association(&symbol(key), registry.clone()).unwrap();
                    peer.runtime_call("xdr", vec![row, Value::Primitive(alternate)]).unwrap();
                }
                assert_eq!(revision, e.expansion_revision);
                ["((lit prim join) (lit . held) nil)", "((lit prim car) (lit . held))",
                 "((lit prim id) (lit . held) nil)", "((lit prim type) (lit . held))"]
                    .map(|form| e.runtime_form(read(form)).unwrap())
            };
            for warm in [false, true] {
                let expected = run(true, warm);
                let actual = run(false, warm);
                for (x, y) in actual.iter().zip(&expected) {
                    assert!(same_syntax(x, y), "{name} warm={warm}");
                }
            }
        }
    }

    #[test]
    fn constructor_rejects_live_substitutions_without_publishing() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let args = inputs(&e, "push", "(new cell)");
        e.runtime_call("xar", vec![read("(before)"), symbol("after")]).unwrap();
        assert!(try_binding_template(&mut e, &args).is_some());
        let revision = e.expansion_revision;
        for name in ["join", "car", "cdr", "id", "type", "bootstrap-expand-if"] {
            let other = symbol("other");
            e.primitive_resolution = (revision, Default::default());
            e.primitive_resolution.1.insert(Rc::from(name), other.clone());
            assert!(publish_constructor_quotes(&mut e, &args).is_none(), "{name}");
            assert_eq!(e.primitive_resolution.1.len(), 1);
            assert!(identical(&e.primitive_resolution.1[name], &other));
        }
        e.primitive_resolution = (revision, Default::default());
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let row = live_association(&symbol("join"), e.globals["bootstrap-primitives"].clone()).unwrap();
        peer.runtime_call("xdr", vec![row, Value::Primitive(Primitive::Id)]).unwrap();
        assert!(try_binding_template(&mut e, &args).is_none());
        assert!(publish_constructor_quotes(&mut e, &args).is_none());
        assert!(e.primitive_resolution.1.is_empty());
        assert!(matches!(e.runtime_form(read("((lit prim join) (lit . held) nil)")).unwrap(), Value::Nil));
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn constructor_optional_rechecks_reattached_predicate_macros() {
    if !has_generated_native_entries() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let read = |source| crate::Reader::new(source).read_one().unwrap();
    for operator in ["and", "or"] {
        for operands in ["((rdc))", "((rdc) no)"] {
            let mut owner = Evaluator::for_stdin_document().unwrap();
            let mut other = Evaluator::for_stdin_document().unwrap();
            let mut probe = Evaluator::for_stdin_document().unwrap();
            let source = owner.globals["rbel/printer-globe"].clone();
            let form = super::super::value_for(&symbol("drain"), source).unwrap();
            let [_, _, target] = fixed_fields(&form).unwrap();
            let call = vec![target, read(operands), Value::Nil, Value::Nil, Value::Nil,
                list([Value::Nil, owner.globals["globe"].clone()])];
            let descriptor = owner.globals[operator].clone();
            let transformer = ordinary_macro_transformer(&descriptor).unwrap();

            let replacement = probe.runtime_form(read(
                "(rbel-closure clauses (cdr (lit . (lit . other))))")).unwrap();
            let row = Value::pair(symbol("bootstrap-expand-if"), replacement);
            let registry = Value::pair(row, probe.globals["bootstrap-primitives"].clone());
            probe.runtime_call("rbel-bind", vec![symbol("if"), owner.globals["if"].clone()]).unwrap();
            probe.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            while owner.expansion_revision < probe.expansion_revision {
                owner.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
            }
            for _ in 0..2 { owner.runtime_call("applyf", call.clone()).unwrap(); }
            assert!(transformer.aot.for_evaluator(&owner).is_some());

            // Sharing changes the attached native plan without changing
            // the source or the original evaluator's expansion revision.
            other.runtime_call("rbel-bind", vec![symbol(operator), descriptor]).unwrap();
            other.activate_bundled_compiler(false);
            assert!(transformer.aot.for_evaluator(&owner).is_none());
            assert!(owner.private_controls_current());
            owner.runtime_call("applyf", call).unwrap();
            assert_eq!(probe.expansion_revision, owner.expansion_revision);

            // The real validator must have entered the interpreted macro's
            // conditional. A missing publication resolves the peer's branch.
            let invoke = |e: &mut Evaluator| e.call(Value::Closure(transformer.clone()),
                vec![symbol("held")], &Scope::default(), 0).unwrap();
            assert!(named(&invoke(&mut probe), "held"), "{operator} {operands}");
            probe.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
            assert!(same_syntax(&invoke(&mut probe), &read("(lit . other)")), "{operator} {operands}");
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn constructor_preserves_public_parameter_checks_seen_by_a_peer() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let read = |text| crate::Reader::new(text).read_one().unwrap();
    for (name, text, tested, optional) in [
        ("atomic", "(x)", false, false), ("letu", "(x y)", true, false),
        ("zap", "(op cell x)", true, false), ("drain", "(x)", true, true),
        ("drain", "(x f)", true, true),
    ] {
        for warm in [false, true] {
            let mut owner = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let snapshot = owner.globals["rbel/printer-globe"].clone();
            let descriptor = super::super::value_for(&symbol(name), snapshot).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let args = vec![target, read(text), Value::Nil, Value::Nil, Value::Nil,
                list([Value::Nil, owner.globals["globe"].clone()])];
            if warm { owner.runtime_call("applyf", args.clone()).unwrap(); }
            for _ in 0..6 {
                owner.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
            }
            owner.runtime_call("applyf", args).unwrap();
            let changed = peer.runtime_form(read("(rbel-closure clauses (cdr (lit . (lit . other))))")).unwrap();
            let registry = peer.runtime_form(read("bootstrap-primitives")).unwrap();
            let row = Value::pair(symbol("bootstrap-expand-if"), changed);
            for (original, local) in [("if","if"), ("all","check-all"), ("some","check-some"),
                                      ("map","check-map"), ("okparms","check-parameters")] {
                let helper = owner.runtime_form(read(original)).unwrap();
                peer.runtime_call("rbel-bind", vec![symbol(local), helper]).unwrap();
            }
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
                Value::pair(row, registry)]).unwrap();
            assert_eq!(peer.expansion_revision, owner.expansion_revision);
            for (key, count, admitted, result) in [("check-all", 2, optional, "t"),
                ("check-some", 2, tested, "nil"), ("check-map", 1, tested, "nil"),
                ("check-parameters", 1, optional, "t")] {
                let answer = peer.runtime_call(key, vec![Value::Nil; count]).unwrap();
                let expected = if admitted { result } else { "(lit . other)" };
                assert!(same_syntax(&answer, &read(expected)), "{name} {text} {key} warm={warm}");
            }
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod template_helper_probes {
    use super::*;

    fn shared_helper_target(disabled: bool) {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let mut owner = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        for _ in 0..3 {
            owner.runtime_call("xar", vec![read("(data)"), symbol("updated")]).unwrap();
        }
        let saved = if disabled { owner.binding_template.take() } else { None };
        for _ in 0..2 {
            crate::assert_value(&owner.evaluate_bel(read("(atomic (quote first))")).unwrap(), "first");
        }
        if disabled { owner.binding_template = saved; }

        // Observe the actual helper's returned syntax. Share its quote
        // descriptor and give one quoted marker a different meaning on
        // an as-yet-unresolved registry lookup in another evaluator.
        let quote = owner.runtime_form(read("quote")).unwrap();
        let helper = owner.runtime_form(read("host-expand-pattern-fn")).unwrap();
        let displaced = peer.runtime_form(read(
            "(rbel-closure (value)
               (rbel-branch (id (cdr value) (cdr (lit . rbel/arguments)))
                   (cdr (lit . alternate)) (cdr value)))")).unwrap();
        let registry = peer.runtime_form(read("bootstrap-primitives")).unwrap();
        let registry = Value::pair(Value::pair(symbol("cdr"), displaced), registry);
        peer.runtime_call("rbel-bind", vec![symbol("quote"), quote]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("inspect-pattern"), helper]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision < owner.expansion_revision {
            peer.runtime_call("xar", vec![read("(data)"), symbol("updated")]).unwrap();
        }
        assert_eq!(peer.expansion_revision, owner.expansion_revision);
        let result = peer.runtime_call("inspect-pattern", vec![read("((x))"), symbol("x")]).unwrap();
        let [_, name, _] = fixed_fields(&result).unwrap();
        crate::assert_value(&name, "rbel/arguments");
    }

    #[test]
    fn shared_helper_ordinary() { shared_helper_target(true); }

    #[test]
    fn shared_helper_compiled() { shared_helper_target(false); }
}

#[cfg(all(test, rbel_startup_images))]
mod source_template_tests {
    use super::*;

    #[test]
    fn compiled_templates_observe_shared_body_edits_with_pending_revisions() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut missed = Vec::new();
        for (name, text) in [
            ("letu", "(v x)"),
            ("case", "(value a (quote first) b (quote second) (quote default))"),
            ("zap", "(append (cdr cell) (quote (tail)))"),
            ("bind", "(lock (quote t) (quote body))"),
            ("atomic", "((quote body))"),
            ("push", "((quote insertion) cell)"),
            ("pull", "((quote removal) cell (quote comparison))"),
            ("from", "((quote name) (quote body))"),
            ("to", "((quote name) (quote body))"),
            ("withfile", "(stream (quote name) (quote in) (quote body))"),
            ("accum", "(collect (quote body))"),
            ("poll", "((quote expr) (quote predicate))"),
            ("drain", "((quote expr))"),
            ("rfn", "(recur (x) (quote return))"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let globe = e.globals["rbel/printer-globe"].clone();
            let descriptor = super::super::super::value_for(&symbol(name), globe).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let body_cell = literal_at(target.clone(), "dddd").unwrap();
            let operands = crate::Reader::new(text).read_one().unwrap();
            let args = [target, operands, Value::Nil, Value::Nil, Value::Nil,
                        list([Value::Nil, e.globals["globe"].clone()])];
            assert!(try_binding_template(&mut e, &args).is_some(), "first {name}");
            let first = e.runtime_call("applyf", args.to_vec()).unwrap();
            let before = e.expansion_revision;
            e.runtime_call("xar", vec![list([symbol("data")]), symbol("updated")]).unwrap();
            assert_eq!(e.expansion_revision, before + 1);
            assert!(try_binding_template(&mut e, &args).is_some(), "ordinary write {name}");
            assert_eq!(e.expansion_revision, before + 1);
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let quoted = list([symbol("edited"), symbol(name)]);
            assert!(!identical(&first, &quoted));
            peer.runtime_call("xar", vec![body_cell, list([symbol("quote"), quoted.clone()])]).unwrap();
            assert_eq!(e.expansion_revision, before + 1);
            let actual = e.runtime_call("applyf", args.to_vec()).unwrap();
            let saved = e.binding_template.take();
            let normal = e.runtime_call("applyf", args.to_vec()).unwrap();
            e.binding_template = saved;
            assert!(identical(&normal, &quoted), "ordinary {name}");
            if !identical(&actual, &normal) { missed.push(name); }
            e.activate_bundled_compiler(false);
            assert!(try_binding_template(&mut e, &args).is_none(), "reattached {name}");
            assert!(identical(&e.runtime_call("applyf", args.to_vec()).unwrap(), &quoted),
                    "reattached result {name}");
        }
        assert!(missed.is_empty(), "stale expansion for {missed:?}");
    }

    #[test]
    fn compiled_source_templates_preserve_original_expansion_identities() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["rbel/printer-globe"].clone();
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let cases = [
            ("bind", "(lock (quote t) (quote body))"),
            ("atomic", "((quote body))"),
            ("push", "((quote insertion) cell)"),
            ("pull", "((quote removal) cell (quote comparison))"),
            ("from", "((quote name) (quote body))"),
            ("to", "((quote name) (quote body))"),
            ("withfile", "(stream (quote name) (quote in) (quote body))"),
            ("accum", "(collect (quote body))"),
            ("poll", "((quote expr) (quote predicate))"),
            ("drain", "((quote expr))"),
            ("drain", "((quote expr) (quote predicate))"),
            ("rfn", "(recur (x) (quote return))"),
        ];
        for (name, text) in cases {
            let descriptor = super::super::super::value_for(&symbol(name), globe.clone()).unwrap();
            let [_, _, target] = fixed_fields(&descriptor).unwrap();
            let operands = crate::Reader::new(text).read_one().unwrap();
            let anchors = list([target.clone(), operands.clone()]);
            let args = [target, operands, Value::Nil, Value::Nil, Value::Nil, machine.clone()];
            let Some(Step::Call(mev, state)) = try_binding_template(&mut e, &args) else {
                panic!("{name} did not compile for {text}");
            };
            assert!(identical(&mev, &e.globals["mev"]));
            let actual = pair_field(&state[1], true).unwrap();
            let saved = e.binding_template.take();
            let ordinary = e.runtime_call("applyf", args.to_vec()).unwrap();
            e.binding_template = saved;
            assert!(same_syntax(&actual, &ordinary), "wrong expansion for {name} and {text}");
            assert!(full_quasiquote_probe_tests::matching_pairs(&actual, &ordinary, &anchors),
                    "wrong pair identity for {name} and {text}");
        }
    }

    #[test]
    fn compiled_templates_observe_foreign_private_controls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let globe = e.globals["rbel/printer-globe"].clone();
        let descriptor = super::super::super::value_for(&symbol("atomic"), globe).unwrap();
        let [_, _, target] = fixed_fields(&descriptor).unwrap();
        let args = [target, read("((quote body))"), Value::Nil, Value::Nil, Value::Nil,
                    list([Value::Nil, e.globals["globe"].clone()])];
        let old = e.runtime_call("applyf", args.to_vec()).unwrap();
        crate::assert_value(&old, "(bind lock t (quote body))");

        // A peer can replace the expansion without editing any shared pair.
        let registry = e.globals["bootstrap-primitives"].clone();
        let bquote = live_association(&symbol("bquote"), registry).unwrap();
        let Value::Closure(transformer) = cdr(&bquote).unwrap() else { unreachable!() };
        let site = literal_at(transformer.body.clone(), "ddda").unwrap();
        let nil = peer.runtime_form(read("(rbel-closure ignored nil)")).unwrap();
        let changed = Value::pair(Value::pair(symbol("bootstrap-expand-if"), nil),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), e.globals["if"].clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), changed]).unwrap();
        while peer.expansion_revision <= e.expansion_revision {
            peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        while e.expansion_revision < peer.expansion_revision {
            e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        assert!(e.library_definitions_current() && e.private_controls_current());
        assert!(matches!(peer.runtime_form(site).unwrap(), Value::Nil));
        assert!(e.library_definitions_current() && !e.private_controls_current());
        drop(peer);
        for reattach in [false, true] {
            if reattach { e.activate_bundled_compiler(false); }
            let actual = e.runtime_call("applyf", args.to_vec()).unwrap();
            let saved = e.binding_template.take();
            let ordinary = e.runtime_call("applyf", args.to_vec()).unwrap();
            e.binding_template = saved;
            assert!(matches!(ordinary, Value::Nil), "ordinary reattach={reattach}");
            assert!(identical(&actual, &ordinary), "compiled reattach={reattach}");
        }
    }
}

const CANONICAL_MACROS: &[&str] = &[
    "rbel/canonical-let", "rbel/canonical-with", "rbel/canonical-withs",
    "rbel/canonical-and", "rbel/canonical-or", "rbel/canonical-do",
];

fn bounded_macro_spine(value: &Value) -> bool {
    let mut tail = value.clone();
    for _ in 0..128 {
        match tail {
            Value::Nil => return true,
            Value::Pair(pair) => tail = pair.borrow().1.clone(),
            _ => return false,
        }
    }
    matches!(tail, Value::Nil)
}

fn try_canonical_macro_dispatch(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() {
        return Ok(None);
    }
    let [mac, operands, lexical, stack, results, machine] = args else { return Ok(None) };
    let fallback = |e: &Evaluator| dispatch_step(e, "rbel/reference-canonical-applym", args.to_vec());
    if !CANONICAL_MACROS.iter().any(|name| e.globals.get(*name).is_some_and(|target| identical(target, mac))) {
        return Ok(Some(fallback(e)));
    }
    let Some([pending, globe]) = fixed_fields(machine) else { return Ok(None) };
    if !matches!(pending, Value::Nil) {
        return Ok(Some(fallback(e)));
    }
    let checked = e.fast_library(&[symbol("canonical-expansion"), stack.clone(), globe])?;
    if matches!(checked, Value::Nil) {
        return Ok(Some(fallback(e)));
    }
    if !bounded_macro_spine(operands) {
        return Ok(None);
    }
    if e.globals.get("rbel/canonical-with").is_some_and(|target| identical(target, mac)) {
        let Ok(bindings) = pair_field(operands, true) else { return Ok(None) };
        if !bounded_macro_spine(&bindings) {
            return Ok(None);
        }
    }
    let Ok(expansion) = rbel_expand_canonical_macro(e, &[mac.clone(), operands.clone()]) else {
        return Ok(None);
    };
    if matches!(expansion, Value::Nil) {
        return Ok(Some(fallback(e)));
    }
    let expression = pair_field(&expansion, true)?;
    let next = Value::pair(list([expression, lexical.clone()]), stack.clone());
    Ok(Some(dispatch_step(e, "mev", vec![next, results.clone(), machine.clone()])))
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn constructor_validation_leaves_peer_operands_live_and_rejects_broken_spines() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    fn includes(form: Value, target: &Value) -> bool {
        let mut pending = vec![form];
        let mut seen = std::collections::HashSet::new();
        while let Some(value) = pending.pop() {
            if identical(&value, target) { return true; }
            let Value::Pair(pair) = value else { continue };
            if !seen.insert(Rc::as_ptr(&pair)) { continue; }
            let (a, b) = pair.borrow().clone();
            pending.extend([a, b]);
        }
        false
    }
    let read = |text| crate::Reader::new(text).read_one().unwrap();
    let mut e = Evaluator::for_stdin_document().unwrap();
    let mut peer = Evaluator::for_stdin_document().unwrap();
    let globe = e.globals["rbel/printer-globe"].clone();
    let machine = list([Value::Nil, e.globals["globe"].clone()]);
    let application = |name, operands| {
        let descriptor = super::super::value_for(&symbol(name), globe.clone()).unwrap();
        let [_, _, target] = fixed_fields(&descriptor).unwrap();
        vec![target, operands, Value::Nil, Value::Nil, Value::Nil, machine.clone()]
    };
    let payload = read("(first)");
    peer.runtime_call("xdr", vec![payload.clone(), payload.clone()]).unwrap();
    let revision = e.expansion_revision;
    for (name, inputs) in [
        ("drain", list([payload.clone()])),
        ("drain", list([symbol("x"), payload.clone()])),
        ("push", list([payload.clone(), symbol("place")])),
        ("zap", list([symbol("fn"), symbol("place"), payload.clone()])),
        ("letu", list([read("(a b)"), payload.clone()])),
    ] {
        let args = application(name, inputs);
        let Some(Step::Call(_, call)) = try_binding_template(&mut e, &args) else { panic!("{name}"); };
        assert!(publish_constructor_quotes(&mut e, &args).is_some(), "{name}");
        assert!(includes(call[1].clone(), &payload));
        assert_eq!(e.expansion_revision, revision);
    }
    // Traversal of the operand spine itself must decline before any
    // projected invocation. Keep a cycle in a nested binder list, too.
    for (name, inputs) in [
        ("drain", read("(x . broken)")),
        ("drain", payload.clone()),
        ("letu", payload.clone()),
        ("letu", list([payload.clone(), symbol("body")])),
    ] {
        let args = application(name, inputs);
        assert!(try_binding_template(&mut e, &args).is_none(), "{name}");
    }
    peer.runtime_call("xdr", vec![payload.clone(), Value::Nil]).unwrap();
    peer.runtime_call("xar", vec![payload.clone(), symbol("next")]).unwrap();
    let args = application("letu", list([payload, symbol("body")]));
    let Some(Step::Call(_, call)) = try_binding_template(&mut e, &args) else { panic!() };
    assert!(publish_constructor_quotes(&mut e, &args).is_some());
    assert!(includes(call[1].clone(), &symbol("next")));
}

#[cfg(all(test, rbel_startup_images))]
mod canonical_macro_dispatch_tests {
    use super::*;

    #[test]
    fn compiled_canonical_dispatch_uses_the_authored_construction_and_live_guard() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(dispatcher) = &e.globals["applym"] else { unreachable!() };
        let plan = dispatcher.aot.get().expect("canonical macro dispatcher plan");
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let results = list([symbol("previous")]);
        let lexical = list([Value::pair(symbol("x"), symbol("local"))]);
        let cases = [
            ("rbel/canonical-let", "(x (quote init) (quote body))"),
            ("rbel/canonical-with", "((x (quote init) y (quote next)) (quote body))"),
            ("rbel/canonical-withs", "((x (quote init) y (quote next)) (quote body))"),
            ("rbel/canonical-or", "((quote a) (quote b) (quote c))"),
            ("rbel/canonical-and", "((quote a) (quote b) (quote c))"),
            ("rbel/canonical-do", "((quote a) (quote b) (quote c))"),
        ];
        for (name, text) in cases {
            let target = e.globals[name].clone();
            let operands = crate::Reader::new(text).read_one().unwrap();
            let anchors = list([target.clone(), operands.clone()]);
            let args = [target.clone(), operands.clone(), lexical.clone(), Value::Nil,
                        results.clone(), machine.clone()];
            let Some(Step::Call(mev, state)) = (plan.code)(&mut e, &args).unwrap() else {
                panic!("canonical {name} declined");
            };
            assert!(identical(&mev, &e.globals["mev"]));
            let [actual, local] = fixed_fields::<2>(&pair_field(&state[0], true).unwrap()).unwrap();
            assert!(identical(&local, &lexical));
            assert!(identical(&state[1], &results));
            assert!(identical(&state[2], &machine));
            let ordinary = e.runtime_call("rbel/expand-canonical-macro", vec![target, operands]).unwrap();
            let expected = pair_field(&ordinary, true).unwrap();
            assert!(same_syntax(&actual, &expected), "{name}");
            assert!(full_quasiquote_probe_tests::matching_pairs(&actual, &expected, &anchors), "{name}");
        }

        let dynamic = list([list([list([e.globals["smark"].clone(), symbol("bind"),
                                        Value::pair(symbol("append"), symbol("replacement"))]),
                                  Value::Nil])]);
        let target = e.globals["rbel/canonical-let"].clone();
        let operands = list([symbol("x"), Value::Nil, symbol("x")]);
        let args = [target, operands, lexical, dynamic, results, machine];
        let Some(Step::Call(target, state)) = (plan.code)(&mut e, &args).unwrap() else {
            panic!("dynamic checks should tail-call the original macro route");
        };
        assert!(identical(&target, &e.globals["rbel/reference-canonical-applym"]));
        assert!(state.iter().zip(args.iter()).all(|(lhs, rhs)| identical(lhs, rhs)));
    }
}

fn bind_plain_parameters(
    pattern: &Value, arguments: &Value, mut lexical: Value, marker: &Value,
) -> Option<Value> {
    let mut pending = vec![(pattern.clone(), arguments.clone())];
    let mut budget = 256usize;
    while let Some((pattern, value)) = pending.pop() {
        budget = budget.checked_sub(1)?;
        match &pattern {
            Value::Nil => {
                if !matches!(value, Value::Nil) {
                    return None;
                }
            }
            Value::Symbol(name) => {
                if matches!(name.as_ref(), "t" | "o" | "apply") {
                    return None;
                }
                lexical = Value::pair(Value::pair(pattern, value), lexical);
            }
            Value::Pair(pair) => {
                let fields = pair.borrow();
                if identical(&fields.0, marker) {
                    drop(fields);
                    lexical = Value::pair(Value::pair(pattern, value), lexical);
                    continue;
                }
                if matches!(&fields.0, Value::Character(_) | Value::Surrogate(_))
                    || ["t", "o", "lit"].iter().any(|tag| named(&fields.0, tag))
                {
                    return None;
                }
                let Value::Pair(arguments) = value else { return None };
                let values = arguments.borrow();
                // The ordinary pass procedure binds the car first and extends
                // the resulting environment while processing the cdr.
                pending.push((fields.1.clone(), values.1.clone()));
                pending.push((fields.0.clone(), values.0.clone()));
            }
            _ => return None,
        }
    }
    Some(lexical)
}

#[cfg(test)]
thread_local! { static OPTIONAL_BIND_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

fn bind_simple_optional(pattern: &Value, arguments: &Value, mut lexical: Value) -> Option<Value> {
    let (names, required) = simple_optional_names(pattern)?;
    let mut values = arguments.clone();
    for (index, name) in names.iter().enumerate() {
        let value = match values {
            Value::Pair(ref pair) => {
                let (head, tail) = pair.borrow().clone();
                values = tail;
                head
            }
            Value::Nil if index >= required => Value::Nil,
            _ => return None,
        };
        lexical = Value::pair(Value::pair(name.clone(), value), lexical);
    }
    if !matches!(values, Value::Nil) { return None; }
    #[cfg(test)] OPTIONAL_BIND_HITS.with(|hits| hits.set(hits.get() + 1));
    Some(lexical)
}

fn try_compiled_pass(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [pattern, arguments, lexical, stack, results, machine] = args else { return Ok(None) };
    let Some([Value::Nil, _]) = fixed_fields(machine) else { return Ok(None) };
    if let Value::Pair(cell) = pattern {
        let fields = cell.borrow();
        // A variable marker can itself be a mutable pair resembling (t x f).
        // Both handoff shapes exclude literal patterns by construction.
        if identical(&fields.0, &e.globals["vmark"]) { return Ok(None); }
        if named(&fields.0, "t") && simple_typed_parameter(pattern) {
            let mut call = args.to_vec();
            call[0] = fields.1.clone();
            return Ok(Some(dispatch_step(e, "typecheck", call)));
        }
        if matches!(&fields.0, Value::Pair(_)) && leading_typed_parameters(pattern) {
            return Ok(Some(dispatch_step(e, "destructure", args.to_vec())));
        }
    }
    // Re-read the live suffix when a predicate or default has finished.
    let Some(bound) = bind_plain_parameters(pattern, arguments, lexical.clone(), &e.globals["vmark"])
        else { return Ok(None) };
    Ok(Some(dispatch_step(e, "mev", vec![
        stack.clone(), Value::pair(bound, results.clone()), machine.clone(),
    ])))
}

// With an empty run queue the first applyclo and destructure futures
// run immediately. Keep both remaining futures as real Bel closures:
// a predicate can capture the stack, edit the argument spine or yield.
fn leading_type_entry(e: &Evaluator, args: &[Value], globe: &Value) -> Option<Step> {
    let [pattern, arguments @ Value::Pair(values), env, body, stack, results, machine] = args else {
        return None;
    };
    let Value::Pair(params) = pattern else { return None };
    let (head, tail) = params.borrow().clone();
    if identical(&head, &e.globals["vmark"]) || !leading_typed_parameters(pattern) {
        return None;
    }
    // The validated parameter tail is bounded and proper. Leave mismatched
    // calls to Bel so the predicate still runs before any suffix error.
    let mut remaining = tail.clone();
    let mut supplied = values.borrow().1.clone();
    while let Value::Pair(param) = remaining {
        let Value::Pair(arg) = supplied else { return None };
        remaining = param.borrow().1.clone();
        supplied = arg.borrow().1.clone();
    }
    if !matches!(supplied, Value::Nil) { return None; }
    let resume = |slot: usize, bindings: &[(&str, &Value)]| {
        let params = e.compiled_literals.get(slot)?;
        let code = e.compiled_literals.get(slot + 1)?;
        if !matches!((params, code), (Value::Pair(_), Value::Pair(_))) { return None; }
        let mut scope = Scope::default();
        for &(name, value) in bindings {
            scope.insert(Rc::from(name), value.clone());
        }
        Some(compiled_future_frame(e, params, code, scope))
    };
    let enter_body = resume(CLOSURE_BODY_FUTURE, &[
        ("parms", pattern), ("args", arguments), ("env", env), ("body", body),
        ("s", stack), ("r", results), ("m", machine),
    ])?;
    let pending = Value::pair(enter_body, stack.clone());
    let next_machine = list([Value::Nil, globe.clone()]);
    let bind_tail = resume(BIND_TAIL_FUTURE, &[
        ("pattern", pattern), ("arg", arguments), ("env", env), ("p", &head),
        ("ps", &tail), ("s", &pending), ("r", results), ("m", &next_machine),
    ])?;
    Some(dispatch_step(e, "typecheck", vec![
        cdr(&head).ok()?, values.borrow().0.clone(), env.clone(),
        Value::pair(bind_tail, pending), results.clone(), list([Value::Nil, globe.clone()]),
    ]))
}

fn try_plain_closure_binding(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() {
        return Ok(None);
    }
    let [pattern, arguments, lexical, body, stack, results, machine] = args else { return Ok(None) };
    let Some([Value::Nil, globe]) = fixed_fields(machine) else { return Ok(None) };
    let Some(bound) = bind_plain_parameters(pattern, arguments, lexical.clone(), &e.globals["vmark"])
        .or_else(|| bind_simple_optional(pattern, arguments, lexical.clone()))
    else { return Ok(leading_type_entry(e, args, &globe)) };
    let machine = list([Value::Nil, globe]);
    if let Some(action) = source_body_entry(e, body, &bound, stack, results, &machine) {
        return Ok(Some(action));
    }
    let ready = Value::pair(list([body.clone(), bound]), stack.clone());
    Ok(Some(dispatch_step(e, "mev", vec![ready, results.clone(), machine])))
}

#[cfg(all(test, rbel_startup_images))]
mod compiled_plain_closure_binding_tests {
    use super::*;

    #[test]
    fn typed_pass_hands_off_the_live_pattern_and_keeps_all_other_arguments() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let parse = |text| crate::Reader::new(text).read_one().unwrap();
        let Value::Closure(entry) = &e.globals["pass"] else { unreachable!() };
        let plan = entry.aot.get().expect("compiled pass plan");
        let params = parse("((t x symbol) y)");
        let typed = car(&params).unwrap();
        let globe = e.globals["globe"].clone();
        let mut args = [params.clone(), parse("(first second)"), parse("((outer . binding))"),
                        parse("((frame nil))"), parse("(result)"), list([Value::Nil, globe.clone()])];
        for (pattern, target, live) in [
            (params.clone(), "destructure", params.clone()),
            (typed.clone(), "typecheck", cdr(&typed).unwrap()),
        ] {
            args[0] = pattern;
            let Some(Step::Call(procedure, call)) = (plan.code)(&mut e, &args).unwrap()
                else { panic!("expected {target}") };
            assert!(identical(&procedure, &e.globals[target]));
            assert_eq!(call.len(), args.len());
            assert!(identical(&call[0], &live));
            assert!(call[1..].iter().zip(&args[1..]).all(|(a, b)| identical(a, b)));
            let mut queued = args.clone();
            queued[5] = list([list([symbol("pending")]), globe.clone()]);
            assert!((plan.code)(&mut e, &queued).unwrap().is_none());
        }
        for text in [
            "(t x)", "(t t symbol)", "(t x nil)", "(t x lit)", "(t x symbol extra)",
            "(t x . symbol)", "(t (x) symbol)", "(t x (fn (_) t))", "(lit t x symbol)",
            "((t x nil) y)", "((t x symbol) lit)", "((t x symbol) . r)",
        ] {
            args[0] = parse(text);
            assert!((plan.code)(&mut e, &args).unwrap().is_none(), "{text}");
        }
        let Value::Pair(predicate) = cdr(&cdr(&typed).unwrap()).unwrap() else { unreachable!() };
        predicate.borrow_mut().0 = Value::Nil;
        for pattern in [params.clone(), typed.clone()] {
            args[0] = pattern;
            assert!((plan.code)(&mut e, &args).unwrap().is_none());
        }
        predicate.borrow_mut().0 = symbol("symbol");
        let marker = e.globals["vmark"].clone();
        let Value::Pair(pair) = &marker else { unreachable!() };
        let original = pair.replace((symbol("t"), cdr(&typed).unwrap()));
        args[0] = list([marker.clone(), symbol("y")]);
        assert!(leading_typed_parameters(&args[0]));
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
        pair.replace(original);
        args[0] = typed;
        e.runtime_form(parse("(rbel-bind 'typecheck (rbel-closure (pat arg env s r m) nil))")).unwrap();
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
    }

    #[test]
    fn plain_pass_keeps_the_continuation_and_declines_unsafe_inputs() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let parse = |text| crate::Reader::new(text).read_one().unwrap();
        let Value::Closure(entry) = &e.globals["pass"] else { unreachable!() };
        let plan = entry.aot.get().expect("plain pass plan");
        let rest = parse("(shared)");
        let arguments = Value::pair(parse("(one . two)"), rest.clone());
        let lexical = parse("((prior . binding))");
        let globe = e.globals["globe"].clone();
        let args = [parse("((a . b) . rest)"), arguments, lexical.clone(), parse("((frame nil))"),
                    parse("(result)"), list([Value::Nil, globe.clone()])];
        let Some(Step::Call(mev, state)) = (plan.code)(&mut e, &args).unwrap() else {
            panic!("plain suffix must call mev");
        };
        assert!(identical(&mev, &e.globals["mev"]));
        assert!(identical(&state[0], &args[3]));
        assert!(identical(&cdr(&state[1]).unwrap(), &args[4]));
        assert!(identical(&state[2], &args[5]));
        let bound = car(&state[1]).unwrap();
        crate::assert_value(&bound, "((rest shared) (b . two) (a . one) (prior . binding))");
        assert!(identical(&cdr(&car(&bound).unwrap()).unwrap(), &rest));
        assert!(identical(&cdr(&cdr(&cdr(&bound).unwrap()).unwrap()).unwrap(), &lexical));
        for pattern in ["((o x) y)", "((t x pair) (o y))", "(lit x)", "(x)", "(x y z)"] {
            let mut declined = args.clone();
            declined[0] = parse(pattern);
            assert!((plan.code)(&mut e, &declined).unwrap().is_none(), "{pattern}");
        }
        for machine in [list([symbol("queued"), globe.clone()]), list([Value::Nil, globe, Value::Nil])] {
            let mut declined = args.clone();
            declined[5] = machine;
            assert!((plan.code)(&mut e, &declined).unwrap().is_none());
        }
        e.globals.insert("destructure".into(), Value::Nil);
        e.activate_bundled_compiler(false);
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
    }

    #[test]
    fn plain_pass_observes_predicates_arguments_and_pending_threads() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (text, expected) in [
            ("(let cap 'outer ((fn ((t x symbol) (y . z)) (list cap x y z)) 'a '(b . c)))", "(outer a b c)"),
            ("(let tail (list 'rest) (id tail (apply (fn ((t x symbol) y . r) r) 'a 'b tail)))", "t"),
            ("(dyn y 'live ((fn ((t x symbol) y) y) 'first 'second))", "live"),
            ("(let args (list 'first 'before)
                 (let p (fn (x) (do (xar (cdr args) 'after) t))
                   (apply (fn ((t x p) y) y) args)))", "after"),
            ("(eif e ((fn ((t x symbol) y z) x) 'a 'b) e nil)", "underargs"),
            ("(eif e ((fn ((t x symbol) y) x) 'a 'b 'c) e nil)", "overargs"),
            ("(eif e ((fn ((t x symbol) (y z)) x) 'a 'b) e nil)", "atom-arg"),
        ] {
            let result = e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
            crate::assert_value(&result, expected);
        }
        let form = crate::Reader::new(
            "(let args (list 'first 'before)
               (let worker (fu (s r m)
                    (let changed (xar (cdr args) 'after) (mev s r m)))
                 (let other (list (list (list worker) nil))
                   (pass '(x y) args nil nil nil (list other globe)))))"
        ).read_one().unwrap();
        crate::assert_value(&e.runtime_form(form).unwrap(), "((y . after) (x . first))");
    }

    #[test]
    fn simple_optional_binder_preserves_values_and_declines_complex_patterns() {
        let parse = |text| crate::Reader::new(text).read_one().unwrap();
        let pattern = parse("(first (o last))");
        let outer = list([Value::pair(symbol("outer"), symbol("value"))]);
        let shared = list([symbol("shared")]);
        let supplied = list([symbol("one"), shared.clone()]);
        let bound = bind_simple_optional(&pattern, &supplied, outer.clone()).unwrap();
        let binding = car(&bound).unwrap();
        assert!(identical(&car(&binding).unwrap(), &symbol("last")));
        assert!(identical(&cdr(&binding).unwrap(), &shared));
        assert!(identical(&cdr(&cdr(&bound).unwrap()).unwrap(), &outer));
        let omitted = bind_simple_optional(&pattern, &list([symbol("one")]), outer).unwrap();
        assert!(matches!(cdr(&car(&omitted).unwrap()).unwrap(), Value::Nil));
        assert!(bind_simple_optional(&pattern, &Value::Nil, Value::Nil).is_none());
        assert!(bind_simple_optional(&pattern, &parse("(one two three)"), Value::Nil).is_none());
        assert!(bind_simple_optional(&pattern, &parse("(one . two)"), Value::Nil).is_none());
        for text in ["(lit (o x))", "(a lit (o x))"] {
            assert!(simple_optional_names(&parse(text)).is_none(), "{}", text);
        }
        let optional_lit = parse("((o lit))");
        assert!(bind_simple_optional(&optional_lit, &list([symbol("value")]), Value::Nil).is_some());
        for text in ["(first (o last (side-effect)))", "(first (t last pair))", "(first (o (x)))", "(first (o last) extra)", "(first . (o last))"] {
            assert!(simple_optional_names(&parse(text)).is_none(), "{}", text);
        }
        let mutable = parse("(first (o last))");
        assert!(simple_optional_names(&mutable).is_some());
        let optional = car(&cdr(&mutable).unwrap()).unwrap();
        let Value::Pair(optional_tail) = cdr(&optional).unwrap() else { unreachable!() };
        optional_tail.borrow_mut().1 = list([symbol("late-default")]);
        assert!(simple_optional_names(&mutable).is_none());

        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        for machine in [list([symbol("pending"), globe.clone()]), list([Value::Nil, globe, Value::Nil])] {
            let args = [pattern.clone(), list([symbol("one")]), Value::Nil, symbol("body"),
                        Value::Nil, Value::Nil, machine];
            assert!(try_plain_closure_binding(&mut e, &args).unwrap().is_none());
        }
        let eval = |e: &mut Evaluator, text| e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
        crate::assert_value(&eval(&mut e, "((fn (x (o y)) (list x y)) 'one)"), "(one nil)");
        crate::assert_value(&eval(&mut e, "((fn (x (o y)) (list x y)) 'one 'two)"), "(one two)");
        for text in ["((fn (lit (o x)) 'ran) 'value)", "((fn (a lit (o x)) 'ran) 'a 'value)"] {
            assert!(e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).is_err(), "{}", text);
        }
        crate::assert_value(&eval(&mut e, "((fn ((o lit)) lit) 'value)"), "value");
        crate::assert_value(&eval(&mut e, "(let calls nil (list (split (fn (x) (do (set calls (cons x calls)) (id x 'b))) '(a b c)) calls))"), "(((a) (b c)) (b a))");
        OPTIONAL_BIND_HITS.with(|hits| hits.set(0));
        crate::assert_value(&eval(&mut e, "(split (is \\.) \"999\")"), "(\"999\" nil)");
        if e.trusted_bundled_dependencies_current() {
            assert!(OPTIONAL_BIND_HITS.with(|hits| hits.get()) > 0, "split uses the optional binder");
        }
        crate::assert_value(&eval(&mut e, "(rbel/integer/to-text (rbel/integer/from-text \"999\"))"), "\"999\"");
    }

    #[test]
    fn trailing_optionals_preserve_order_identity_and_fallback() {
        let parse = |text| crate::Reader::new(text).read_one().unwrap();
        let params = parse("(x (o y) (o z))");
        let outer = parse("((y . outer))");
        let shared = list([symbol("shared")]);
        let args = list([symbol("first"), shared.clone()]);
        let bound = bind_simple_optional(&params, &args, outer.clone()).unwrap();
        crate::assert_value(&bound, "((z) (y shared) (x . first) (y . outer))");
        assert!(identical(&cdr(&car(&cdr(&bound).unwrap()).unwrap()).unwrap(), &shared));
        assert!(identical(&cdr(&cdr(&cdr(&bound).unwrap()).unwrap()).unwrap(), &outer));
        let empty = bind_simple_optional(&parse("((o x) (o y))"), &Value::Nil, Value::Nil).unwrap();
        crate::assert_value(&empty, "((y) (x))");
        for args in ["nil", "(a b c d)", "(a . b)", "(a b c . d)"] {
            assert!(bind_simple_optional(&params, &parse(args), Value::Nil).is_none(), "{args}");
        }
        for params in [
            "(x (o y) (o z nil))", "(x (o y) (t z pair))", "(x (o y) (o (z)))",
            "(x (o y) (o t))", "(x (o y) (o apply))", "(x (o y) (o))",
            "(x (o y) z (o w))", "(x (o y) (o z) . rest)", "(x (o y) (o z . expr))",
        ] {
            assert!(simple_optional_names(&parse(params)).is_none(), "{params}");
        }
        let Value::Pair(last) = cdr(&cdr(&params).unwrap()).unwrap() else { unreachable!() };
        last.borrow_mut().1 = params.clone();
        assert!(simple_optional_names(&params).is_none());
        last.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn trailing_optionals_observe_live_defaults_and_argument_count() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let eval = |e: &mut Evaluator, text| e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
        if e.trusted_bundled_dependencies_current() {
            let parse = |text| crate::Reader::new(text).read_one().unwrap();
            let call = [
                parse("(lit clo nil (x (o y) (o z)) z)"), parse("(one two)"),
                Value::Nil, Value::Nil, Value::Nil, list([Value::Nil, e.globals["globe"].clone()]),
            ];
            let Some(Step::Call(target, args)) = try_dispatch_applylit(&mut e, &call).unwrap()
                else { panic!("expected a literal handoff") };
            assert!(identical(&target, &e.globals["applyclo"]));
            OPTIONAL_BIND_HITS.with(|hits| hits.set(0));
            assert!(try_plain_closure_binding(&mut e, &args).unwrap().is_some());
            assert_eq!(OPTIONAL_BIND_HITS.with(|hits| hits.get()), 1);
        }
        for (form, expected) in [
            ("((fn (x (o y) (o z)) (list x y z)) 'one)", "(one nil nil)"),
            ("((fn (x (o y) (o z)) (list x y z)) 'one 'two)", "(one two nil)"),
            ("((fn (x (o y) (o z)) (list x y z)) 'one nil 'three)", "(one nil three)"),
            ("((fn (x (o x) (o x)) x) 'one 'two 'three)", "three"),
            ("((fn (x (o x) (o x)) x) 'one 'two)", "nil"),
            ("(eif e ((fn (x (o y) (o z)) x)) e nil)", "underargs"),
            ("(eif e ((fn (x (o y) (o z)) x) 'a 'b 'c 'd) e nil)", "overargs"),
            ("(let shared (list 'v) (id shared ((fn ((o x) (o y)) y) nil shared)))", "t"),
            ("(dyn z 'live ((fn (x (o y) (o z)) z) 'a))", "live"),
            ("(let tail (list 'rest) (id tail (apply (fn ((o x) (o y) . r) r) 'a 'b tail)))", "t"),
            ("(let events (list nil) (let f (fn ((o a) (o b (xar events 'ran))) b)
                 (list (f nil nil) (car events) (do (f) (car events)))))", "(nil nil ran)"),
            ("(let final (list 'o 'z)
                 (let f (list 'lit 'clo nil (list 'x (list 'o 'y) final) 'z)
                   (list (f 'a) (do (xdr (cdr final) (list (list 'quote 'changed))) (f 'a))
                         (f 'a 'b 'supplied))))", "(nil changed supplied)"),
        ] {
            crate::assert_value(&eval(&mut e, form), expected);
        }
    }

    #[test]
    fn trailing_optionals_leave_pending_threads_in_control() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let form = crate::Reader::new(
            "(let args (list 'first 'second 'before)
               (let worker (fu (s r m)
                    (let changed (xar (cddr args) 'after) (mev s r m)))
                 (let other (list (list (list worker) nil))
                   (applylit '(lit clo nil (x (o y) (o z)) z) args nil nil nil (list other globe)))))"
        ).read_one().unwrap();
        crate::assert_value(&e.runtime_form(form).unwrap(), "after");
    }

    #[test]
    fn compiled_plain_closure_binding_keeps_rest_identity_and_live_body() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(entry) = &e.globals["applyclo"] else { unreachable!() };
        let plan = entry.aot.get().expect("ordinary argument binding plan");
        let pattern = crate::Reader::new("((p . q) . rest)").read_one().unwrap();
        let rest = list([symbol("third"), symbol("fourth")]);
        let inner = Value::pair(symbol("first"), symbol("second"));
        let argument_list = Value::pair(inner, rest.clone());
        let lexical = list([Value::pair(symbol("prior"), symbol("binding"))]);
        let body = crate::Reader::new("(quote body)").read_one().unwrap();
        let stack = list([list([symbol("prior-expression"), lexical.clone()])]);
        let results = list([symbol("retained")]);
        let globe = e.globals["globe"].clone();
        let machine = list([Value::Nil, globe.clone()]);
        let args = [pattern, argument_list, lexical.clone(), body.clone(), stack.clone(),
                    results.clone(), machine.clone()];
        let Some(Step::Call(mev, state)) = (plan.code)(&mut e, &args).unwrap() else {
            panic!("simple destructuring and rest must compile");
        };
        assert!(identical(&mev, &e.globals["mev"]));
        let [expr, bindings] = fixed_fields::<2>(&pair_field(&state[0], true).unwrap()).unwrap();
        assert!(identical(&expr, &body));
        assert!(identical(&pair_field(&state[0], false).unwrap(), &stack));
        assert!(identical(&state[1], &results));
        let [Value::Nil, live_globe] = fixed_fields(&state[2]).unwrap() else { unreachable!() };
        assert!(identical(&live_globe, &globe));
        assert!(!identical(&state[2], &machine));
        let rest_cell = pair_field(&bindings, true).unwrap();
        assert!(identical(&pair_field(&rest_cell, false).unwrap(), &rest));
        let q_cell = live_association(&symbol("q"), bindings.clone()).unwrap();
        assert!(named(&pair_field(&q_cell, false).unwrap(), "second"));
        let p_cell = live_association(&symbol("p"), bindings.clone()).unwrap();
        assert!(named(&pair_field(&p_cell, false).unwrap(), "first"));
        let prior = pair_field(&pair_field(&pair_field(&bindings, false).unwrap(), false).unwrap(), false).unwrap();
        assert!(identical(&prior, &lexical));
        for source in ["((o x (quote default)))", "((t x pair))", "(x y z w)", "((lit x))"] {
            let mut declined = args.clone();
            declined[0] = crate::Reader::new(source).read_one().unwrap();
            assert!((plan.code)(&mut e, &declined).unwrap().is_none(), "{source}");
        }
        let mut scheduled = args;
        scheduled[6] = list([list([symbol("another-thread")]), globe]);
        assert!((plan.code)(&mut e, &scheduled).unwrap().is_none());
    }
}


fn compiled_future_frame(e: &Evaluator, params: &Value, body: &Value, scope: Scope) -> Value {
    let future = Value::Closure(Rc::new(super::Closure {
        aot: Default::default(),
        accumulator: None,
        parameters: params.clone(),
        body: body.clone(),
        program: super::Program::compile(body, e.syntax_revision)
            .map(std::cell::OnceCell::from).unwrap_or_default(),
        lexical: Rc::new(scope),
    }));
    list([list([e.globals["smark"].clone(), symbol("fut"), future]), Value::Nil])
}

fn compiled_source_frame(e: &Evaluator, site: Value, stack: &Value) -> Option<Value> {
    let smark = e.globals.get("smark")?;
    let source_mark = e.globals.get("rbel/source-mark")?;
    let top = pair_field(&pair_field(stack, true).ok()?, true).ok()?;
    let mut rest = stack.clone();
    if let Value::Pair(frame) = top {
        let fields = frame.borrow();
        if identical(&fields.0, smark) && named(&pair_field(&fields.1, true).ok()?, "bind") {
            let cell = pair_field(&pair_field(&fields.1, false).ok()?, true).ok()?;
            if identical(&pair_field(&cell, true).ok()?, source_mark) {
                rest = pair_field(stack, false).ok()?;
            }
        }
    }
    let location = Value::pair(source_mark.clone(), site);
    let frame = list([list([smark.clone(), symbol("bind"), location]), Value::Nil]);
    Some(Value::pair(frame, rest))
}

fn try_source_frame(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() {
        return Ok(None);
    }
    let [site, stack] = args else { return Ok(None) };
    Ok(compiled_source_frame(e, site.clone(), stack).map(Step::Done))
}

fn source_body_entry(
    e: &Evaluator, body: &Value, lexical: &Value, stack: &Value,
    results: &Value, machine: &Value,
) -> Option<Step> {
    let entered = source_body_stack(e, body, lexical, stack)?;
    Some(dispatch_step(e, "mev", vec![entered, results.clone(), machine.clone()]))
}

fn source_frame_plan(e: &Evaluator) -> Option<()> {
    let Value::Closure(source_frame) = e.globals.get("rbel/source-frame")? else { return None };
    let plan = source_frame.aot.for_evaluator(e)?;
    if !std::ptr::fn_addr_eq(plan.code, try_source_frame as Native) {
        return None;
    }
    Some(())
}

fn source_body_stack(e: &Evaluator, body: &Value, lexical: &Value, stack: &Value) -> Option<Value> {
    let Value::Pair(first) = body else { return None };
    let (name, fields) = &*first.borrow();
    if !named(name, "rbel/source-body") || !e.trusted_bundled_dependencies_current() {
        return None;
    }
    let [site, expression] = fixed_fields(fields)?;
    source_frame_plan(e)?;
    let stack = compiled_source_frame(e, site, stack)?;
    Some(Value::pair(list([expression, lexical.clone()]), stack))
}

fn try_source_body_expression(e: &Evaluator, args: &[Value]) -> Option<Step> {
    let [stack, results, machine] = args else { return None };
    let entered = source_stack(e, stack)?;
    Some(dispatch_step(e, "mev", vec![entered, results.clone(), machine.clone()]))
}

fn source_stack(e: &Evaluator, stack: &Value) -> Option<Value> {
    let Value::Pair(frames) = stack else { return None };
    let (Value::Pair(top), rest) = &*frames.borrow() else { return None };
    let (body, Value::Pair(tail)) = &*top.borrow() else { return None };
    let (lexical, Value::Nil) = &*tail.borrow() else { return None };
    source_body_stack(e, body, lexical, rest)
}

fn operator_future_syntax(e: &Evaluator) -> Option<(&Value, &Value)> {
    let params = e.compiled_literals.get(OPERATOR_FUTURE_PARAMS)?;
    let body = e.compiled_literals.get(OPERATOR_FUTURE_BODY)?;
    matches!((params, body), (Value::Pair(_), Value::Pair(_))).then_some((params, body))
}

fn prepare_computed_operator(
    e: &Evaluator, operator: Value, call: &Value, lexical: &Value, stack: &Value,
    results: &Value, machine: &Value,
) -> Option<Step> {
    let (params, body) = operator_future_syntax(e)?;
    let mut scope = Scope::default();
    for (name, value) in [("e", call), ("a", lexical), ("s", stack), ("r", results), ("m", machine)] {
        scope.insert(Rc::from(name), value.clone());
    }
    let future = compiled_future_frame(e, params, body, scope);
    let next = Value::pair(list([operator, lexical.clone()]), Value::pair(future, stack.clone()));
    Some(dispatch_step(e, "mev", vec![next, results.clone(), machine.clone()]))
}

pub(super) fn try_operator_future(
    e: &Evaluator, closure: &Rc<super::Closure>, args: &[Value],
) -> Option<Step> {
    let [stack, results, machine] = args else { return None };
    let (params, body) = operator_future_syntax(e)?;
    if !identical(&closure.parameters, params) || !identical(&closure.body, body)
        || !e.trusted_bundled_dependencies_current()
    {
        return None;
    }
    let call = closure.lexical.get("e")?.clone();
    let lexical = closure.lexical.get("a")?.clone();
    Some(dispatch_step(e, "evcall2", vec![call, lexical, stack.clone(), results.clone(), machine.clone()]))
}

#[cfg(all(test, rbel_startup_images))]
mod source_resume_tests {
    use super::*;

    #[test]
    fn stack_suffix_coalesces_only_the_top_source_and_keeps_peer_edits_live() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let marker = e.globals["smark"].clone();
        let source = e.globals["rbel/source-mark"].clone();
        let lookup = |stack: &Value| live_stack_cell(&source, stack.clone(), &marker).unwrap();
        let site = |cell: &Value| pair_field(cell, false).unwrap();
        let first = list([symbol("first")]);
        let next = list([symbol("next")]);
        let newest = list([symbol("newest")]);
        let pending = list([symbol("pending"), Value::Nil]);
        let base = compiled_source_frame(&e, first.clone(), &list([pending.clone()])).unwrap();
        let first_cell = lookup(&base);
        let rest = Value::pair(pending, base);
        let old = compiled_source_frame(&e, next.clone(), &rest).unwrap();
        let old_cell = lookup(&old);
        let replaced = compiled_source_frame(&e, newest.clone(), &old).unwrap();
        drop(old);
        let new_cell = lookup(&replaced);
        assert!(!identical(&new_cell, &old_cell));
        assert!(identical(&site(&first_cell), &first));
        assert!(identical(&site(&old_cell), &next));
        assert!(identical(&site(&new_cell), &newest));
        assert!(identical(&pair_field(&replaced, false).unwrap(), &rest));

        let key_copy = Value::pair(pair_field(&source, true).unwrap(), pair_field(&source, false).unwrap());
        assert!(!identical(&key_copy, &source));
        assert!(matches!(live_stack_cell(&key_copy, replaced.clone(), &marker), Some(Value::Nil)));
        let revision = e.expansion_revision;
        let edited = list([symbol("edited")]);
        peer.runtime_call("xdr", vec![new_cell.clone(), edited.clone()]).unwrap();
        assert!(identical(&site(&lookup(&replaced)), &edited));
        peer.runtime_call("xar", vec![new_cell.clone(), key_copy.clone()]).unwrap();
        assert!(identical(&lookup(&replaced), &first_cell));
        assert!(identical(&live_stack_cell(&key_copy, replaced.clone(), &marker).unwrap(), &new_cell));
        assert_eq!(e.expansion_revision, revision);
        let actual = e.runtime_call("rbel/stack-source", vec![replaced.clone()]).unwrap();
        assert!(identical(&actual, &first));
        peer.runtime_call("xar", vec![new_cell, source.clone()]).unwrap();
        let actual = e.runtime_call("rbel/stack-source", vec![replaced]).unwrap();
        assert!(identical(&actual, &edited));
    }

    #[test]
    fn stack_suffix_rechecks_replaced_future_and_malformed_tail_beyond_a_hit() {
        let e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let marker = e.globals["smark"].clone();
        let source = e.globals["rbel/source-mark"].clone();
        let lookup = |s: &Value| live_stack_cell(&source, s.clone(), &marker);
        let guard = |s: &Value| crate::eval::StackWalk::Guard.scan(s.clone(), &marker, 512, |_, _| true);
        let future = || {
            let payload = list([symbol("ready")]);
            let frame = Value::pair(marker.clone(), Value::pair(symbol("fut"), payload.clone()));
            (list([list([frame, Value::Nil])]), payload)
        };
        let (old, _) = future();
        let (new, payload) = future();
        let base = compiled_source_frame(&e, symbol("loc"), &old).unwrap();
        let top = Value::pair(list([symbol("pending"), Value::Nil]), base.clone());
        let cell = lookup(&base).unwrap();
        assert!(guard(&top));
        let revision = e.expansion_revision;
        Primitive::Xdr.call(&mut peer, &[base.clone(), new.clone()]).unwrap();
        assert!(guard(&base));
        let raw = list([symbol("lit"), symbol("mac"), Value::Nil]);
        Primitive::Xar.call(&mut peer, &[payload.clone(), raw]).unwrap();
        assert!(identical(&lookup(&top).unwrap(), &cell));
        assert!(!guard(&base));
        assert!(guard(&old));
        Primitive::Xar.call(&mut peer, &[payload, symbol("ready")]).unwrap();
        assert!(guard(&top));
        Primitive::Xdr.call(&mut peer, &[new.clone(), symbol("dotted")]).unwrap();
        assert!(lookup(&base).is_none());
        Primitive::Xdr.call(&mut peer, &[new.clone(), top.clone()]).unwrap();
        assert!(lookup(&top).is_none());
        assert!(!guard(&base));
        Primitive::Xdr.call(&mut peer, &[new, Value::Nil]).unwrap();
        assert_eq!(e.expansion_revision, revision);
        assert!(identical(&lookup(&base).unwrap(), &cell));
        assert!(guard(&top));
    }

    #[test]
    fn compiled_source_body_keeps_the_real_frame_and_coalesces_only_the_previous_source() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let site = list([symbol("current-source")]);
        let older = list([symbol("earlier-source")]);
        let expression = list([symbol("quote"), symbol("result")]);
        let wrapped = list([symbol("rbel/source-body"), site.clone(), expression.clone()]);
        let lexical = list([Value::pair(symbol("binding"), symbol("value"))]);
        let results = list([symbol("prior-result")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let rest = list([list([symbol("previous"), lexical.clone()])]);
        let stack = compiled_source_frame(&e, older, &rest).unwrap();
        let Some(Step::Call(mev, state)) =
            source_body_entry(&e, &wrapped, &lexical, &stack, &results, &machine)
        else { panic!("authentic source body declined") };
        assert!(identical(&mev, &e.globals["mev"]));
        let [body, environment] = fixed_fields::<2>(&pair_field(&state[0], true).unwrap()).unwrap();
        assert!(identical(&body, &expression));
        assert!(identical(&environment, &lexical));
        let installed = pair_field(&state[0], false).unwrap();
        let prior = pair_field(&installed, false).unwrap();
        assert!(identical(&prior, &rest));
        let Value::Closure(private_frame) = e.globals["rbel/source-frame"].clone() else { unreachable!() };
        let plan = private_frame.aot.take().unwrap();
        let ordinary = e.runtime_call("rbel/source-frame", vec![site.clone(), stack.clone()]).unwrap();
        private_frame.aot.set(Some(plan));
        assert!(same_syntax(&installed, &ordinary));
        let actual_site = e.runtime_call("rbel/stack-source", vec![installed]).unwrap();
        assert!(identical(&actual_site, &site));
        assert!(identical(&state[1], &results));
        assert!(identical(&state[2], &machine));
    }

    #[test]
    fn compiled_computed_operator_resumes_with_the_actual_callee_and_result_tail() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let expression = crate::Reader::new("((if switch f g) argument)").read_one().unwrap();
        let lexical = list([Value::pair(symbol("switch"), symbol("t"))]);
        let rest = list([symbol("prior-expression")]);
        let results = list([symbol("prior-result")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let args = [expression.clone(), lexical.clone(), rest.clone(), results.clone(), machine.clone()];
        let Some(Step::Call(mev, state)) = try_symbol_call_prefix(&mut e, &args).unwrap()
        else { panic!("computed head declined") };
        assert!(identical(&mev, &e.globals["mev"]));
        let [actual, environment] = fixed_fields::<2>(&pair_field(&state[0], true).unwrap()).unwrap();
        assert!(identical(&actual, &pair_field(&expression, true).unwrap()));
        assert!(identical(&environment, &lexical));
        let scheduled = pair_field(&state[0], false).unwrap();
        assert!(identical(&pair_field(&scheduled, false).unwrap(), &rest));
        let [mark, _] = fixed_fields::<2>(&pair_field(&scheduled, true).unwrap()).unwrap();
        let [_, _, Value::Closure(future)] = fixed_fields::<3>(&mark).unwrap() else { unreachable!() };
        let actual_target = list([symbol("lit"), symbol("prim"), symbol("car")]);
        let live = [rest.clone(), Value::pair(actual_target, results), machine];
        let Some(Step::Call(evcall2, state)) = try_operator_future(&e, &future, &live)
        else { panic!("computed head future declined") };
        assert!(identical(&evcall2, &e.globals["evcall2"]));
        assert!(identical(&state[0], &expression));
        assert!(identical(&state[1], &lexical));
        assert!(state[2..].iter().zip(live.iter()).all(|(a, b)| identical(a, b)));
    }
}

// Both leaf operands and public plans can skip an ordinary form lookup.
// Watch each preceding key and link, but never inspect an arbitrary tail.
// A cyclic or unprotected prefix cannot certify an entry.
#[cfg(rbel_startup_images)]
fn protected_form_handler(
    e: &Evaluator, name: &str, canonical: fn(&super::Closure) -> bool,
    sources: Option<&mut crate::eval::PrivateSources>,
) -> Option<Rc<super::Closure>> {
    let mut rows = e.globals.get("forms")?.clone();
    let mut prefix = Vec::new();
    for _ in 0..512 {
        let Value::Pair(link) = rows else { return None };
        let (Value::Pair(entry), tail) = &*link.borrow() else { return None };
        if !link.compiled_syntax.get() || !entry.compiled_syntax.get() { return None; }
        if sources.is_some() {
            prefix.push(Rc::downgrade(&link));
            prefix.push(Rc::downgrade(entry));
        }
        let (key, value) = &*entry.borrow();
        if named(key, name) {
            let Value::Closure(handler) = value else { return None };
            if handler.lexical.local_pair.iter().any(Option::is_some)
                || !handler.lexical.other_locals.is_empty()
                || !canonical(handler) || !protected_closure_source(handler) { return None; }
            if let Some(sources) = sources {
                sources.cells.extend(prefix);
                watch_private_source(&handler.parameters, sources);
                watch_private_source(&handler.body, sources);
            }
            return Some(handler.clone());
        }
        rows = tail.clone();
    }
    None
}

#[cfg(rbel_startup_images)]
pub(in super::super) fn canonical_public_leaf_quote(e: &Evaluator) -> bool {
    protected_form_handler(e, "quote", canonical_public_quote_source, None).is_some()
}

#[cfg(rbel_startup_images)]
fn canonical_public_quote_source(handler: &super::Closure) -> bool {
    let read = |source| crate::Reader::new(source).read_one().ok();
    read("(operands a s r m)").is_some_and(|form| same_syntax(&form, &handler.parameters))
        && read("(if (and operands (no (cdr operands))) (mev s (cons (car operands) r) m) (sigerr (quote bad-form) s r m))")
            .is_some_and(|form| same_syntax(&form, &handler.body))
}

#[cfg(rbel_startup_images)]
fn leaf_operand_value(
    e: &mut Evaluator, expression: &Value, lexical: &Value, stack: &Value, globe: &Value,
) -> Option<Value> {
    match expression {
        Value::Nil | Value::Character(_) => return Some(expression.clone()),
        Value::Symbol(name) if matches!(name.as_ref(), "t" | "o" | "apply") =>
            return Some(expression.clone()),
        Value::Symbol(_) => {}
        Value::Pair(pair) => {
            let (head, tail) = pair.borrow().clone();
            if named(&head, "lit") {
                return Some(expression.clone());
            }
            if named(&head, "quote") && e.public_leaf_quote {
                let [quoted] = fixed_fields(&tail)?;
                return Some(quoted);
            }
            if !identical(&head, e.globals.get("vmark")?) {
                return None;
            }
        }
        _ => return None,
    }
    let cell = live_lookup_cell(e, expression, lexical, stack, globe)?;
    if matches!(cell, Value::Nil) { return None; }
    pair_field(&cell, false).ok()
}

#[cfg(rbel_startup_images)]
fn try_leaf_call_operands(e: &mut Evaluator, args: &[Value], operator: &Value, returned: &Value) -> Option<Step> {
    let [call, lexical, stack, _, machine] = args else { return None };
    let [Value::Nil, globe] = fixed_fields(machine)? else { return None };
    complete_leaf_operands(e, call, lexical, stack, operator, returned, globe)
}

#[cfg(rbel_startup_images)]
fn complete_leaf_operands(
    e: &mut Evaluator, call: &Value, lexical: &Value, stack: &Value, operator: &Value,
    returned: &Value, globe: Value,
) -> Option<Step> {
    if !identical(&globe, e.globals.get("globe")?)
        || no_location(stack, e.globals.get("smark")?) != Some(true)
    {
        return None;
    }

    let mut operands = pair_field(call, false).ok()?;
    let mut values = Vec::new();
    for _ in 0..16 {
        let Value::Pair(pair) = operands else { break };
        let (head, tail) = pair.borrow().clone();
        values.push(leaf_operand_value(e, &head, lexical, stack, &globe)?);
        operands = tail;
    }
    if !matches!(operands, Value::Nil) {
        return None;
    }

    // Every operand was resolved without effects. Preserve the original
    // argument-completion handoff, including the live source and results.
    let machine = list([Value::Nil, globe]);
    let action = dispatch_step(e, "applyf", vec![
        operator.clone(), list(values), lexical.clone(), stack.clone(), returned.clone(), machine,
    ]);
    Some(Step::AtSource { source: call.clone(), action: Box::new(action) })
}

#[cfg(all(test, rbel_startup_images))]
mod leaf_operand_tests {
    use super::*;

    #[test]
    fn shared_form_edits_reach_cached_plans_and_live_operands_after_reattachment() {
        let read = |text| crate::Reader::new(text).read_one().unwrap();
        for (name, source) in [("quote", "(car '(x))"), ("if", "(if t 'x 'y)")] {
            for (edit, reattach) in ["entry", "prefix", "body"].into_iter().flat_map(|mode| [(mode, false), (mode, true)]) {
                let mut e = Evaluator::for_stdin_document().unwrap();
                let mut peer = Evaluator::for_stdin_document().unwrap();
                e.activate_bundled_compiler(false);
                let forms = e.globals["forms"].clone();
                let entry = live_association(&symbol(name), forms.clone()).unwrap();
                let Value::Closure(handler) = cdr(&entry).unwrap() else { unreachable!() };
                let replacement = e.runtime_form(read("(rbel-closure (ops a s r m) 'replacement)")).unwrap();
                let call = read(source);
                crate::assert_value(&e.evaluate_bel(call.clone()).unwrap(), "x");
                let before = e.compiler_dependencies();
                let other = live_association(&symbol(name), peer.globals["forms"].clone()).unwrap();
                peer.runtime_call("xdr", vec![other, replacement.clone()]).unwrap();
                assert_eq!(e.compiler_dependencies(), before);
                let (op, cell, value, expected) = match edit {
                    "entry" => ("xdr", entry, replacement, symbol("replacement")),
                    "prefix" => ("xar", forms, Value::pair(symbol(name), replacement), symbol("replacement")),
                    _ => ("xar", handler.body.clone(), symbol("lit"), handler.body.clone()),
                };
                peer.runtime_call(op, vec![cell, value]).unwrap();
                if reattach { e.activate_bundled_compiler(false); }
                assert!(identical(&e.evaluate_bel(call.clone()).unwrap(), &expected), "public {name} {edit} reattach={reattach}");
                assert!(identical(&e.runtime_call("bootstrap-evaluator", vec![call]).unwrap(), &expected),
                        "operand {name} {edit} reattach={reattach}");
            }
        }
    }

    #[test]
    fn form_reattachment_stops_at_the_first_match_even_with_cyclic_tail() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut tail = e.globals["forms"].clone();
        while matches!(cdr(&tail).unwrap(), Value::Pair(_)) { tail = cdr(&tail).unwrap(); }
        let Value::Pair(link) = &tail else { unreachable!() };
        link.borrow_mut().1 = tail.clone();
        e.activate_bundled_compiler(false);
        assert!(canonical_public_leaf_quote(&e));
        assert!(protected_form_handler(&e, "absent", canonical_public_quote_source, None).is_none());
        link.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn compiled_leaf_operands_use_live_values_and_the_same_source_handoff() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert!(e.public_leaf_quote, "canonical public quote must attest");
        let call = crate::Reader::new("(target x (quote preserved))").read_one().unwrap();
        let cell = Value::pair(symbol("x"), symbol("old"));
        let Value::Pair(binding) = &cell else { unreachable!() };
        let lexical = list([cell.clone()]);
        let operator = list([symbol("lit"), symbol("prim"), symbol("join")]);
        let results = list([symbol("result-tail")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let state = [call.clone(), lexical.clone(), Value::Nil,
                     Value::pair(operator.clone(), results.clone()), machine];

        binding.borrow_mut().1 = symbol("new");
        let Some(Step::AtSource { source, action }) = try_call_setup(&mut e, &state).unwrap()
        else { panic!("pure leaf operands declined") };
        assert!(identical(&source, &call));
        let Step::Call(target, args) = *action else { unreachable!() };
        assert!(identical(&target, &e.globals["applyf"]));
        assert!(identical(&args[0], &operator));
        let [first, second] = fixed_fields::<2>(&args[1]).unwrap();
        assert!(named(&first, "new"));
        assert!(named(&second, "preserved"));
        assert!(identical(&args[2], &lexical));
        assert!(identical(&args[4], &results));

        let mut computed = state;
        computed[0] = crate::Reader::new("(target (do (err (quote effect)) y))").read_one().unwrap();
        assert!(matches!(try_call_setup(&mut e, &computed).unwrap(),
                         Some(Step::Call(target, _)) if identical(&target, &e.globals["mev"])));
    }
}

// A successful bounded test proves that these exact cells were character
// pairs ending in nil, and that this exact second spine allowed each step.
// Neither the data nor its budget is retained. Even a write through a peer
// evaluator invalidates both facts, including writes to interior cells.
#[cfg(rbel_startup_images)]
#[derive(Default)]
struct TextCheck {
    root: std::rc::Weak<crate::Pair>,
    fuel: std::rc::Weak<crate::Pair>,
    writes: u64,
    revision: u64,
}

#[cfg(rbel_startup_images)]
#[derive(Default)]
pub(in crate::eval) struct TextChecks(Option<Box<[TextCheck; 128]>>);

#[cfg(rbel_startup_images)]
impl TextChecks {
    // Use four adjacent entries per bucket so nearby live keys can
    // share the same low address bits. The total capacity stays at 128.
    fn bucket(root: &Rc<crate::Pair>) -> usize {
        let address = Rc::as_ptr(root) as usize;
        (((address >> 4) ^ (address >> 11)) & 31) * 4
    }

    #[inline]
    fn inspect(
        e: &mut Evaluator, args: &[Value], fresh: impl FnOnce(&mut Evaluator, &[Value]) -> Result<Value>,
        yes: impl FnOnce() -> Value,
    ) -> Result<Value> {
        let [Value::Pair(root), Value::Pair(fuel)] = args else { return fresh(e, args) };
        let writes = crate::SYNTAX_WRITES.get();
        let revision = e.expansion_revision;
        if writes == u64::MAX || !e.trusted_bundled_dependencies_current()
            || !e.private_controls_current() || !e.library_definitions_current()
            || e.trace.is_some() || e.compiled_character_check || super::function_observer::active()
        {
            return fresh(e, args);
        }
        let slot = Self::bucket(root);
        let checks = &e.library.text_checks.0;
        if checks.as_ref().is_some_and(|table| {
            table[slot..slot + 4].iter().any(|prior|
                prior.root.as_ptr() == Rc::as_ptr(root) && prior.fuel.as_ptr() == Rc::as_ptr(fuel)
                    && prior.writes == writes && prior.revision == revision)
        }) {
            return Ok(yes());
        }
        let result = fresh(e, args)?;
        if matches!(&result, Value::Symbol(name) if name.as_ref() == "t")
            && writes == crate::SYNTAX_WRITES.get() && revision == e.expansion_revision
        {
            let table = e.library.text_checks.0.get_or_insert_with(||
                Box::new(std::array::from_fn(|_| TextCheck::default())));
            table[slot..slot + 4].rotate_right(1);
            table[slot] = TextCheck { root: Rc::downgrade(root), fuel: Rc::downgrade(fuel), writes, revision };
        }
        Ok(result)
    }
}

#[cfg(all(test, rbel_startup_images))]
mod bounded_text_tests {
    use super::*;

    fn witnesses(e: &mut Evaluator, args: &[Value]) -> bool {
        let result = TextChecks::inspect(e, args, |_, _| Ok(Value::Nil), || symbol("t")).unwrap();
        identical(&result, &symbol("t"))
    }

    #[test]
    fn bounded_text_checks_both_spines_after_local_and_peer_writes() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let xs = list([Value::Character('λ'), Value::Surrogate(0xd800), Value::Character('🦀')]);
        let budget = list([Value::Nil, Value::Nil, Value::Nil]);
        let args = [xs.clone(), budget.clone()];
        let tail = cdr(&xs).unwrap();
        let saved = car(&tail).unwrap();
        let second = cdr(&budget).unwrap();
        let last = cdr(&second).unwrap();
        crate::assert_value(&rbel_short_key_text(&mut e, &args).unwrap(), "t");
        assert!(witnesses(&mut e, &args));
        assert!(!witnesses(&mut peer, &args));
        let shorter = [xs.clone(), second.clone()];
        assert!(matches!(rbel_short_key_text(&mut e, &shorter), Ok(Value::Nil)));
        assert!(!witnesses(&mut e, &shorter));
        assert!(witnesses(&mut e, &args));
        let revision = e.expansion_revision;
        Primitive::Xdr.call(&mut peer, &[second.clone(), symbol("broken")]).unwrap();
        assert_eq!(revision, e.expansion_revision);
        assert!(!witnesses(&mut e, &args));
        assert_eq!(rbel_short_key_text(&mut e, &args).err().as_deref(), Some("expected a pair"));
        Primitive::Xar.call(&mut peer, &[tail.clone(), symbol("stop")]).unwrap();
        assert!(matches!(rbel_short_key_text(&mut e, &args), Ok(Value::Nil)));
        Primitive::Xar.call(&mut peer, &[tail.clone(), saved]).unwrap();
        Primitive::Xdr.call(&mut peer, &[second, last]).unwrap();
        crate::assert_value(&rbel_short_key_text(&mut e, &args).unwrap(), "t");
        assert!(witnesses(&mut e, &args));
        let saved = cdr(&tail).unwrap();
        Primitive::Xdr.call(&mut e, &[tail.clone(), xs.clone()]).unwrap();
        assert!(matches!(rbel_short_key_text(&mut e, &args), Ok(Value::Nil)));
        Primitive::Xdr.call(&mut e, &[tail, saved]).unwrap();
        crate::assert_value(&rbel_short_key_text(&mut e, &args).unwrap(), "t");
    }

    #[test]
    fn bounded_text_preserves_first_row_identity_aliases_and_early_exit() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let text = || list([Value::Character('a'), Value::Character('b')]);
        let key = text();
        let alias = text();
        let first = Value::pair(alias.clone(), symbol("one"));
        let second = Value::pair(text(), symbol("two"));
        let rows = list([first.clone(), second.clone(), symbol("malformed")]);
        let find = |e: &mut Evaluator| e.runtime_call(
            "rbel/opaque-binary-call", vec![symbol("get"), key.clone(), rows.clone()]);
        for _ in 0..2 {
            assert!(identical(&car(&find(&mut e).unwrap()).unwrap(), &first));
        }
        let tail = cdr(&alias).unwrap();
        Primitive::Xar.call(&mut peer, &[tail.clone(), Value::Character('c')]).unwrap();
        assert!(identical(&car(&find(&mut e).unwrap()).unwrap(), &second));
        Primitive::Xar.call(&mut peer, &[tail.clone(), symbol("bad")]).unwrap();
        assert!(matches!(find(&mut e), Ok(Value::Nil)));
        Primitive::Xar.call(&mut peer, &[tail, Value::Character('b')]).unwrap();
        assert!(identical(&car(&find(&mut e).unwrap()).unwrap(), &first));
    }

    #[test]
    fn bounded_text_collisions_keep_both_identities_and_evict_the_oldest() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.library.text_checks = TextChecks::default();
        let fuel = list([Value::Nil]);
        let mut buckets: [Vec<[Value; 2]>; 32] = std::array::from_fn(|_| Vec::new());
        for _ in 0..129 {
            let xs = list([Value::Character('a')]);
            let Value::Pair(pair) = &xs else { unreachable!() };
            buckets[TextChecks::bucket(pair) / 4].push([xs, fuel.clone()]);
        }
        let group = buckets.iter().find(|group| group.len() >= 5).unwrap();
        for args in &group[..4] {
            crate::assert_value(&rbel_short_key_text(&mut e, args).unwrap(), "t");
        }
        for args in &group[..4] {
            assert!(witnesses(&mut e, args));
            assert!(!witnesses(&mut e, &[args[0].clone(), list([Value::Nil])]));
        }
        assert!(!witnesses(&mut e, &group[4]));
        crate::assert_value(&rbel_short_key_text(&mut e, &group[4]).unwrap(), "t");
        assert!(!witnesses(&mut e, &group[0]));
        for args in &group[1..5] { assert!(witnesses(&mut e, args)); }
    }

    #[test]
    fn bounded_text_keeps_no_data_alive_and_respects_observation() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let data = list([Value::Character('x')]);
        let Value::Pair(root) = &data else { unreachable!() };
        let weak = Rc::downgrade(root);
        let args = [data, list([Value::Nil])];
        crate::assert_value(&rbel_short_key_text(&mut e, &args).unwrap(), "t");
        assert!(witnesses(&mut e, &args));
        e.compiled_character_check = true;
        assert!(!witnesses(&mut e, &args));
        e.compiled_character_check = false;
        assert!(witnesses(&mut e, &args));
        drop(args);
        assert!(weak.upgrade().is_none());
    }
}

#[cfg(rbel_startup_images)]
pub(in super::super) struct TextEntryIndex {
    root: Value,
    entries: std::collections::HashMap<String, Value>,
}

#[cfg(rbel_startup_images)]
fn text_entry_key(mut text: Value, protected: bool) -> Option<String> {
    let mut key = String::new();
    for _ in 0..128 {
        match text {
            Value::Nil => return Some(key),
            Value::Pair(pair) if !protected || pair.compiled_syntax.get() => {
                let fields = pair.borrow();
                let Value::Character(character) = fields.0 else { return None };
                key.push(character);
                text = fields.1.clone();
            }
            _ => return None,
        }
    }
    matches!(text, Value::Nil).then_some(key)
}

#[cfg(rbel_startup_images)]
impl TextEntryIndex {
    fn prepare(root: &Value) -> Option<Self> {
        let mut cursor = root.clone();
        let mut entries = std::collections::HashMap::new();
        let mut rows = 0;
        while let Value::Pair(link) = cursor {
            if !link.compiled_syntax.get() || rows == 512 {
                return None;
            }
            let (entry, tail) = link.borrow().clone();
            let Value::Pair(pair) = &entry else { return None };
            if !pair.compiled_syntax.get() {
                return None;
            }
            let key = text_entry_key(pair.borrow().1.clone(), true)?;
            entries.entry(key).or_insert(entry);
            cursor = tail;
            rows += 1;
        }
        if rows < 16 || !matches!(cursor, Value::Nil) {
            return None;
        }
        Some(Self { root: root.clone(), entries })
    }
}

#[cfg(rbel_startup_images)]
fn try_indexed_text_entry(e: &mut Evaluator, args: &[Value]) -> Option<Value> {
    if !e.trusted_bundled_dependencies_current() {
        return None;
    }
    let [text, entries] = args else { return None };
    let Value::Pair(root) = entries else { return None };
    if !root.compiled_syntax.get() {
        return None;
    }
    let key = text_entry_key(text.clone(), false)?;
    if !e.text_entry_index.as_ref().is_some_and(|index| identical(&index.root, entries)) {
        e.text_entry_index = Some(TextEntryIndex::prepare(entries)?);
    }
    let result = e.text_entry_index.as_ref()?.entries.get(&key).cloned().unwrap_or(Value::Nil);
    Some(list([result]))
}

#[cfg(all(test, rbel_startup_images))]
mod text_entry_index_tests {
    use super::*;

    #[test]
    fn protected_text_index_retains_first_entry_identity_and_declines_after_mutation() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let chars = super::super::super::value_for(&symbol("chars"), globe).unwrap();
        let original = pair_field(&chars, true).unwrap();
        let text = pair_field(&original, false).unwrap();
        let found = try_indexed_text_entry(&mut e, &[text, chars]).expect("protected character table");
        assert!(identical(&pair_field(&found, true).unwrap(), &original));

        let key = list([Value::Character('a')]);
        let first = Value::pair(symbol("first"), key.clone());
        let second = Value::pair(symbol("second"), key.clone());
        let rows = list([first.clone(), second.clone()].into_iter().chain(
            (0..14).map(|_| Value::pair(symbol("padding"), Value::Nil))));
        let mut work = vec![rows.clone()];
        while let Some(value) = work.pop() {
            if let Value::Pair(pair) = value {
                if pair.compiled_syntax.replace(true) { continue; }
                let fields = pair.borrow();
                work.extend([fields.0.clone(), fields.1.clone()]);
            }
        }
        let found = try_indexed_text_entry(&mut e, &[key.clone(), rows.clone()]).unwrap();
        assert!(identical(&pair_field(&found, true).unwrap(), &first));

        Primitive::Xdr.call(&mut e, &[first, Value::Nil]).unwrap();
        assert!(try_indexed_text_entry(&mut e, &[key.clone(), rows.clone()]).is_none());
        let original = e.runtime_call("rbel/gets-text-entry", vec![key, rows]).unwrap();
        assert!(identical(&pair_field(&original, true).unwrap(), &second));
    }
}

fn try_variable_access(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [key, lexical, stack, results, machine] = args else { return Ok(None); };
    let Some([Value::Nil, globe]) = fixed_fields(machine) else { return Ok(None); };
    if !identical(&globe, &e.globals["globe"]) { return Ok(None); }
    let Some((stack, value)) = resolved_variable(e, key, lexical, stack, &globe)? else { return Ok(None); };
    Ok(Some(dispatch_step(e, "mev", vec![stack, Value::pair(value, results.clone()), machine.clone()])))
}

fn resolved_variable(
    e: &mut Evaluator, key: &Value, lexical: &Value, stack: &Value, globe: &Value,
) -> Result<Option<(Value, Value)>> {
    match key {
        Value::Symbol(name) if !matches!(name.as_ref(), "t" | "o" | "apply") => {}
        Value::Pair(pair) if identical(&pair.borrow().0, &e.globals["vmark"]) => {}
        _ => return Ok(None),
    }

    let marker = &e.globals["smark"];
    let location_tail = match no_location(stack, marker) {
        Some(true) => None,
        Some(false) => {
            let top = pair_field(stack, true)?;
            let expression = pair_field(&top, true)?;
            let Some([head, kind, _create]) = fixed_fields::<3>(&expression)
            else { return Ok(None); };
            // Assignment places carry an additional source marker and stay in
            // the authored wrapper. An ordinary location returns the live cell.
            if !same_syntax(&head, marker) || !named(&kind, "loc") {
                return Ok(None);
            }
            Some(pair_field(stack, false)?)
        }
        None => return Ok(None),
    };
    let Some(cell) = live_lookup_cell(e, key, lexical, stack, globe) else { return Ok(None); };
    if !matches!(cell, Value::Pair(_)) { return Ok(None); }
    let (stack, value) = match location_tail {
        Some(tail) => (tail, list([cell, symbol("d")])),
        None => (stack.clone(), pair_field(&cell, false)?),
    };
    Ok(Some((stack, value)))
}

#[cfg(all(test, rbel_startup_images))]
mod variable_access_tests {
    use super::*;

    #[test]
    fn compiled_variable_access_keeps_current_cell_and_leaves_assignment_to_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(access) = &e.globals["vref"] else { unreachable!() };
        let plan = access.aot.get().expect("canonical variable-access plan");
        let key = symbol("probe");
        let old = symbol("shadowed");
        let current = symbol("current");
        let cell = Value::pair(key.clone(), current.clone());
        let lexical = list([Value::pair(key.clone(), old)]);
        let mark = e.globals["smark"].clone();
        let binding = list([list([mark.clone(), symbol("bind"), cell.clone()]), Value::Nil]);
        let stack = list([binding]);
        let tail = list([symbol("prior")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let mut args = [key, lexical, stack.clone(), tail.clone(), machine.clone()];
        let Some(Step::Call(mev, normal)) = (plan.code)(&mut e, &args).unwrap()
        else { panic!("ordinary dynamic read declined") };
        assert!(identical(&mev, &e.globals["mev"]));
        assert!(identical(&normal[0], &stack));
        assert!(identical(&pair_field(&normal[1], true).unwrap(), &current));
        assert!(identical(&pair_field(&normal[1], false).unwrap(), &tail));
        assert!(identical(&normal[2], &machine));

        let loc = list([list([mark.clone(), symbol("loc"), Value::Nil]), Value::Nil]);
        args[2] = Value::pair(loc, stack.clone());
        let Some(Step::Call(_, located)) = (plan.code)(&mut e, &args).unwrap()
        else { panic!("ordinary location declined") };
        assert!(identical(&located[0], &stack));
        let location = pair_field(&located[1], true).unwrap();
        assert!(identical(&pair_field(&location, true).unwrap(), &cell));

        let loc = list([list([mark, symbol("loc"), symbol("t"), e.globals["rbel/assignment-mark"].clone()]),
                        Value::Nil]);
        args[2] = Value::pair(loc, stack.clone());
        assert!((plan.code)(&mut e, &args).unwrap().is_none());

        args[0] = symbol("probe-absent");
        args[2] = stack;
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
        let form = crate::Reader::new("(let a 'before (let loc (where a) (xdr (car loc) 'after) a))")
            .read_one().unwrap();
        crate::assert_value(&e.evaluate_bel(form).unwrap(), "after");
    }
}

#[cfg(rbel_startup_images)]
fn try_immediate_public_function(
    e: &mut Evaluator,
    function: &Value,
    call: &Value,
    lexical: &Value,
    stack: &Value,
    results: &Value,
    machine: &Value,
    public_forms: &Value,
    globe: &Value,
) -> Option<Step> {
    if !e.public_function_constructor { return None; }
    let [name, parameters, body] = fixed_fields(function)?;
    if !named(&name, "fn") || !identical(globe, &e.globals["globe"]) { return None; }
    if !matches!(public_binding(e, &name, public_forms), Value::Nil) { return None; }
    let marker = e.globals["smark"].clone();
    if no_location(stack, &marker) != Some(true) { return None; }
    let cell = live_lookup_cell(e, &name, lexical, stack, globe)?;
    let transformer = pair_field(&cell, false).ok()?;
    if !identical(&transformer, e.globals.get("rbel/source-fn")?) { return None; }
    let expected = e.globals.get("rbel/source-fn-shape")?.clone();
    if matches!(Primitive::FastLibrary.call(e, &[symbol("matches-syntax"), transformer, expected]).ok()?, Value::Nil)
        || matches!(e.fast_library(&[symbol("canonical-expansion"), stack.clone(), globe.clone()]).ok()?, Value::Nil)
    {
        return None;
    }

    // The canonical fn handler wraps only unlocated pair bodies with the
    // source of the operator expression or its nearest real source frame.
    let source_mark = e.globals["rbel/source-mark"].clone();
    let site = if function.source_site().is_some() {
        function.clone()
    } else {
        let binding = live_stack_cell(&source_mark, stack.clone(), &marker)?;
        pair_field(&binding, false).ok()?
    };
    let descriptor = list([
        symbol("lit"), symbol("clo"), lexical.clone(), parameters, public_function_body(site, body),
    ]);
    Some(dispatch_step(e, "evcall2", vec![
        call.clone(), lexical.clone(), stack.clone(), Value::pair(descriptor, results.clone()), machine.clone(),
    ]))
}

#[cfg(all(test, rbel_startup_images))]
mod immediate_public_function_tests {
    use super::*;

    #[test]
    fn compiled_immediate_public_function_preserves_capture_and_live_constructor() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert!(e.public_function_constructor, "bundled fn constructor did not attest");
        // Construct new macro output without a reader-assigned source site.
        let body = list([symbol("join"), symbol("x"), symbol("captured")]);
        assert!(body.source_site().is_none());
        let form = list([symbol("fn"), list([symbol("x")]), body.clone()]);
        let call = list([form, symbol("argument")]);
        let lexical = list([Value::pair(symbol("captured"), symbol("kept"))]);
        let tail = list([symbol("already-returned")]);
        let globe = e.globals["globe"].clone();
        let machine = list([Value::Nil, globe.clone()]);
        let site = list([symbol("actual-source-tag")]);
        let stack = compiled_source_frame(&e, site.clone(), &Value::Nil).unwrap();
        let Some(Step::Call(target, next)) = symbol_call_prefix(&mut e, &[call.clone(), lexical.clone(), stack.clone(), tail.clone(), machine.clone()])
        else { panic!("canonical immediate fn declined") };
        assert!(identical(&target, &e.globals["evcall2"]));
        let [_, _, environment, _, body] = fixed_fields(&pair_field(&next[3], true).unwrap()).unwrap();
        assert!(identical(&environment, &lexical));
        let [wrapper, actual_site, retained] = fixed_fields(&body).unwrap();
        assert!(named(&pair_field(&retained, true).unwrap(), "join"));
        assert!(named(&wrapper, "rbel/source-body"));
        assert!(identical(&actual_site, &site));
        assert!(identical(&next[2], &stack));
        assert!(identical(&pair_field(&next[3], false).unwrap(), &tail));

        let shadow = Value::pair(symbol("fn"), Value::Nil);
        let lexical = Value::pair(shadow, lexical);
        let Some(Step::Call(target, _)) = symbol_call_prefix(&mut e, &[call, lexical, stack, tail, machine])
        else { panic!("live constructor could not use normal dispatch") };
        assert!(identical(&target, &e.globals["mev"]));

        let form = crate::Reader::new("(let x 'outer ((fn (v) (list v x)) 'value))").read_one().unwrap();
        crate::assert_value(&e.evaluate_bel(form).unwrap(), "(value outer)");
    }
}

#[cfg(all(test, rbel_startup_images))]
mod macro_source_adapter_tests {
    use super::*;

    #[test]
    fn compiled_macro_source_adapter_keeps_real_operator_and_source_frame() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(adapter) = &e.globals["evcall2"] else { unreachable!() };
        let plan = adapter.aot.get().expect("source adapter should attest");
        let call = list([symbol("operator"), symbol("argument")]);
        let site = list([symbol("previous-source")]);
        let tail = list([list([symbol("already-waiting"), Value::Nil])]);
        let stack = compiled_source_frame(&e, site.clone(), &tail).unwrap();
        let transformer = list([symbol("lit"), symbol("mac"), symbol("body")]);
        let results = list([transformer.clone(), symbol("prior-result")]);
        let environment = list([Value::pair(symbol("prior-binding"), symbol("unchanged"))]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let args = [call.clone(), environment.clone(), stack.clone(), results.clone(), machine.clone()];
        let Some(Step::Call(target, passed)) = (plan.code)(&mut e, &args).unwrap() else {
            panic!("canonical quoted macro call declined");
        };
        assert!(identical(&target, &e.globals["rbel/reference-evcall2"]));
        assert!(identical(&passed[0], &call));
        assert!(identical(&passed[1], &environment));
        assert!(identical(&passed[3], &results));
        assert!(identical(&passed[4], &machine));
        let captured = e.runtime_call("rbel/stack-source", vec![passed[2].clone()]).unwrap();
        assert!(identical(&captured, &site));
        assert!(identical(&pair_field(&passed[2], false).unwrap(), &tail));

        let mut scheduled = args.clone();
        scheduled[4] = list([list([symbol("pending")]), e.globals["globe"].clone()]);
        assert!((plan.code)(&mut e, &scheduled).unwrap().is_none());
        let mut malformed = args;
        malformed[3] = list([list([symbol("lit"), symbol("mac")])]);
        assert!((plan.code)(&mut e, &malformed).unwrap().is_none());
    }
}

#[cfg(all(test, rbel_startup_images))]
mod macro_source_handoff_tests {
    use super::*;

    #[test]
    fn compiled_macro_handoff_keeps_the_actual_applym_source_and_raw_operands() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(reference) = &e.globals["rbel/reference-evcall2"] else { unreachable!() };
        let plan = reference.aot.get().expect("reference evcall2 plan");
        let operand = list([symbol("raw"), symbol("syntax")]);
        let operands = list([operand.clone()]);
        let call = Value::pair(symbol("public-macro"), operands.clone());
        let environment = list([Value::pair(symbol("value"), symbol("shadow"))]);
        let stack = list([list([symbol("already-on-stack"), Value::Nil])]);
        let prior = list([symbol("earlier")]);
        let macro_value = list([symbol("lit"), symbol("mac"), symbol("opaque-transformer")]);
        let results = Value::pair(macro_value.clone(), prior.clone());
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let args = [call.clone(), environment.clone(), stack.clone(), results, machine.clone()];
        let Some(Step::AtSource { source, action }) = (plan.code)(&mut e, &args).unwrap()
        else { panic!("ordinary macro handoff declined") };
        assert!(identical(&source, &call));
        let Step::Call(actual, state) = *action else { unreachable!() };
        assert!(identical(&actual, &e.globals["applym"]));
        assert!(state.iter().zip([macro_value, operands, environment, stack, prior, machine])
                .all(|(actual, expected)| identical(actual, &expected)));

        let mut pending = args;
        pending[4] = list([list([symbol("work")]), e.globals["globe"].clone()]);
        assert!((plan.code)(&mut e, &pending).unwrap().is_none());
        let form = crate::Reader::new("(let macro-value (macro (x) (list 'quote x)) (macro-value (raw syntax)))")
            .read_one().unwrap();
        crate::assert_value(&e.evaluate_bel(form).unwrap(), "(raw syntax)");
    }
}

#[cfg(all(test, rbel_startup_images))]
mod generated_guards {
    use super::*;

    #[test]
    fn generated_guards_reject_peer_source_before_visiting_its_unmatched_tail() {
        if NATIVE.is_empty() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        // A fresh finite tail makes the traversal visible without asking
        // the old guard to inspect a cycle. Use an actual reattachment so
        // initial compiler checks cannot accidentally mask the predicate.
        for (callee, caller) in [
            ("rbel/builtin-applylit", "applylit"),
            ("bqthru", "bqex"),
            ("bqexpair", "bqex"),
            ("rbel/source-mark", "rbel/source-frame"),
            ("smark", "rbel/source-frame"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let active = |e: &Evaluator, name: &str| {
                matches!(&e.globals[name], Value::Closure(c) if c.aot.for_evaluator(e).is_some())
            };
            assert!(active(&e, caller), "{callee} initial");
            let root = match &e.globals[callee] {
                Value::Closure(c) => c.body.clone(),
                pair @ Value::Pair(_) => pair.clone(),
                _ => unreachable!(),
            };
            let Value::Pair(cell) = &root else { unreachable!() };
            let original = cell.borrow().clone();
            let tail = list([symbol("later")]);
            let Value::Pair(last) = &tail else { unreachable!() };
            let revision = e.expansion_revision;
            peer.runtime_call("xar", vec![root.clone(), symbol("different")]).unwrap();
            peer.runtime_call("xdr", vec![root.clone(), tail.clone()]).unwrap();
            assert_eq!(revision, e.expansion_revision);
            SOURCE_TAIL_PROBE.set(Some(Rc::as_ptr(last) as usize));
            e.activate_bundled_compiler(false);
            let untouched = SOURCE_TAIL_PROBE.take().is_some();
            assert!(active(&e, "applyf"), "{callee} group");
            assert!(!active(&e, caller), "{callee} changed");
            assert!(untouched, "inspected a rejected tail under {callee}");
            peer.runtime_call("xar", vec![root.clone(), original.0]).unwrap();
            peer.runtime_call("xdr", vec![root, original.1]).unwrap();
            e.activate_bundled_compiler(false);
            assert!(active(&e, caller), "{callee} restored");
        }
    }
}

#[cfg(rbel_startup_images)]
pub(in crate::eval) fn install_public_branch(e: &mut Evaluator) {
    let Some(handler) = protected_form_handler(e, "if", canonical_public_branch_source, None) else { return };
    if handler.aot.get().is_some() { return; }
    handler.aot.attach(Some(Plan {
        dependencies: e.compiler_dependencies(), arity: (5, 5), code: try_start_public_branch,
    }), e);
}

#[cfg(rbel_startup_images)]
fn try_start_public_branch(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [forms, environment, stack, results, machine] = args else { return Ok(None); };
    if !matches!(fixed_fields::<2>(machine), Some([Value::Nil, _])) {
        return Ok(None);
    }

    let Some([s, r]) = prepare_branch(e, forms, environment, stack, results, || machine.clone())
        else { return Ok(None); };
    Ok(Some(dispatch_step(e, "mev", vec![s, r, machine.clone()])))
}

#[cfg(rbel_startup_images)]
fn prepare_branch(
    e: &Evaluator, forms: &Value, environment: &Value, stack: &Value, results: &Value,
    fresh_machine: impl FnOnce() -> Value,
) -> Option<[Value; 2]> {
    if matches!(forms, Value::Nil) {
        return Some([stack.clone(), Value::pair(Value::Nil, results.clone())]);
    }
    let Value::Pair(first) = forms else { return None; };
    let (condition, suffix) = first.borrow().clone();
    let stack = match &suffix {
        Value::Nil => stack.clone(),
        Value::Pair(_) => {
            let Some(parameters) = e.compiled_literals.get(BRANCH_FUTURE_PARAMETERS) else { return None; };
            let Some(body) = e.compiled_literals.get(BRANCH_FUTURE_BODY) else { return None; };
            thread_local! {
                static NAMES: [Rc<str>; 5] = ["es", "a", "s", "r", "m"].map(Rc::from);
            }
            let scope = capture(&NAMES, [
                forms.clone(), environment.clone(), stack.clone(), results.clone(), fresh_machine(),
            ]);
            let future = compiled_future_frame(e, parameters, body, scope);
            Value::pair(future, stack.clone())
        }
        _ => return None,
    };
    let ready = Value::pair(list([condition, environment.clone()]), stack);
    Some([ready, results.clone()])
}

fn try_resume_public_branch(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.trusted_bundled_dependencies_current() { return Ok(None); }
    let [suffix, environment, stack, results, machine] = args else { return Ok(None); };
    if !matches!(fixed_fields::<2>(machine), Some([Value::Nil, _])) { return Ok(None); }
    let Some([next, prior]) = select_branch(suffix, environment, stack, results) else { return Ok(None); };
    Ok(Some(dispatch_step(e, "mev", vec![next, prior, machine.clone()])))
}

fn select_branch(suffix: &Value, environment: &Value, stack: &Value, results: &Value) -> Option<[Value; 2]> {
    let Value::Pair(result) = results else { return None; };
    let (condition, prior) = result.borrow().clone();
    let Ok(arm) = pair_field(suffix, !matches!(condition, Value::Nil)) else { return None; };
    let arm = if matches!(condition, Value::Nil) { Value::pair(symbol("if"), arm) } else { arm };
    let next = Value::pair(list([arm, environment.clone()]), stack.clone());
    Some([next, prior])
}

#[cfg(all(test, rbel_startup_images))]
mod resumable_branch_tests {
    use super::*;

    #[test]
    fn reattaching_keeps_public_branch_futures_callable() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let descriptor = crate::eval::value_for(&symbol("letu"), e.globals["rbel/printer-globe"].clone()).unwrap();
        let [_, _, target] = fixed_fields(&descriptor).unwrap();
        // Take the actual public conditional inside the transformer.
        e.binding_template = None;
        for reconnect in [false, true] {
            if reconnect { e.activate_bundled_compiler(false); }
            let operands = [target.clone(), read("(x (f x))"), Value::Nil, Value::Nil,
                Value::Nil, list([Value::Nil, e.globals["globe"].clone()])];
            let form = e.runtime_call("applyf", operands.to_vec()).unwrap();
            assert!(same_syntax(&form, &read("(let x (uvar) (f x))")));
            crate::assert_value(&e.evaluate_bel(read("(if nil 'wrong t 'selected)")).unwrap(), "selected");
        }
    }

    #[test]
    fn reattaching_restores_exact_branch_source_cells() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.activate_bundled_compiler(false);
        let handler = protected_form_handler(&e, "if", canonical_public_branch_source, None).unwrap();
        assert!(handler.aot.for_evaluator(&e).is_some());
        for (slot, path) in [(BRANCH_FUTURE_PARAMETERS, BRANCH_FUTURE_PARAMETERS_PATH),
                             (BRANCH_FUTURE_BODY, BRANCH_FUTURE_BODY_PATH)] {
            let source = literal_at(handler.body.clone(), path).unwrap();
            assert!(identical(&e.compiled_literals[slot], &source));
        }
    }

    #[test]
    fn public_branch_schedules_actual_predicate_and_reads_mutated_suffix_at_resume() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let branch = live_association(&symbol("if"), e.globals["forms"].clone()).unwrap();
        let Value::Closure(handler) = pair_field(&branch, false).unwrap() else { unreachable!() };
        let plan = handler.aot.get().expect("compiled public if");
        let Value::Closure(resume) = &e.globals["if2"] else { unreachable!() };
        let resume = resume.aot.get().expect("compiled public if2");
        let condition = list([symbol("condition"), symbol("with-effect")]);
        let arms = list([symbol("old-arm"), symbol("else")]);
        let operands = Value::pair(condition.clone(), arms.clone());
        let environment = list([Value::pair(symbol("argument"), symbol("visible"))]);
        let stack = list([list([symbol("prior-expression"), Value::Nil])]);
        let tail = list([symbol("prior-result")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let args = [operands, environment.clone(), stack.clone(), tail.clone(), machine.clone()];
        let Some(Step::Call(mev, state)) = (plan.code)(&mut e, &args).unwrap() else { unreachable!() };
        assert!(identical(&mev, &e.globals["mev"]));
        let [form, captured] = fixed_fields(&pair_field(&state[0], true).unwrap()).unwrap();
        assert!(identical(&form, &condition));
        assert!(identical(&captured, &environment));
        let actual_future = pair_field(&state[0], false).unwrap();
        assert!(identical(&pair_field(&actual_future, false).unwrap(), &stack));
        assert!(identical(&state[1], &tail));

        Primitive::Xar.call(&mut e, &[arms.clone(), symbol("edited-arm")]).unwrap();
        let results = Value::pair(symbol("t"), tail.clone());
        let Some(Step::Call(_, resumed)) = (resume.code)(&mut e, &[arms, environment, stack, results, machine]).unwrap()
        else { panic!("resume declined a live suffix") };
        let [chosen, _] = fixed_fields(&pair_field(&resumed[0], true).unwrap()).unwrap();
        assert!(named(&chosen, "edited-arm"));
        assert!(identical(&resumed[1], &tail));

        let form = crate::Reader::new("(let edits (join nil nil) (list (if (do (xar edits 'once) t) (car edits) 'wrong) (car edits)))")
            .read_one().unwrap();
        crate::assert_value(&e.evaluate_bel(form).unwrap(), "(once once)");
    }

    #[test]
    fn reattaching_preserves_public_loop_exit() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        for reconnect in [false, true] {
            if reconnect { e.activate_bundled_compiler(false); }
            let result = e.evaluate_bel(read("(while nil (err 'unreachable))")).unwrap();
            assert!(matches!(result, Value::Nil));
            crate::assert_value(&e.evaluate_bel(read("(if nil 'wrong t 'selected)")).unwrap(), "selected");
        }
    }
}

#[cfg(rbel_startup_images)]
fn function_body(body_forms: Value) -> Option<Value> {
    match &body_forms {
        Value::Nil => Some(Value::Nil),
        Value::Pair(forms) if matches!(forms.borrow().1, Value::Nil) => Some(forms.borrow().0.clone()),
        Value::Pair(_) => Some(Value::pair(symbol("do"), body_forms)),
        _ => None,
    }
}

#[cfg(rbel_startup_images)]
fn needs_source_body(site: &Value, body: &Value) -> bool {
    !matches!(site, Value::Nil) && matches!(body, Value::Pair(_)) && body.source_site().is_none()
}

#[cfg(rbel_startup_images)]
fn public_function_body(site: Value, body: Value) -> Value {
    if needs_source_body(&site, &body) {
        list([symbol("rbel/source-body"), site, body])
    } else {
        body
    }
}

#[cfg(rbel_startup_images)]
pub(in crate::eval) fn install_public_function_constructor(e: &Evaluator) {
    if !e.public_function_constructor { return; }
    let Some(Value::Closure(handler)) = e.globals.get("rbel/source-fn-handler") else { return; };
    if handler.aot.get().is_none() {
        handler.aot.attach(Some(Plan {
            dependencies: e.compiler_dependencies(), arity: (5, 5), code: try_source_function_constructor,
        }), e);
    }
}

#[cfg(rbel_startup_images)]
fn try_source_function_constructor(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.public_function_constructor || !e.trusted_bundled_dependencies_current() {
        return Ok(None);
    }
    let [Value::Pair(operands), environment, stack, results, machine] = args else { return Ok(None); };
    if !matches!(fixed_fields::<2>(machine), Some([Value::Nil, _])) {
        return Ok(None);
    }
    let (parameters, body_forms) = operands.borrow().clone();
    let Some(body) = function_body(body_forms) else { return Ok(None) };
    let Some(binding) = live_stack_cell(&e.globals["rbel/source-mark"], stack.clone(), &e.globals["smark"])
    else { return Ok(None); };
    let Ok(site) = pair_field(&binding, false) else { return Ok(None); };
    let descriptor = list([
        symbol("lit"), symbol("clo"), environment.clone(), parameters, public_function_body(site, body),
    ]);
    Ok(Some(dispatch_step(e, "mev", vec![
        stack.clone(), Value::pair(descriptor, results.clone()), machine.clone(),
    ])))
}

#[cfg(all(test, rbel_startup_images))]
mod returned_function_constructor_tests {
    use super::*;

    #[test]
    fn returned_function_constructor_preserves_scope_source_and_multi_body_aliases() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(handler) = &e.globals["rbel/source-fn-handler"] else { unreachable!() };
        let plan = handler.aot.get().expect("authentic returned function constructor");
        let parameters = list([symbol("argument")]);
        let first = list([symbol("effect"), symbol("argument")]);
        let body_forms = list([first.clone(), symbol("result")]);
        let operands = Value::pair(parameters.clone(), body_forms.clone());
        let environment = list([Value::pair(symbol("captured"), symbol("visible"))]);
        let site = list([symbol("actual-source")]);
        let stack = compiled_source_frame(&e, site.clone(), &Value::Nil).unwrap();
        let prior = list([symbol("prior")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let args = [operands, environment.clone(), stack.clone(), prior.clone(), machine.clone()];
        let Some(Step::Call(mev, result)) = (plan.code)(&mut e, &args).unwrap() else { unreachable!() };
        assert!(identical(&mev, &e.globals["mev"]));
        assert!(identical(&result[0], &stack));
        assert!(identical(&result[2], &machine));
        let [_, _, captured, params, body] = fixed_fields(&pair_field(&result[1], true).unwrap()).unwrap();
        assert!(identical(&captured, &environment));
        assert!(identical(&params, &parameters));
        assert!(identical(&pair_field(&result[1], false).unwrap(), &prior));
        let [wrapper, actual_site, built] = fixed_fields(&body).unwrap();
        assert!(named(&wrapper, "rbel/source-body"));
        assert!(identical(&actual_site, &site));
        assert!(named(&pair_field(&built, true).unwrap(), "do"));
        assert!(identical(&pair_field(&built, false).unwrap(), &body_forms));

        let form = crate::Reader::new("(let saved (let x 'captured (fn (y) (no y) (list x y))) (saved 'supplied))")
            .read_one().unwrap();
        crate::assert_value(&e.evaluate_bel(form).unwrap(), "(captured supplied)");
    }
}

#[cfg(rbel_startup_images)]
pub(in crate::eval) fn install_function_macro_route(e: &Evaluator) {
    if !e.public_function_constructor { return; }
    let Some(Value::Closure(adapter)) = e.globals.get("rbel/reference-canonical-applym") else { return; };
    if adapter.aot.get().is_none() {
        adapter.aot.attach(Some(Plan {
            dependencies: e.compiler_dependencies(), arity: (6, 6), code: try_function_macro_route,
        }), e);
    }
}

#[cfg(rbel_startup_images)]
fn try_function_macro_route(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
    if !e.public_function_constructor || !e.trusted_bundled_dependencies_current() {
        return Ok(None);
    }
    let [target, operands, environment, stack, results, machine] = args else { return Ok(None); };
    if !identical(target, &e.globals["rbel/source-fn"]) {
        if let Some(value) = e.fold_cursor_loop(target, operands, environment, stack, machine) {
            return Ok(Some(dispatch_step(e, "mev", vec![
                stack.clone(), Value::pair(value, results.clone()), machine.clone(),
            ])));
        }
        if e.advance_cursor_prefix(target, operands, environment, stack, machine).is_some() {
            // The same macro still owns the last assignment, exit and return.
            return Ok(Some(dispatch_step(e, "rbel/apply-source-macro", args.to_vec())));
        }
        if e.compiled_literals.get(LITERALS).is_some_and(|case| identical(case, target)) {
            if let Some(step) = try_public_case_selection(e, target, operands, environment, stack, results, machine) {
                return Ok(Some(step));
            }
        }
        return Ok(Some(dispatch_step(e, "rbel/apply-source-macro", args.to_vec())));
    }
    let Some([Value::Nil, globe]) = fixed_fields(machine) else { return Ok(None); };
    let reference = e.globals["rbel/source-fn-shape"].clone();
    let same = Primitive::FastLibrary.call(e, &[symbol("matches-syntax"), target.clone(), reference])?;
    if matches!(same, Value::Nil) {
        return Ok(Some(dispatch_step(e, "rbel/apply-source-macro", args.to_vec())));
    }
    let guard = e.fast_library(&[symbol("canonical-expansion"), stack.clone(), globe])?;
    if matches!(guard, Value::Nil) { return Ok(None); }
    Ok(Some(dispatch_step(e, "rbel/source-fn-handler", vec![
        operands.clone(), environment.clone(), stack.clone(), results.clone(), machine.clone(),
    ])))
}

#[cfg(all(test, rbel_startup_images))]
mod function_macro_route_tests {
    use super::*;

    #[test]
    fn function_macro_route_calls_the_live_handler_with_original_state() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(reference) = &e.globals["rbel/reference-canonical-applym"] else { unreachable!() };
        let plan = reference.aot.get().expect("canonical function macro route");
        let target = e.globals["rbel/source-fn"].clone();
        let parameters = list([symbol("parameter")]);
        let operands = list([parameters, symbol("body")]);
        let environment = list([Value::pair(symbol("captured"), symbol("visible"))]);
        let stack = list([list([list([symbol("waiting")]), Value::Nil])]);
        let prior = list([symbol("prior-result")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let mut args = [target, operands, environment, stack, prior, machine];
        let Some(Step::Call(handler, state)) = (plan.code)(&mut e, &args).unwrap() else { unreachable!() };
        assert!(identical(&handler, &e.globals["rbel/source-fn-handler"]));
        assert!(state.iter().zip(&args[1..]).all(|(actual, expected)| identical(actual, expected)));
        let smark = e.globals["smark"].clone();
        let replaced = list([list([smark, symbol("bind"), Value::pair(symbol("cons"), symbol("other"))]), Value::Nil]);
        args[3] = list([replaced]);
        assert!((plan.code)(&mut e, &args).unwrap().is_none());
        args[0] = symbol("different-live-transformer");
        let Some(Step::Call(fallback, state)) = (plan.code)(&mut e, &args).unwrap() else { unreachable!() };
        assert!(identical(&fallback, &e.globals["rbel/apply-source-macro"]));
        assert!(state.iter().zip(args.iter()).all(|(actual, expected)| identical(actual, expected)));
    }
}

#[cfg(rbel_startup_images)]
pub(in crate::eval) fn install_public_case_selection(e: &mut Evaluator) {
    // The generated entries occupy 0..LITERALS. The image seal runs once,
    // and a later reattachment discards this additional proof.
    if e.compiled_literals.len() == LITERALS {
        if let Some(operator) = canonical_public_case(e) {
            e.compiled_literals.push(operator);
        }
    }
}

#[cfg(rbel_startup_images)]
fn canonical_public_case(e: &mut Evaluator) -> Option<Value> {
    let globe = e.globals.get("globe")?.clone();
    let read = |source| crate::Reader::new(source).read_one().ok();
    let operator = pair_field(&public_binding(e, &symbol("case"), &globe), false).ok()?;
    let authored = read("(lit mac (lit clo nil (expr . args)
        (if (no (cdr args)) (car args)
            (let v (uvar)
              (bquote (let (comma v) (comma expr)
                        (if (= (comma v) (quote (comma (car args))))
                            (comma (cadr args)) (case (comma v) (comma-at (cddr args))))))))))")?;
    if !same_syntax(&authored, &operator) || !protected_syntax(&operator) { return None; }
    let uvar = pair_field(&public_binding(e, &symbol("uvar"), &globe), false).ok()?;
    if !same_syntax(&read("(lit clo nil nil (list vmark))")?, &uvar) || !protected_syntax(&uvar) {
        return None;
    }
    Some(operator)
}

#[cfg(rbel_startup_images)]
#[inline(never)]
fn try_public_case_selection(
    e: &mut Evaluator, operator: &Value, operands: &Value, lexical: &Value,
    stack: &Value, results: &Value, machine: &Value,
) -> Option<Step> {
    if !e.trusted_bundled_dependencies_current() || !identical(e.compiled_literals.get(LITERALS)?, operator)
        || !bounded_macro_spine(operands) {
        return None;
    }
    let [Value::Nil, globe] = fixed_fields(machine)? else { return None; };
    if !identical(&globe, &e.globals["globe"]) || no_location(stack, &e.globals["smark"]) != Some(true) {
        return None;
    }
    let public_forms = pair_field(&public_binding(e, &symbol("forms"), &globe), false).ok()?;
    for name in ["case", "let", "fn", "if", "=", "quote"] {
        let name = symbol(name);
        if !matches!(live_association(&name, lexical.clone())?, Value::Nil)
            || !matches!(public_binding(e, &name, &public_forms), Value::Nil) {
            return None;
        }
    }
    if matches!(e.fast_library(&[symbol("canonical-expansion"), stack.clone(), globe.clone()]).ok()?, Value::Nil)
        || !e.public_leaf_quote || !e.public_function_constructor {
        return None;
    }
    let equality = symbol("=");
    let target = pair_field(&public_binding(e, &equality, &globe), false).ok()?;
    let LiteralCall::Primitive(primitive) = literal_call(&target)? else { return None; };
    if !identical(&equality, &primitive) { return None; }
    let equality = match e.resolve_primitive(&primitive)? {
        Value::Closure(equality) => equality,
        // The compact-aware primitive delegates ordinary atom comparisons to
        // this same closure; this case selector only accepts atomic keys and
        // symbol labels below.
        Value::Primitive(Primitive::CompactEqual) => match e.globals.get("=")? {
            Value::Closure(equality) => equality.clone(),
            _ => return None,
        },
        _ => return None,
    };
    let plan = equality.aot.for_evaluator(e)?;
    if !std::ptr::fn_addr_eq(plan.code, try_binary_equal as Native) { return None; }

    let mut alternatives = pair_field(operands, false).ok()?;
    if !matches!(pair_field(&alternatives, false).ok()?, Value::Pair(_)) { return None; }
    let key = leaf_operand_value(e, &pair_field(operands, true).ok()?, lexical, stack, &globe)?;
    if !matches!(&key, Value::Nil | Value::Symbol(_) | Value::Character(_)) { return None; }
    let marker = pair_field(&public_binding(e, &symbol("vmark"), &globe), false).ok()?;
    if !identical(&marker, &e.globals["vmark"]) { return None; }
    let mut bindings = lexical.clone();
    let mut remaining = 4;
    let arm = loop {
        if matches!(alternatives, Value::Nil) { break Value::Nil; }
        let Value::Pair(link) = alternatives else { return None; };
        let (label, tail) = link.borrow().clone();
        if matches!(tail, Value::Nil) { break label; }
        if remaining == 0 || !matches!(label, Value::Symbol(_)) { return None; }
        remaining -= 1;
        let Value::Pair(arm) = tail else { return None; };
        let fields = arm.borrow();
        // Each authored recursive comparison binds a fresh generated variable.
        // Reflective scope and closures must still see these same kinds of cells.
        bindings = Value::pair(Value::pair(list([marker.clone()]), key.clone()), bindings);
        if identical(&key, &label) { break fields.0.clone(); }
        alternatives = fields.1.clone();
    };
    let site = live_stack_cell(&e.globals["rbel/source-mark"], stack.clone(), &e.globals["smark"])?;
    let site = pair_field(&site, false).ok()?;
    let stack = if matches!(site, Value::Nil) { stack.clone() } else { compiled_source_frame(e, site, stack)? };
    let next = Value::pair(list([arm, bindings]), stack);
    Some(dispatch_step(e, "mev", vec![next, results.clone(), machine.clone()]))
}

#[cfg(all(test, rbel_startup_images))]
mod public_case_selection_tests {
    use super::*;

    #[test]
    fn public_case_selection_keeps_original_arm_scope_source_and_fallbacks() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |source| crate::Reader::new(source).read_one().unwrap();
        let globe = e.globals["globe"].clone();
        let cell = public_binding(&mut e, &symbol("case"), &globe);
        let operator = pair_field(&cell, false).unwrap();
        assert!(e.compiled_literals.get(LITERALS).is_some_and(|expected| identical(expected, &operator)));
        let machine = list([Value::Nil, globe]);
        let key = Value::pair(symbol("key"), symbol("wanted"));
        let lexical = list([key]);
        let source = read("(expansion-site)");
        let stack = compiled_source_frame(&e, source.clone(), &Value::Nil).unwrap();
        let original_arm = list([symbol("join"), symbol("key"), Value::Nil]);
        let operands = list([symbol("key"), symbol("wanted"), original_arm.clone(),
                             symbol("wanted"), read("(err 'duplicate)"), read("(err 'default)")]);
        let results = list([symbol("result-tail")]);
        let Some(Step::Call(mev, state)) =
            try_public_case_selection(&mut e, &operator, &operands, &lexical, &stack, &results, &machine)
        else { panic!("canonical public case declined"); };
        assert!(identical(&mev, &e.globals["mev"]));
        let [arm, captured] = fixed_fields(&pair_field(&state[0], true).unwrap()).unwrap();
        assert!(identical(&arm, &original_arm));
        assert!(identical(&pair_field(&captured, false).unwrap(), &lexical));
        let binding = pair_field(&captured, true).unwrap();
        assert!(named(&pair_field(&binding, false).unwrap(), "wanted"));
        let [marker] = fixed_fields(&pair_field(&binding, true).unwrap()).unwrap();
        assert!(identical(&marker, &e.globals["vmark"]));
        assert!(identical(&state[1], &results) && identical(&state[2], &machine));
        let effective = e.runtime_call("rbel/stack-source", vec![pair_field(&state[0], false).unwrap()]).unwrap();
        assert!(identical(&effective, &source));

        for helper in ["case", "let", "fn", "if", "=", "quote"] {
            let shadowed = Value::pair(Value::pair(symbol(helper), Value::Nil), lexical.clone());
            assert!(try_public_case_selection(&mut e, &operator, &operands, &shadowed, &stack, &results, &machine).is_none());
        }
        let computed = read("((err 'computed) wanted 'taken 'default)");
        assert!(try_public_case_selection(&mut e, &operator, &computed, &lexical, &stack, &results, &machine).is_none());
        let dotted = read("(key wanted 'taken . invalid)");
        assert!(try_public_case_selection(&mut e, &operator, &dotted, &lexical, &stack, &results, &machine).is_none());
        let example = read("(let x (join 'old nil) (let tag 'wanted (list (case tag wanted (xar x 'new) wanted (err 'duplicate) (err 'default)) (car x))))");
        crate::assert_value(&e.evaluate_bel(example).unwrap(), "(new new)");

        let reflective = || read("(let caller 'kept (case 'wanted missing (err 'unselected) wanted (list (cdr (car scope)) (cdr (cadr scope)) (cdr (caddr scope))) 'default))");
        let actual = e.evaluate_bel(reflective()).unwrap();
        let saved = e.compiled_literals.pop().unwrap();
        let reference = e.evaluate_bel(reflective()).unwrap();
        e.compiled_literals.push(saved);
        assert!(same_syntax(&actual, &reference));
        crate::assert_value(&actual, "(wanted wanted kept)");
    }
}

#[cfg(all(test, rbel_startup_images))]
mod direct_traversal_controls {
    use super::*;
    use super::super::Scope;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    // Use the original descriptor in another evaluator with its own
    // transformer. No watched Bel source or global binding is edited here.
    pub(super) fn replace_conditional(e: &Evaluator, name: &str, offset: u64) {
        fn conditional(value: &Value, depth: usize) -> Option<Rc<crate::Pair>> {
            let depth = depth.checked_sub(1)?;
            let Value::Pair(pair) = value else { return None };
            let fields = pair.borrow();
            if identical(&fields.0, &symbol("if")) { return Some(pair.clone()); }
            conditional(&fields.0, depth).or_else(|| conditional(&fields.1, depth))
        }
        let Value::Closure(owner) = &e.globals[name] else { unreachable!() };
        let site = conditional(&owner.body, 24).unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let descriptor = e.globals["if"].clone();
        let other = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
        let registry = Value::pair(Value::pair(symbol("bootstrap-expand-if"), other),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), descriptor.clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        assert!(peer.expansion_revision < e.expansion_revision);
        let invoke = |peer: &mut Evaluator| peer.eval(Value::Pair(site.clone()), &Scope::default(), 0);
        assert!(matches!(invoke(&mut peer), Ok(Value::Nil)));
        while peer.expansion_revision < e.expansion_revision + offset {
            peer.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        assert!(matches!(invoke(&mut peer), Ok(Value::Nil)));
        let cache = site.host_expansion.borrow();
        let entry = cache.as_ref().unwrap();
        assert_eq!(entry.revision, e.expansion_revision + offset);
        assert!(identical(&entry.callable, &descriptor) && matches!(entry.form, Value::Nil));
    }


    fn direct_call(name: &str, offset: Option<u64>, cross_now: bool, native: bool) -> (bool, bool) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        let Value::Closure(owner) = e.globals[name].clone() else { unreachable!() };
        let (left, right, displaced) = match name {
            "some" => (e.globals["no"].clone(), read("(nil)"), "some"),
            "reduce" => (e.globals["join"].clone(), read("(a b c)"), "reduce"),
            "append" => (read("(a)"), read("(b)"), "append"),
            "list" => (symbol("a"), symbol("b"), "append"),
            _ => unreachable!(),
        };
        let arguments = || vec![left.clone(), right.clone()];
        if !native {
            owner.aot.take();
            // A compiled list may eliminate append altogether. Restore both
            // bodies to compare with the ordinary nested call.
            if name == "list" {
                let Value::Closure(target) = &e.globals["append"] else { unreachable!() };
                target.aot.take();
            }
        }
        let invoke = |e: &mut Evaluator| {
            let result = e.runtime_call(name, arguments()).unwrap();
            if matches!(result, Value::Nil) { return false; }
            match name {
                "some" => assert!(identical(&result, &right)),
                "reduce" => crate::assert_value(&result, "(a b . c)"),
                _ => crate::assert_value(&result, "(a b)"),
            }
            true
        };
        assert!(invoke(&mut e));
        if let Some(offset) = offset {
            replace_conditional(&e, displaced, offset);
            assert!(!e.private_controls_current());
        }
        let first = !cross_now && invoke(&mut e);
        e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        (first, invoke(&mut e))
    }

    fn literal_box(site: &str, offset: Option<u64>, skip: bool, native: bool) -> (String, String) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        let Value::Closure(owner) = e.globals["applylit"].clone() else { unreachable!() };
        assert!(owner.aot.for_evaluator(&e).is_some());
        if !native { owner.aot.take(); }
        let globe = e.globals["globe"].clone();
        let target = cdr(&e.public_cell(&symbol("no"), &globe).unwrap()).unwrap();
        let operands = list([Value::Nil]);
        let machine = list([Value::Nil, globe.clone()]);
        let arguments = || vec![target.clone(), operands.clone(), Value::Nil, Value::Nil, Value::Nil, machine.clone()];
        let invoke = |e: &mut Evaluator| match e.runtime_call("applylit", arguments()) {
            Ok(Value::Nil) => String::from("nil"),
            Ok(Value::Symbol(name)) => name.to_string(),
            Ok(value) => format!("value {:?}",value.type_name()),
            Err(message) => format!("error {message}"),
        };
        // Prove that the target enters the successful bridge, then use the
        // same arguments on both sides of the contrast.
        let fast = Primitive::FastLibrary.call(&mut e, &[target.clone(), operands.clone(), Value::Nil, globe]).unwrap();
        crate::assert_value(&fast, "(t)");
        assert_eq!(invoke(&mut e), "t");
        if let Some(offset) = offset { replace_conditional(&e, site, offset); }
        let before = if skip { String::from("skipped") } else { invoke(&mut e) };
        e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        (before, invoke(&mut e))
    }

    #[test]
    fn applylit_boxes_with_the_live_constructor() {
        let e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        for site in ["reduce", "append", "some"] {
            for (offset, skip) in [(None, false), (Some(0), false), (Some(1), true), (Some(1), false)] {
                let ordinary = literal_box(site, offset, skip, false);
                let native = literal_box(site, offset, skip, true);
                assert_eq!(native, ordinary, "{site} {offset:?} {skip}");
            }
        }
    }

    #[derive(Clone, Copy, Debug, Eq, PartialEq)]
    enum Edit { Before, Inside, After }

    struct Probe {
        call: Native,
        site: Rc<crate::source::Source>,
        effect: Value,
        inside: bool,
        entries: usize,
    }
    thread_local! {
        static OBSERVE_ATOM: std::cell::RefCell<Option<Probe>> = const { std::cell::RefCell::new(None) };
    }

    // Instrument one real library entry. Run the original target even in
    // the effectful case, and never change the dispatcher's result shape.
    fn observe_atom(e: &mut Evaluator, args: &[Value]) -> Result<Option<Step>> {
        let (target, write) = OBSERVE_ATOM.with_borrow_mut(|state| {
            let probe = state.as_mut().unwrap();
            let selected = matches!(args, [v] if named(v, "bridge-input"));
            if selected {
                probe.entries += 1;
                assert!(e.source().is_some_and(|site| Rc::ptr_eq(&site, &probe.site)));
            }
            (probe.call, (selected && probe.inside).then(|| probe.effect.clone()))
        });
        if let Some(log) = write { effect(e, &log); }
        target(e, args)
    }

    fn effect(e: &mut Evaluator, log: &Value) {
        let update = Value::pair(symbol("once"), cdr(log).unwrap());
        e.runtime_call("xdr", vec![log.clone(), update]).unwrap();
    }

    fn boxed_call(control: &str, offset: u64, edit: Edit, compiled: bool) -> (String, usize) {
        use crate::source::{Source, SourceSite};
        let mut e = Evaluator::for_stdin_document().unwrap();
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        let Value::Closure(dispatch) = e.globals["applylit"].clone() else { unreachable!() };
        let Value::Closure(closure) = e.globals["atom"].clone() else { unreachable!() };
        let original = closure.aot.for_evaluator(&e).unwrap();
        let globe = e.globals["globe"].clone();
        let target = cdr(&e.public_cell(&symbol("atom"), &globe).unwrap()).unwrap();
        let operands = list([symbol("bridge-input")]);
        let args = vec![target, operands, Value::Nil, Value::Nil, read("(prior)"), list([Value::Nil, globe])];
        crate::assert_value(&e.runtime_call("applylit", args.clone()).unwrap(), "t");
        let owner = Evaluator::for_stdin_document().unwrap();
        assert!(dispatch.aot.for_evaluator(&e).is_some());
        assert!(dispatch.aot.for_evaluator(&owner).is_none());
        if !compiled { dispatch.aot.take(); }
        if control != "owner" { replace_conditional(&e, control, offset); }
        let log = read("(seen)");
        let start = e.expansion_revision;
        let site = Rc::new(Source::Bundled("rbel.rbel.md"));
        let expression = read("(atom bridge-input)").with_source(Rc::new(SourceSite {
            file: Some(site.clone()), line: Some(31),
        }));
        OBSERVE_ATOM.with_borrow_mut(|state| *state = Some(Probe {
            call: original.code, site, effect: log.clone(), inside: edit == Edit::Inside, entries: 0,
        }));
        closure.aot.set(Some(Plan { code: observe_atom, ..original }));
        if edit == Edit::Before { effect(&mut e, &log); }
        let previous = e.source();
        let action = Step::Call(Value::Closure(dispatch), args);
        let result = e.run_step(Step::AtSource { source: expression, action: Box::new(action) },
                                &Scope::default(), 0);
        assert!(e.source() == previous);
        if edit == Edit::After { effect(&mut e, &log); }
        closure.aot.set(Some(original));
        let count = OBSERVE_ATOM.with_borrow_mut(|state| state.take().unwrap().entries);
        assert_eq!(e.expansion_revision, start + 1, "{control} {offset} {edit:?} {compiled} {count}");
        crate::assert_value(&log, "(seen once)");
        let result = match result {
            Ok(Value::Nil) => "nil".to_owned(),
            Ok(Value::Symbol(name)) => name.to_string(),
            Ok(value) => panic!("unexpected {}", value.type_name()),
            Err(error) => format!("error {error}"),
        };
        (result, count)
    }

    #[test]
    fn applylit_constructor_matrix() {
        let e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        for (control, offset, edit) in [
            ("owner", 0, Edit::Inside), ("some", 0, Edit::Inside), ("append", 0, Edit::Inside),
            ("reduce", 0, Edit::After), ("reduce", 0, Edit::Inside), ("reduce", 0, Edit::Before),
            ("reduce", 1, Edit::Before), ("reduce", 1, Edit::Inside), ("reduce", 1, Edit::After),
        ] {
            let ordinary = boxed_call(control, offset, edit, false);
            let compiled = boxed_call(control, offset, edit, true);
            let expected = match (control, offset, edit) {
                ("reduce", 0, Edit::After) | ("reduce", 1, Edit::Before) => "nil",
                _ => "t",
            };
            assert_eq!(ordinary, (expected.to_string(), 1), "{control} {offset} {edit:?}");
            assert_eq!(compiled, ordinary, "{control} {offset} {edit:?}");
        }
    }

    // The generated reader helper returns (list status detail nil).
    // Compare with the same compiled list and append but no outer plan.
    fn constructor_call(name: &str, site: &str, offset: Option<u64>, cross_now: bool, native: bool) -> (bool, bool) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        let Value::Closure(owner) = e.globals[name].clone() else { unreachable!() };
        assert!(owner.aot.for_evaluator(&e).is_some(), "{name}");
        if !native { owner.aot.take(); }
        let invoke = |e: &mut Evaluator| {
            let result = e.runtime_call(name, vec![symbol("a"), symbol("b")]).unwrap();
            if matches!(result, Value::Nil) { return false; }
            crate::assert_value(&result, "(a b nil)");
            true
        };
        assert!(invoke(&mut e));
        if let Some(offset) = offset {
            replace_conditional(&e, site, offset);
            assert!(!e.private_controls_current());
            assert_eq!(e.list_controls_current(), site == "some", "{site}");
        }
        let first = !cross_now && invoke(&mut e);
        e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        (first, invoke(&mut e))
    }

    #[test]
    fn generated_reader_constructor_respects_shared_list_dependencies() {
        let e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        for (name, site) in [("rbel/reader-error", "append"), ("rbel/reader-error", "reduce"),
                             ("rbel/reader-error", "some")] {
            for (offset, cross_now) in [(None, false), (Some(0), false), (Some(1), true), (Some(1), false)] {
                let ordinary = constructor_call(name, site, offset, cross_now, false);
                let compiled = constructor_call(name, site, offset, cross_now, true);
                let expected = match (site, offset, cross_now) {
                    ("some", _, true) => (false, true),
                    ("some", _, _) | (_, None, _) | (_, Some(1), false) => (true, true),
                    (_, Some(0), false) => (false, true),
                    (_, Some(1), true) => (false, false),
                    _ => unreachable!(),
                };
                assert_eq!(ordinary, expected, "{site} {offset:?} {cross_now}");
                assert_eq!(compiled, ordinary, "{site} {offset:?} {cross_now}");
            }
        }
    }

    #[test]
    fn generated_reader_open_rechecks_a_second_peer_through_reader_more() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        for name in ["rbel/reader-open", "rbel/reader-more"] {
            let Value::Closure(target) = &e.globals[name] else { unreachable!() };
            assert!(target.aot.for_evaluator(&e).is_some());
        }
        // Reader-open emits a direct call to reader-more. Only the latter
        // contains a list expression. Neither name is changed by the peer.
        let call = |e: &mut Evaluator| e.runtime_call("rbel/reader-open", vec![
            symbol("input"), read("(old)"), read("(budget tail)"), symbol("frame"),
        ]).unwrap();
        let expected = "(more (input (frame old) (tail) nil))";
        crate::assert_value(&call(&mut e), expected);
        replace_conditional(&e, "some", 0);
        assert!(e.list_controls_current());
        crate::assert_value(&call(&mut e), expected);
        replace_conditional(&e, "append", 0);
        assert!(!e.list_controls_current());
        assert!(matches!(call(&mut e), Value::Nil));
        e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        crate::assert_value(&call(&mut e), expected);
    }

    fn compare(name: &str) {
        let e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        let Value::Closure(owner) = &e.globals[name] else { unreachable!() };
        assert!(owner.aot.for_evaluator(&e).is_some());
        for (offset, cross_now, expected) in [
            (None, false, (true, true)),
            (Some(0), false, (false, true)),
            (Some(1), true, (false, false)),
            (Some(1), false, (true, true)),
        ] {
            let ordinary = direct_call(name, offset, cross_now, false);
            let compiled = direct_call(name, offset, cross_now, true);
            assert_eq!(ordinary, expected);
            assert_eq!(compiled, ordinary);
        }
    }

    #[test]
    fn some_no_one_preserves_displaced_shared_controls() { compare("some"); }

    #[test]
    fn append_preserves_displaced_shared_controls() { compare("append"); }

    #[test]
    fn list_preserves_displaced_append_controls() { compare("list"); }

    #[test]
    fn counted_return_rechecks_displaced_reducer_and_restores_each_live_argument() {
        use super::super::{Continuation, Frame, Machine};
        for pending in 0..=2 {
            let mut e = Evaluator::for_stdin_document().unwrap();
            if !e.stable_embedded_printer_spelling() { return; }
            for _ in 0..5 {
                e.runtime_call("xar", vec![read("(old)"), symbol("new")]).unwrap();
            }
            let constructor = e.globals["cons"].clone();
            let outer = Frame {
                continuation: Continuation::Arguments {
                    callable: Value::Primitive(Primitive::Join),
                    operands: vec![symbol("outer"), Value::Nil], index: 1,
                },
                scope: Rc::default(), depth: 3,
            };
            let mut machine = Machine {
                frames: vec![outer], operand_buffers: None, scope: Rc::default(), depth: 4,
            };
            replace_conditional(&e, "reduce", pending);
            assert!(!e.private_controls_current());
            for _ in 0..pending {
                e.runtime_call("xar", vec![read("(old)"), symbol("new")]).unwrap();
            }
            let revision = e.expansion_revision;
            let step = counted::finish(&e, &mut machine, constructor.clone(),
                vec![symbol("a"), symbol("b")], symbol("tail"));
            assert_eq!((machine.frames.len(), machine.depth), (3, 6));
            for (i, frame) in machine.frames[1..].iter().enumerate() {
                let Continuation::Arguments { callable, operands, index: 1 } = &frame.continuation
                    else { panic!("lost pending argument {i}") };
                assert!(identical(callable, &constructor));
                assert!(identical(&operands[0], &symbol(["a", "b"][i])));
                assert_eq!(frame.depth, 4 + i);
            }
            let result = e.run_machine(step, machine).unwrap();
            crate::assert_value(&result, "(outer)");
            assert_eq!(e.expansion_revision, revision);
        }
    }

    #[test]
    fn reduce_join_preserves_displaced_shared_controls() { compare("reduce"); }
}

#[cfg(all(test, rbel_startup_images))]
mod unary_expression_tests {
    use super::*;
    use super::super::function_observer;

    fn source(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn hits() -> usize { UNARY_READS.replace(0) }
    fn enabled() -> bool { !PRIVATE_READS.is_empty() && std::env::var_os("RBEL_AOT_DISABLE").is_none() }

    #[test]
    fn unary_expression_observes_live_aliased_inputs_and_nested_predicates() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        let xs = source("(first nil held)");
        let tail = cdr(&xs).unwrap();
        let held = cdr(&tail).unwrap();
        scope.insert("xs".into(), xs);
        scope.insert("held".into(), held.clone());
        scope.insert("negate".into(), e.globals["no"].clone());
        let form = source("(rbel-branch (negate (cadr xs)) held (err 'unexpected))");
        hits();
        assert!(identical(&e.eval(form, &scope, 0).unwrap(), &held));
        assert_eq!(hits(), 2);
        peer.runtime_call("xar", vec![tail, symbol("changed")]).unwrap();
        let form = source("(join (negate (cadr xs)) (cddr xs))");
        let value = e.eval(form, &scope, 0).unwrap();
        crate::assert_value(&value, "(nil held)");
        assert!(identical(&cdr(&value).unwrap(), &held));
        assert_eq!(hits(), 3);
    }

    #[test]
    fn unary_expression_preserves_effect_and_error_order_and_depth() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        let cell = source("(before)");
        scope.insert("cell".into(), cell.clone());
        let before = e.expansion_revision;
        let form = source("(rbel-branch (no (xar cell 'once)) (err 'unexpected) cell)");
        hits();
        assert!(identical(&e.eval(form, &scope, 0).unwrap(), &cell));
        crate::assert_value(&cell, "(once)");
        assert_eq!(e.expansion_revision, before + 1);
        assert_eq!(hits(), 0);
        let bad = source("(rbel-branch (no (cadr t)) (xar cell 'bad) (xar cell 'bad))");
        assert_eq!(e.eval(bad, &scope, 0).err().as_deref(), Some("expected a pair"));
        assert_eq!(hits(), 1);
        crate::assert_value(&cell, "(once)");
        for depth in [1900, 2047] {
            let form = source("(rbel-branch (no nil) cell (err 'unexpected))");
            let result = e.eval(form, &scope, depth);
            if depth == 1900 {
                assert!(identical(&result.unwrap(), &cell));
            } else {
                assert_eq!(result.err().as_deref(), Some("bootstrap evaluation depth exceeded"));
            }
            assert_eq!(hits(), 0);
        }
        let wrong = source("(rbel-branch (no nil nil) t nil)");
        assert_eq!(e.eval(wrong, &scope, 0).err().as_deref(), Some("invalid bootstrap argument list"));
        assert_eq!(hits(), 0);
    }

    #[test]
    fn unary_expression_respects_observation_shadowing_and_reattachment() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        scope.insert("x".into(), source("(yes)"));
        let form = source("(rbel-branch (no x) 'left 'right)");
        hits();
        crate::assert_value(&e.eval(form.clone(), &scope, 0).unwrap(), "right");
        assert_eq!(hits(), 1);
        let mut shadow = scope.clone();
        shadow.insert("no".into(), Value::Primitive(Primitive::Car));
        crate::assert_value(&e.eval(form.clone(), &shadow, 0).unwrap(), "left");
        assert_eq!(hits(), 0);
        {
            let _session = function_observer::EvaluationScope::enter(&e.profile_control);
            function_observer::interactive_start(&e, Value::Nil).unwrap();
            function_observer::refresh(&e);
            assert!(function_observer::active());
            crate::assert_value(&e.eval(form.clone(), &scope, 0).unwrap(), "right");
            assert_eq!(hits(), 0);
            function_observer::interactive_stop(&e).unwrap();
        }
        let shared = e.globals["no"].clone();
        peer.globals.insert("no".into(), shared.clone());
        peer.activate_bundled_compiler(false);
        let Value::Closure(closure) = shared else { unreachable!() };
        assert!(closure.aot.for_evaluator(&peer).is_some());
        assert!(closure.aot.for_evaluator(&e).is_none());
        crate::assert_value(&e.eval(form, &scope, 0).unwrap(), "right");
        assert_eq!(hits(), 0);
    }

    #[test]
    fn unary_expression_respects_a_shared_control_fill() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let form = source("(rbel-branch (no t) 'wrong 'ok)");
        hits();
        crate::assert_value(&e.runtime_form(form.clone()).unwrap(), "ok");
        assert_eq!(hits(), 1);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        while peer.expansion_revision <= e.expansion_revision {
            peer.runtime_call("xar", vec![source("(unused)"), symbol("new")]).unwrap();
        }
        let helper = e.globals["bootstrap-case-select"].clone();
        assert!(e.private_controls_current());
        peer.call(helper, vec![source("(key arm default)"), symbol("alternatives")],
            &Scope::default(), 0).unwrap();
        drop(peer);
        assert!(!e.private_controls_current());
        for reattach in [false, true] {
            if reattach { e.activate_bundled_compiler(false); }
            assert!(!e.private_controls_current());
            hits();
            crate::assert_value(&e.runtime_form(form.clone()).unwrap(), "ok");
            assert_eq!(hits(), 0);
        }
    }

    #[test]
    fn unary_expression_follows_peer_changes_to_the_attached_source() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let form = source("(rbel-branch (no t) 'changed 'initial)");
        hits();
        crate::assert_value(&e.runtime_form(form.clone()).unwrap(), "initial");
        assert_eq!(hits(), 1);
        let Value::Closure(negation) = &e.globals["no"] else { unreachable!() };
        let last = cdr(&cdr(&negation.body).unwrap()).unwrap();
        peer.runtime_call("xar", vec![last, symbol("x")]).unwrap();
        assert!(negation.aot.for_evaluator(&e).is_none());
        crate::assert_value(&e.runtime_form(form).unwrap(), "changed");
        assert_eq!(hits(), 0);
    }
}
