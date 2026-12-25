//! Pure public closures lowered at the library call boundary. All public
//! dependencies are checked before entry; unsupported syntax stays in Bel.
use super::*;
use std::collections::{HashMap, HashSet, VecDeque};
#[cfg(rbel_startup_images)]
#[path = "dependency_limits.rs"]
mod dependency_limits;

type Key = (Vec<PatternToken>, usize, Vec<Rc<str>>, Vec<PatternToken>);

#[derive(Default)]
pub(super) struct Regions {
    templates: HashMap<Key, Template>,
    #[cfg(rbel_startup_images)]
    limits: VecDeque<dependency_limits::Limit>,
    #[cfg(rbel_startup_images)]
    pending: Vec<TemplateChange>,
    observed_syntax_revision: Option<u64>,
    order: VecDeque<Key>,
    host_references: HashMap<usize, u8>,
    bridge_rows: Option<((CompilerDependencies, u64), Value)>,
    guarded_plus: Option<Value>,
    pub(super) host_if: Option<Value>,
}

// A cold template lookup also resolves primitives. Keeping its template
// after a speculative decline would silently omit those resolutions when
// Bel retries the same call. Restore both replacements and FIFO evictions.
#[cfg(rbel_startup_images)]
struct TemplateChange {
    key: Key,
    previous: Option<Template>,
    evicted: Option<(Key, Template)>,
}

#[cfg(rbel_startup_images)]
impl Evaluator {
    pub(in crate::eval) fn finish_region_attempt(&mut self, keep: bool) {
        let regions = &mut self.library.regions;
        if keep {
            regions.pending.clear();
            return;
        }
        while let Some(TemplateChange { key, previous, evicted }) = regions.pending.pop() {
            if let Some(entry) = previous {
                regions.templates.insert(key, entry);
            } else {
                regions.templates.remove(&key);
                let last = regions.order.pop_back();
                debug_assert!(last.as_ref() == Some(&key));
            }
            if let Some((old, entry)) = evicted {
                regions.order.push_front(old.clone());
                regions.templates.insert(old, entry);
            }
        }
    }
}

// Library reattachment may follow a live host binding change. Trust only
// the bundled descriptor whose registry entry is the verified transformer.
pub(super) fn trusted_host_if(globals: &GlobalBindings) -> Option<Value> {
    let (callable, registered) = resolve_static_macro(globals, "if", "bootstrap-expand-if")?;
    let expected = globals.get("bootstrap-expand-if")?;
    identical(&registered, expected).then_some(callable)
}

pub(super) fn resolve_static_macro(
    globals: &GlobalBindings, binding: &str, primitive: &str,
) -> Option<(Value, Value)> {
    let callable = globals.get(binding)?;
    let fields = bounded_list(callable.clone(), 3)?;
    let [literal, tag, transformer] = fields.as_slice() else {
        return None;
    };
    if !identical(literal, &symbol("lit")) || !identical(tag, &symbol("static-mac")) {
        return None;
    }
    let descriptor = bounded_list(transformer.clone(), 3)?;
    let [literal, tag, name] = descriptor.as_slice() else {
        return None;
    };
    if !identical(literal, &symbol("lit"))
        || !identical(tag, &symbol("prim"))
        || !matches!(name, Value::Symbol(name) if name.as_ref() == primitive)
    {
        return None;
    }
    let registry = bounded_list(globals.get("bootstrap-primitives")?.clone(), 1024)?;
    let registered = registry.into_iter().find_map(|entry| {
        let Value::Pair(cell) = entry else {
            return None;
        };
        let fields = cell.borrow();
        identical(&fields.0, name).then(|| fields.1.clone())
    })?;
    Some((callable.clone(), registered))
}

#[derive(Clone, Hash, PartialEq, Eq)]
enum PatternToken {
    Nil,
    Name(Rc<str>),
    Character(char),
    Identity(usize),
    Quoted,
    Literal,
    Open,
    Close,
}
// Read-only cdr walks have one successor. Compare against a checkpoint
// at each power of two (Brent) instead of hashing every visited address.
// Never use this for general graphs or callbacks with observable effects.
#[derive(Default)]
pub(in super::super) struct Spine {
    checkpoint: Option<*const crate::Pair>,
    index: usize,
}

impl Spine {
    pub(in super::super) fn advance(&mut self, cell: &Rc<crate::Pair>) -> Option<()> {
        let ptr = Rc::as_ptr(cell);
        if self.checkpoint == Some(ptr) { return None; }
        self.index = self.index.checked_add(1)?;
        if self.index.is_power_of_two() { self.checkpoint = Some(ptr); }
        Some(())
    }
}

pub(in super::super) fn bounded_list(mut value: Value, budget: usize) -> Option<Vec<Value>> {
    let mut values = Vec::new();
    let mut seen = Spine::default();
    while let Value::Pair(pair) = value {
        if values.len() == budget {
            return None;
        }
        seen.advance(&pair)?;
        let fields = pair.borrow();
        values.push(fields.0.clone());
        value = fields.1.clone();
    }
    matches!(value, Value::Nil).then_some(values)
}
fn pattern_key(value: &Value, out: &mut Vec<PatternToken>, fuel: &mut usize) -> Option<()> {
    *fuel = fuel.checked_sub(1)?;
    match value {
        Value::Nil => out.push(PatternToken::Nil),
        Value::Symbol(name) => out.push(PatternToken::Name(name.clone())),
        Value::Character(c) => out.push(PatternToken::Character(*c)),
        Value::Pair(pair) => {
            let fields = pair.borrow();
            if identical(&fields.0, &symbol("quote")) {
                let parts = bounded_list(fields.1.clone(), 2)?;
                if parts.len() != 1 {
                    return None;
                }
                out.push(PatternToken::Quoted);
                if matches!(&parts[0], Value::Pair(_)) {
                    out.push(PatternToken::Identity(address(&parts[0])));
                } else {
                    pattern_key(&parts[0], out, fuel)?;
                }
                return Some(());
            }
            if identical(&fields.0, &symbol("lit"))
                || bounded_list(value.clone(), 256).is_some_and(|parts| {
                    !parts.is_empty() && parts.iter().all(|v| matches!(v, Value::Character(_)))
                })
            {
                out.push(PatternToken::Literal);
                out.push(PatternToken::Identity(Rc::as_ptr(pair) as usize));
                return Some(());
            }
            out.push(PatternToken::Open);
            pattern_key(&fields.0, out, fuel)?;
            pattern_key(&fields.1, out, fuel)?;
            out.push(PatternToken::Close);
        }
        _ => return None,
    }
    Some(())
}
struct Template {
    _syntax: Value,
    dependencies: Vec<(Rc<str>, Value)>,
    syntax_revision: (u64, u64),
    referenced: u8,
    target: Option<Value>,
    dispatched: bool,
    bridges: Value,
    callees: Vec<Rc<str>>,
}

// Preparation is per activation. It never enters the reusable template cache.
// Existing walkers/lowering also have their own per-proof bounds.
struct Preparation {
    checked_root: Option<Value>,
    remaining: usize,
    active: HashSet<usize>,
    proved: HashMap<usize, Value>,
}
impl Preparation {
    fn new() -> Self {
        Self {
            checked_root: None,
            remaining: 32,
            active: HashSet::new(),
            proved: HashMap::new(),
        }
    }
}

fn address(value: &Value) -> usize {
    if let Value::Pair(pair) = value {
        Rc::as_ptr(pair) as usize
    } else {
        0
    }
}
fn quote(value: Value) -> Value {
    list([symbol("quote"), value])
}
fn branch(test: Value, yes: Value, no: Value) -> Value {
    list([symbol("rbel-branch"), test, yes, no])
}

struct Admission;
impl Admission {
    fn names(
        pattern: &Value,
        names: &mut Vec<Rc<str>>,
        fuel: &mut usize,
        marker: &Value,
    ) -> Option<()> {
        *fuel = fuel.checked_sub(1)?;
        match pattern {
            Value::Nil => Some(()),
            Value::Symbol(name)
                if !matches!(name.as_ref(), "t" | "o" | "nil")
                    && !name.starts_with("rbel-region-")
                    && !name.starts_with("rbel-compiled-")
                    && !names.contains(name) =>
            {
                names.push(name.clone());
                Some(())
            }
            Value::Pair(pair) => {
                let (head, tail) = pair.borrow().clone();
                if identical(&head, marker)
                    || identical(&head, &symbol("t"))
                    || identical(&head, &symbol("lit"))
                {
                    return None;
                }
                if identical(&head, &symbol("o")) {
                    let fields = bounded_list(tail, 3)?;
                    if !(1..=2).contains(&fields.len()) {
                        return None;
                    }
                    return Self::names(&fields[0], names, fuel, marker);
                }
                Self::names(&head, names, fuel, marker)?;
                Self::names(&tail, names, fuel, marker)
            }
            _ => None,
        }
    }
}

// Guards retain values only for names in code, and follow closed loaded
// functions. Quoted payloads are shared values, not executable syntax.
pub(super) fn dynamic_flag(name: &str) -> u8 {
    match name {
        "err" => 1,
        "lock" => 2,
        "ins" | "bel/ins" => 4,
        "outs" | "bel/outs" => 8,
        _ => 0,
    }
}

fn canonical_references(e: &mut Evaluator, target: &Value) -> u8 {
    let Value::Closure(closure) = target else {
        return 0;
    };
    let key = Rc::as_ptr(closure) as usize;
    if let Some(flags) = e.library.regions.host_references.get(&key) {
        return *flags;
    }
    let flags = host_references(e, target);
    e.library.regions.host_references.insert(key, flags);
    flags
}

// Canonical targets use the existing library contract, including public-shaped
// results and pure decline. Read host callees transitively as well, so an
// allowed dynamic name is never hidden by a public/native call boundary.
fn host_references(e: &Evaluator, target: &Value) -> u8 {
    let mut names = 0u8;
    let mut pending = vec![(target.clone(), true)];
    let mut pairs = HashSet::new();
    let mut closures = HashSet::new();
    let mut budget = 16384usize;
    while let Some((value, expression)) = pending.pop() {
        if budget == 0 {
            return 15;
        }
        budget -= 1;
        match value {
            Value::Closure(closure) if closures.insert(Rc::as_ptr(&closure)) => {
                pending.extend([
                    (closure.parameters.clone(), false),
                    (closure.body.clone(), true),
                ]);
                for (name, _) in closure.lexical.local_pair.iter().flatten() {
                    names |= dynamic_flag(name);
                }
                for name in closure.lexical.other_locals.keys() {
                    names |= dynamic_flag(name);
                }
                pending.extend(
                    closure
                        .lexical
                        .local_pair
                        .iter()
                        .flatten()
                        .filter(|(_, v)| matches!(v, Value::Closure(_)))
                        .map(|(_, v)| (v.clone(), true)),
                );
                pending.extend(
                    closure
                        .lexical
                        .other_locals
                        .values()
                        .filter(|v| matches!(v, Value::Closure(_)))
                        .cloned()
                        .map(|v| (v, true)),
                );
            }
            Value::Symbol(name) => {
                names |= dynamic_flag(&name);
                if let Some(Value::Closure(c)) = e.globals.get(&name) {
                    pending.push((Value::Closure(c.clone()), true));
                }
            }
            Value::Pair(pair) if pairs.insert((Rc::as_ptr(&pair), expression)) => {
                let fields = pair.borrow();
                if !expression {
                    pending.extend([(fields.0.clone(), false), (fields.1.clone(), false)]);
                    continue;
                }
                if identical(&fields.0, &symbol("quote")) || identical(&fields.0, &symbol("lit")) {
                    continue;
                }
                // Only the proved private Error callee is not a public read.
                // Every operand remains scanned: it can read dynamic values
                // or invoke another helper before Error is reached. Any error
                // causes the outer pure region to replay the original call.
                // Parameters, lexical captures and binding names remain reads,
                // so a shadowed err callee still forces deoptimization.
                let private_error = identical(&fields.0, &symbol("err"))
                    && matches!(
                        e.globals.get("err"),
                        Some(Value::Primitive(Primitive::Error))
                    );
                let Some(arguments) = bounded_list(fields.1.clone(), 128) else {
                    return 15;
                };
                if matches!(&fields.0,Value::Symbol(n) if matches!(n.as_ref(),"fn"|"rbel-closure"))
                    && arguments.len() >= 2
                {
                    pending.push((arguments[0].clone(), false));
                    pending.extend(arguments[1..].iter().cloned().map(|v| (v, true)));
                } else {
                    if !private_error {
                        pending.push((fields.0.clone(), true));
                    }
                    // A macro receives syntax, not evaluated arguments. Unknown
                    // operand positions stay structural and conservative;
                    // in particular a binding list headed by err is not an
                    // executable private Error application.
                    let expression_arguments = match &fields.0 {
                        Value::Symbol(name) => e.globals.get(name).is_none_or(|value| {
                            if e.library
                                .regions
                                .host_if
                                .as_ref()
                                .is_some_and(|expected| identical(value, expected))
                            {
                                return true;
                            }
                            !matches!(bounded_list(value.clone(), 4).as_deref(),
                                Some([Value::Symbol(lit), Value::Symbol(tag), _])
                                    if lit.as_ref() == "lit"
                                        && matches!(tag.as_ref(), "mac" | "static-mac"))
                        }),
                        _ => true,
                    };
                    pending.extend(
                        arguments
                            .into_iter()
                            .map(|value| (value, expression_arguments)),
                    );
                }
            }
            _ => {}
        }
    }
    names
}

// Public error calls may only fail a pure speculation. The original evaluator
// replays the call, including its live dynamic handler, after that decline.
fn canonical_public_error(e: &Evaluator, public: &Value) -> bool {
    let Some(target) = e.globals.get("err") else { return false };
    matches!(target, Value::Primitive(Primitive::Error))
        && base::aot::same_syntax(
            public,
            &list([symbol("lit"), symbol("prim"), symbol("err")]),
        )
        && e.globals.get("bootstrap-primitives")
            .and_then(|registry| symbol_bindings(registry.clone()))
            .and_then(|bindings| bindings.get("err").cloned())
            .is_some_and(|registered| identical(&registered, target))
}

fn dependencies(
    e: &mut Evaluator,
    _globe: &Value,
    params: &Value,
    body: &Value,
    captures: &[Rc<str>],
    binding: impl Fn(&Evaluator, &str) -> Option<Value>,
) -> Option<(Vec<(Rc<str>, Value)>, u8)> {
    walk_dependencies::<false>(e, _globe, params, body, captures, &mut false, binding)
}

fn walk_dependencies<const CHECK_ONLY: bool>(
    e: &mut Evaluator,
    _globe: &Value,
    params: &Value,
    body: &Value,
    captures: &[Rc<str>],
    unwatched: &mut bool,
    binding: impl Fn(&Evaluator, &str) -> Option<Value>,
) -> Option<(Vec<(Rc<str>, Value)>, u8)> {
    let mut watch = |pair: &crate::Pair| {
        if CHECK_ONLY {
            if !pair.public_syntax.get() { *unwatched = true; return None; }
        } else {
            pair.public_syntax.set(true);
        }
        Some(())
    };
    #[cfg(rbel_startup_images)]
    if dependency_limits::exhausted(e, _globe, params, body, captures, CHECK_ONLY) {
        return None;
    }
    let mut referenced = captures
        .iter()
        .fold(0, |flags, name| flags | dynamic_flag(name));
    // A captured quote is an ordinary local callee, so its operands are reads.
    let opaque_quote = !captures.iter().any(|name| name.as_ref() == "quote");
    let mut pending = vec![(params.clone(), false), (body.clone(), true)];
    let mut seen = HashSet::new();
    let mut functions = HashSet::new();
    let mut dependencies = HashMap::new();
    let mut private_error_seen = false;
    let mut budget = 2048usize;
    while let Some((value, expression)) = pending.pop() {
        if budget == 0 {
            #[cfg(rbel_startup_images)]
            {
                pending.push((value, expression));
                let _ = dependency_limits::remember(e, _globe, params, body, captures, CHECK_ONLY,
                    &dependencies, &pending, private_error_seen);
            }
            return None;
        }
        budget -= 1;
        match value {
            Value::Symbol(name) => {
                let std::collections::hash_map::Entry::Vacant(entry) = dependencies.entry(name) else {
                    continue;
                };
                referenced |= dynamic_flag(entry.key());
                let dependency = binding(e, entry.key());
                let Some(value) = entry.insert(dependency).as_ref() else {
                    continue;
                };
                if let Some((_, target)) = e
                    .library
                    .targets
                    .get(&(address(value) as *const super::super::super::Pair))
                    .cloned()
                {
                    if !CHECK_ONLY { referenced |= canonical_references(e, &target); }
                    continue;
                }
                if let Some(fields) = bounded_list(value.clone(), 6) {
                    if let [tag, kind, env, parameters, body] = fields.as_slice() {
                        if identical(tag, &symbol("lit"))
                            && identical(kind, &symbol("clo"))
                            && functions.insert(address(value))
                        {
                            let mut spine = value.clone();
                            while let Value::Pair(pair) = spine {
                                watch(&pair)?;
                                spine = pair.borrow().1.clone();
                            }
                            // A named helper may carry lexical bindings. Watch
                            // its descriptor here and let its own preparation
                            // account for the live captured names.
                            if matches!(env, Value::Nil) {
                                pending.extend([(parameters.clone(), false), (body.clone(), true)]);
                            }
                        }
                    }
                }
            }
            Value::Pair(pair) if seen.insert((Rc::as_ptr(&pair), expression)) => {
                watch(&pair)?;
                let (head, tail) = pair.borrow().clone();
                if !expression {
                    pending.extend([(head, false), (tail, false)]);
                    continue;
                }
                if (opaque_quote && identical(&head, &symbol("quote"))) || identical(&head, &symbol("lit")) {
                    let mut spine = tail;
                    let mut cells = HashSet::new();
                    while let Value::Pair(cell) = spine {
                        if !cells.insert(Rc::as_ptr(&cell)) { break; }
                        watch(&cell)?;
                        spine = cell.borrow().1.clone();
                    }
                    continue;
                }
                let arguments = bounded_list(tail.clone(), 128)?;
                let mut spine = tail;
                while let Value::Pair(cell) = spine {
                    watch(&cell)?;
                    spine = cell.borrow().1.clone();
                }
                let private_error = identical(&head, &symbol("err"))
                    && binding(e, "err").is_some_and(|value| canonical_public_error(e, &value));
                if private_error {
                    // Retain the public identity guard even though the private
                    // Error callee does not read the dynamic handler.
                    private_error_seen = true;
                    pending.extend(arguments.into_iter().map(|value| (value, true)));
                    continue;
                }
                pending.push((head.clone(), true));
                if identical(&head, &symbol("fn")) && arguments.len() == 2 {
                    pending.extend([(arguments[0].clone(), false), (arguments[1].clone(), true)]);
                } else if identical(&head, &symbol("let")) && arguments.len() == 3 {
                    pending.extend([
                        (arguments[0].clone(), false),
                        (arguments[1].clone(), true),
                        (arguments[2].clone(), true),
                    ]);
                } else {
                    // These are the guarded syntax positions understood by
                    // public-region-application. Unknown macro operands remain
                    // structural, including any binding patterns they contain.
                    let expression_arguments = match &head {
                        Value::Symbol(name) if matches!(name.as_ref(), "if" | "and" | "or" | "rbel/source-body") => true,
                        Value::Symbol(name) => binding(e, name).is_none_or(|value| {
                            !matches!(bounded_list(value, 4).as_deref(),
                                Some([Value::Symbol(lit), Value::Symbol(tag), _])
                                    if lit.as_ref() == "lit" && matches!(tag.as_ref(), "mac" | "static-mac"))
                        }),
                        _ => false,
                    };
                    pending.extend(arguments.into_iter().map(|value| (value, expression_arguments)));
                }
            }
            _ => {}
        }
    }
    if private_error_seen {
        dependencies.insert(Rc::from("err"), binding(e, "err"));
    }
    let dependencies = dependencies.into_iter()
        .filter_map(|(name, value)| value.map(|value| (name, value)))
        .collect();
    Some((dependencies, referenced))
}
impl Evaluator {
    // A peer may have edited a region already prepared here. Let the
    // ordinary caller synchronize both syntax clocks on that call, before
    // attempting a path that would otherwise bypass region preparation.
    #[cfg(rbel_startup_images)]
    pub(super) fn region_sources_current(&self) -> bool {
        self.library.regions.observed_syntax_revision
            .is_none_or(|seen| seen == super::super::character_guard::region_syntax_revision())
    }

    pub(in super::super) fn note_local_region_syntax_write(&mut self) {
        // The local revision already invalidates every plan, including any
        // affected by earlier writes from another evaluator on this thread.
        self.library.regions.observed_syntax_revision =
            Some(super::super::character_guard::region_syntax_revision());
    }

    pub(in crate::eval) fn guarded_region_plus(&self) -> Option<Value> {
        self.library.regions.guarded_plus.clone()
    }
    pub(in super::super) fn public_region_bridges(&mut self) -> Option<Value> {
        let epoch = (self.compiler_dependencies(), self.public_syntax_revision);
        if let Some((cached, rows)) = &self.library.regions.bridge_rows {
            if *cached == epoch { return Some(rows.clone()); }
        }
        let rows = self.build_public_region_bridges()?;
        if epoch == (self.compiler_dependencies(), self.public_syntax_revision) {
            self.library.regions.bridge_rows = Some((epoch, rows.clone()));
        }
        Some(rows)
    }

    fn build_public_region_bridges(&mut self) -> Option<Value> {
        let mut rows = Vec::new();
        for name in FUNCTIONS.iter().chain(NUMERIC) {
            let Some(public) = self.library.all.expected.get(super::public_name(name)).cloned() else {
                continue;
            };
            let Some((resolved, target)) = self
                .library
                .targets
                .get(&(address(&public) as *const super::super::super::Pair))
                .cloned()
            else {
                continue;
            };
            let target = if matches!(
                resolved.as_ref(),
                "drop"
                    | "nth"
                    | "<"
                    | ">"
                    | "<="
                    | ">="
                    | "number"
                    | "real"
                    | "int"
                    | "whole"
                    | "pint"
            ) {
                let args = symbol("rbel-region-args");
                let result = symbol("rbel-region-result");
                let choose = branch(
                    result.clone(),
                    list([symbol("car"), result.clone()]),
                    list([
                        quote(Value::Primitive(Primitive::Error)),
                        quote(symbol("rbel-region-declined")),
                    ]),
                );
                let body = list([
                    list([symbol("rbel-closure"), list([result]), choose]),
                    list([symbol("apply"), quote(target), args.clone()]),
                ]);
                self.runtime_form(list([symbol("rbel-closure"), args, body]))
                    .ok()?
            } else {
                target
            };
            // Static region calls invoke bridge targets directly. Guard the
            // evaluated operands here, including values from captures, globals,
            // literals and defaults, before using legacy specialized code.
            let target = if NUMERIC.contains(&resolved.as_ref()) || matches!(resolved.as_ref(),
                "mem" | "in" | "get" | "begins" | "caris" | "find" | "keep" | "map" | "reduce" | "all" | "some") {
                let args = symbol("rbel-region-guard-arguments");
                let candidate = if matches!(resolved.as_ref(), "in" | "mem") {
                    list([quote(Value::Primitive(Primitive::CompactMembership)), quote(symbol(&resolved)), args.clone()])
                } else {
                    list([quote(Value::Primitive(Primitive::CompactCandidate)), args.clone()])
                };
                let body = branch(
                    candidate,
                    list([quote(Value::Primitive(Primitive::Error)), quote(symbol("rbel-region-declined"))]),
                    list([symbol("apply"), quote(target), args.clone()]),
                );
                self.runtime_form(list([symbol("rbel-closure"), args, body])).ok()?
            } else { target };
            if resolved.as_ref() == "+" {
                self.library.regions.guarded_plus = Some(target.clone());
            }
            let callback = match resolved.as_ref() {
                "find" | "some" | "all" | "map" | "keep" | "reduce" => symbol("first"),
                "mem" | "get" | "begins" | "caris" => symbol("third"),
                _ => Value::Nil,
            };
            let predicate = if self.library.predicate(&public).is_some() {
                symbol("t")
            } else {
                Value::Nil
            };
            rows.push(list([public, target, callback, predicate]));
        }
        if let Some(public) = self.library.all.expected.get("err") {
            if canonical_public_error(self, public) {
                rows.push(list([
                    public.clone(),
                    self.runtime_form(list([
                        symbol("rbel-closure"),
                        symbol("rbel-region-error-arguments"),
                        list([
                            quote(Value::Primitive(Primitive::Error)),
                            quote(symbol("rbel-region-declined")),
                        ]),
                    ])).ok()?,
                    Value::Nil,
                    Value::Nil,
                ]));
            }
        }
        if let Some(public) = self.library.all.expected.get("=") {
            if base::aot::same_syntax(public, &list([symbol("lit"), symbol("prim"), symbol("=")]))
                && matches!(value_for(&symbol("="), self.globals["bootstrap-primitives"].clone()),
                            Some(Value::Primitive(Primitive::CompactEqual)))
            {
                rows.push(list([public.clone(), Value::Primitive(Primitive::CompactEqual), Value::Nil, Value::Nil]));
            }
        }
        for (name, primitive) in [
            ("id", Primitive::Id),
            ("car", Primitive::Car),
            ("cdr", Primitive::Cdr),
            ("join", Primitive::Join),
            ("type", Primitive::Type),
        ] {
            let Some(public) = self.library.all.expected.get(super::public_name(name)).cloned() else {
                continue;
            };
            if !base::aot::same_syntax(
                &public,
                &list([symbol("lit"), symbol("prim"), symbol(name)]),
            ) || !matches!(self.globals.get(name),Some(Value::Primitive(p)) if *p==primitive)
            {
                continue;
            }
            rows.push(list([
                public,
                Value::Primitive(primitive),
                Value::Nil,
                symbol("t"),
            ]));
        }
        if let (Some(public), Some(target), Some(primitives)) = (
            self.library.all.expected.get("="),
            self.globals.get("="),
            self.globals.get("bootstrap-primitives"),
        ) {
            if base::aot::same_syntax(public, &list([symbol("lit"), symbol("prim"), symbol("=")]))
                && symbol_bindings(primitives.clone())
                    .is_some_and(|p| p.get("=").is_some_and(|v| identical(v, target)))
            {
                rows.push(list([
                    public.clone(),
                    target.clone(),
                    Value::Nil,
                    Value::Nil,
                ]));
            }
        }
        Some(list(rows))
    }
    // A closed traversal can use its second parameter as opaque data. Prove
    // this on live syntax before skipping either conservative argument scan.
    // Only the checked counter and canonical literals can reach arithmetic,
    // including on recursive calls. The usual compiler, library and stack
    // guards still apply. Limit syntax work even on cyclic or shared bodies.
    pub(super) fn checked_traversal_pattern(
        &mut self, source: &Value, args: &Value, globe: &Value,
    ) -> Option<Value> {
        let [_, _, Value::Nil, params, body] = base::fields(source)? else { return None };
        let [head, items @ Value::Symbol(_)] = base::fields(&params)? else { return None };
        let [tag, count @ Value::Symbol(_), Value::Symbol(_)] = base::fields(&head)? else { return None };
        if !identical(&tag, &symbol("t")) || identical(&count, &items)
            || !self.trusted_bundled_dependencies_current() { return None; }
        let [actual, _] = base::fields(args)?;
        base::aot::whole_length(&actual, 4096)?;
        let number = |v: &Value| identical(v, &count) || base::aot::whole_length(v, 4096).is_some();
        let mut pending = vec![body];
        for _ in 0..128 {
            let Some(expr) = pending.pop() else { return Some(list([count, items])) };
            if matches!(expr, Value::Nil) || identical(&expr, &items) || identical(&expr, &count) {
                continue;
            }
            let form = bounded_list(expr, 4)?;
            let [operator @ Value::Symbol(name), operands @ ..] = form.as_slice() else { return None };
            if identical(operator, &count) || identical(operator, &items) { return None; }
            match (name.as_ref(), operands) {
                ("rbel/source-body", [_, body]) => pending.push(body.clone()),
                ("if", [_, _, _]) | ("and" | "or" | "bel/join" | "bel/cons", [_, _])
                | ("bel/no" | "bel/car" | "bel/cdr", [_]) => pending.extend_from_slice(operands),
                ("=" | "-", [a, b]) if number(a) && number(b) => {}
                (_, [next, data]) => {
                    let Value::Pair(cell) = self.public_cell(operator, globe)? else { return None };
                    if !identical(&cell.borrow().1, source)
                        || association(operator, self.globals["forms"].clone()).is_some()
                        || association(operator, self.library.all.expected.get("forms")?.clone()).is_some()
                    { return None; }
                    let [minus, n, step] = base::fields(next)?;
                    if !identical(&minus, &symbol("-")) || identical(&minus, &count) || identical(&minus, &items)
                        || !identical(&n, &count) || base::aot::whole_length(&step, 4096)? == 0
                    { return None; }
                    pending.push(data.clone());
                }
                _ => return None,
            }
        }
        None
    }

    pub(super) fn pure_public_closure(&mut self, source: &Value, globe: &Value) -> Option<Value> {
        self.pure_public_closure_with_shadows(source, globe, 0)
    }
    pub(super) fn pure_public_closure_with_shadows(
        &mut self,
        source: &Value,
        globe: &Value,
        shadows: u8,
    ) -> Option<Value> {
        self.prepare_public_root(source, globe, shadows, None)
    }

    // Source watches alone do not tell us whether the ordinary public
    // call would compile a new template. Compilation can warm primitive
    // resolutions that survive the next use of the same helper.
    #[cfg(rbel_startup_images)]
    pub(super) fn prepared_activation_helper(&self, source: &Value, globe: &Value) -> Option<()> {
        let [_, _, lexical, params, body] = base::fields(source)?;
        // Match the same environment key that the public region prepared.
        bounded_list(lexical.clone(), 256)?;
        let mut names: Vec<_> = symbol_bindings(lexical)?.into_keys().collect();
        names.sort();
        let mut pattern = Vec::new();
        pattern_key(&params, &mut pattern, &mut 256)?;
        let mut atom = Vec::new();
        if !matches!(body, Value::Pair(_)) { pattern_key(&body, &mut atom, &mut 8)?; }
        let key = (pattern, address(&body), names, atom);
        let entry = self.library.regions.templates.get(&key)?;
        let [pattern, expression] = base::fields(&entry._syntax)?;
        if !identical(&pattern, &params) || !identical(&expression, &body)
            || entry.syntax_revision != (self.syntax_revision, self.public_syntax_revision)
            || !self.has_region_binding_index(globe) { return None; }
        entry.dependencies.iter().all(|(name, expected)|
            self.indexed_region_binding(name).is_some_and(|actual| identical(&actual, expected))
        ).then_some(())
    }

    // A large mutually recursive closure may not have any public
    // template. Repeat the actual bounded syntax walk with writes disabled.
    // A normal completion, any new source watch or any existing template
    // requires the ordinary call, even if the dependency list is empty.
    // No source clocks, host masks or primitive targets are installed here.
    #[cfg(rbel_startup_images)]
    pub(super) fn read_only_decline(&mut self, source: &Value, globe: &Value) -> Option<()> {
        if self.library.regions.observed_syntax_revision
                != Some(super::super::character_guard::region_syntax_revision())
            || !self.has_region_binding_index(globe) { return None; }
        let [_, _, Value::Nil, params, body @ Value::Pair(_)] = base::fields(source)? else { return None };
        let mut pattern = Vec::new();
        pattern_key(&params, &mut pattern, &mut 256)?;
        if self.library.regions.templates.contains_key(&(pattern, address(&body), Vec::new(), Vec::new())) {
            return None;
        }
        let mut unwatched = false;
        let failed = walk_dependencies::<true>(self, globe, &params, &body, &[], &mut unwatched,
            |e, name| e.indexed_region_binding(name)).is_none();
        (failed && !unwatched).then_some(())
    }

    pub(super) fn prepare_public_root(
        &mut self, source: &Value, globe: &Value, shadows: u8, checked_root: Option<Value>,
    ) -> Option<Value> {
        let current = super::super::character_guard::region_syntax_revision();
        let observed = self.library.regions.observed_syntax_revision.replace(current);
        if observed.is_some_and(|old| old != current) {
            // Pairs can be shared across evaluators. Invalidate this evaluator's
            // cached source plans even when a different evaluator made the edit.
            self.syntax_revision += 1;
            self.public_syntax_revision += 1;
        }
        let mut preparation = Preparation::new();
        preparation.checked_root = checked_root;
        self.prepare_public_region(source, globe, shadows, &mut preparation)
    }

    fn prepare_public_region(
        &mut self,
        source: &Value,
        globe: &Value,
        shadows: u8,
        preparation: &mut Preparation,
    ) -> Option<Value> {
        let key = address(source);
        if let Some(target) = preparation.proved.get(&key) {
            return Some(target.clone());
        }
        if preparation.remaining == 0
            || preparation.active.len() == 16
            || !preparation.active.insert(key)
        {
            return None;
        }
        preparation.remaining -= 1;
        let result = self.prepare_public_region_body(source, globe, shadows, preparation);
        preparation.active.remove(&key);
        if let Some(target) = &result {
            preparation.proved.insert(key, target.clone());
        }
        result
    }

    fn has_region_binding_index(&self, globe: &Value) -> bool {
        self.public_cells.as_ref().is_some_and(|index|
            index.all_pair_entries && index.revision == super::super::character_guard::globe_revision()
                && identical(&index.root, globe))
    }

    fn indexed_region_binding(&self, name: &str) -> Option<Value> {
        let (Value::Pair(cell), _) = self.public_cells.as_ref()?.cells.get(name)? else { return None };
        let value = cell.borrow().1.clone();
        Some(value)
    }

    // Bind (fn (item) (f item key)) once per activation. Only a canonical
    // bridge with an omitted third callback may take this path. The caller
    // has already filtered these rows for the current dynamic environment.
    fn bind_region_second(
        &mut self, params: &Value, body: &Value, captures: &HashMap<Rc<str>, Value>, bridges: &Value,
    ) -> Option<Value> {
        if !self.trusted_printer_image || !self.trusted_bundled_dependencies_current() {
            return None;
        }
        let parameters = bounded_list(params.clone(), 1)?;
        let [Value::Symbol(item)] = parameters.as_slice() else { return None };
        let parts = bounded_list(body.clone(), 3)?;
        let [Value::Symbol(f), Value::Symbol(first), Value::Symbol(key)] = parts.as_slice()
            else { return None };
        if first != item || f == item || key == item || matches!(key.as_ref(), "t" | "o" | "apply") {
            return None;
        }
        let public = captures.get(f)?;
        let key = captures.get(key)?;
        let row = association(public, bridges.clone())?;
        let fields = bounded_list(row, 4)?;
        let [_, guarded, Value::Symbol(callback), _] = fields.as_slice() else { return None };
        if callback.as_ref() != "third" { return None; }
        let (_, target) = self.library.targets.get(&(address(public) as *const super::super::super::Pair))?;
        self.runtime_call("rbel/region-bind-second", vec![target.clone(), guarded.clone(), key.clone()]).ok()
    }

    fn prepare_public_region_body(
        &mut self,
        source: &Value,
        globe: &Value,
        shadows: u8,
        preparation: &mut Preparation,
    ) -> Option<Value> {
        let parts = bounded_list(source.clone(), 6)?;
        let [tag, kind, lexical, params, body] = parts.as_slice() else {
            return None;
        };
        if !identical(tag, &symbol("lit")) || !identical(kind, &symbol("clo")) {
            return None;
        }
        // Passing Vec operands would copy an apply-supplied rest spine.
        // Keep rest-parameter calls in the public evaluator until that boundary
        // can pass the original argument list without copying it.
        bounded_list(params.clone(), 128)?;
        // Generated uninterned variables belong to macro execution, which
        // stays in the reference evaluator. Reject before allocating a cache entry.
        // Only the root may have a checked leading pattern. Keep the original
        // pattern in the dependency walk, cache key and Bel lowering.
        let checked_root = preparation.checked_root.take();
        Admission::names(
            checked_root.as_ref().unwrap_or(params),
            &mut Vec::new(),
            &mut 128,
            self.globals.get("vmark")?,
        )?;
        // Environments are mutable public data; bound speculative discovery.
        bounded_list(lexical.clone(),256)?;
        let captures = symbol_bindings(lexical.clone())?;
        let mut names: Vec<_> = captures.keys().cloned().collect();
        names.sort();
        if names
            .iter()
            .any(|name| name.starts_with("rbel-region-") || name.starts_with("rbel-compiled-"))
        {
            return None;
        }
        let mut pattern = Vec::new();
        pattern_key(params, &mut pattern, &mut 256)?;
        let mut atomic_body = Vec::new();
        if !matches!(body, Value::Pair(_)) {
            pattern_key(body, &mut atomic_body, &mut 8)?;
        }
        let key = (pattern, address(body), names.clone(), atomic_body);
        let cached = self
            .library
            .regions
            .templates
            .get(&key)
            .map(|entry| (entry.syntax_revision, entry.dependencies.clone()));
        let reusable = cached.is_some_and(|(revision, dependencies)| {
            revision == (self.syntax_revision, self.public_syntax_revision)
                && dependencies.iter().all(|(name, expected)| {
                    self.public_cell(&Value::Symbol(name.clone()), globe).is_some_and(|cell|
                    matches!(cell, Value::Pair(cell) if identical(&cell.borrow().1, expected)))
                })
        });

        if !reusable {
            // Ordinary lookup also accepts nil rows. Dependency discovery can
            // reuse only a complete index that accepted the original map shape.
            let indexed = self.has_region_binding_index(globe);
            let bindings = if indexed { None } else { Some(symbol_bindings(globe.clone())?) };
            let binding = |e: &Evaluator, name: &str| match &bindings {
                Some(values) => values.get(name).cloned(),
                None => e.indexed_region_binding(name),
            };
            let (dependencies, referenced) = dependencies(self, globe, params, body, &names, binding)?;
            let captures = list(names.iter().map(|name| Value::Symbol(name.clone())));
            let compiled =
                base::aot::make_region(self, source.clone(), params.clone(), body.clone(),
                                       captures, globe.clone(), checked_root.is_some());
            let (target, callees, bridges) = match compiled {
                Some((target, callees, bridges)) => (Some(target), callees, bridges),
                None => (None, Value::Nil, Value::Nil),
            };
            let callees: Vec<Rc<str>> = bounded_list(callees, 128)?
                .into_iter()
                .map(|callee| match callee {
                    Value::Symbol(name) => Some(name),
                    _ => None,
                })
                .collect::<Option<_>>()?;
            let dispatched = !callees.is_empty();
            let syntax_revision = (self.syntax_revision, self.public_syntax_revision);
            // Retain syntax only, never this invocation's captured environment.
            // A bounded FIFO also limits retention of replaced global constants.
            let regions = &mut self.library.regions;
            let mut _evicted = None;
            if !regions.templates.contains_key(&key) {
                if regions.order.len() == 256 {
                    if let Some(oldest) = regions.order.pop_front() {
                        _evicted = regions.templates.remove_entry(&oldest);
                    }
                }
                regions.order.push_back(key.clone());
            }
            let _previous = regions.templates.insert(
                key.clone(),
                Template {
                    _syntax: list([params.clone(), body.clone()]),
                    dependencies,
                    referenced,
                    syntax_revision,
                    target,
                    dispatched,
                    bridges,
                    callees,
                },
            );
            #[cfg(rbel_startup_images)]
            if self.library.expansion_history.is_some() {
                regions.pending.push(TemplateChange {
                    key: key.clone(), previous: _previous, evicted: _evicted,
                });
            }
        }
        let entry = self.library.regions.templates.get(&key)?;
        if entry.referenced & shadows != 0 {
            return None;
        }
        // Require the Bel lowerer's admission before binding any captured
        // operator. In particular literal operators never use lexical lookup.
        let target = entry.target.clone()?;
        let dispatched = entry.dispatched;
        let callees = entry.callees.clone();
        let cached_bridges = entry.bridges.clone();
        let mut bridges = Value::Nil;
        if dispatched {
            // Recheck canonical dispatch targets under this activation's shadows.
            for row in bounded_list(cached_bridges, 256)? {
                let fields = bounded_list(row.clone(), 4)?;
                // Library reattachment replaces the region cache and bridge registry.
                // Inspect the original target, before any numeric decline wrapper.
                let public = fields.first()?;
                let target = self.library.targets
                    .get(&(address(public) as *const super::super::super::Pair))
                    .map(|(_, target)| target.clone())
                    .unwrap_or(fields.get(1)?.clone());
                let flags = canonical_references(self, &target);
                if flags & shadows == 0 {
                    bridges = super::entry(row, bridges);
                }
            }
            if let Some(bound) = self.bind_region_second(params, body, &captures, &bridges) {
                return Some(bound);
            }
            let mut seen = HashSet::new();
            for name in callees {
                let Some(public) = captures.get(&name) else { continue };
                let Some(parts) = bounded_list(public.clone(), 5) else { continue };
                if !matches!(parts.as_slice(), [tag, kind, _, _, _]
                    if identical(tag, &symbol("lit")) && identical(kind, &symbol("clo")))
                    || !seen.insert(address(public))
                {
                    continue;
                }
                // Raw captures remain data; only the dispatcher sees proved targets.
                if let Some(target) = self.prepare_public_region(public, globe, shadows, preparation) {
                    bridges = super::entry(
                        list([public.clone(), target, Value::Nil, Value::Nil]),
                        bridges,
                    );
                }
            }
        }
        let mut arguments: Vec<_> = names.iter().map(|name| captures[name].clone()).collect();
        if dispatched {
            arguments.insert(0, bridges);
        }
        self.call(target, arguments, &Scope::default(), 0).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn public(params: Value, body: Value, lexical: Value) -> Value {
        list([symbol("lit"), symbol("clo"), lexical, params, body])
    }
    fn evaluator() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.protect_bundled_compiler();
        e
    }
    fn evaluate(e: &mut Evaluator, text: &str) -> Value {
        let form = crate::document_repl::read_one(e, text).unwrap();
        e.evaluate_bel(form).unwrap_or_else(|error| panic!("{text}: {error}"))
    }

    #[test]
    fn typed_traversal_admits_live_table_and_preserves_element_identity() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        evaluate(&mut e, "(def region-take (k|bel/whole rows) (if (bel/no rows) nil (if (= k 0) nil (bel/join (bel/car rows) (region-take (- k 1) (bel/cdr rows))))))");
        let count = evaluate(&mut e, "32");
        let chars = evaluate(&mut e, "bel/chars");
        let args = list([count, chars.clone()]);
        assert!(base::contains_compact_candidate(&args));
        for name in ["bel/first", "region-take"] {
            let source = evaluate(&mut e, name);
            let call = [source, args.clone(), Value::Nil, e.globals["globe"].clone()];
            assert!(e.checked_traversal_pattern(&call[0], &args, &call[3]).is_some(), "{name} proof");
            let mut previous = Value::Nil;
            for _ in 0..2 {
                let [mut result] = base::fields(&e.fast_library(&call).unwrap()).expect("typed region must execute");
                assert!(!identical(&result, &previous));
                previous = result.clone();
                let mut input = chars.clone();
                for _ in 0..32 {
                    assert!(!identical(&result, &input));
                    let (Value::Pair(out), Value::Pair(row)) = (result, input) else { panic!("{name} prefix") };
                    assert!(identical(&out.borrow().0, &row.borrow().0));
                    result = out.borrow().1.clone();
                    input = row.borrow().1.clone();
                }
                assert!(matches!(result, Value::Nil));
            }
        }
    }

    #[test]
    fn typed_traversal_rechecks_predicates_operators_and_recursion() {
        crate::document::check_named_example(
            &mut evaluator(), include_str!("../../areas/rbel/test-callbacks.rbel.md"),
            "typed-traversal-rechecks-predicates-operators-and-recursion",
        ).unwrap();
    }

    #[test]
    fn typed_traversal_rechecks_live_bindings_and_in_place_body_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        let source = evaluate(&mut e, "bel/first");
        let args = list([evaluate(&mut e, "1"), list([symbol("a"), symbol("b")])]);
        let globe = e.globals["globe"].clone();
        let call = [source.clone(), args, Value::Nil, globe.clone()];
        #[cfg(feature = "scheduling")]
        assert!(e.scheduled_first(&source, &Value::Nil, &globe).is_some());
        for name in ["bel/whole", "bel/snap", "-", "=", "or", "bel/no", "bel/cons", "bel/car", "bel/cdr", "bel/first"] {
            crate::assert_value(&e.fast_library(&call).unwrap(), "((a))");
            let cell = association(&symbol(name), globe.clone()).unwrap();
            let prior = value_for(&symbol(name), globe.clone()).unwrap();
            e.runtime_call("xdr", vec![cell.clone(), symbol("replacement")]).unwrap();
            #[cfg(feature = "scheduling")]
            assert!(e.scheduled_first(&source, &Value::Nil, &globe).is_none(), "{name} rebound");
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "{name} rebound");
            e.runtime_call("xdr", vec![cell, prior]).unwrap();
        }
        let mut body_cell = source.clone();
        for _ in 0..4 {
            let Value::Pair(cell) = body_cell else { unreachable!() };
            body_cell = cell.borrow().1.clone();
        }
        e.runtime_call("xar", vec![body_cell, symbol("xs")]).unwrap();
        #[cfg(feature = "scheduling")]
        assert!(e.scheduled_first(&source, &Value::Nil, &globe).is_none());
        crate::assert_value(&evaluate(&mut e, "(bel/first 1 '(a b))"), "(a b)");
    }

    #[test]
    fn typed_traversal_rechecks_edited_predicates_after_warmup() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        evaluate(&mut e, "(def take-check (k|bel/whole xs) xs)");
        let source = evaluate(&mut e, "take-check");
        let zero = evaluate(&mut e, "0");
        let args = list([zero, list([symbol("a")])]);
        let call = [source.clone(), args, Value::Nil, e.globals["globe"].clone()];
        crate::assert_value(&e.fast_library(&call).unwrap(), "((a))");
        let [_, _, _, params, _] = base::fields(&source).unwrap();
        let [predicate, _] = base::fields(&params).unwrap();
        let Value::Pair(pattern) = predicate else { unreachable!() };
        let Value::Pair(tail) = pattern.borrow().1.clone() else { unreachable!() };
        let slot = tail.borrow().1.clone();
        e.runtime_call("xar", vec![slot, symbol("bel/pint")]).unwrap();
        crate::assert_value(&evaluate(&mut e, "(bel/eif msg (take-check 0 '(a)) msg nil)"), "mistype");
    }

    #[test]
    fn typed_traversal_rechecks_predicate_body_shared_with_another_evaluator() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        let mut other = evaluator();
        let args = list([evaluate(&mut e, "1"), list([symbol("a"), symbol("b")])]);
        let call = [evaluate(&mut e, "bel/first"), args, Value::Nil, e.globals["globe"].clone()];
        let mut body_slot = evaluate(&mut e, "bel/whole");
        for _ in 0..4 {
            let Value::Pair(cell) = body_slot else { unreachable!() };
            body_slot = cell.borrow().1.clone();
        }
        let form = crate::document_repl::read_one(&mut e, "(bel/eif msg (bel/first 1 '(a b)) msg nil)").unwrap();
        crate::assert_value(&evaluate(&mut e, "(bel/first 1 '(a b))"), "(a)");
        crate::assert_value(&e.fast_library(&call).unwrap(), "((a))");
        other.runtime_call("xar", vec![body_slot, Value::Nil]).unwrap();
        assert!(e.trusted_bundled_dependencies_current());
        assert!(!e.library_definitions_current());
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "reused an edited predicate");
        crate::assert_value(&e.evaluate_bel(form).unwrap(), "mistype");
    }

    #[test]
    fn typed_traversal_rechecks_unrestored_predicate_after_reattachment() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for shared in [false, true] {
            let mut e = evaluator();
            let mut other = evaluator();
            let args = list([evaluate(&mut e, "1"), list([symbol("a"), symbol("b")])]);
            let call = [evaluate(&mut e, "bel/first"), args, Value::Nil, e.globals["globe"].clone()];
            let mut body_slot = evaluate(&mut e, "bel/whole");
            for _ in 0..4 {
                let Value::Pair(cell) = body_slot else { unreachable!() };
                body_slot = cell.borrow().1.clone();
            }
            let form = crate::document_repl::read_one(&mut e, "(bel/eif msg (bel/first 1 '(a b)) msg nil)").unwrap();
            crate::assert_value(&evaluate(&mut e, "(bel/first 1 '(a b))"), "(a)");
            crate::assert_value(&e.fast_library(&call).unwrap(), "((a))");
            let writer = if shared { &mut other } else { &mut e };
            writer.runtime_call("xar", vec![body_slot, Value::Nil]).unwrap();
            e.activate_bundled_compiler(false);
            assert!(!e.library_definitions_current());
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
            crate::assert_value(&e.evaluate_bel(form).unwrap(), "mistype");
        }
    }

    #[test]
    fn typed_traversal_keeps_cycles_and_compact_elements_opaque() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        let source = evaluate(&mut e, "bel/first");
        let count = evaluate(&mut e, "2");
        let element = evaluate(&mut e, r#"(rbel/integer/from-text "9007199254740993")"#);
        assert!(base::contains_compact_candidate(&element));
        let cycle = list([element.clone()]);
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        let mut call = [source, list([count.clone(), cycle.clone()]), Value::Nil, e.globals["globe"].clone()];
        let result = e.fast_library(&call).unwrap();
        cell.borrow_mut().1 = Value::Nil;
        let [prefix] = base::fields(&result).expect("opaque input");
        let [a, b] = base::fields(&prefix).unwrap();
        assert!(identical(&a, &element) && identical(&b, &element));
        call[1] = list([element, cycle]);
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        let parse = |text| crate::Reader::new(text).read_one().unwrap();
        call[1] = list([count, Value::Nil]);
        for text in [
            "(lit clo nil ((t n whole) . xs) xs)",
            "(lit clo nil ((t n whole) (o xs)) xs)",
            "(lit clo nil ((t n whole extra) xs) xs)",
            "(lit clo nil ((t n whole) xs) (= n xs))",
            "(lit clo nil ((t n whole) xs) (get n xs))",
            "(lit clo nil ((t n whole) xs) (bel/xar xs n))",
            "(lit clo ((whole . nil)) ((t n whole) xs) xs)",
        ] {
            call[0] = parse(text);
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "{text}");
        }
    }

    #[test]
    fn non_tail_recursion_keeps_results_and_live_bindings() {
        let mut e = evaluator();
        let run = |e: &mut Evaluator, text| e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
        run(&mut e, "(def region-copy (xs) (if (bel/no xs) nil (bel/cons (bel/car xs) (region-copy (bel/cdr xs)))))");
        let source = run(&mut e, "region-copy");
        let globe = e.globals["globe"].clone();
        assert!(e.pure_public_closure(&source, &globe).is_some());
        crate::assert_value(&run(&mut e, "(region-copy '(a b c))"), "(a b c)");
        crate::assert_value(&run(&mut e, "(dyn bel/cons (fn (a b) 'changed) (region-copy '(a b)))"), "changed");
        run(&mut e, "(set region-copy-original region-copy)");
        run(&mut e, "(set region-copy (fn (xs) 'replacement))");
        crate::assert_value(&run(&mut e, "(region-copy-original '(a b))"), "(a . replacement)");
        crate::assert_value(&run(&mut e, "(bel/onerr 'caught (region-copy-original 'not-a-list))"), "caught");
    }
    #[test]
    fn tail_recursion_under_let_keeps_live_binding_and_scope() {
        let mut e = evaluator();
        let run = |e: &mut Evaluator, text| e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
        run(&mut e, "(def region-let-walk (xs result) (if (bel/no xs) result (let next (bel/cdr xs) (region-let-walk next (bel/car xs)))))");
        let source = run(&mut e, "region-let-walk");
        let globe = e.globals["globe"].clone();
        let target = e.pure_public_closure(&source, &globe).expect("tail recursion under let");
        let arguments = vec![list([symbol("first"), symbol("last")]), Value::Nil];
        let result = e.call(target, arguments.clone(), &Scope::default(), 0).unwrap();
        crate::assert_value(&result, "last");
        run(&mut e, "(set region-let-walk (fn (xs result) 'replacement))");
        let result = e.fast_library(&[source, list(arguments), Value::Nil, globe]).unwrap();
        crate::assert_value(&result, "(replacement)");

        for (source, expected) in [
            ("(let x 'outer (let x 'inner x))", "inner"),
            ("(let seen nil (list (let x (do (set seen (bel/cons 'once seen)) 'value) x) seen))", "(value (once))"),
        ] {
            let actual = run(&mut e, source);
            crate::assert_value(&actual, expected);
        }
        let shadow = crate::Reader::new("(let x 'outer (let bel/fn (fn args 'shadowed) (let y x y)))").read_one().unwrap();
        assert!(e.evaluate_bel(shadow).is_err());
    }
    #[test]
    fn region_let_does_not_admit_multi_form_mutation() {
        let mut e = evaluator();
        let run = |e: &mut Evaluator, text| e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
        run(&mut e, "(def region-let-multi (xs) (let x (bel/car xs) (set x 'changed) x))");
        let source = run(&mut e, "region-let-multi");
        let globe = e.globals["globe"].clone();
        assert!(e.pure_public_closure(&source, &globe).is_none());
        crate::assert_value(&run(&mut e, "(region-let-multi '(original))"), "changed");
    }
    #[test]
    fn compiled_public_cycle_check_handles_finite_dotted_and_cyclic_spines() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = value_for(&symbol("rbel/integer/finite-spine"), globe.clone()).unwrap();
        let target = e.pure_public_closure(&source, &globe).expect("cycle-check region");
        for value in [list([symbol("a"), symbol("b")]), Value::pair(symbol("a"), symbol("tail"))] {
            let result = e.call(target.clone(), vec![value.clone(), value], &Scope::default(), 0).unwrap();
            crate::assert_value(&result, "t");
        }
        let cycle = Value::pair(symbol("a"), Value::Nil);
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
        let result = e.call(target, vec![cycle.clone(), cycle.clone()], &Scope::default(), 0).unwrap();
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
        assert!(matches!(result, Value::Nil));
    }
    #[test]
    fn region_bridge_rows_reuse_exact_epoch_and_expire_after_syntax_edits() {
        let mut e = evaluator();
        let first = e.public_region_bridges().expect("bundled bridge table");
        let second = e.public_region_bridges().unwrap();
        assert!(identical(&first, &second));

        let data = Value::pair(symbol("data"), Value::Nil);
        e.runtime_call("xdr", vec![data, symbol("changed")]).unwrap();
        assert!(identical(&first, &e.public_region_bridges().unwrap()));

        let syntax = Value::pair(symbol("form"), Value::Nil);
        let Value::Pair(node) = &syntax else { unreachable!() };
        node.public_syntax.set(true);
        e.runtime_call("xdr", vec![syntax, symbol("changed")]).unwrap();
        let refreshed = e.public_region_bridges().unwrap();
        assert!(!identical(&first, &refreshed));
        assert!(identical(&refreshed, &e.public_region_bridges().unwrap()));

        e.runtime_call("rbel-bind", vec![symbol("test-private-revision"), symbol("changed")]).unwrap();
        assert!(!identical(&refreshed, &e.public_region_bridges().unwrap()));
    }

    #[test]
    fn region_binding_index_requires_complete_pair_entries_and_current_shape() {
        let mut e = evaluator();
        let name = symbol("region-index-key");
        let first = list([symbol("first")]);
        let cell = Value::pair(name.clone(), first.clone());
        let duplicate = Value::pair(name.clone(), symbol("later"));
        let globe = list([cell.clone(), duplicate.clone()]);
        e.globals.insert("globe".into(), globe.clone());
        assert!(!e.has_region_binding_index(&globe));
        assert!(identical(&e.public_cell(&name, &globe).unwrap(), &cell));
        assert!(e.has_region_binding_index(&globe));
        assert!(identical(&e.indexed_region_binding("region-index-key").unwrap(), &first));

        e.runtime_call("xar", vec![cell, symbol("different")]).unwrap();
        assert!(!e.has_region_binding_index(&globe));
        assert!(identical(&e.public_cell(&name, &globe).unwrap(), &duplicate));
        assert!(matches!(e.indexed_region_binding("region-index-key"), Some(Value::Symbol(name)) if name.as_ref() == "later"));

        let lenient = list([Value::Nil, duplicate.clone()]);
        e.globals.insert("globe".into(), lenient.clone());
        assert!(identical(&e.public_cell(&name, &lenient).unwrap(), &duplicate));
        assert!(!e.has_region_binding_index(&lenient));
        assert!(symbol_bindings(lenient).is_none());

        let cyc = Value::pair(duplicate, Value::Nil);
        e.runtime_call("xdr", vec![cyc.clone(), cyc.clone()]).unwrap();
        e.globals.insert("globe".into(), cyc.clone());
        assert!(e.public_cell(&name, &cyc).is_none());
        assert!(!e.has_region_binding_index(&cyc));
        assert!(symbol_bindings(cyc.clone()).is_none());
        e.runtime_call("xdr", vec![cyc, Value::Nil]).unwrap();
    }


    #[test]
    fn direct_accumulator_dispatch_preserves_nested_calls_and_parallel_updates() {
        let mut e = evaluator();
        let eval = |e: &mut Evaluator, text| {
            let form = crate::document_repl::read_one(e, text).unwrap();
            e.evaluate_bel(form).unwrap()
        };
        eval(&mut e, "(def slot-equal (xs ys)
            (if (bel/no xs) (bel/no ys)
                (bel/no ys) nil
                (bel/id (bel/car xs) (bel/car ys)) (slot-equal (bel/cdr xs) (bel/cdr ys))
                nil))");
        eval(&mut e, "(def slot-walk (items first second count)
            (if (slot-equal items first) count
                (bel/no items) (bel/err 'missing)
                (slot-walk (bel/cdr items) second first (+ count 1))))");
        let source = eval(&mut e, "slot-walk");
        let globe = e.globals["globe"].clone();
        let target = e.pure_public_closure(&source, &globe).expect("compiled walk");
        let Value::Closure(closure) = target else { panic!("expected closure") };
        assert!(closure.accumulator.as_ref().is_some_and(|plan| plan.has_direct_dispatch()));
        let result = eval(&mut e, "(slot-walk '(x x a b) '(a b) '(b a) 0)");
        assert_eq!(crate::eval::integer(&result), Some(2));
        let error = eval(&mut e, "(dyn err (fn (message) message) (slot-walk '(x) '(a) '(b) 0))");
        crate::assert_value(&error, "missing");
        let error = eval(&mut e, "(bel/catch (dyn err (fn (message) (throw 'caught)) (slot-walk 'bad '(a) '(b) 0)))");
        crate::assert_value(&error, "caught");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn conditional_counter_preserves_skips_identity_and_fallback() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        evaluate(&mut e, "(define-function count-open (rows n)
            (if (bel/no rows) n
                (bel/id (bel/car (bel/car rows)) 'open)
                  (count-open (bel/cdr rows) (+ n 1))
                (count-open (bel/cdr rows) n)))");
        let source = evaluate(&mut e, "count-open");
        let globe = e.globals["globe"].clone();
        let target = e.pure_public_closure(&source, &globe).expect("compiled count");
        let Value::Closure(closure) = &target else { panic!("expected closure") };
        assert_eq!(closure.accumulator.is_some(), crate::eval::planner::enabled());
        let initial = crate::eval::integer_value(7);
        for rows in ["nil", "'((closed) (closed))"] {
            let rows = evaluate(&mut e, rows);
            let result = e.call(target.clone(), vec![rows, initial.clone()], &Scope::default(), 0).unwrap();
            assert!(identical(&result, &initial));
        }
        let mixed = "'((closed) (open) (closed) (open) (closed))";
        if crate::eval::planner::enabled() {
            // Check public dispatch, not just the compiler's private target.
            let rows = evaluate(&mut e, mixed);
            let call = [source.clone(), list([rows, initial.clone()]), Value::Nil, globe.clone()];
            let [count] = base::fields(&e.fast_library(&call).unwrap()).expect("planned count");
            assert_eq!(crate::eval::integer(&count), Some(9));
            // A malformed row after an increment must decline before returning
            // an answer. The normal evaluator still reports the original error.
            let bad = evaluate(&mut e, "'((open) invalid)");
            let call = [source, list([bad, initial.clone()]), Value::Nil, globe];
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        }
        crate::assert_value(&evaluate(&mut e,
            "(bel/onerr 'caught (count-open '((open) invalid) 0))"), "caught");
        for (start, expected) in [(7, 9), (-3, -1)] {
            let result = evaluate(&mut e, &format!("(count-open {mixed} {start})"));
            assert_eq!(crate::eval::integer(&result), Some(expected));
        }
        // A changed public operation must take effect even after warming the loop.
        evaluate(&mut e, "(set + (function (a b) 'changed))");
        crate::assert_value(&evaluate(&mut e, "(count-open '((open) (closed)) 0)"), "changed");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn conditional_counter_declines_observable_intermediates() {
        let mut e = evaluator();
        evaluate(&mut e, "(define-function observe-count (xs n)
            (if (bel/no xs) n
                (bel/id n (bel/car xs)) (observe-count (bel/cdr xs) (+ n 1))
                (observe-count (bel/cdr xs) n)))");
        let source = evaluate(&mut e, "observe-count");
        let globe = e.globals["globe"].clone();
        let target = e.pure_public_closure(&source, &globe).expect("ordinary compiled loop");
        let Value::Closure(closure) = &target else { panic!("expected closure") };
        assert!(closure.accumulator.is_none());
    }

    #[test]
    fn scalar_accumulator_preserves_identity_and_declines_escapes() {
        let mut e = evaluator();
        let evaluate = |e: &mut Evaluator, text| {
            let form = crate::document_repl::read_one(e, text).unwrap();
            e.evaluate_bel(form).unwrap()
        };
        evaluate(&mut e, "(def sum-walk (items n) (if items (sum-walk (bel/cdr items) (+ 2 n)) n))");
        let source = evaluate(&mut e, "sum-walk");
        let globe = e.globals["globe"].clone();
        let target = e.pure_public_closure(&source, &globe).expect("compiled walk");
        let Value::Closure(closure) = &target else { panic!("expected closure") };
        assert!(closure.accumulator.is_some());
        let initial = crate::eval::integer_value(7);
        let result = e.call(target.clone(), vec![Value::Nil, initial.clone()], &Scope::default(), 0).unwrap();
        assert!(identical(&result, &initial));
        let items = list([symbol("a"), symbol("b")]);
        let result = e.call(target.clone(), vec![items.clone(), initial], &Scope::default(), 0).unwrap();
        assert_eq!(crate::eval::integer(&result), Some(11));
        let result = e.call(target, vec![items, crate::eval::integer_value(-3)], &Scope::default(), 0).unwrap();
        assert_eq!(crate::eval::integer(&result), Some(1));

        evaluate(&mut e, "(def leaking-walk (items n) (if items (leaking-walk (bel/cdr items) (+ n 1)) (bel/join n nil)))");
        let source = evaluate(&mut e, "leaking-walk");
        let target = e.pure_public_closure(&source, &globe).expect("ordinary compiled walk");
        let Value::Closure(closure) = &target else { panic!("expected closure") };
        assert!(closure.accumulator.is_none());
    }

    #[test]
    fn fixed_tail_recursion_preserves_live_global_calls_after_rebinding() {
        let mut e = evaluator();
        let run = |e: &mut Evaluator, text| {
            e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap()
        };
        run(&mut e, "(def region-walk (items result) (if (bel/no items) result (region-walk (bel/cdr items) (bel/car items))))");
        let source = run(&mut e, "region-walk");
        let globe = e.globals["globe"].clone();
        let target = e.pure_public_closure(&source, &globe).expect("recursive region");
        let arguments = vec![list([symbol("first"), symbol("last")]), Value::Nil];
        let result = e.call(target, arguments.clone(), &Scope::default(), 0).unwrap();
        crate::assert_value(&result, "last");

        run(&mut e, "(set region-walk (fn (items result) 'replacement))");
        let result = e.fast_library(&[source, list(arguments), Value::Nil, globe]).unwrap();
        crate::assert_value(&result, "(replacement)");
    }

    #[test]
    fn region_list_constructor_admits_composite_and_keeps_shared_values() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = public(
            list([symbol("x")]),
            crate::Reader::new("(list x (list x))").read_one().unwrap(),
            Value::Nil,
        );
        let target = e
            .pure_public_closure(&source, &globe)
            .expect("composite list builder admission");
        let shared = list([symbol("shared")]);
        let first = e
            .call(target.clone(), vec![shared.clone()], &Scope::default(), 0)
            .unwrap();
        let second = e
            .call(target, vec![shared.clone()], &Scope::default(), 0)
            .unwrap();
        let parts = bounded_list(first.clone(), 3).unwrap();
        assert!(!identical(&first, &second));
        assert!(identical(&parts[0], &shared));
        assert!(identical(
            &bounded_list(parts[1].clone(), 2).unwrap()[0],
            &shared
        ));
        let public_list = e.evaluate_bel(symbol("list")).unwrap();
        let fields = bounded_list(public_list, 4).unwrap();
        assert!(identical(&fields[2], &symbol("list")));
        let value = e.evaluate_bel(symbol("list")).unwrap();
        let Value::Pair(first) = value else {
            unreachable!()
        };
        let Value::Pair(second) = first.borrow().1.clone() else {
            unreachable!()
        };
        let tail = second.borrow().1.clone();
        e.runtime_call("xar", vec![tail.clone(), symbol("type")])
            .unwrap();
        let args = list([shared.clone()]);
        assert!(matches!(
            e.fast_library(&[source.clone(), args.clone(), Value::Nil, globe.clone()])
                .unwrap(),
            Value::Nil
        ));
        e.runtime_call("xar", vec![tail, symbol("list")]).unwrap();
        e.activate_bundled_compiler(false);
        assert!(!matches!(
            e.fast_library(&[source, args, Value::Nil, globe]).unwrap(),
            Value::Nil
        ));
    }

    #[test]
    fn optional_literal_defaults_keep_identity_between_templates() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let first = list([symbol("value")]);
        let second = list([symbol("value")]);
        for expected in [first, second] {
            let params = list([list([symbol("o"), symbol("x"), quote(expected.clone())])]);
            let source = public(params, symbol("x"), Value::Nil);
            let target = e
                .pure_public_closure(&source, &globe)
                .expect("optional template");
            let actual = e.call(target, vec![], &Scope::default(), 0).unwrap();
            assert!(identical(&expected, &actual));
        }
        assert_eq!(e.library.regions.templates.len(), 2);
    }
    #[test]
    fn templates_release_runtime_captures_and_bound_retention() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let weak = {
            let captured = list([symbol("large-runtime-value")]);
            let Value::Pair(pair) = &captured else {
                unreachable!()
            };
            let weak = Rc::downgrade(pair);
            let lexical = list([Value::pair(symbol("captured"), captured)]);
            let body = list([symbol("bel/id"), symbol("captured"), symbol("captured")]);
            let source = public(Value::Nil, body, lexical);
            let target = e
                .pure_public_closure(&source, &globe)
                .expect("capture template");
            assert!(identical(
                &e.call(target, vec![], &Scope::default(), 0).unwrap(),
                &symbol("t")
            ));
            weak
        };
        assert!(
            weak.upgrade().is_none(),
            "the cache must not retain a captured adventure"
        );
        for _ in 0..300 {
            let source = public(Value::Nil, quote(list([symbol("constant")])), Value::Nil);
            assert!(e.pure_public_closure(&source, &globe).is_some());
        }
        assert_eq!(e.library.regions.templates.len(), 256);
        assert_eq!(e.library.regions.order.len(), 256);
    }
    #[test]
    fn quote_operand_replacement_invalidates_warm_template() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let first = list([symbol("first")]);
        let second = list([symbol("second")]);
        let body = quote(first.clone());
        let source = public(Value::Nil, body.clone(), Value::Nil);
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &first
        ));
        let Value::Pair(form) = body else {
            unreachable!()
        };
        let operand = form.borrow().1.clone();
        e.runtime_call("xar", vec![operand, second.clone()])
            .unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &second
        ));
    }
    #[test]
    fn caller_capture_name_cannot_hide_closed_callee_global_dependency() {
        let mut e = evaluator();
        for text in [
            "(set region-shared 'first)",
            "(def region-helper () region-shared)",
        ] {
            e.evaluate_bel(crate::Reader::new(text).read_one().unwrap())
                .unwrap();
        }
        let globe = e.globals["globe"].clone();
        let source = public(
            Value::Nil,
            list([symbol("region-helper")]),
            list([Value::pair(symbol("region-shared"), symbol("captured"))]),
        );
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &symbol("first")
        ));
        e.evaluate_bel(
            crate::Reader::new("(set region-shared 'second)")
                .read_one()
                .unwrap(),
        )
        .unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &symbol("second")
        ));
    }

    #[test]
    fn real_optional_field_is_admitted_not_just_interpreted() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = e.evaluate_bel(symbol("record/get")).unwrap();
        let target = e
            .pure_public_closure(&source, &globe)
            .expect("real record/get admission");
        let record = crate::Reader::new("((status ready) (owner gm))")
            .read_one()
            .unwrap();
        assert!(identical(
            &e.call(target, vec![record, symbol("owner")], &Scope::default(), 0)
                .unwrap(),
            &symbol("gm")
        ));
    }
    #[test]
    fn cyclic_global_data_is_opaque_to_speculative_guard() {
        let mut e = evaluator();
        e.evaluate_bel(
            crate::Reader::new("(set region-cycle (list 'head))")
                .read_one()
                .unwrap(),
        )
        .unwrap();
        let data = e.evaluate_bel(symbol("region-cycle")).unwrap();
        e.runtime_call("xdr", vec![data.clone(), data]).unwrap();
        let globe = e.globals["globe"].clone();
        let source = public(
            Value::Nil,
            list([symbol("bel/car"), symbol("region-cycle")]),
            Value::Nil,
        );
        let target = e
            .pure_public_closure(&source, &globe)
            .expect("finite car of cyclic data");
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &symbol("head")
        ));
    }
    #[test]
    fn cyclic_quoted_default_keeps_identity_without_traversal() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let data = list([symbol("head")]);
        e.runtime_call("xdr", vec![data.clone(), data.clone()])
            .unwrap();
        let params = list([list([symbol("o"), symbol("x"), quote(data.clone())])]);
        let source = public(params, symbol("x"), Value::Nil);
        let target = e
            .pure_public_closure(&source, &globe)
            .expect("opaque cyclic literal");
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &data
        ));
    }

    #[test]
    fn general_regions_preserve_dynamic_bindings_and_optional_scope() {
        crate::document::check_named_example(
            &mut evaluator(), include_str!("../../areas/rbel/test-callbacks.rbel.md"),
            "general-regions-preserve-dynamic-bindings-and-optional-scope",
        ).unwrap();
    }
    #[test]
    fn implicit_macro_constructor_shadow_is_not_bypassed() {
        crate::document::check_named_example(
            &mut evaluator(), include_str!("../../areas/rbel/test-callbacks.rbel.md"),
            "implicit-macro-constructor-shadow-is-not-bypassed",
        ).unwrap();
    }
    #[test]
    fn speculative_cyclic_argument_list_declines_in_bounded_time() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let arguments = list([symbol("head")]);
        e.runtime_call("xdr", vec![arguments.clone(), arguments.clone()])
            .unwrap();
        let source = public(
            symbol("args"),
            list([symbol("bel/car"), symbol("args")]),
            Value::Nil,
        );
        assert!(matches!(
            e.fast_library(&[source, arguments, Value::Nil, globe])
                .unwrap(),
            Value::Nil
        ));
    }
    #[test]
    fn mutating_quoted_data_does_not_invalidate_region_syntax() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let data = list([symbol("before")]);
        let source = public(Value::Nil, quote(data.clone()), Value::Nil);
        let target = e.pure_public_closure(&source, &globe).unwrap();
        let revision = super::super::super::character_guard::region_syntax_revision();
        e.runtime_call("xar", vec![data.clone(), symbol("after")]).unwrap();
        assert_eq!(super::super::super::character_guard::region_syntax_revision(), revision);
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &data
        ));
        let Value::Pair(data) = data else { unreachable!() };
        assert!(identical(&data.borrow().0, &symbol("after")));
    }
    #[test]
    fn shared_user_syntax_write_keeps_bootstrap_enabled_and_declines_raw_data_path() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let body = quote(symbol("before"));
        let source = public(Value::Nil, body.clone(), Value::Nil);
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &symbol("before")
        ));
        let Value::Pair(body) = body else {
            unreachable!()
        };
        let data_alias = body.borrow().1.clone();
        assert!(matches!(
            e.runtime_call(
                "rbel/fast-library",
                vec![symbol("data-cell"), data_alias.clone()]
            )
            .unwrap(),
            Value::Nil
        ));
        let native = e.compiler_dependencies();
        let public = e.public_syntax_revision;
        e.runtime_call("xar", vec![data_alias, symbol("after")])
            .unwrap();
        assert_eq!(e.compiler_dependencies(), native);
        assert!(e.public_syntax_revision > public);
        assert_eq!(
            e.bundled_compiler.as_ref().unwrap().dependencies,
            Some(native)
        );
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(identical(
            &e.call(target, vec![], &Scope::default(), 0).unwrap(),
            &symbol("after")
        ));
    }
    #[test]
    fn literal_parameters_and_apply_rest_identity_stay_public() {
        let mut e = evaluator();
        for text in [
            "((fn (lit x) x) 'a 'b)",
            "((fn (x lit y) y) 'a 'b 'c)",
            "((fn ((lit x)) t) '(a b))",
            "((fn ((o (lit x))) x) '(a b))",
        ] {
            let error = e
                .evaluate_bel(crate::Reader::new(text).read_one().unwrap())
                .err()
                .expect("literal parameter must signal");
            assert!(error.ends_with("literal-parm"), "{}: {}", text, error);
        }
        let text="(let args (list 'head 'middle 'last) (let tail (apply (fn (head . rest) rest) args) (let changed (bel/xdr tail nil) (list (bel/id tail (bel/cdr args)) args))))";
        let result = e
            .evaluate_bel(crate::Reader::new(text).read_one().unwrap())
            .unwrap();
        crate::assert_value(&result, "(t (head middle))");
    }
    #[test]
    fn lexical_dispatch_uses_live_callable_values_and_preserves_data_identity() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let params = list([symbol("f"), symbol("x"), symbol("y")]);
        let source = public(params, crate::Reader::new("(f x y)").read_one().unwrap(), Value::Nil);
        let target = e.pure_public_closure(&source, &globe).expect("lexical dispatcher");
        let id = value_for(&symbol("bel/id"), globe.clone()).unwrap();
        let join = value_for(&symbol("bel/join"), globe.clone()).unwrap();
        let row = list([symbol("head")]);
        crate::assert_value(&e.call(target.clone(), vec![id, row.clone(), row.clone()], &Scope::default(), 0).unwrap(), "t");
        let result = e.call(target, vec![join, row.clone(), Value::Nil], &Scope::default(), 0).unwrap();
        let Value::Pair(pair) = result else {
            panic!("join pair")
        };
        assert!(identical(&pair.borrow().0, &row));
        assert!(e.pure_public_closure_with_shadows(&source, &globe, dynamic_flag("err")).is_some());
        assert!(e.pure_public_closure_with_shadows(&source, &globe, dynamic_flag("lock")).is_some());
    }
    #[test]
    fn lexical_dispatch_allows_absent_optional_callbacks_but_preserves_live_ones() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let mut evaluate = |text| e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap();
        let predicate = evaluate("(let f bel/caris (let x 'drop (fn (_) (bel/no (f _ x)))))");
        let callback = evaluate("(fn (x) (bel/xdr region-optional-callback-events (bel/join x (bel/cdr region-optional-callback-events))))");
        evaluate("(set region-optional-callback-events (bel/join nil nil))");
        let keep = value_for(&symbol("bel/keep"), globe.clone()).unwrap();
        let retained = list([symbol("retain")]);
        let data = list([list([symbol("drop")]), retained.clone()]);
        let result = e.fast_library(&[keep, list([predicate, data]), Value::Nil, globe.clone()]).unwrap();
        let filtered = bounded_list(result, 1).expect("bridged keep result");
        assert_eq!(filtered.len(), 1);
        let items = bounded_list(filtered[0].clone(), 1).unwrap();
        assert_eq!(items.len(), 1);
        assert!(identical(&items[0], &retained));

        let source = public(
            list([symbol("f"), symbol("value"), symbol("key"), symbol("callback")]),
            crate::Reader::new("(f value key callback)").read_one().unwrap(), Value::Nil,
        );
        let target = e.pure_public_closure(&source, &globe).unwrap();
        let caris = value_for(&symbol("bel/caris"), globe).unwrap();
        assert!(e.call(target, vec![caris, retained, symbol("retain"), callback], &Scope::default(), 0).is_err());
        crate::assert_value(&e.evaluate_bel(symbol("region-optional-callback-events")).unwrap(), "(nil)");
    }

    #[test]
    fn captured_binary_callback_follows_live_keys_rows_and_functions() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let function = super::entry(symbol("f"), value_for(&symbol("bel/caris"), globe.clone()).unwrap());
        let key = super::entry(symbol("key"), symbol("b"));
        let source = public(list([symbol("item")]), crate::Reader::new("(f item key)").read_one().unwrap(),
            list([function.clone(), key.clone()]));
        let row = Value::pair(symbol("a"), symbol("tail"));
        let target = e.pure_public_closure(&source, &globe).unwrap();
        if e.trusted_printer_image && e.trusted_bundled_dependencies_current() {
            let Value::Closure(bound) = &target else { panic!("expected bound callback") };
            assert!(bound.lexical.get("key").is_some_and(|value| identical(value, &symbol("b"))));
            assert!(bound.lexical.get("rbel-region-bridges").is_none());
        }
        let invoke = |e: &mut Evaluator, target: &Value, item| {
            e.call(target.clone(), vec![item], &Scope::default(), 0)
        };
        crate::assert_value(&invoke(&mut e, &target, row.clone()).unwrap(), "nil");
        e.runtime_call("xar", vec![row.clone(), symbol("b")]).unwrap();
        crate::assert_value(&invoke(&mut e, &target, row.clone()).unwrap(), "t");
        let number = crate::Reader::new("(lit num foreign integer (foreign-integer nil))").read_one().unwrap();
        assert!(invoke(&mut e, &target, list([symbol("b"), number])).is_err());

        e.runtime_call("xdr", vec![key.clone(), Value::Nil]).unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        crate::assert_value(&invoke(&mut e, &target, Value::Nil).unwrap(), "nil");
        crate::assert_value(&invoke(&mut e, &target, list([Value::Nil])).unwrap(), "t");
        crate::assert_value(&invoke(&mut e, &target, row.clone()).unwrap(), "nil");

        e.runtime_call("xdr", vec![key, list([symbol("b")])]).unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        crate::assert_value(&invoke(&mut e, &target, list([list([symbol("b")])])).unwrap(), "t");
        e.runtime_call("xdr", vec![function, value_for(&symbol("bel/begins"), globe.clone()).unwrap()]).unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        crate::assert_value(&invoke(&mut e, &target, row).unwrap(), "t");
    }

    #[test]
    fn captured_binary_callback_declines_literal_operators_before_dispatch() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        for name in ["t", "o", "apply"] {
            let text = format!("(list 'lit 'clo (list (bel/join '{name} bel/caris) (bel/join 'k 'a)) '(x) '({name} x k))");
            let source = error_test_eval(&mut e, &text);
            assert!(e.pure_public_closure(&source, &globe).is_none(), "{name}");
            if name != "apply" {
                let call = crate::Reader::new(&format!("({text} '(a))")).read_one().unwrap();
                assert_eq!(e.evaluate_bel(call).err().as_deref(), Some("Bel evaluator: cannot-apply"));
            }
        }
        let result = error_test_eval(&mut e,
            "((list 'lit 'clo (list (bel/join 'apply bel/caris) (bel/join 'k '(a a))) '(x) '(apply x k)) bel/id)");
        crate::assert_value(&result, "t");
    }

    #[test]
    fn captured_binary_callback_preserves_suffix_and_dynamic_effect_order() {
        crate::document::check_named_example(
            &mut evaluator(), include_str!("../../areas/rbel/test-callbacks.rbel.md"),
            "captured-binary-callback-preserves-suffix-and-dynamic-effect-order",
        ).unwrap();
    }

    #[test]
    fn lexical_dispatch_refuses_callback_bridges_before_running_user_code() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        e.evaluate_bel(crate::Reader::new("(set region-dispatch-events (bel/join nil nil))").read_one().unwrap()).unwrap();
        let callback = e.evaluate_bel(crate::Reader::new("(fn (x) (bel/xdr region-dispatch-events (bel/join x (bel/cdr region-dispatch-events))))").read_one().unwrap()).unwrap();
        let params = list([symbol("f"), symbol("callback"), symbol("items")]);
        let source = public(params, crate::Reader::new("(f callback items)").read_one().unwrap(), Value::Nil);
        let target = e.pure_public_closure(&source, &globe).unwrap();
        let map = value_for(&symbol("bel/map"), globe.clone()).unwrap();
        let items = list([symbol("a"), symbol("b")]);
        assert!(e.call(target, vec![map.clone(), callback.clone(), items.clone()], &Scope::default(), 0).is_err());
        crate::assert_value(&e.evaluate_bel(symbol("region-dispatch-events")).unwrap(), "(nil)");
        e.evaluate_bel(list([quote(source), quote(map), quote(callback), quote(items)])).unwrap();
        crate::assert_value(&e.evaluate_bel(symbol("region-dispatch-events")).unwrap(), "(nil b a)");
    }
    #[test]
    fn lexical_dispatch_refuses_capability_before_host_effects() {
        let mut evaluator = evaluator();
        let calls = Rc::new(std::cell::Cell::new(0));
        let observed = calls.clone();
        evaluator.capabilities.insert(Rc::from("test"), Rc::new(move |value| {
            observed.set(observed.get() + 1);
            Ok(value)
        }));
        let globe = evaluator.globals["globe"].clone();
        let params = list([symbol("f"), symbol("name"), symbol("request")]);
        let source = public(params, crate::Reader::new("(f name request)").read_one().unwrap(), Value::Nil);
        let target = evaluator.pure_public_closure(&source, &globe).expect("lexical dispatcher");
        let capability = value_for(&symbol("rbel/capability"), globe).unwrap();
        let arguments = vec![capability, text_value("test"), Value::Nil];
        assert!(evaluator.call(target, arguments, &Scope::default(), 0).is_err());
        assert_eq!(calls.get(), 0, "declined region must not call the host");

        let form = crate::Reader::new(r#"(rbel/capability "test" nil)"#).read_one().unwrap();
        assert!(evaluator.evaluate_bel(form).is_ok());
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn captured_dispatch_rechecks_nested_live_cells_and_keeps_raw_values() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = e.evaluate_bel(crate::Reader::new("(let f bel/id (let first (fn (x y) (f x y)) (fn (x y) (first x y))))").read_one().unwrap()).unwrap();
        let fields = bounded_list(source.clone(), 5).unwrap();
        let cell = bounded_list(fields[2].clone(), 256).unwrap().into_iter().find(|cell|             matches!(cell, Value::Pair(pair) if identical(&pair.borrow().0, &symbol("f")))).unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        crate::assert_value(&e.call(target, vec![symbol("a"), symbol("b")], &Scope::default(), 0).unwrap(), "nil");
        let join = value_for(&symbol("bel/join"), globe.clone()).unwrap();
        e.runtime_call("xdr", vec![cell, join]).unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        crate::assert_value(&e.call(target, vec![symbol("a"), symbol("b")], &Scope::default(), 0).unwrap(), "(a . b)");
        let outer = public(list([symbol("x"), symbol("y")]), crate::Reader::new("(bel/join f (f x y))").read_one().unwrap(), list([super::entry(symbol("f"), source.clone())]));
        let target = e.pure_public_closure(&outer, &globe).unwrap();
        let result = e.call(target, vec![symbol("a"), symbol("b")], &Scope::default(), 0).unwrap();
        let Value::Pair(result) = result else {
            panic!("raw data result")
        };
        assert!(identical(&result.borrow().0, &source));
        crate::assert_value(&result.borrow().1, "(a . b)");
    }
    #[test]
    fn captured_dispatch_cycles_and_deep_proof_chains_decline_boundedly() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let params = list([symbol("x"), symbol("y")]);
        let body = crate::Reader::new("(f x y)").read_one().unwrap();
        let cell = super::entry(symbol("f"), Value::Nil);
        let source = public(params.clone(), body.clone(), list([cell.clone()]));
        e.runtime_call("xdr", vec![cell, source.clone()]).unwrap();
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(e.call(target, vec![symbol("a"), symbol("b")], &Scope::default(), 0).is_err());
        let mut source = value_for(&symbol("bel/id"), globe.clone()).unwrap();
        for _ in 0..40 {
            source = public(params.clone(), body.clone(), list([super::entry(symbol("f"), source)]));
        }
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(e.call(target, vec![symbol("a"), symbol("b")], &Scope::default(), 0).is_err());
        assert_eq!(e.library.regions.templates.len(), 1, "one reusable body, no capture-instance cache");
    }
    #[test]
    fn captured_dispatch_does_not_run_effectful_closures_during_proof() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        e.evaluate_bel(crate::Reader::new("(set region-dispatch-effects (bel/join nil nil))").read_one().unwrap()).unwrap();
        let effect = e.evaluate_bel(crate::Reader::new("(fn (x) (bel/xdr region-dispatch-effects (bel/join x (bel/cdr region-dispatch-effects))))").read_one().unwrap()).unwrap();
        let source = public(list([symbol("x")]), crate::Reader::new("(f x)").read_one().unwrap(), list([super::entry(symbol("f"), effect)]));
        let target = e.pure_public_closure(&source, &globe).unwrap();
        assert!(e.call(target, vec![symbol("once")], &Scope::default(), 0).is_err());
        crate::assert_value(&e.evaluate_bel(symbol("region-dispatch-effects")).unwrap(), "(nil)");
        e.evaluate_bel(list([quote(source), quote(symbol("once"))])).unwrap();
        crate::assert_value(&e.evaluate_bel(symbol("region-dispatch-effects")).unwrap(), "(nil once)");
    }
    #[test]
    fn captured_dispatch_templates_release_derived_runtime_environments() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let weak = {
            let payload = list([symbol("payload")]);
            let Value::Pair(pair) = &payload else {
                unreachable!()
            };
            let weak = Rc::downgrade(pair);
            let leaf = public(list([symbol("x")]), symbol("x"), list([super::entry(symbol("unused"), payload)]));
            let source = public(list([symbol("x")]), crate::Reader::new("(f x)").read_one().unwrap(), list([super::entry(symbol("f"), leaf)]));
            let target = e.pure_public_closure(&source, &globe).unwrap();
            crate::assert_value(&e.call(target, vec![symbol("value")], &Scope::default(), 0).unwrap(), "value");
            weak
        };
        assert!(weak.upgrade().is_none(), "template retained an activation's derived row");
    }
    #[test]
    fn lexical_dispatch_cache_obeys_private_helper_rebinding_body_edits_and_restore() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = public(list([symbol("f"), symbol("x"), symbol("y")]), crate::Reader::new("(f x y)").read_one().unwrap(), Value::Nil);
        let id = value_for(&symbol("bel/id"), globe.clone()).unwrap();
        let arguments = list([id, symbol("a"), symbol("a")]);
        let call = [source, arguments, Value::Nil, globe];
        crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
        let original = e.globals["rbel/region-dispatch"].clone();
        e.runtime_form(crate::Reader::new("(rbel-bind 'rbel/region-dispatch (rbel-closure (function bridges arguments) 'wrong))").read_one().unwrap()).unwrap();
        crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
        e.globals.insert(Rc::from("rbel/region-dispatch"), original.clone());
        e.activate_bundled_compiler(false);
        crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
        let Value::Closure(closure) = original else {
            panic!("private dispatcher closure")
        };
        let Value::Pair(body) = &closure.body else {
            panic!("dispatcher body")
        };
        assert!(body.compiled_syntax.get());
        let head = body.borrow().0.clone();
        e.runtime_call("xar", vec![closure.body.clone(), symbol("quote")]).unwrap();
        crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
        e.runtime_call("xar", vec![closure.body.clone(), head]).unwrap();
        e.activate_bundled_compiler(false);
        crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
    }
    #[test]
    fn trusted_if_reattachment_requires_descriptor_and_live_registry_identity() {
        let mut e = evaluator();
        let original = e.globals["if"].clone();
        assert!(trusted_host_if(&e.globals).is_some());
        let replacement = e.globals["with"].clone();
        e.globals.insert("if".into(), replacement);
        assert!(Library::prepare(&e.globals).regions.host_if.is_none());

        e.globals.insert("if".into(), original);
        let registry = e.globals["bootstrap-primitives"].clone();
        let replacement = Value::pair(
            symbol("bootstrap-expand-if"),
            Value::Primitive(Primitive::Id),
        );
        e.globals.insert(
            "bootstrap-primitives".into(),
            Value::pair(replacement, registry),
        );
        assert!(Library::prepare(&e.globals).regions.host_if.is_none());

        let cyclic = Value::pair(Value::Nil, Value::Nil);
        if let Value::Pair(pair) = &cyclic {
            pair.borrow_mut().1 = cyclic.clone();
        }
        e.globals.insert("bootstrap-primitives".into(), cyclic);
        assert!(trusted_host_if(&e.globals).is_none());
    }

    #[test]
    fn private_error_calls_are_declines_but_values_and_shadows_remain_reads() {
        let mut e = evaluator();
        e.runtime_form(
            crate::Reader::new("(rbel-bind 'region-lock-reader (rbel-closure nil lock))")
                .read_one()
                .unwrap(),
        )
        .unwrap();
        e.runtime_form(
            crate::Reader::new("(rbel-bind 'region-if-alias if)")
                .read_one()
                .unwrap(),
        )
        .unwrap();
        for (text, expected) in [
            (
                "(rbel-closure nil (region-if-alias t 'ok (err 'private-failure)))",
                0,
            ),
            ("(rbel-closure nil (err 'private-failure))", 0),
            ("(rbel-closure nil err)", 1),
            ("(rbel-closure nil (err outs))", 8),
            ("(rbel-closure nil (err (region-lock-reader)))", 2),
            ("(rbel-closure nil (err err))", 1),
            ("(rbel-closure nil (fn (err) t t))", 1),
            ("(rbel-closure nil (let (err x) '(a b) t))", 1),
            ("(rbel-closure nil (with (err t) (err 'argument)))", 1),
            ("(rbel-closure nil (id err err))", 1),
            ("(rbel-closure (err) (err 'argument))", 1),
            (
                "(rbel-closure nil ((rbel-closure (err) (err 'local)) t))",
                1,
            ),
            (
                "((rbel-closure (err) (rbel-closure nil (err 'capture))) t)",
                1,
            ),
        ] {
            let target = e
                .runtime_form(crate::Reader::new(text).read_one().unwrap())
                .unwrap();
            assert_eq!(host_references(&e, &target), expected, "{}", text);
        }
        let aliased = e
            .runtime_form(
                crate::Reader::new("(rbel-closure nil (region-if-alias t 'ok (err 'failure)))")
                    .read_one()
                    .unwrap(),
            )
            .unwrap();
        let unknown_macro = e.globals["with"].clone();
        e.globals.insert("region-if-alias".into(), unknown_macro);
        assert_eq!(host_references(&e, &aliased), 1);

        // A cached proof cannot survive a mutation of the trusted macro.
        // The ordinary compiler dependency guard runs before region admission.
        let before = e.compiler_dependencies();
        let canonical = e.library.regions.host_if.clone().unwrap();
        e.call(
            Value::Primitive(Primitive::Xdr),
            vec![canonical, Value::Nil],
            &Scope::default(),
            0,
        )
        .unwrap();
        assert_ne!(e.compiler_dependencies(), before);
        assert!(!e.has_bundled_compiler());
    }
    #[test]
    fn selected_captured_dynamic_reads_decline_and_pure_calls_survive_shadows() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = e.evaluate_bel(crate::Reader::new("(let f = (let g (fn (x y) (f (bel/car x) y)) (let x 'd (fn (_) (bel/no (g _ x))))))").read_one().unwrap()).unwrap();
        let shadows = dynamic_flag("err") | dynamic_flag("lock");
        let target = e.pure_public_closure_with_shadows(&source, &globe, shadows).unwrap();
        crate::assert_value(&e.call(target, vec![list([symbol("a")])], &Scope::default(), 0).unwrap(), "t");
        let source = e.evaluate_bel(crate::Reader::new("(let f (fn (x) lock) (fn (x) (f x)))").read_one().unwrap()).unwrap();
        let target = e.pure_public_closure_with_shadows(&source, &globe, shadows).unwrap();
        assert!(e.call(target, vec![symbol("a")], &Scope::default(), 0).is_err());
    }
    #[test]
    fn captured_callback_error_replays_public_handler_once() {
        crate::document::check_named_example(
            &mut evaluator(), include_str!("../../areas/rbel/test-callbacks.rbel.md"),
            "captured-callback-error-replays-public-handler-once",
        ).unwrap();
    }


    fn error_test_eval(e: &mut Evaluator, text: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap()
    }

    #[test]
    fn public_error_calls_admit_success_and_decline_failure_under_handlers() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = error_test_eval(&mut e, "(fn (x) (if x x (bel/err 'failure)))");
        let shadows = dynamic_flag("err") | dynamic_flag("lock");
        let target = e.pure_public_closure_with_shadows(&source, &globe, shadows)
            .expect("a canonical error call is a pure decline");
        crate::assert_value(&e.call(target.clone(), vec![symbol("ok")], &Scope::default(), 0).unwrap(), "ok");
        assert!(e.call(target, vec![Value::Nil], &Scope::default(), 0).is_err());
        let call = [source, list([Value::Nil]), Value::Nil, globe];
        crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
    }

    #[test]
    fn public_error_operands_and_handlers_execute_once_after_decline() {
        for reference in [false, true] {
            let mut e = evaluator();
            if reference { e.bundled_compiler = None; }
            let text = "(do (set error-region-events (bel/join nil nil)) (let f (fn () (bel/err (do (bel/xdr error-region-events (bel/join 'operand (bel/cdr error-region-events))) 'failure))) (dyn lock t (dyn err (fn (message) (do (bel/xdr error-region-events (bel/join 'handler (bel/cdr error-region-events))) 'caught)) (f)))))";
            crate::assert_value(&error_test_eval(&mut e, text), "caught");
            crate::assert_value(&error_test_eval(&mut e, "error-region-events"), "(nil handler operand)");
            let text = "(let f (fn () (bel/err 'failure)) (dyn lock t (dyn err (fn (message) (do (bel/xdr error-region-events (bel/join 'pure-handler (bel/cdr error-region-events))) 'caught)) (f))))";
            crate::assert_value(&error_test_eval(&mut e, text), "caught");
            crate::assert_value(&error_test_eval(&mut e, "error-region-events"), "(nil pure-handler handler operand)");
        }
    }

    #[test]
    fn public_error_dependency_calls_values_patterns_and_quotes_are_distinct() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let bindings = symbol_bindings(globe.clone()).unwrap();
        assert!(canonical_public_error(&e, &bindings["bel/err"]));
        let binding = |_: &Evaluator, name: &str| bindings.get(name).cloned();
        e.public_cell(&symbol("bel/err"), &globe).unwrap();
        assert!(e.has_region_binding_index(&globe));
        for (text, expected) in [
            ("(bel/err 'failure)", 0),
            ("(if x x (bel/err 'failure))", 0),
            ("(or x (bel/err 'failure))", 0),
            ("(list (bel/err 'failure))", 0),
            ("(bel/err err)", 1),
            ("(bel/id 'a err)", 1),
            ("(bel/id err err)", 1),
            ("(let err 'bound (bel/err 'failure))", 1),
            ("(let (err x) '(a b) (bel/err 'failure))", 1),
            ("(find (fn (err) (bel/err 'failure)) xs)", 1),
            ("(with (err t) (bel/err 'failure))", 1),
            ("'(bel/err (bel/err err))", 0),
            ("(find (fn (quote err) (bel/err 'failure)) xs)", 1),
            ("(let (quote err) '(a b) (bel/err 'failure))", 1),
        ] {
            let body = crate::Reader::new(text).read_one().unwrap();
            let (_, flags) = dependencies(&mut e, &globe, &Value::Nil, &body, &[], binding).unwrap();
            let (_, indexed) = dependencies(&mut e, &globe, &Value::Nil, &body, &[],
                Evaluator::indexed_region_binding).unwrap();
            assert_eq!(flags, expected, "{text}");
            assert_eq!(indexed, expected, "{text}");
        }
        let body = crate::Reader::new("(quote err)").read_one().unwrap();
        assert_eq!(dependencies(&mut e, &globe, &Value::Nil, &body, &[Rc::from("quote")], binding).unwrap().1, 1);
        let params = crate::Reader::new("(quote err)").read_one().unwrap();
        let body = crate::Reader::new("(bel/err 'failure)").read_one().unwrap();
        assert_eq!(dependencies(&mut e, &globe, &params, &body, &[], binding).unwrap().1, 1);
        for text in [
            "(fn () err)",
            "(fn (err) (bel/err 'failure))",
            "(let err bel/err (fn () (bel/err 'failure)))",
            "(fn () (let err 'bound (bel/err 'failure)))",
            "(fn () (let (err x) '(a b) (bel/err 'failure)))",
        ] {
            let source = error_test_eval(&mut e, text);
            assert!(e.pure_public_closure_with_shadows(&source, &globe, dynamic_flag("err")).is_none(), "{text}");
        }
        crate::assert_value(&error_test_eval(&mut e, "(dyn err 'live ((fn () err)))"), "live");
        crate::assert_value(&error_test_eval(&mut e, "(dyn err 'live ((fn () '(bel/err err))))"), "(bel/err err)");
    }

    #[test]
    fn public_error_warm_proof_obeys_public_and_private_rebinding() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = error_test_eval(&mut e, "(fn (x) (if x x (bel/err 'failure)))");
        let call = [source.clone(), list([symbol("ok")]), Value::Nil, globe.clone()];
        crate::assert_value(&e.fast_library(&call).unwrap(), "(ok)");
        let Value::Pair(cell) = e.public_cell(&symbol("bel/err"), &globe).unwrap() else { unreachable!() };
        let original = cell.borrow().1.clone();
        let replacement = error_test_eval(&mut e, "(fn (message) 'rebound)");
        e.runtime_call("xdr", vec![Value::Pair(cell.clone()), replacement]).unwrap();
        crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
        crate::assert_value(&error_test_eval(&mut e, "((fn () (bel/err 'failure)))"), "rebound");
        e.runtime_call("xdr", vec![Value::Pair(cell), original]).unwrap();
        e.activate_bundled_compiler(false);
        crate::assert_value(&e.fast_library(&call).unwrap(), "(ok)");

        let registry = e.globals["bootstrap-primitives"].clone();
        let entry = bounded_list(registry.clone(), 1024).unwrap().into_iter().find(|entry|
            matches!(entry, Value::Pair(cell) if identical(&cell.borrow().0, &symbol("err")))).unwrap();
        let original = if let Value::Pair(cell) = &entry { cell.borrow().1.clone() } else { unreachable!() };
        e.runtime_call("xdr", vec![entry.clone(), Value::Primitive(Primitive::Id)]).unwrap();
        assert!(!canonical_public_error(&e, &list([symbol("lit"), symbol("prim"), symbol("err")])));
        crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
        e.runtime_call("xdr", vec![entry, original]).unwrap();
        e.activate_bundled_compiler(false);
        crate::assert_value(&e.fast_library(&call).unwrap(), "(ok)");
        let original = e.globals["err"].clone();
        e.globals.insert(Rc::from("err"), Value::Primitive(Primitive::Id));
        crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
        e.globals.insert(Rc::from("err"), original);
        e.activate_bundled_compiler(false);
        crate::assert_value(&e.fast_library(&call).unwrap(), "(ok)");
    }

    #[test]
    fn public_error_speculation_never_formats_user_payload() {
        let mut e = evaluator();
        let globe = e.globals["globe"].clone();
        let source = error_test_eval(&mut e, "(fn (payload) (bel/err payload))");
        let target = e.pure_public_closure_with_shadows(&source, &globe, dynamic_flag("err")).unwrap();
        let cyclic = Value::pair(symbol("payload"), Value::Nil);
        e.runtime_call("xdr", vec![cyclic.clone(), cyclic.clone()]).unwrap();
        let error = e.call(target, vec![cyclic], &Scope::default(), 0).err().expect("private decline");
        assert_eq!(error, "rbel-region-declined");
        crate::assert_value(&error_test_eval(&mut e, "(let payload (list 'complex '(nested data)) (dyn lock t (dyn err (fn (message) (bel/id message payload)) ((fn (x) (bel/err x)) payload))))"), "t");
    }

}

#[cfg(test)]
mod typed_countdown_tests {
    use super::*;

    fn evaluator() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.protect_bundled_compiler();
        e
    }

    fn evaluate(e: &mut Evaluator, text: &str) -> Value {
        let form = crate::document_repl::read_one(e, text).unwrap();
        e.evaluate_bel(form).unwrap_or_else(|error| panic!("{text}: {error}"))
    }

    // Inspect the actual prepared target, including the private helpers.
    // A successful public replay alone would also produce the right result.
    fn countdown_lowered(e: &mut Evaluator, call: &[Value; 4]) -> bool {
        fn contains(expr: &Value, helper: &Value) -> bool {
            let Value::Pair(pair) = expr else { return identical(expr, helper) };
            let fields = pair.borrow();
            contains(&fields.0, helper) || contains(&fields.1, helper)
        }
        let pattern = e.checked_traversal_pattern(&call[0], &call[1], &call[3]).unwrap();
        let Value::Closure(target) = e.prepare_public_root(&call[0], &call[3], 0, Some(pattern)).unwrap()
            else { panic!("expected a compiled traversal") };
        ["rbel/countdown-start", "rbel/countdown-step", "rbel/countdown-equal"]
            .iter().all(|name| contains(&target.body, &e.globals[*name]))
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn counted_initial_returns_keep_second_visit_targets_and_rollback() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        fn sites(v: &Value, found: &mut Vec<Rc<crate::Pair>>, depth: usize) {
            if depth == 0 { return; }
            let Value::Pair(cell) = v else { return };
            let fields = cell.borrow();
            if identical(&fields.0, &symbol("quote")) { found.push(cell.clone()); return; }
            sites(&fields.0, found, depth - 1);
            sites(&fields.1, found, depth - 1);
        }
        use base::aot::counted::INITIAL;
        let mut e = evaluator();
        let source = evaluate(&mut e, "bel/first");
        let globe = e.globals["globe"].clone();
        let shared = list([symbol("row")]);
        let rows = Value::list(std::iter::repeat_n(shared.clone(), 4), symbol("untouched"));
        let counts = ["0","1","2","4"].map(|s| evaluate(&mut e, s));
        let args = vec![counts[3].clone(), rows.clone()];
        let pattern = e.checked_traversal_pattern(&source, &list(args.clone()), &globe).unwrap();
        let target = e.prepare_public_root(&source, &globe, 0, Some(pattern)).unwrap();
        let prior = e.call(target.clone(), args.clone(), &Scope::default(), 0).unwrap();
        let Value::Closure(body) = &target else { unreachable!() };
        let mut quotes = Vec::new();
        sites(&body.body, &mut quotes, 32);
        let history = || quotes.iter().map(|site| {
            site.host_expansion.borrow().as_ref().map(|entry| (
                entry.revision, entry.form.clone(), entry.immediate_call.as_ref().and_then(|c| c.target.get())
            ))
        }).collect::<Vec<_>>();
        let original = history();
        let revision = e.expansion_revision;
        for (n, amount) in counts.into_iter().zip([0, 1, 2, 4]) {
            INITIAL.set(0);
            let fresh = e.isolated_expansions(|e| e.at_pending_writes(2, |e| {
                let value = e.call(target.clone(), vec![n, rows.clone()], &Scope::default(), 0).ok()?;
                if amount >= 2 {
                    for (entry, old) in history().iter().zip(&original) {
                        let Some((_, _, target)) = old else { assert!(entry.is_none()); continue };
                        let (r, _, current) = entry.as_ref().unwrap();
                        assert_eq!(*r, revision + 2);
                        assert!(*target == *current);
                    }
                }
                Some(value)
            })).unwrap();
            assert_eq!(INITIAL.get(), usize::from(amount >= 2));
            assert_eq!(e.expansion_revision, revision);
            for (entry, old) in history().iter().zip(&original) {
                let Some((before, original, first)) = old else { assert!(entry.is_none()); continue };
                let (after, restored, second) = entry.as_ref().unwrap();
                assert_eq!(*before, *after);
                assert!(identical(original, restored) && first == second);
            }
            assert!(!identical(&fresh, &prior));
            let out = bounded_list(fresh, 4).unwrap();
            assert_eq!(out.len(), amount);
            assert!(out.iter().all(|v| identical(v, &shared)));
        }
    }

    #[test]
    fn counted_constructor_preserves_unread_data_and_fresh_return_cells() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        evaluate(&mut e, "(def copied-rows (amount|bel/whole input)
            (if (or (= amount 0) (bel/no input)) nil
                (bel/join (bel/car input) (copied-rows (- amount 2) (bel/cdr input)))))");
        let shared = list([symbol("row")]);
        let rows = Value::list(std::iter::repeat_n(shared.clone(), 4), symbol("unread"));
        for (name, count) in [("bel/first", "4"), ("copied-rows", "8")] {
            let call = [evaluate(&mut e, name), list([evaluate(&mut e, count), rows.clone()]),
                Value::Nil, e.globals["globe"].clone()];
            assert!(countdown_lowered(&mut e, &call));
            let mut previous = Vec::new();
            for _ in 0..2 {
                #[cfg(rbel_startup_images)]
                base::aot::counted::STEPS.set(0);
                let [mut out] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
                #[cfg(rbel_startup_images)]
                assert!(base::aot::counted::STEPS.get() >= 2, "no constructor steps for {name}");
                let mut tail = rows.clone();
                for _ in 0..4 {
                    assert!(!identical(&out, &tail));
                    assert!(!previous.iter().any(|prior| identical(&out, prior)));
                    previous.push(out.clone());
                    let (Value::Pair(copy), Value::Pair(original)) = (out, tail) else { panic!() };
                    assert!(identical(&copy.borrow().0, &shared));
                    out = copy.borrow().1.clone();
                    tail = original.borrow().1.clone();
                }
                assert!(matches!(out, Value::Nil));
            }
        }
        crate::assert_value(&evaluate(&mut e, "(bel/eif msg (copied-rows 7 '(a b c d e)) msg nil)"), "mistype");
        crate::assert_value(&evaluate(&mut e, "(copied-rows 8 '(a b))"), "(a b)");
        crate::assert_value(&evaluate(&mut e, "(copied-rows 0 'unread)"), "nil");
        let ring = Value::pair(shared.clone(), Value::Nil);
        let Value::Pair(cell) = &ring else { unreachable!() };
        cell.borrow_mut().1 = ring.clone();
        let args = list([evaluate(&mut e, "5"), ring.clone()]);
        let call = [evaluate(&mut e, "bel/first"), args, Value::Nil, e.globals["globe"].clone()];
        let answer = e.fast_library(&call);
        cell.borrow_mut().1 = Value::Nil;
        let [rows] = base::fields(&answer.unwrap()).unwrap();
        let copies = bounded_list(rows, 5).unwrap();
        assert_eq!(copies.len(), 5);
        assert!(copies.iter().all(|v| identical(v, &shared)));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn counted_constructor_runs_the_live_terminal_and_replays_only_waiting_calls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        let read = |s| crate::Reader::new(s).read_one().unwrap();
        let source = evaluate(&mut e, "bel/first");
        let globe = e.globals["globe"].clone();
        let args = vec![evaluate(&mut e, "8"), read("(a b c d e f g h unread)")];
        let pattern = e.checked_traversal_pattern(&source, &list(args.clone()), &globe).unwrap();
        let target = e.prepare_public_root(&source, &globe, 0, Some(pattern)).unwrap();
        let original = e.call(target.clone(), args.clone(), &Scope::default(), 0).unwrap();
        crate::assert_value(&original, "(a b c d e f g h)");

        // The generated function tests an actual closure and then selects
        // its own terminal. Change just that unselected operand using Bel.
        let Value::Closure(private) = &target else { unreachable!() };
        let [_, function] = base::fields(&private.body).unwrap();
        let [_, _, check] = base::fields(&function).unwrap();
        let [_, _, branch, _] = base::fields(&check).unwrap();
        let [_, _, terminal, _] = base::fields(&branch).unwrap();
        crate::assert_value(&terminal, "(quote nil)");
        e.runtime_call("xar", vec![terminal.clone(), symbol("rbel-bind")]).unwrap();
        e.runtime_call("xdr", vec![terminal, read("((quote reduce)
            (rbel-closure (op inputs) (join (car (cdr inputs)) (car inputs))))")]).unwrap();

        // The changed reducer reverses the two operands. Check order, count,
        // and the actual value returned by the one terminal binding write.
        let revision = e.expansion_revision;
        base::aot::counted::STEPS.set(0);
        let mut result = e.call(target, args, &Scope::default(), 0).unwrap();
        assert!(base::aot::counted::STEPS.get() >= 2);
        assert_eq!(e.expansion_revision, revision + 1);
        for name in ["a", "b", "c", "d", "e", "f", "g", "h"] {
            let Value::Pair(row) = result else { panic!("missing {name}") };
            assert!(identical(&row.borrow().1, &symbol(name)));
            result = row.borrow().0.clone();
        }
        assert!(identical(&result, &e.globals["reduce"]));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn counted_constructor_keeps_the_lazy_terminal_at_pending_revisions() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        fn terminal(body: &Value, depth: usize) -> Option<Value> {
            let Value::Pair(cell) = body else { return None };
            let depth = depth.checked_sub(1)?;
            if matches!(base::fields(body), Some([name,Value::Nil]) if identical(&name, &symbol("quote")))
                && cell.host_expansion.borrow().is_some()
            { return Some(body.clone()); }
            let (a,d) = cell.borrow().clone();
            terminal(&a,depth).or_else(|| terminal(&d,depth))
        }
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        for pending in 0..=2 {
            let mut e = evaluator();
            let mut peer = evaluator();
            let other = peer.runtime_form(read(r"(rbel-closure args \Z)")).unwrap();
            let entry = Value::pair(symbol("bootstrap-expand-quote"), other);
            let registry = Value::pair(entry, peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol("quote"), e.globals["quote"].clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            let source = evaluate(&mut e, "bel/first");
            let globe = e.globals["globe"].clone();
            let args = vec![evaluate(&mut e, "4"), read("(a b c d untouched)")];
            let pattern = e.checked_traversal_pattern(&source, &list(args.clone()), &globe).unwrap();
            let target = e.prepare_public_root(&source, &globe, 0, Some(pattern)).unwrap();
            while peer.expansion_revision >= e.expansion_revision {
                e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            }
            let value = e.call(target.clone(), args.clone(), &Scope::default(), 0).unwrap();
            crate::assert_value(&value, "(a b c d)");
            let Value::Closure(private) = &target else { panic!() };
            let site = terminal(&private.body, 48).expect("warm quoted nil terminal");
            let earlier = e.expansion_revision;
            assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Character('Z'))));
            while peer.expansion_revision < earlier + pending {
                peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            }
            assert!(matches!(peer.runtime_form(site), Ok(Value::Character('Z'))));
            drop(peer);
            let result = e.with_expansion_history(|e| e.at_pending_writes(pending as usize,
                |e| e.call(target, args, &Scope::default(), 0).ok())).unwrap();
            assert_eq!(earlier, e.expansion_revision);
            let mut value = result;
            for name in ["a","b","c","d"] {
                let Value::Pair(row) = value else { panic!() };
                assert!(identical(&row.borrow().0, &symbol(name)));
                value = row.borrow().1.clone();
            }
            assert!(matches!(value, Value::Character('Z')));
        }
    }

    #[test]
    fn lowers_non_tail_and_tail_calls_but_keeps_escaping_numbers() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        evaluate(&mut e, "(def region-hop (k|bel/whole rows) (if (= k 1) rows (region-hop (- k 2) (bel/cdr rows))))");
        evaluate(&mut e, "(def region-show (k|bel/whole rows) (if (= k 0) nil (bel/join k (region-show (- k 1) rows))))");
        let three = evaluate(&mut e, "3");
        let tail = list([symbol("b")]);
        let rows = Value::pair(symbol("a"), tail.clone());
        let mut call = [evaluate(&mut e, "bel/first"), list([three.clone(), rows]), Value::Nil, e.globals["globe"].clone()];
        assert!(countdown_lowered(&mut e, &call));
        crate::assert_value(&e.fast_library(&call).unwrap(), "((a b))");
        call[0] = evaluate(&mut e, "region-hop");
        assert!(countdown_lowered(&mut e, &call));
        let [suffix] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
        assert!(identical(&suffix, &tail));
        call[0] = evaluate(&mut e, "region-show");
        assert!(!countdown_lowered(&mut e, &call));
        let [result] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
        let [initial, _, _] = base::fields(&result).unwrap();
        assert!(identical(&initial, &three));
        crate::assert_value(&evaluate(&mut e, "(bel/eif msg (region-hop 2 '(a b)) msg nil)"), "mistype");
    }

    #[test]
    fn reads_edited_literals_and_rejects_noncanonical_steps() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        evaluate(&mut e, "(def region-skip (k|bel/whole xs) (if (= k 0) xs (region-skip (- k 2) (bel/cdr xs))))");
        let args = list([evaluate(&mut e, "4"), evaluate(&mut e, "'(a b c d e)")]);
        let call = [evaluate(&mut e, "region-skip"), args, Value::Nil, e.globals["globe"].clone()];
        assert!(countdown_lowered(&mut e, &call));
        crate::assert_value(&e.fast_library(&call).unwrap(), "((c d e))");
        let [_, _, _, _, body] = base::fields(&call[0]).unwrap();
        let body = match base::fields(&body) {
            Some([tag, _, inner]) if identical(&tag, &symbol("rbel/source-body")) => inner,
            _ => body,
        };
        let [_, test, _, recur] = base::fields(&body).unwrap();
        let [_, subtraction, _] = base::fields(&recur).unwrap();
        let set_literal = |e: &mut Evaluator, form: &Value, numerator: Value| {
            let [_, _, number] = base::fields(form).unwrap();
            let [_, _, Value::Pair(real), _] = base::fields(&number).unwrap() else { unreachable!() };
            let slot = real.borrow().1.clone();
            e.runtime_call("xar", vec![slot, numerator]).unwrap();
        };
        set_literal(&mut e, &subtraction, list([symbol("t")]));
        crate::assert_value(&e.fast_library(&call).unwrap(), "((e))");
        set_literal(&mut e, &test, list([symbol("t")]));
        crate::assert_value(&e.fast_library(&call).unwrap(), "((d e))");
        set_literal(&mut e, &subtraction, list([symbol("bad")]));
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
    }

    #[test]
    fn typed_countdown_rechecks_step_body_shared_with_another_evaluator() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = evaluator();
        let mut other = evaluator();
        let args = list([evaluate(&mut e, "1"), list([symbol("a"), symbol("b")])]);
        let call = [evaluate(&mut e, "bel/first"), args, Value::Nil, e.globals["globe"].clone()];
        assert!(countdown_lowered(&mut e, &call));
        crate::assert_value(&e.fast_library(&call).unwrap(), "((a))");

        let Value::Closure(step) = &e.globals["rbel/countdown-step"] else { unreachable!() };
        other.runtime_call("xar", vec![step.body.clone(), symbol("quote")]).unwrap();
        assert!(!e.trusted_bundled_dependencies_current());
        assert!(!e.library_definitions_current());
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
    }

    #[test]
    fn rechecks_private_helpers_after_warmup() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for edit_body in [false, true] {
            let mut e = evaluator();
            let args = list([evaluate(&mut e, "1"), list([symbol("a")])]);
            let call = [evaluate(&mut e, "bel/first"), args, Value::Nil, e.globals["globe"].clone()];
            assert!(countdown_lowered(&mut e, &call));
            crate::assert_value(&e.fast_library(&call).unwrap(), "((a))");
            // Invalidating compiler dependencies also disables the entire
            // compiled reader. Isolate the public evaluation of the same form.
            let form = crate::document_repl::read_one(&mut e, "(bel/first 1 '(a))").unwrap();
            let before = e.compiler_dependencies();
            let original = e.globals["rbel/countdown-equal"].clone();
            let edited = if edit_body {
                let Value::Closure(step) = e.globals["rbel/countdown-step"].clone() else { unreachable!() };
                let Value::Pair(body) = &step.body else { unreachable!() };
                let head = body.borrow().0.clone();
                e.runtime_call("xar", vec![step.body.clone(), symbol("quote")]).unwrap();
                Some((step.body.clone(), head))
            } else {
                e.globals.insert("rbel/countdown-equal".into(), Value::Primitive(Primitive::Id));
                None
            };
            assert_ne!(before, e.compiler_dependencies());
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));

            // Reattach ordinary compiled execution for the public call.
            // Restoration cannot renew the trusted image seal, so the typed
            // traversal must still decline even with the original helpers.
            if let Some((body, head)) = edited {
                e.runtime_call("xar", vec![body, head]).unwrap();
            } else {
                e.globals.insert("rbel/countdown-equal".into(), original);
            }
            e.activate_bundled_compiler(false);
            assert_eq!(e.bundled_compiler.as_ref().unwrap().dependencies, Some(e.compiler_dependencies()));
            assert!(!e.trusted_bundled_dependencies_current());
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
            crate::assert_value(&e.evaluate_bel(form).unwrap(), "(a)");
        }
    }
}
#[cfg(all(test, rbel_startup_images))]
#[test]
fn activation_group_rejects_partial_watches_and_successful_empty_dependencies() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut e = Evaluator::for_stdin_document().unwrap();
    let globe = e.globals["globe"].clone();
    e.public_cell(&symbol("bel/car"), &globe).unwrap();
    let form = |body| list([symbol("lit"), symbol("clo"), Value::Nil, list([symbol("unused-argument-for-proof")]), body]);
    let empty = form(list([Value::Character('a')]));
    let deep = form(list(std::iter::once(symbol("if")).chain((0..150).map(|_| Value::Nil))));
    let [_, _, _, params, body] = base::fields(&deep).unwrap();
    let Value::Pair(head) = &body else { panic!() };
    // A failed normal preparation marks this root, even though the
    // overlong branch prevents the creation of a template.
    let status = |e: &Evaluator| (e.syntax_revision, e.public_syntax_revision, e.expansion_revision,
        e.primitive_resolution.0, e.primitive_resolution.1.len(),
        e.library.regions.observed_syntax_revision, e.library.regions.order.len());
    let snapshot = status(&e);
    assert!(e.read_only_decline(&deep, &globe).is_none());
    assert_eq!(status(&e), snapshot);
    assert!(!head.public_syntax.get());
    assert!(e.prepare_public_root(&deep, &globe, 0, None).is_none());
    let snapshot = status(&e);
    assert!(head.public_syntax.get());
    assert!(e.read_only_decline(&deep, &globe).is_some());
    assert_eq!(status(&e), snapshot);
    let fresh = form(list([symbol("if"), Value::Nil, Value::Nil]));
    let [_, _, _, _, Value::Pair(unwatched)] = base::fields(&fresh).unwrap() else { panic!() };
    assert!(e.read_only_decline(&fresh, &globe).is_none());
    assert!(!unwatched.public_syntax.get());
    let [_, _, _, no_names, short] = base::fields(&empty).unwrap();
    let (empty_dependencies, _) = dependencies(&mut e, &globe, &no_names, &short, &[], |e, name| e.indexed_region_binding(name)).unwrap();
    assert!(empty_dependencies.is_empty());
    assert!(e.read_only_decline(&empty, &globe).is_none());
    let [_, _, _, _, Value::Pair(body)] = base::fields(&deep).unwrap() else { panic!() };
    let mut peer = Evaluator::for_stdin_document().unwrap();
    peer.runtime_call("xdr", vec![Value::Pair(body), Value::Nil]).unwrap();
    assert!(e.read_only_decline(&deep, &globe).is_none());
    assert!(matches!(params, Value::Pair(_)));
}

#[cfg(test)]
#[test]
fn spine_checks_keep_exact_budgets_and_reject_cycles_beyond_a_prefix() {
    let tail = list([symbol("x"), symbol("y")]);
    let data = Value::pair(tail.clone(), Value::pair(tail.clone(), tail.clone()));
    assert_eq!(bounded_list(data.clone(), 4).unwrap().len(), 4);
    assert!(bounded_list(data.clone(), 3).is_none());
    let Value::Pair(first) = &tail else { unreachable!() };
    let Value::Pair(second) = first.borrow().1.clone() else { unreachable!() };
    second.borrow_mut().1 = tail.clone();
    assert!(bounded_list(data.clone(), 128).is_none());
    second.borrow_mut().1 = symbol("dotted");
    assert!(bounded_list(data, 128).is_none());
}
