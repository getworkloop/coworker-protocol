//! Call the existing host copy of a public Bel list routine when both
//! environments still implement the same closed group of definitions.
use super::*;
#[cfg(rbel_startup_images)]
#[path = "tagged_prefix.rs"]
mod tagged_prefix;
#[cfg(rbel_startup_images)]
mod keep_prefix;
use std::collections::{HashMap, HashSet};
#[path = "closure_regions.rs"]
pub(super) mod closure_regions;
#[path = "supplied.rs"]
mod supplied;
#[cfg(rbel_startup_images)]
#[path = "tree_map.rs"]
mod tree_map;
#[cfg(rbel_startup_images)]
#[path = "row_index.rs"]
mod row_index;

#[cfg(all(test, rbel_startup_images))]
thread_local! { static INDEX_BUILDS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }

// The evaluator retains its own function-first map.
fn public_name(name: &str) -> &str {
    if name == "with" { "bel/with" } else if name == "map" { "bel/map" } else { crate::document::list_override(name).unwrap_or(name) }
}

const FUNCTIONS: &[&str] = &[
    "no", "atom", "pair", "char", "proper", "string", "mem", "in", "find",
    "get", "begins", "caris", "rev", "snap", "cadr", "cddr", "caddr",
    "append", "cons", "snoc", "all", "some", "reduce", "map", "keep", "len",
];
// These traversals receive their callback as the first argument. Some
// are loaded from the guide itself by collect_numeric, which also lowers
// their optional parameter patterns through the ordinary Bel binder.
const FIRST_CALLBACK: &[&str] = &["find", "keep", "map", "reduce", "all", "some", "split"];
const DEPENDENCIES: &[&str] = &[
    "id", "type", "car", "cdr", "join", "=", "list", "let", "fn", "and", "or",
    "with", "withs", "apply", "case", "pcase", "symbol", "stream", "t", "o", "forms", "locfns", "virfns", "nof", "do", "sort", "len", "of", "catch",
];

// Arithmetic is written in Bel down to list operations on unary integers.
// Replay its closed group of source definitions through the existing closure
// VM. The forms have already been parsed by Bel, including shorthand and
// destructuring. Shared constants come from the initialized public bindings.
const NUMERIC: &[&str] = &[
    "udrop", "i<", "i+", "i-", "i*", "i/", "i^", "r+", "r-", "r*", "r/",
    "sr+", "sr-", "srinv", "sr*", "sr/", "srrecip", "sr<", "c+", "c*",
    "litnum", "inv", "abs", "simplify", "factor", "common",
    "recip", "+", "-", "*", "/", "inc", "dec", "drop", "nth", "<", ">", "<=", ">=",
    "number", "real", "int", "whole", "pint",
];
const SPECIALIZED: &[(&str, &str)] = &[
    ("floor", "rbel/floor-real"),
    ("mod", "rbel/mod-real"),
    ("parseword", "rbel/decimal-reader-word"),
    ("parsenum", "rbel/binary-number-word"),
    ("rand", "rbel/sample-whole"),
    ("tokens", "rbel/tokens-default"),
    ("dedup", "rbel/dedup-default"),
    ("read", "rbel/try-reader"),
    ("gets", "rbel/gets-text"),
    ("rdc", "rbel/try-reader"),
    ("peek", "rbel/try-reader"),
    ("bitc", "rbel/try-reader"),
];
const SUPPORT: &[&str] = &[
    "con", "compose", "combine", "cand", "cor", "foldr", "fuse", "is", "of",
    "idfn", "split", "numr", "numi", "srnum", "srden", "buildnum", "len",
];
const CONSTANTS: &[&str] = &["i0", "i1", "i2", "i10", "i16", "srzero", "srone"];

impl Evaluator {
    pub(crate) fn collect_numeric(&self, form: &Value, definitions: &mut Vec<Value>) {
        let Ok(parts) = proper_list(form.clone()) else { return };
        let Some(Value::Symbol(operator)) = parts.first() else { return };
        let selected = |name: &str| NUMERIC.contains(&name) || SUPPORT.contains(&name);
        match operator.as_ref() {
            "def" if matches!(parts.get(1), Some(Value::Symbol(name)) if selected(name)) =>
                definitions.push(form.clone()),
            "set" => {
                for fields in parts[1..].chunks_exact(2) {
                    let Value::Symbol(name) = &fields[0] else { continue };
                    if selected(name) {
                        definitions.push(list([symbol("set"), fields[0].clone(), fields[1].clone()]));
                    } else if CONSTANTS.contains(&name.as_ref()) {
                        let value = value_for(&fields[0], self.globals["globe"].clone()).unwrap();
                        definitions.push(list([symbol("set"), fields[0].clone(), list([symbol("quote"), value])]));
                    }
                }
            }
            _ => {}
        }
    }
}

#[derive(Default)]
pub(super) struct Library {
    #[cfg(rbel_startup_images)]
    pub(super) expansion_history: Option<base::ExpansionHistory>,
    pub(super) scan: Option<Scan>,
    pub(super) map_compact: base::MapCompact,
    #[cfg(rbel_startup_images)]
    row_index: row_index::Index,
    #[cfg(rbel_startup_images)]
    tuple_index: std::cell::RefCell<row_index::TupleIndex>,
    #[cfg(rbel_startup_images)]
    pub(super) unary_lengths: std::cell::RefCell<base::UnaryLengths>,
    #[cfg(rbel_startup_images)]
    pub(super) insertions: Vec<base::aot::RightInsertion>,
    #[cfg(test)]
    scan_hits: usize,
    regions: closure_regions::Regions,
    compiled_writes: u64,
    #[cfg(rbel_startup_images)]
    projection_seal: Option<(u64, Rc<Closure>)>,
    #[cfg(rbel_startup_images)]
    public_mem: Option<Value>,
    local_edit: Option<LocalEdit>,
    targets: HashMap<*const super::super::Pair, (Rc<str>, Value)>,
    #[cfg(rbel_startup_images)]
    pub(super) public_plan_library: std::cell::OnceCell<(u64, Value)>,
    pub(super) reference_names: HashSet<Rc<str>>,
    all: LibraryGuard,
    characters: LibraryGuard,
    drain_text: LibraryGuard,
    binding_template: LibraryGuard,
    cursor: LibraryGuard,
    source_templates: LibraryGuard,
    tree_dependencies: LibraryGuard,
    printer: LibraryGuard,
    comparison_registry: Option<Vec<(Value, Value, Value, Value)>>,
    comparison_registry_initialized: bool,
}

// Lower a bounded recurrence with a unary callback, cursor and optional
// accumulator. The original public iteration and ordinary predicate compiler
// have already run. Parse the actual private binder and resolve the selected
// helpers only while the authenticated image and its expansions are current.
#[cfg(rbel_startup_images)]
mod prefix {
    use super::*;
    use base::fields;

    #[cfg(test)]
    thread_local! {
        pub(in crate::eval) static RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    fn named(v: &Value, name: &str) -> bool {
        matches!(v, Value::Symbol(key) if key.as_ref() == name)
    }

    // Capture the slots from the immediate lambdas emitted by
    // host-pattern-bind. Do not assume their spelling or position in a map.
    fn binding(expr: &Value) -> Option<(Value, Value, Value)> {
        let [lambda, arg] = fields(expr)?;
        let [op, params, body] = fields(&lambda)?;
        let [key @ Value::Symbol(_)] = fields(&params)? else { return None };
        named(&op, "rbel-closure").then_some((key, arg, body))
    }

    fn access(form: &Value, root: &Value, n: usize) -> Option<()> {
        let mut expr = form.clone();
        for _ in 0..n {
            let [op, inner] = fields(&expr)?;
            if !named(&op, "cdr") { return None; }
            expr = inner;
        }
        identical(&expr, root).then_some(())
    }

    fn required(expr: &Value, args: &Value, n: usize) -> Option<(Value, Value)> {
        let [branch, test, take, _] = fields(expr)?;
        let [eq, kind, pair] = fields(&test)?;
        let [ty, input] = fields(&kind)?;
        let [quote, tag] = fields(&pair)?;
        let (key, read, body) = binding(&take)?;
        let [car, source] = fields(&read)?;
        if !named(&branch, "if") || !named(&eq, "id") || !named(&ty, "type")
            || !named(&quote, "quote") || !named(&tag, "pair") || !named(&car, "car")
        { return None; }
        access(&input, args, n)?;
        access(&source, args, n)?;
        Some((key, body))
    }

    // A rebuilt image can be authentic while defining a different combiner.
    // Check the actually selected higher-order wrappers and their capture.
    // The operands here are always nonempty, so neither fallback is entered.
    fn predicates(e: &Evaluator, choice: &Value, compose: &Value, atom: &Value) -> Option<()> {
        thread_local! {
            static FORMS: [Value; 4] = [
                "(reduce (fn (f g) (fn args (op (apply f args) (apply g args))))
                    (or fs (list (con (op)))))",
                "(reduce (fn (f g) (fn args (f (apply g args)))) (or fs (list idfn)))",
                "(no (id (type x) (quote pair)))",
                "(if (no (cdr xs)) (car xs) (f (car xs) (reduce f (cdr xs))))",
            ].map(|source| crate::Reader::new(source).read_one().unwrap());
        }
        let (Value::Closure(combine), Value::Closure(project), Value::Closure(test)) =
            (choice, compose, atom) else { return None };
        let Value::Closure(reduce) = e.globals.get("reduce")? else { return None };
        let [x] = fields(&test.parameters)?;
        let [f, xs] = fields(&reduce.parameters)?;
        if !named(&combine.parameters, "fs") || !named(&project.parameters, "fs")
            || !named(&x, "x") || !named(&f, "f") || !named(&xs, "xs")
            || !identical(combine.lexical.get("op")?, e.globals.get("or")?)
            || combine.lexical.local_pair[1].is_some() || !combine.lexical.other_locals.is_empty()
            || [project, test, reduce].iter().any(|c| c.lexical.local_pair[0].is_some()
                || !c.lexical.other_locals.is_empty())
        { return None; }
        FORMS.with(|forms| forms.iter().zip([combine, project, test, reduce])
            .all(|(form, closure)| base::aot::same_syntax(form, &closure.body))).then_some(())
    }

    #[test]
    fn predicate_scan_matches_actual_wrappers_and_operator_capture() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        let combine = e.globals["cor"].clone();
        let compose = e.globals["compose"].clone();
        let atom = e.globals["atom"].clone();
        assert!(predicates(&e, &combine, &compose, &atom).is_some());
        let copy = |e: &mut Evaluator, op: &Value, binding: &str, target: &str| {
            let Value::Closure(f) = op else { unreachable!() };
            let mut scope = Scope::default();
            scope.insert(binding.into(), e.globals[target].clone());
            let form = list([symbol("rbel-closure"), f.parameters.clone(), f.body.clone()]);
            e.eval(form, &scope, 0).unwrap()
        };
        let changed = copy(&mut e, &combine, "op", "and");
        assert!(predicates(&e, &changed, &compose, &atom).is_none());
        let captured = copy(&mut e, &compose, "reduce", "map");
        assert!(predicates(&e, &combine, &captured, &atom).is_none());
        let altered = e.runtime_form(crate::Reader::new(
            "(rbel-closure fs (reduce (fn (f g) (fn args (g (apply f args)))) (or fs (list idfn))))"
        ).read_one().unwrap()).unwrap();
        assert!(predicates(&e, &combine, &altered, &atom).is_none());
    }

    fn plan(e: &Evaluator, target: &Value) -> Option<Value> {
        let Value::Closure(f) = target else { return None };
        let args = &f.parameters;
        if !matches!(args, Value::Symbol(_)) || f.lexical.local_pair[0].is_some()
            || !f.lexical.other_locals.is_empty() || f.accumulator.is_some() || f.aot.get().is_some()
        { return None; }
        let (callback, body) = required(&f.body, args, 0)?;
        let (items, body) = required(&body, args, 1)?;
        let (temp, arg, body) = binding(&body)?;
        let [select, present, read, _] = fields(&arg)?;
        let [car, source] = fields(&read)?;
        let (acc, value, body) = binding(&body)?;
        let [check, rest, _, body] = fields(&body)?;
        if !named(&select, "if") || !named(&car, "car") || !identical(&temp, &value)
            || !named(&check, "if") { return None; }
        access(&present, args, 2)?;
        access(&source, args, 2)?;
        access(&rest, args, 3)?;

        let [branch, test, stop, advance] = fields(&body)?;
        let [choice, cursor] = fields(&test)?;
        let [or, atom, project] = fields(&choice)?;
        let [compose, pred, head] = fields(&project)?;
        let [result @ Value::Symbol(_), initial, tail] = fields(&stop)? else { return None };
        let [recur @ Value::Symbol(_), pass, step, add] = fields(&advance)? else { return None };
        let [cdr, next] = fields(&step)?;
        let [push, prior, element] = fields(&add)?;
        let [selector, from] = fields(&element)?;
        if !named(&branch, "if") || !named(&or, "cor") || !named(&atom, "atom")
            || !named(&compose, "compose") || !named(&head, "car") || !named(&cdr, "cdr")
            || !named(&push, "snoc") || !named(&selector, "car")
            || !identical(&pred, &callback) || !identical(&pass, &callback)
            || !identical(&initial, &acc) || !identical(&prior, &acc)
            || [&cursor, &tail, &next, &from].iter().any(|v| !identical(v, &items))
        { return None; }
        let locals = [args, &callback, &items, &temp, &acc];
        for (i, key) in locals.iter().enumerate() {
            if locals[..i].iter().any(|other| identical(key, other))
                || [&select, &car, &cdr, &or, &atom, &compose, &result, &recur, &push]
                    .iter().any(|name| identical(key, name))
                || matches!(key, Value::Symbol(k) if matches!(k.as_ref(), "type" | "id" | "quote"))
            { return None; }
        }
        let resolve = |key: &Value| match key {
            Value::Symbol(name) => e.globals.get(name.as_ref()),
            _ => None,
        };
        if !identical(resolve(&recur)?, target)
            || !matches!(resolve(&head)?, Value::Primitive(Primitive::Car))
            || !matches!(resolve(&cdr)?, Value::Primitive(Primitive::Cdr))
            || !named(&result, "list")
        { return None; }
        predicates(e, resolve(&or)?, resolve(&compose)?, resolve(&atom)?)?;
        let Value::Closure(append) = resolve(&push)? else { return None };
        let [op, first, last] = fields(&append.body)?;
        let [a, arg] = fields(&first)?;
        let [d, rest] = fields(&last)?;
        if !named(&op, "append") || !named(&a, "car") || !named(&d, "cdr")
            || !identical(&append.parameters, &arg) || !identical(&append.parameters, &rest)
            || append.lexical.local_pair[0].is_some() || !append.lexical.other_locals.is_empty()
        { return None; }
        Some(resolve(&result)?.clone())
    }

    pub(super) fn run(e: &mut Evaluator, target: Value, args: Vec<Value>, mut acc: Vec<Value>) -> Option<Value> {
        let terminal = if e.trace.is_none() && !e.compiled_character_check && !base::function_observer::active()
            && e.stable_embedded_printer_spelling() && e.library_definitions_current()
            && e.private_controls_current() && e.library.expansion_history.is_some()
        { plan(e, &target) } else { None };
        let (Some(result), [predicate, items, original]) = (terminal, args.as_slice()) else {
            return e.call(target, args, &Scope::default(), 0).ok();
        };
        #[cfg(test)]
        RUNS.set(RUNS.get() + 1);
        let mut cursor = items.clone();
        let initial = acc.len();
        // The bounds and character checks used the live argument spines.
        // No write, observation or callback with effects can intervene.
        while let Value::Pair(ref pair) = cursor {
            let (head, tail) = pair.borrow().clone();
            let stop = e.call(predicate.clone(), vec![head.clone()], &Scope::default(), 0).ok()?;
            if !matches!(stop, Value::Nil) { break; }
            acc.push(head);
            cursor = tail;
        }
        // Appending at least once copies the old accumulator spine.
        // The terminal constructor receives the original suffix in all cases.
        let prefix = if initial == acc.len() { original.clone() } else { list(acc) };
        e.call(result, vec![prefix, cursor], &Scope::default(), 0).ok()
    }
}

enum ScanInput {
    Ordinary,
    Characters(Vec<Value>),
}

// Scoped to a single evaluator run. This is only a hint to repeat
// the live proof on a recursive call, never a saved code or data value.
pub(super) struct Scan {
    revision: u64,
    callback: std::rc::Weak<crate::Pair>,
    tail: std::rc::Weak<crate::Pair>,
}

enum LocalEdit {
    Pending { pair: std::rc::Weak<crate::Pair>, head: bool, original: Value },
    Restored,
}

#[derive(Default)]
struct LibraryGuard {
    // Keep compiler keys stable and watch the cells exposed to programs.
    public: Option<HashMap<Rc<str>, Value>>,
    expected: HashMap<Rc<str>, Value>,
    checked: Option<(u64, Value, bool)>,
}

// Capture the actual registry cells as well as their contents: Bel permits
// mutating a table in place without replacing its global binding.
fn comparison_registry(value: &Value) -> Option<Vec<(Value, Value, Value, Value)>> {
    let mut result = Vec::new();
    let mut current = value.clone();
    let mut seen = HashSet::new();
    while let Value::Pair(cell) = current {
        if result.len() >= 128 || !seen.insert(Rc::as_ptr(&cell)) { return None; }
        let (entry, tail) = cell.borrow().clone();
        let Value::Pair(pair) = &entry else { return None };
        let (predicate, compare) = pair.borrow().clone();
        result.push((Value::Pair(cell), entry, predicate, compare));
        current = tail;
    }
    matches!(current, Value::Nil).then_some(result)
}

impl Library {
    // Remember one protected field before xar/xdr overwrites it. Pair identity
    // matters even for structurally equal syntax. Never rewind the shared epoch.
    // Return true only when the writer can keep its local syntax assumptions.
    pub(super) fn before_syntax_write(&mut self, pair: &Rc<crate::Pair>, head: bool, value: &Value) -> bool {
        let writes = COMPILED_WRITES.get().wrapping_sub(self.compiled_writes);
        if writes == 0 && head && !pair.public_syntax.get() && !pair.private_source.get()
            && matches!(value, Value::Symbol(_)) && identical(value, &pair.borrow().0)
        {
            self.local_edit = None;
            return true;
        }
        self.local_edit = match (writes, self.local_edit.take()) {
            (0, _) => {
                let fields = pair.borrow();
                let original = if head { fields.0.clone() } else { fields.1.clone() };
                Some(LocalEdit::Pending { pair: Rc::downgrade(pair), head, original })
            }
            (1, Some(LocalEdit::Pending { pair: edited, head: field, original }))
                if edited.as_ptr() == Rc::as_ptr(pair) && field == head && identical(&original, value) =>
                Some(LocalEdit::Restored),
            _ => None,
        };
        false
    }

    // The actual write still advances every shared watch. Account for just
    // this write locally without accepting any intervening or foreign edit.
    pub(super) fn accept_unchanged_write(&mut self) {
        self.compiled_writes = self.compiled_writes.wrapping_add(1);
    }

    #[cfg(rbel_startup_images)]
    pub(super) fn seal_projection_sources(&mut self, quote: Rc<Closure>) {
        self.projection_seal = Some((COMPILED_WRITES.get(), quote));
    }

    pub(super) fn preserve_comparison_registry(&mut self, previous: &Self) {
        // Reattaching the compiler cannot authenticate an edited validator.
        #[cfg(rbel_startup_images)]
        { self.projection_seal = previous.projection_seal.clone(); }
        if previous.comparison_registry_initialized {
            // Only successful reattachment after exactly the two local writes
            // can recover the library. Any other protected write blocks it.
            if !matches!(previous.local_edit, Some(LocalEdit::Restored))
                || self.compiled_writes.wrapping_sub(previous.compiled_writes) != 2
            {
                self.compiled_writes = previous.compiled_writes;
            }
            #[cfg(rbel_startup_images)]
            { self.insertions = previous.insertions.clone(); }
            self.comparison_registry = previous.comparison_registry.clone();
            self.comparison_registry_initialized = true;
        }
    }

    // prepare() certifies the private descriptor and its registry target. The
    // caller's current AOT epochs cover later protected syntax/registry edits.
    pub(super) fn canonical_host_if(&self, globals: &GlobalBindings) -> bool {
        self.regions.host_if.as_ref().is_some_and(|expected|
            globals.get("if").is_some_and(|current| identical(current, expected)))
    }

    pub(super) fn canonical_private_if(globals: &GlobalBindings) -> bool {
        closure_regions::trusted_host_if(globals).is_some()
    }

    pub(super) fn private_static_macro_target(
        globals: &GlobalBindings, binding: &str, primitive: &str,
    ) -> Option<Value> {
        closure_regions::resolve_static_macro(globals, binding, primitive).map(|(_, target)| target)
    }

    // Keep the RBL1 order in sync with prepare_indexed below.
    // The index belongs only to the pristine library image. Reattachment
    // after any edits must walk the current graph again.
    #[cfg(any(rbel_startup_builder, test))]
    pub(super) fn dependency_groups(&self) -> [&Bindings; 7] {
        [&self.all.expected, &self.tree_dependencies.expected, &self.cursor.expected,
         &self.binding_template.expected, &self.source_templates.expected,
         &self.drain_text.expected, &self.characters.expected]
    }

    pub(super) fn prepare(globals: &GlobalBindings) -> Self {
        Self::prepare_indexed(globals, None)
    }

    pub(super) fn prepare_indexed(globals: &GlobalBindings, index: Option<&DependencyIndex<'_>>) -> Self {
        let mut library = Self::default();
        library.compiled_writes = COMPILED_WRITES.get();
        library.regions.host_if = closure_regions::trusted_host_if(globals);
        let Some(reference) = globals.get("rbel/printer-globe") else { return library };
        let Some(bindings) = symbol_bindings(reference.clone()) else { return library };
        library.reference_names.extend(bindings.keys().cloned());
        library.comparison_registry_initialized = true;
        library.comparison_registry = bindings.get("comfns").and_then(comparison_registry)
            .filter(|entries| bindings.get("real").is_some_and(|real|
                entries.first().is_some_and(|(_, _, predicate, _)| identical(predicate, real))));
        let roots = FUNCTIONS.iter().chain(DEPENDENCIES).chain(NUMERIC).chain(SUPPORT)
            .chain(CONSTANTS).chain(SPECIALIZED.iter().map(|(public, _)| public));
        for &name in roots.clone() {
            let expected = bindings.get(public_name(name));
            let specialized = SPECIALIZED.iter()
                .find_map(|&(public, private)| (public == name).then_some(private));
            let host_name = match name {
                "drop" => "rbel/whole-drop",
                "nth" => "rbel/whole-index",
                "<" => "rbel/whole-lt", ">" => "rbel/whole-gt",
                "<=" => "rbel/whole-le", ">=" => "rbel/whole-ge",
                "number" | "real" | "int" | "whole" => "rbel/whole-predicate",
                "pint" => "rbel/positive-predicate",
                name => specialized.unwrap_or(name),
            };
            if let (Some(Value::Pair(callable)), Some(Value::Closure(host))) = (expected, globals.get(host_name)) {
                if NUMERIC.contains(&name) || specialized.is_some()
                    || (cfg!(rbel_startup_images) && SUPPORT.contains(&name) && FIRST_CALLBACK.contains(&name))
                {
                    library.targets.insert(Rc::as_ptr(callable), (Rc::from(name), Value::Closure(host.clone())));
                } else if FUNCTIONS.contains(&name) {
                    let Ok(parts) = proper_list(Value::Pair(callable.clone())) else { return Self::default() };
                    let [tag, kind, Value::Nil, parameters, body] = parts.as_slice() else { continue };
                    // Compare the private evaluator body in public spelling.
                    let expected_body = crate::document::library_body(&host.body, &library.reference_names);
                    if identical(tag, &symbol("lit")) && identical(kind, &symbol("clo"))
                        && base::aot::same_syntax(parameters, &host.parameters)
                        && base::aot::same_syntax(body, &expected_body)
                    {
                        library.targets.insert(Rc::as_ptr(callable), (Rc::from(name), Value::Closure(host.clone())));
                    }
                }
            }
        }
        for (reference_name, dispatch_name, host_name) in [
            ("rbel/integer/reference-add", "+", "+"),
            ("rbel/integer/reference-multiply", "*", "*"),
            ("rbel/integer/reference-number", "number", "rbel/whole-predicate"),
        ] {
            if let (Some(Value::Pair(callable)), Some(Value::Closure(host))) =
                (bindings.get(reference_name), globals.get(host_name))
            {
                library.targets.insert(Rc::as_ptr(callable),
                    (Rc::from(dispatch_name), Value::Closure(host.clone())));
            }
        }
        // Follow names in the actual captured closures and transformers too.
        // For instance rebinding uvar changes how or expands, even though
        // none of the arithmetic bodies calls uvar directly.
        library.all.expected = indexed_bindings(index, 0, &bindings, roots.copied().map(public_name).chain(["bel/rev"]));
        // The public optional predicate differs from the private rest
        // parameter. Recognize only the exact default-taking public wrapper.
        #[cfg(rbel_startup_images)]
        if let Some(mem) = library.all.expected.get("mem") {
            let mut wrapper = crate::Reader::new("(lit clo nil (x ys (o f =)) (bel/some (fn (_) (f _ x)) ys))");
            if wrapper.read_one().is_ok_and(|form| base::aot::same_syntax(mem, &form)) {
                library.public_mem = Some(mem.clone());
            }
        }
        let mut reference = bindings.clone();
        if let Some(original) = reference.get("rbel/reference-prsymbol").cloned() {
            reference.insert(Rc::from("prsymbol"), original);
            let operators = ["no", "symbol", "id", "type", "string", "int", "proper", "bel/cons", "list",
                             "nom", "bel/map", "rbel/integer/to-text", "prs"];
            if operators.iter().all(|name| reference.contains_key(*name)) {
                library.tree_dependencies.expected = indexed_bindings(index, 1, &reference, operators.into_iter());
            }
        }
        library.cursor.expected = indexed_bindings(index, 2, &bindings,
            ["while", "loop", "rfn", "yc", "when", "letu", "vmark", "uvar",
             "bquote", "spa", "spd", "do", "fn", "let", "set", "list", "and", "or"].into_iter());
        library.binding_template.expected = indexed_bindings(index, 3, &bindings, ["letu", "case", "zap", "uvar", "vmark", "bel/cons", "append", "spa", "spd"].into_iter());
        let syntax_helpers = ["letu", "bquote", "uvar", "vmark", "bel/cons", "append", "spa", "spd"];
        library.source_templates.expected = indexed_bindings(index, 4, &bindings,
            base::aot::SOURCE_MACRO_TEMPLATES.iter().map(|(name, _)| *name).chain(syntax_helpers));
        library.drain_text.expected = indexed_bindings(index, 5, &bindings,
            ["drain", "rdc", "forms", "locfns", "virfns"].into_iter());
        library.characters.expected = indexed_bindings(index, 6, &bindings,
            ["rdc", "peek", "bitc", "forms", "locfns", "virfns"].into_iter());
        if let (Some(Value::Pair(callable)), Some(Value::Closure(host))) =
            (bindings.get("prs"), globals.get("rbel/prs-tree")) {
            library.targets.insert(Rc::as_ptr(callable), (Rc::from("prs"), Value::Closure(host.clone())));
        }
        if let Some(public) = globals.get("globe").and_then(|g| symbol_bindings(g.clone())) {
            for guard in [&mut library.all, &mut library.cursor, &mut library.characters,
                          &mut library.binding_template, &mut library.source_templates,
                          &mut library.tree_dependencies, &mut library.drain_text] {
                guard.watch_public_names(&bindings, &public);
            }
        }
        library
    }

    pub(super) fn protect_snapshot(globals: &GlobalBindings, pending: &mut Vec<Value>, prepared: Option<&Self>) {
        let Some(mut entries) = globals.get("rbel/printer-globe").cloned() else { return };
        // The copied dictionary belongs to the renderer. Its values include
        // ordinary mutable library data such as templates. Only values used
        // by compiled closures participate in their syntax guard.
        if let Some(bindings) = symbol_bindings(entries.clone()) {
            // Bare spelling depends on the canonical reader and printer.
            // The public apply plan also depends on the installed or and reduce.
            let roots = ["prs", "print", "prsymbol", "rbel/reference-prsymbol", "saferead", "read",
                "syntax", "i10", "or", "bel/reduce", "let", "list", "set", "do", "bel/cadr", "locfns", "bel/find", "some", "bel/map", "="];
            pending.extend(reachable_bindings(&bindings, roots.into_iter()).into_values());
        }
        let mut seen = HashSet::new();
        while let Value::Pair(link) = entries {
            if !seen.insert(Rc::as_ptr(&link)) { break; }
            link.compiled_syntax.set(true);
            let (cell, tail) = link.borrow().clone();
            if let Value::Pair(cell) = cell { cell.compiled_syntax.set(true); }
            entries = tail;
        }
        let fallback;
        let library = match prepared {
            Some(library) => library,
            None => { fallback = Self::prepare(globals); &fallback }
        };
        pending.extend(library.all.expected.values().cloned());
        pending.extend(library.drain_text.expected.values().cloned());
        pending.extend(library.cursor.expected.values().cloned());
        pending.extend(library.binding_template.expected.values().cloned());
        pending.extend(library.source_templates.expected.values().cloned());
        pending.extend(library.tree_dependencies.expected.values().cloned());
    }

    // A successful guard checked the full spine and the first binding of
    // every watched name. A plain forms binding cannot rule out bel/forms.
    fn verified_forms(&self, globe: &Value) -> bool {
        self.all.checked_match(globe) == Some(true)
            && self.all.expected.get("forms").is_some_and(|expected|
                self.all.public_bindings().get("bel/forms").is_some_and(|live| identical(live, expected)))
    }

    pub(super) fn initial_forms(&self, globe: &Value) -> bool {
        if self.verified_forms(globe) { return true; }
        let Some(expected) = self.all.expected.get("forms") else { return true };
        let mut qualified = None;
        let mut fallback = None;
        // The first qualified binding wins even when the plain name appears
        // earlier. Validate the entire globe, including rows after a match.
        visit_symbol_bindings(globe.clone(), None, |name, value| match name.as_ref() {
            "bel/forms" if qualified.is_none() => qualified = Some(identical(value, expected)),
            "forms" if fallback.is_none() => fallback = Some(identical(value, expected)),
            _ => {}
        }).is_some() && qualified.or(fallback) == Some(true)
    }

    pub(super) fn matches(&mut self, globe: &Value) -> bool {
        self.all.matches(globe)
    }

    fn predicate(&self, value: &Value) -> Option<Value> {
        let Value::Pair(pair) = value else { return None };
        if let Some((name, host)) = self.targets.get(&Rc::as_ptr(pair)) {
            return matches!(name.as_ref(), "no" | "atom" | "pair" | "char" | "proper" |
                            "string" | "rev" | "cadr" | "cddr" | "caddr").then(|| host.clone());
        }
        let tag = pair.borrow();
        if !identical(&tag.0, &symbol("lit")) { return None; }
        let Value::Pair(kind) = &tag.1 else { return None };
        let kind = kind.borrow();
        if !identical(&kind.0, &symbol("prim")) { return None; }
        let Value::Pair(rest) = &kind.1 else { return None };
        let rest = rest.borrow();
        let Value::Symbol(name) = &rest.0 else { return None };
        if !matches!(rest.1, Value::Nil) { return None; }
        Some(Value::Primitive(match name.as_ref() {
            "id" => Primitive::Id, "car" => Primitive::Car, "cdr" => Primitive::Cdr,
            "join" => Primitive::Join, "type" => Primitive::Type, _ => return None,
        }))
    }
}

// Bel pairs cannot cross threads. Use a shared epoch so a write to a pair
// held by more than one evaluator invalidates all proofs watching it.
const BINDING_HEAD: u8 = 1;
const BINDING_TAIL: u8 = 2;

thread_local! {
    static COMPILED_WRITES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static BINDING_REVISION: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

fn watch_binding_fields(pair: &crate::Pair, fields: u8) {
    pair.library_binding_fields.set(pair.library_binding_fields.get() | fields);
}

pub(super) fn notify_binding_write(pair: &crate::Pair, head: bool) {
    if pair.compiled_syntax.get() {
        COMPILED_WRITES.set(COMPILED_WRITES.get().wrapping_add(1));
    }
    let changed = if head { BINDING_HEAD } else { BINDING_TAIL };
    if pair.library_binding_fields.get() & changed != 0 {
        BINDING_REVISION.set(BINDING_REVISION.get() + 1);
    }
}

impl LibraryGuard {
    fn watch_public_names(&mut self, bindings: &HashMap<Rc<str>, Value>, public: &HashMap<Rc<str>, Value>) {
        self.public = Some(self.expected.iter().map(|(name, value)| {
            let key: Rc<str> = Rc::from(format!("bel/{name}"));
            let live = if !public.contains_key(name) && bindings.get(&key).is_some_and(|v| identical(v, value)) {
                key
            } else { name.clone() };
            (live, value.clone())
        }).collect());
    }


    fn public_bindings(&self) -> &HashMap<Rc<str>, Value> {
        self.public.as_ref().unwrap_or(&self.expected)
    }

    fn checked_match(&self, globe: &Value) -> Option<bool> {
        let (revision, root, valid) = self.checked.as_ref()?;
        (*revision == BINDING_REVISION.get() && identical(root, globe)).then_some(*valid)
    }

    fn matches(&mut self, globe: &Value) -> bool {
        if let Some(valid) = self.checked_match(globe) { return valid; }
        let revision = BINDING_REVISION.get();
        let dependencies = self.public_bindings();
        let valid = !dependencies.is_empty()
            && collect_symbol_bindings(globe.clone(), Some(dependencies)).is_some_and(|bindings|
                dependencies.iter().all(|(name, expected)|
                    bindings.get(name).is_some_and(|actual| identical(actual, expected))));
        self.checked = Some((revision, globe.clone(), valid));
        valid
    }
}

fn indexed_bindings<'a>(index: Option<&DependencyIndex<'_>>, group: usize, bindings: &Bindings,
                        roots: impl Iterator<Item = &'a str>) -> Bindings {
    if let Some(names) = index.and_then(|groups| groups.get(group)) {
        if let Some(values) = names.iter().map(|name| {
            bindings.get_key_value(*name).map(|(key, value)| (key.clone(), value.clone()))
        }).collect::<Option<Bindings>>() {
            return values;
        }
    }
    reachable_bindings(bindings, roots)
}

fn reachable_bindings<'a>(
    bindings: &HashMap<Rc<str>, Value>, roots: impl Iterator<Item = &'a str>,
) -> HashMap<Rc<str>, Value> {
    let mut expected = HashMap::new();
    let mut pending: Vec<Value> = roots.map(symbol).collect();
    let mut visited = HashSet::new();
    while let Some(value) = pending.pop() {
        match value {
            // Stream operations read these mutable buffers from the live globe.
            // Their contents can change with every bit and lookahead.
            Value::Symbol(key) if matches!(key.as_ref(), "bbuf" | "cbuf" | "bel/bbuf" | "bel/cbuf") => {}
            Value::Symbol(key) if !expected.contains_key(&key) => {
                if let Some(binding) = bindings.get(&key) {
                    expected.insert(key, binding.clone());
                    pending.push(binding.clone());
                }
            }
            Value::Pair(pair) if visited.insert(Rc::as_ptr(&pair)) => {
                let fields = pair.borrow();
                pending.extend([fields.0.clone(), fields.1.clone()]);
            }
            _ => {}
        }
    }
    expected
}

fn symbol_bindings(entries: Value) -> Option<HashMap<Rc<str>, Value>> {
    collect_symbol_bindings(entries, None)
}

fn collect_symbol_bindings(
    entries: Value, guard: Option<&HashMap<Rc<str>, Value>>,
) -> Option<HashMap<Rc<str>, Value>> {
    let mut bindings = HashMap::new();
    visit_symbol_bindings(entries, guard, |name, value| {
        bindings.entry(name.clone()).or_insert_with(|| value.clone());
    })?;
    Some(bindings)
}

fn visit_symbol_bindings(
    mut entries: Value, guard: Option<&HashMap<Rc<str>, Value>>,
    mut visit: impl FnMut(&Rc<str>, &Value),
) -> Option<()> {
    let mut seen = closure_regions::Spine::default();
    while let Value::Pair(link) = entries {
        seen.advance(&link)?;
        let (cell, tail) = link.borrow().clone();
        if guard.is_some() { watch_binding_fields(&link, BINDING_HEAD | BINDING_TAIL); }
        let Value::Pair(pair) = cell else { return None };
        let cell = pair.borrow();
        if let Some(expected) = guard {
            let watch_value = matches!(&cell.0, Value::Symbol(name) if expected.contains_key(name));
            let fields = if watch_value { BINDING_HEAD | BINDING_TAIL } else { BINDING_HEAD };
            watch_binding_fields(&pair, fields);
        }
        if let Value::Symbol(name) = &cell.0 {
            visit(name, &cell.1);
        }
        entries = tail;
    }
    matches!(entries, Value::Nil).then_some(())
}

fn ordinary_stack(stack: Value, marker: &Value) -> bool {
    ordinary_stack_with_limit(stack, marker, usize::MAX)
}

fn ordinary_stack_with_limit(stack: Value, marker: &Value, limit: usize) -> bool {
    StackWalk::guard_symbols(stack, marker, limit, |name| closure_regions::dynamic_flag(name) != 0)
}

// General regions accept the four standard dynamic slots only when their
// source and canonical callees cannot read those names. The private source
// marker is unobservable to admitted code. Other bindings stay in Bel.
fn region_stack(stack: Value, marker: &Value, source_mark: &Value) -> Option<u8> {
    // Region plans already record reads as a bit mask. Collect the same
    // mask directly, without allocating or deduplicating a list of names.
    let mut shadows = 0;
    let valid = StackWalk::guard_except(stack, marker, 512, Some(source_mark), |key| {
        let Value::Symbol(name) = key else { return false };
        let flag = closure_regions::dynamic_flag(name);
        shadows |= flag;
        flag != 0
    });
    valid.then_some(shadows)
}

impl Evaluator {
    #[cfg(rbel_startup_images)]
    pub(in crate::eval) fn constructor_helper(&self, name: &str) -> Option<Value> {
        self.library.binding_template.expected.get(name).cloned()
    }

    // The certified constructor only reads its caller. Inspect that stack
    // once for this synchronous expansion, then discard the shadow mask.
    #[cfg(rbel_startup_images)]
    pub(in crate::eval) fn constructor_context(&mut self, stack: &Value) -> Option<(Value, u8)> {
        let globe = self.globals.get("globe")?.clone();
        if !self.region_sources_current() || !self.trusted_bundled_dependencies_current()
            || !self.library.all.matches(&globe) || !self.library.binding_template.matches(&globe)
        { return None; }
        let shadows = region_stack(stack.clone(), &self.globals["smark"], &self.globals["rbel/source-mark"])?;
        Some((globe, shadows))
    }

    // Even a failed public plan can resolve primitives and enter the
    // negative cache. Visit every selected closure in source order.
    #[cfg(rbel_startup_images)]
    pub(in crate::eval) fn prepare_constructor_roots(&mut self, roots: &[Value], context: &(Value, u8)) -> Option<()> {
        if !self.trusted_bundled_dependencies_current() { return None; }
        for root in roots {
            let _ = self.prepare_public_root(root, &context.0, context.1, None);
        }
        Some(())
    }

    // The certified initializer accepts only binder names and returns
    // (name original-quoted-expression). Use the same public closure as
    // fast_library. No name can invoke a callback or change the lexical
    // environment, and a later invocation cannot replace a region row.
    #[cfg(rbel_startup_images)]
    pub(in crate::eval) fn run_binding_initializer(
        &mut self, context: &(Value, u8), source: &Value, names: &[Value], initializer: &Value,
    ) -> Option<()> {
        if names.is_empty() { return Some(()); }
        if !self.trusted_bundled_dependencies_current()
            || names.iter().any(|v| !matches!(v, Value::Symbol(_))) { return None; }
        let target = self.prepare_public_root(source, &context.0, context.1, None)?;
        let scope = Scope::default();
        for name in names {
            if self.character_guard.as_ref().is_some_and(|guard|
                !guard.region_avoids_lookup(source, &list([name.clone()]), &self.globals))
            { return None; }
            let row = self.call(target.clone(), vec![name.clone()], &scope, 0).ok()?;
            let [key, expr] = base::fields(&row)?;
            if !identical(&key, name) || !identical(&expr, initializer) { return None; }
        }
        Some(())
    }

    #[cfg(rbel_startup_images)]
    pub(in crate::eval) fn binding_template_allowed(&mut self, stack: &Value, globe: &Value, from_source: bool) -> bool {
        let current = self.library_definitions_current() && self.private_controls_current()
            && self.stable_printer_spelling() && identical(globe, &self.globals["globe"]);
        let guard = if from_source { &mut self.library.source_templates } else { &mut self.library.binding_template };
        // The public constructor makes nested calls before returning its
        // expansion. Near the 512-frame stack limit those calls can switch
        // to Bel and heat private controls shared with another evaluator.
        // Preserve room for the bounded binding and splice initializers.
        current && !base::function_observer::active() && guard.matches(globe)
            && ordinary_stack_with_limit(stack.clone(), &self.globals["smark"], 448)
    }

    // Pairs can be shared by evaluators on this thread. A write through
    // another evaluator changes neither our local epoch nor pair identity.
    pub(super) fn library_definitions_current(&self) -> bool {
        self.library.compiled_writes == COMPILED_WRITES.get()
    }

    // Reuse a complete watch set. A speculative selector must not be
    // the first operation to install the original binding watches.
    #[cfg(rbel_startup_images)]
    pub(super) fn selector_guard(&self, stack: &Value, globe: &Value) -> Option<&Rc<Closure>> {
        let (revision, root, true) = self.library.all.checked.as_ref()? else { return None };
        let (writes, quote) = self.library.projection_seal.as_ref()?;
        if *revision != BINDING_REVISION.get() || !identical(root, globe)
            || *writes != COMPILED_WRITES.get() || !self.library_definitions_current()
            || !self.stable_embedded_printer_spelling() || !self.private_controls_current()
            || !self.direct_scope || self.trace.is_some() || self.compiled_character_check
            || base::function_observer::active()
            || !ordinary_stack_with_limit(stack.clone(), self.globals.get("smark")?, 496)
            || matches!(self.compiler_public_cell(&symbol("bel/forms"), globe, usize::MAX)?, Value::Nil)
        { return None; }
        Some(quote)
    }

    // A bounded scan can decline because of data the operation never
    // compares. Let trusted Bel decide whether the binary call can still
    // run. Neither a supplied predicate nor the virtual table may enter.
    #[cfg(rbel_startup_images)]
    fn opaque_binary_call(
        &mut self, name: &Rc<str>, args: &Value, stack: &Value, globe: &Value,
    ) -> Option<Value> {
        let [first, second] = base::fields(args)?;
        // Reject altered definitions, location frames, observation and
        // dynamic shadows before calling the private comparison helper.
        if !self.stable_embedded_printer_spelling() || !self.library_definitions_current()
            || !identical(globe, self.globals.get("globe")?) || !self.library.matches(globe)
            || base::function_observer::active()
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
        {
            return None;
        }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        self.library.all.expected.get("forms")?;
        let guard = self.character_guard.as_ref()?;
        if guard.is_table(&first) || guard.is_table(&second) || !guard.matches(globe, stack) {
            return None;
        }
        if name.as_ref() == "get" && planner::enabled() {
            if let Some(result) = self.tuple_entry(&first, &second) {
                return Some(result);
            }
        }
        self.runtime_call("rbel/opaque-binary-call",
            vec![Value::Symbol(name.clone()), first, second]).ok()
    }

    // Symbol-keyed records need only the keys and spine. Recheck every
    // call so an alias can change the first match. Never inspect payloads.
    #[cfg(rbel_startup_images)]
    fn plan_symbol_entry(&mut self, args: &Value, stack: &Value, globe: &Value) -> Option<Value> {
        let [Value::Symbol(key), mut rows] = base::fields(args)? else { return None };
        if !self.stable_embedded_printer_spelling() || !self.library_definitions_current()
            || !identical(globe, self.globals.get("globe")?) || !self.library.matches(globe)
            || base::function_observer::active()
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
        { return None; }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        self.library.all.expected.get("forms")?;
        let guard = self.character_guard.as_ref()?;
        if !guard.matches(globe, stack) { return None; }
        let mut found = Value::Nil;
        for _ in 0..128 {
            if matches!(rows, Value::Nil) { break; }
            let Value::Pair(link) = &rows else { return None };
            if guard.is_table(&rows) { return None; }
            let (row, next) = link.borrow().clone();
            if matches!(found, Value::Nil) {
                let Value::Pair(cell) = &row else { return None };
                if guard.is_table(&row) { return None; }
                let Value::Symbol(field) = &cell.borrow().0 else { return None };
                if *field == key { found = row.clone(); }
            }
            rows = next;
        }
        matches!(rows, Value::Nil).then(|| list([found]))
    }

    // Composite default keys can be compared without touching row values.
    // Check the spine for cycles and bound each component. Reject literal tags,
    // unary numbers and virtual tables, even in a shared suffix.
    #[cfg(rbel_startup_images)]
    fn tuple_entry(&self, key: &Value, rows: &Value) -> Option<Value> {
        let guard = self.character_guard.as_ref()?;
        let valid = |mut xs: Value, text_limit: usize| -> Option<()> {
            let mut count = 0;
            while let Value::Pair(ref link) = xs {
                if count == 4 || guard.is_table(&xs) { return None; }
                let (item, next) = link.borrow().clone();
                match item {
                    Value::Symbol(s) if !matches!(s.as_ref(), "lit" | "t") => {}
                    Value::Pair(_) => {
                        let mut text = item;
                        let mut left = text_limit;
                        while let Value::Pair(ref cell) = text {
                            left = left.checked_sub(1)?;
                            if guard.is_table(&text) || !matches!(cell.borrow().0, Value::Character(_)) { return None; }
                            let rest = cell.borrow().1.clone();
                            text = rest;
                        }
                        if !matches!(text, Value::Nil) { return None; }
                    }
                    _ => return None,
                }
                count += 1;
                xs = next;
            }
            (count >= 2 && matches!(xs, Value::Nil)).then_some(())
        };
        // Keep the short probe guard. During the first scans, stored keys
        // must accept the same bounded text as the eventual tuple index.
        valid(key.clone(), 64)?;
        let mut index = self.library.tuple_index.borrow_mut();
        if let Some(result) = index.lookup(key, rows, guard) { return Some(result); }
        let mut visited = 0;
        let mut entries = rows.clone();
        let mut hit = None;
        let mut lengths = self.library.unary_lengths.borrow_mut();
        // Validate the entire spine even after a hit, without a catalog size limit.
        let mut spine = closure_regions::Spine::default();
        while let Value::Pair(link) = &entries {
            visited += 1;
            spine.advance(link)?;
            if guard.is_table(&entries) { return None; }
            let (row, next) = link.borrow().clone();
            if hit.is_none() {
                if guard.is_table(&row) { return None; }
                let Value::Pair(cell) = &row else { return None };
                let candidate = cell.borrow().0.clone();
                if valid(candidate.clone(), row_index::STORED_TEXT_LIMIT).is_none() {
                    index.scanned(visited);
                    return None;
                }
                if base::scan_equal(key, &candidate, &mut lengths)? { hit = Some(row); }
            }
            entries = next;
        }
        index.scanned(visited);
        matches!(entries, Value::Nil).then(|| list([hit.unwrap_or(Value::Nil)]))
    }

    #[cfg(all(test, rbel_startup_images))]
    pub(super) fn mixed_route(&self, target: &Value) -> Option<&str> {
        let Value::Pair(pair) = target else { return None };
        self.library.targets.get(&Rc::as_ptr(pair)).map(|(name, _)| name.as_ref())
    }

    // Reuse only the established public guards. Compact rejection can
    // precede the first binding scan. Let ordinary calls install it.
    #[cfg(rbel_startup_images)]
    pub(super) fn map_operators(
        &self, target: &Value, globe: &Value, stack: &Value, operator: &Value, rest: &Value,
    ) -> Option<(Value, Value)> {
        let library = &self.library;
        let (revision, root, true) = library.all.checked.as_ref()? else { return None };
        if !identical(target, library.all.expected.get("bel/map")?)
            || *revision != BINDING_REVISION.get() || !identical(root, globe)
            || !identical(globe, self.globals.get("globe")?)
            || library.projection_seal.as_ref()?.0 != COMPILED_WRITES.get()
            || !self.library_definitions_current() || !self.stable_embedded_printer_spelling()
            || !self.private_controls_current() || !self.direct_scope
            || !identical(library.cursor.expected.get("vmark")?, self.globals.get("vmark")?)
            || self.trace.is_some() || base::function_observer::active()
        { return None; }
        // The dropped public calls put no more than four frames above
        // this stack. Leave room for those lookups and reject shadows.
        let marker = self.globals.get("smark")?;
        if !ordinary_stack_with_limit(stack.clone(), marker, 496)
            || !StackWalk::Lookup(operator).scan(stack.clone(), marker, 496, |_, key|
                !identical(operator, key) && !identical(rest, key))
            || !StackWalk::Lookup(rest).scan(stack.clone(), marker, 496, |_, key|
                !identical(rest, key))
        { return None; }
        for name in ["map", "no", "some"] {
            let Value::Pair(pair) = library.all.expected.get(public_name(name))? else { return None };
            let (op, Value::Closure(plan)) = library.targets.get(&Rc::as_ptr(pair))? else { return None };
            if op.as_ref() != name { return None; }
            if name != "map" { plan.aot.for_evaluator(self)?; }
        }
        for name in ["car", "cdr"] {
            let [Value::Symbol(tag), Value::Symbol(kind), Value::Symbol(op)] =
                base::fields(library.all.expected.get(public_name(name))?)? else { return None };
            if tag.as_ref() != "lit" || kind.as_ref() != "prim" || op.as_ref() != name { return None; }
        }
        Some((library.all.expected.get("forms")?.clone(), library.all.expected.get("bel/cons")?.clone()))
    }

    // A unary predicate over the item and literal arguments cannot
    // inspect any captured data. Check the live operator in each activation
    // and leave the actual lowering to the usual pure closure compiler.
    // This avoids scanning e.g. a large unused captured tail for numbers.
    fn literal_predicate_scan(&mut self, args: &Value, stack: &Value, globe: &Value) -> Option<ScanInput> {
        // Isolating our own fills cannot undo a peer's earlier replacement
        // of the private traversal's expansion at the current revision.
        #[cfg(rbel_startup_images)]
        if !self.private_controls_current() { return None; }
        let Value::Pair(link) = args else { return None };
        let (callback, lists) = link.borrow().clone();
        let [Value::Symbol(tag), Value::Symbol(kind), lexical, params, mut body] =
            base::fields(&callback)? else { return None };
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
        let [Value::Symbol(param)] = base::fields(&params)? else { return None };
        if matches!(param.as_ref(), "t" | "nil" | "o" | "lit" | "apply") { return None; }
        if let Some([Value::Symbol(wrapper), _, inner]) = base::fields(&body) {
            if wrapper.as_ref() == "rbel/source-body" { body = inner; }
        }
        let parts = closure_regions::bounded_list(body, 10)?;
        let [op @ Value::Symbol(name), Value::Symbol(item), constants @ ..] = parts.as_slice()
            else { return None };
        if item != &param || name == item || !matches!(name.as_ref(), "bel/id" | "bel/in")
            || (name.as_ref() == "bel/id" && constants.len() != 1)
            || !constants.iter().all(|v| matches!(v, Value::Nil | Value::Character(_)))
            || !matches!(base::aot::live_association(op, lexical)?, Value::Nil)
        {
            return None;
        }
        if !self.stable_embedded_printer_spelling() || !identical(globe, self.globals.get("globe")?)
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
            || !self.library.matches(globe)
        {
            return None;
        }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        // Bound the input and optional accumulator before recursive Bel
        // code sees either one. Leave cyclic and dotted inputs in public Bel.
        let values = closure_regions::bounded_list(lists.clone(), 2)?;
        let Some(Value::Pair(input)) = values.first() else { return None };
        let heads = closure_regions::bounded_list(values[0].clone(), 128)?;
        let prior = match values.get(1) {
            Some(acc) => closure_regions::bounded_list(acc.clone(), 128)?,
            None => Vec::new(),
        };
        if base::contains_compact_candidate(&lists) { return None; }

        // Let the first nonempty call run ordinary public dispatch including
        // its observable expansions. Accept only the next suffix in the same
        // run, with the same predicate and an explicit accumulator.
        let Value::Pair(predicate) = callback else { return None };
        let callback = Rc::downgrade(&predicate);
        if let Some(scan) = self.library.scan.take() {
            if scan.revision == self.expansion_revision && values.len() == 2
                && scan.callback.ptr_eq(&callback) && scan.tail.ptr_eq(&Rc::downgrade(input))
            {
                return Some(if heads.iter().chain(&prior).all(|v| matches!(v, Value::Character(_))) {
                    ScanInput::Characters(prior)
                } else { ScanInput::Ordinary });
            }
        }
        if let Value::Pair(tail) = &input.borrow().1 {
            self.library.scan = Some(Scan {
                revision: self.expansion_revision, callback, tail: Rc::downgrade(tail),
            });
        }
        None
    }

    pub(in crate::eval) fn is_drain(&self, mac: &Value) -> bool {
        self.library.drain_text.expected.get("drain").is_some_and(|value| identical(value, mac))
    }

    pub(in crate::eval) fn try_drain_text(&mut self, stream: &Value, stack: &Value, globe: &Value) -> Result<Option<Value>> {
        let marker = &self.globals["smark"];
        if !self.library_definitions_current()
            || !identical(globe, &self.globals["globe"])
            || !StackWalk::guard_except(stack.clone(), marker, 512, Some(&self.globals["rbel/source-mark"]),
                |key| matches!(key, Value::Symbol(name) if name.as_ref() == "bel/ins"))
            || !self.library.drain_text.matches(globe)
            || !self.character_guard.as_ref().is_some_and(|guard| guard.permits_utf8(stack, globe))
            || !matches!(value_for(&symbol("bel/bbuf"), globe.clone()), Some(Value::Nil))
        { return Ok(None); }
        let Some(Value::Pair(cell)) = StackWalk::first_cell(&symbol("bel/ins"), stack.clone(), marker, 512)
            else { return Ok(None) };
        if !identical(&cell.borrow().1, stream) { return Ok(None); }
        let Some(Value::Pair(ports)) = value_for(&symbol("bel/cbuf"), globe.clone()) else { return Ok(None) };
        let Value::Pair(head) = &ports.borrow().0 else { return Ok(None) };
        let (key, saved) = head.borrow().clone();
        if !identical(&key, stream) || !matches!(saved, Value::Nil) { return Ok(None); }
        let Some(text) = self.streams.try_read_text(stream)? else { return Ok(None) };
        self.character_guard.as_mut().unwrap().remember_text(&text);
        Ok(Some(text_value(&text)))
    }

    #[cfg(rbel_startup_images)]
    fn search_captures(&mut self, env: Value, stack: &Value, globe: &Value,
                       primitives: &[(&str, Primitive)]) -> Option<HashMap<Rc<str>, Value>> {
        if !self.stable_embedded_printer_spelling() || !self.private_controls_current()
            || !self.region_sources_current() || self.trace.is_some() || self.compiled_character_check
            || !identical(globe, self.globals.get("globe")?) || !self.library.matches(globe)
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
        { return None; }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        let captures = symbol_bindings(env)?;
        for &(name, primitive) in primitives {
            let expected = list([symbol("lit"), symbol("prim"), symbol(name)]);
            let live = value_for(&symbol(name), self.globals.get("bootstrap-primitives")?.clone())?;
            if captures.contains_key(public_name(name)) || !identical(&live, &Value::Primitive(primitive))
                || !base::aot::same_syntax(self.library.all.expected.get(public_name(name))?, &expected)
            { return None; }
        }
        Some(captures)
    }

    // Two-argument mem uses the live equality primitive. On symbols that
    // operation is identity. Return the original tail, just as some does.
    // Any uncertain comparison or exhausted budget replays the whole call.
    #[cfg(rbel_startup_images)]
    fn symbol_membership(&mut self, args: &Value, stack: &Value, globe: &Value) -> Option<Value> {
        let [key @ Value::Symbol(_), mut items] = base::fields(args)? else { return None };
        if base::function_observer::active() || !self.library_definitions_current() {
            return None;
        }
        self.search_captures(Value::Nil, stack, globe, &[
            ("=", Primitive::CompactEqual), ("car", Primitive::Car),
            ("cdr", Primitive::Cdr), ("id", Primitive::Id),
        ])?;
        let guard = self.character_guard.as_ref()?;
        if !guard.matches(globe, stack) { return None; }
        for _ in 0..128 {
            if guard.is_table(&items) { return None; }
            let Value::Pair(cell) = &items else {
                return matches!(items, Value::Nil).then_some(Value::Nil);
            };
            let pair = cell.borrow();
            if !matches!(pair.0, Value::Symbol(_)) { return None; }
            if identical(&key, &pair.0) { return Some(items.clone()); }
            let next = pair.1.clone();
            drop(pair);
            items = next;
        }
        None
    }

    // Index only a captured list inside one already guarded, read-only
    // traversal. Keep the existing 64-cell bound and decline on unfamiliar
    // cells. A partial index is never used.
    #[cfg(rbel_startup_images)]
    fn symbol_index(&self, items: &Value) -> Option<HashSet<Rc<str>>> {
        let guard = self.character_guard.as_ref()?;
        let mut cursor = items.clone();
        let mut keys = HashSet::new();
        for _ in 0..64 {
            if guard.is_table(&cursor) { return None; }
            let Value::Pair(cell) = &cursor else { break };
            let (Value::Symbol(key), next) = cell.borrow().clone() else { return None };
            keys.insert(key);
            cursor = next;
        }
        if !matches!(cursor, Value::Nil) { return None; }
        #[cfg(test)]
        INDEX_BUILDS.with(|count| count.set(count.get() + 1));
        Some(keys)
    }

    // Evaluate pure conjunctions of symbol tests over flat rows. The first
    // success returns the original suffix. If a live operand is unfamiliar,
    // replay from the start, since no test here can have side effects.
    #[cfg(rbel_startup_images)]
    fn symbol_conjunction(&mut self, tests: &[Value], names: &[Value], captures: &HashMap<Rc<str>, Value>,
                          items: &Value, stack: &Value, globe: &Value,
                          enabled: bool, mut stats: Option<&mut planner_stats::Stats>) -> Option<Value> {
        use base::fields;
        use std::time::Instant;
        enum Operand { Field(usize), Constant(Value) }
        impl Operand {
            fn read<'a>(&'a self, row: &'a [Value]) -> &'a Value {
                match self { Self::Field(i) => &row[*i], Self::Constant(v) => v }
            }
        }
        let operand = |value: &Value| {
            let Value::Symbol(key) = value else { return None };
            if matches!(key.as_ref(), "t" | "nil" | "lit" | "apply" | "o" | "and" | "bel/id" | "bel/mem" | "=")
                || closure_regions::dynamic_flag(key) != 0 { return None; }
            if let Some(i) = names.iter().position(|v| identical(v, value)) { return Some(Operand::Field(i)); }
            Some(Operand::Constant(captures.get(key)?.clone()))
        };
        let mut plan = Vec::new();
        for test in tests {
            let [Value::Symbol(op), a, b] = fields(test)? else { return None };
            if !matches!(op.as_ref(), "bel/id" | "bel/mem") { return None; }
            plan.push((op.as_ref() == "bel/id", operand(&a)?, operand(&b)?));
        }
        self.library.public_mem.as_ref()?;
        for name in ["bel/id", "bel/mem"] {
            if captures.contains_key(name) || names.iter().any(|v| identical(v,&symbol(name)))
                || !matches!(base::aot::live_association(&symbol(name), self.library.all.expected.get("forms")?.clone())?, Value::Nil)
            { return None; }
        }
        self.search_captures(Value::Nil, stack, globe, &[("id", Primitive::Id), ("car", Primitive::Car), ("cdr", Primitive::Cdr)])?;
        let guard = self.character_guard.as_ref()?;
        if !guard.matches(globe, stack) { return None; }
        let mut index = None;
        let start = stats.as_ref().map(|_| Instant::now());
        let mut rule = planner::AdaptiveIndex::select(enabled, stats.is_some(),
            plan.iter().enumerate().filter_map(|(slot, (id, _, b))|
                (!*id && matches!(b, Operand::Constant(_))).then_some(slot)));
        if let (Some(s), Some(start)) = (stats.as_deref_mut(), start) {
            if enabled { s.selection_ns += start.elapsed().as_nanos(); }
            if rule.has_candidate() {
                s.candidates += 1;
                if !enabled { s.disabled += 1; }
            } else { s.no_capture += 1; }
        }
        let mut tail = items.clone();
        'rows: for _ in 0..64 {
            if guard.is_table(&tail) { return None; }
            let Value::Pair(link) = &tail else { return matches!(tail, Value::Nil).then_some(Value::Nil) };
            let (row, next) = link.borrow().clone();
            if guard.is_table(&row) { return None; }
            let row = closure_regions::bounded_list(row, names.len())?;
            if row.len() != names.len() { return None; }
            for (slot, (id, a, b)) in plan.iter().enumerate() {
                let key @ Value::Symbol(name) = a.read(&row) else { return None };
                let other = b.read(&row);
                let hit = if *id {
                    if !matches!(other, Value::Symbol(_)) { return None; }
                    identical(key, other)
                } else {
                    let tracked = rule.tracks(slot);
                    if tracked && rule.should_build() {
                        let start = stats.as_ref().map(|_| Instant::now());
                        let built = self.symbol_index(other);
                        if let (Some(s), Some(start)) = (stats.as_deref_mut(), start) {
                            s.build_ns += start.elapsed().as_nanos();
                            s.builds += usize::from(built.is_some());
                            s.declines += usize::from(built.is_none());
                        }
                        rule.record_build(built.is_some());
                        index = built;
                    }
                    if let (true, Some(keys)) = (tracked, &index) {
                        if let Some(s) = stats.as_deref_mut() {
                            // Already validated as a bounded, read-only symbol list.
                            s.indexed_probes += 1;
                            let mut cursor = other.clone();
                            while let Value::Pair(cell) = &cursor {
                                let (item, rest) = cell.borrow().clone();
                                s.skipped_cells += 1;
                                if identical(&item, key) { break; }
                                cursor = rest;
                            }
                        }
                        if keys.contains(name) { continue; }
                        tail = next;
                        continue 'rows;
                    }
                    let mut cursor = other.clone();
                    let mut budget = 64usize;
                    while let Value::Pair(cell) = &cursor {
                        budget = budget.checked_sub(1)?;
                        if guard.is_table(&cursor) { return None; }
                        let (item, rest) = cell.borrow().clone();
                        if !matches!(item, Value::Symbol(_)) { return None; }
                        if identical(&item, key) { break; }
                        cursor = rest;
                    }
                    if tracked { rule.record_scan(64 - budget); }
                    match cursor { Value::Nil => false, Value::Pair(_) => true, _ => return None }
                };
                if !hit { tail = next; continue 'rows; }
            }
            return Some(tail);
        }
        None
    }

    // The public or expands through let and bel/fn. Resolve those implicit
    // calls as well as the explicit operators before discarding either arm.
    #[cfg(rbel_startup_images)]
    fn inert_find_guard(&mut self, test: &Value, names: &[Value], captures: &Bindings, globe: &Value) -> Option<()> {
        let (op, flag) = planner::bounded_find::negated_flag(test)?;
        let bound = |key: &str| names.iter().any(|v| matches!(v, Value::Symbol(n) if n.as_ref() == key));
        if !supplied::ordinary(&flag) || flag.as_ref() == "globe" || bound(&flag)
            || !matches!(captures.get(&flag)?, Value::Nil)
        { return None; }
        let forms = self.library.all.expected.get("forms")?.clone();
        for (name, canonical) in [("or", "or"), ("let", "let"), ("bel/fn", "fn"), (op.as_ref(), "no")] {
            if bound(name) || captures.contains_key(name)
                || !matches!(base::aot::live_association(&symbol(name), forms.clone())?, Value::Nil)
            { return None; }
            let Value::Pair(cell) = self.public_cell(&symbol(name), globe)? else { return None };
            if !identical(&cell.borrow().1, self.library.all.expected.get(canonical)?) { return None; }
        }
        Some(())
    }

    // Only skip rows whose leading tests are provably false. Resume public
    // some at the original tail for the first possible match, so the
    // remaining operands can run arbitrary code and change later comparisons.
    #[cfg(rbel_startup_images)]
    fn skip_mismatches(&mut self, source: &Value, args: &Value, stack: &Value, globe: &Value) -> Option<Value> {
        use base::fields;
        let [callback, items] = fields(args)?;
        let [tag, kind, env, params, body] = fields(&callback)?;
        if !identical(&tag, &symbol("lit")) || !identical(&kind, &symbol("clo")) { return None; }
        let [pattern] = fields(&params)?;
        let tests = closure_regions::bounded_list(body, 16)?;
        let [and, first, rest @ ..] = tests.as_slice() else { return None };
        if !identical(and, &symbol("and")) || rest.is_empty() { return None; }
        let find = identical(source, self.library.all.expected.get("bel/find")?);
        let (names, width) = if find {
            planner::bounded_find::pattern(pattern)?
        } else {
            let names = closure_regions::bounded_list(pattern, 16)?;
            let width = names.len();
            (names, width)
        };
        let valid = |name: &str| !matches!(name, "t" | "nil" | "o" | "lit" | "apply" | "and" | "=")
            && closure_regions::dynamic_flag(name) == 0;
        for (i, arg) in names.iter().enumerate() {
            let Value::Symbol(name) = arg else { return None };
            if !valid(name) || names[..i].iter().any(|prev| identical(prev, arg)) {
                return None;
            }
        }
        let captures = self.search_captures(env, stack, globe, &[("=", Primitive::CompactEqual)])?;
        let forms = self.library.all.expected.get("forms")?;
        if captures.contains_key("and") || !self.library.all.expected.contains_key("and")
            || !matches!(base::aot::live_association(and, forms.clone())?, Value::Nil)
            || !matches!(base::aot::live_association(&symbol("="), forms.clone())?, Value::Nil)
        { return None; }
        if find {
            // Only a complete, read-only predicate can answer find here.
            // Unlike some, find returns the first matching row, not its suffix.
            let [bound, extra @ ..] = rest else { return None };
            let [eq, Value::Symbol(key), field] = fields(first)? else { return None };
            let [le, version, Value::Symbol(limit)] = fields(bound)? else { return None };
            if !identical(&eq, &symbol("=")) || !identical(&le, &symbol("<="))
                || !identical(names.first()?, &field) || !identical(names.get(1)?, &version)
                || !valid(&key) || !valid(&limit) || captures.contains_key("<=")
                || names.iter().any(|x| identical(x, &le)
                    || matches!(x, Value::Symbol(n) if n == &key || n == &limit))
                || !self.library.all.expected.contains_key("<=")
                || !matches!(base::aot::live_association(&le, forms.clone())?, Value::Nil)
                || !ordinary_stack(stack.clone(), &self.globals["smark"])
                || !self.trusted_bundled_dependencies_current()
            { return None; }
            let extended = width != names.len() || !extra.is_empty();
            if extended {
                let ordinary = |name: &str| supplied::ordinary(name) && !matches!(name, "globe" | "bel/fn");
                if !planner::bounded_find::enabled() || !ordinary(&key) || !ordinary(&limit)
                    || names.iter().any(|v| !matches!(v, Value::Symbol(n) if ordinary(n)))
                { return None; }
                match extra {
                    [] => (),
                    [test] => self.inert_find_guard(test, &names, &captures, globe)?,
                    _ => return None,
                }
            }
            let hit = self.find_under_bound(items, width, captures.get(&key)?, captures.get(&limit)?, stack, globe)?;
            if extended {
                if let Some(mut stats) = planner_stats::collect() { stats.guarded_finds += 1; }
            }
            return Some(list([hit]));
        }
        if matches!(fields(first), Some([Value::Symbol(op), _, _]) if op.as_ref() == "bel/id") {
            let mut stats = planner_stats::collect();
            let before = stats.as_ref().map(|s| (s.candidates, s.builds + s.declines));
            let result = self.symbol_conjunction(&tests[1..], &names, &captures, &items, stack, globe,
                                                 planner::enabled(), stats.as_deref_mut());
            if let (Some(mut s), Some((candidates, attempts))) = (stats, before) {
                s.attempts += 1;
                if result.is_none() { s.fallback += 1; }
                else if planner::enabled() && s.candidates > candidates && s.builds + s.declines == attempts {
                    s.short += 1;
                }
            }
            return result.map(|v| list([v]));
        }
        let equal = if let Some([op, Value::Symbol(key), field]) = fields(first) {
            if !identical(&op, &symbol("=")) || !identical(names.first()?, &field)
                || !valid(&key) || names.iter().any(|n| matches!(n, Value::Symbol(v) if v == &key))
            { return None; }
            Some(captures.get(&key)?)
        } else { None };
        if equal.is_some() {
            return self.skip_rows(source, callback, items, names.len(), equal, None);
        }
        // Roll back any newly prepared helper templates and expansion
        // sites, including after a successful speculative rejection.
        self.isolated_expansions(|e| {
            let prefix = e.tagged_prefix(&tests[1..], &names, &captures, stack, globe)?;
            e.skip_rows(source, callback, items, names.len(), None, Some(&prefix))
        })
    }

    #[cfg(rbel_startup_images)]
    fn find_under_bound(&mut self, mut rows: Value, width: usize, key: &Value, limit: &Value,
                        stack: &Value, globe: &Value) -> Option<Value> {
        let guard = self.character_guard.as_ref()?;
        if !guard.matches(globe, stack) { return None; }
        let mut observing = planner::enabled();
        if observing {
            if let Some(selected) = self.library.row_index.select(&rows, width, key, guard,
                    &mut self.library.unary_lengths.borrow_mut()) {
                rows = selected;
                observing = false;
            }
        }
        let mut bound = planner::ScanBound::default();
        // Follow the spine only as far as the first visible row. Brent's
        // cycle check avoids both a fixed history limit and a visited set.
        let mut checkpoint = None;
        let mut scanned = 0usize;
        let record = |index: &mut row_index::Index, cells| {
            if let Some(mut stats) = planner_stats::collect() {
                if observing {
                    stats.row_scan_cells += cells;
                } else if planner::enabled() {
                    stats.row_probe_cells += cells;
                }
                stats.row_longest = stats.row_longest.max(cells);
            }
            if observing {
                index.policy.record_scan(cells);
            } else if planner::enabled() {
                index.record_probe(cells);
            }
        };
        while let Value::Pair(link) = &rows {
            let address = Rc::as_ptr(link);
            if checkpoint == Some(address) {
                record(&mut self.library.row_index, scanned);
                return None;
            }
            scanned += 1;
            if scanned.is_power_of_two() { checkpoint = Some(address); }
            let entry = link.borrow();
            let guard = self.character_guard.as_ref()?;
            if guard.is_table(&rows) || guard.is_table(&entry.0) { return None; }
            let Value::Pair(head) = &entry.0 else { return None };
            let first = head.borrow();
            if !Self::exact_tail(&first.1, width.checked_sub(1)?) { return None; }
            let equal = base::version_key_equal(key, &first.0, &mut self.library.unary_lengths.borrow_mut())?;
            if equal {
                let Value::Pair(second) = &first.1 else { return None };
                // This scan runs no callbacks or Bel code. The ordering table
                // and limit stay fixed, but each matching row has its own version.
                let ceiling = bound.get(|| {
                    self.check_whole_order(globe)?;
                    Self::whole_count(limit, usize::MAX)
                })?;
                let version = Self::whole_count(&second.borrow().0, usize::MAX)?;
                if version <= ceiling {
                    record(&mut self.library.row_index, scanned);
                    return Some(entry.0.clone());
                }
            }
            let next = entry.1.clone();
            drop(first);
            drop(entry);
            rows = next;
        }
        if !matches!(rows, Value::Nil) { return None; }
        record(&mut self.library.row_index, scanned);
        Some(Value::Nil)
    }

    #[cfg(rbel_startup_images)]
    fn exact_tail(row: &Value, width: usize) -> bool {
        if width == 0 { return matches!(row, Value::Nil); }
        let Value::Pair(cell) = row else { return false };
        Self::exact_tail(&cell.borrow().1, width - 1)
    }

    #[cfg(rbel_startup_images)]
    fn skip_rows(&mut self, source: &Value, callback: Value, items: Value, width: usize,
                 equal: Option<&Value>, prefix: Option<&tagged_prefix::Prefix>) -> Option<Value> {
        // Destructuring patterns are bounded to 16 fields. For an equality
        // prefix only the first value is read. Check the remaining spine
        // without cloning either the fields or their enclosing pairs.
        let mut suffix = items.clone();
        let mut remaining = 512usize;
        if let Some(key) = equal {
            let mut lengths = self.library.unary_lengths.borrow_mut();
            while let Value::Pair(link) = &suffix {
                remaining = remaining.checked_sub(1)?;
                let next = {
                    let entry = link.borrow();
                    let Value::Pair(row) = &entry.0 else { return None };
                    let row = row.borrow();
                    if !Self::exact_tail(&row.1, width.checked_sub(1)?) ||
                        base::scan_equal(key, &row.0, &mut lengths)? { break; }
                    entry.1.clone()
                };
                suffix = next;
            }
        } else {
            let mut cells = Vec::with_capacity(width);
            while let Value::Pair(link) = &suffix {
                // Return the first unchecked row through the same continuation
                // as a possible hit. Discarding this prefix repeats up to 512 checks.
                if remaining == 0 && planner::enabled() { break; }
                remaining = remaining.checked_sub(1)?;
                let (mut row, next) = link.borrow().clone();
                cells.clear();
                for _ in 0..width {
                    let Value::Pair(cell) = row else { return None };
                    let (field, tail) = cell.borrow().clone();
                    cells.push(field);
                    row = tail;
                }
                if !matches!(row, Value::Nil) || prefix?.possible(self, &cells)? { break; }
                suffix = next;
            }
        }
        if matches!(suffix, Value::Nil) { return Some(list([Value::Nil])); }
        if !matches!(suffix, Value::Pair(_)) || identical(&suffix, &items) { return None; }
        Some(list([source.clone(), list([callback, suffix])]))
    }

    // Lower a unary comparison of a captured key into the existing private list
    // traversal. Resolve the live key on every call and keep the public
    // callback's syntax out of the private evaluator's expansion cache.
    #[cfg(rbel_startup_images)]
    fn projected_search(&mut self, args: &Value, stack: &Value, globe: &Value, target: &Value) -> Option<Value> {
        use base::fields;
        let [callback, items] = fields(args)?;
        let [tag, kind, env, params, body] = fields(&callback)?;
        if !identical(&tag, &symbol("lit")) || !identical(&kind, &symbol("clo")) { return None; }
        let [Value::Symbol(item)] = fields(&params)? else { return None };
        let [Value::Symbol(op), left, right] = fields(&body)? else { return None };
        // Identity is symmetric. Normalize a captured left key into the
        // existing projected predicate without changing structural equality.
        let (comparison, projection, key) = match (op.as_ref(), left, right) {
            ("=", x, Value::Symbol(key)) => (Primitive::CompactEqual, x, key),
            ("id", Value::Symbol(key), x) | ("id", x, Value::Symbol(key)) =>
                (Primitive::Id, x, key),
            _ => return None,
        };
        let [car, arg] = fields(&projection)?;
        if !identical(&car, &symbol("bel/car"))
            || !identical(&arg, &Value::Symbol(item.clone())) || key == item
            || [&key, &item].iter().any(|name| *name == &op
                || matches!(name.as_ref(), "t" | "nil" | "o" | "lit" | "apply" | "bel/car")
                || closure_regions::dynamic_flag(name) != 0)
        { return None; }
        let captures = self.search_captures(env, stack, globe,
            &[(op.as_ref(), comparison), ("car", Primitive::Car)])?;
        let key = captures.get(&key)?;
        // A cold branch or unsupported equality case may enter ordinary
        // recursion. Keep dotted, cyclic and unbounded inputs in public Bel.
        // Validate only the spine. The bound also rejects cycles, and
        // the predicate loop reads each live row from the original list.
        let mut tail = items.clone();
        for _ in 0..512 {
            let Value::Pair(cell) = tail else { break };
            tail = cell.borrow().1.clone();
        }
        if !matches!(tail, Value::Nil) { return None; }
        let mut scope = Scope::default();
        scope.insert("same".into(), Value::Primitive(comparison));
        scope.insert("wanted".into(), key.clone());
        let form = list([symbol("rbel-closure"), list([symbol("item")]),
            list([symbol("same"), list([symbol("car"), symbol("item")]), symbol("wanted")])]);
        let predicate = self.eval(form, &scope, 0).ok()?;
        self.call(target.clone(), vec![predicate, items], &Scope::default(), 0).ok()
    }

    #[cfg(rbel_startup_images)]
    fn large_whole_call(&mut self, op: &str, args: &Value, globe: &Value) -> Option<Value> {
        if !matches!(op, "<=" | ">=") {
            let values = closure_regions::bounded_list(args.clone(), 2)?;
            self.check_whole_order(globe)?;
            return base::aot::whole_arithmetic(self, &values, op);
        }
        let mut values = closure_regions::bounded_list(args.clone(), 128)?;
        // Match rbel/whole-order by reversing only the private argument vector.
        if op == ">=" { values.reverse(); }
        self.whole_comparison_with_limit(&values, globe, usize::MAX)
    }

    #[cfg(rbel_startup_images)]
    fn whole_comparison(&mut self, args: &[Value], globe: &Value) -> Option<Value> {
        self.whole_comparison_with_limit(args, globe, base::UNARY_LIMIT)
    }

    #[cfg(rbel_startup_images)]
    fn whole_comparison_with_limit(&mut self, args: &[Value], globe: &Value,
                                   limit: usize) -> Option<Value> {
        if args.len() < 2 { return None; }
        self.check_whole_order(globe)?;
        let mut last = 0;
        let mut ordered = true;
        for arg in args {
            let count = Self::whole_count(arg, limit)?;
            ordered &= last <= count;
            last = count;
        }
        Some(Value::truth(ordered))
    }

    #[cfg(rbel_startup_images)]
    fn whole_count(arg: &Value, limit: usize) -> Option<usize> {
        base::aot::whole_length(arg, limit).or_else(|| {
            if limit != usize::MAX { return None; }
            base::compact_integer_text(arg)?.parse::<usize>().ok()
        })
    }

    #[cfg(rbel_startup_images)]
    pub(super) fn arithmetic_comparison_guard(
        &mut self, (compare, comparison): (&Value, &str), (inner, arithmetic): (&Value, &str),
        stack: &Value, globe: &Value,
    ) -> Option<()> {
        if !ordinary_stack_with_limit(stack.clone(), &self.globals["smark"], 512)
            || !self.list_controls_current() { return None; }
        self.check_whole_order(globe)?;
        let bindings = self.library.all.public_bindings();
        (identical(compare, bindings.get(comparison)?) && identical(inner, bindings.get(arithmetic)?))
            .then_some(())
    }

    #[cfg(rbel_startup_images)]
    fn integer_context_current(&mut self, stack: &Value, globe: &Value) -> bool {
        self.bundled_compiler.as_ref().and_then(|state| state.dependencies) == Some(self.compiler_dependencies())
            && ordinary_stack_with_limit(stack.clone(), &self.globals["smark"], 512)
            && self.check_whole_order(globe).is_some()
    }

    #[cfg(rbel_startup_images)]
    fn check_whole_order(&mut self, globe: &Value) -> Option<()> {
        // Callers validate the representation. Check the live standard table here.
        if base::function_observer::active() || self.trace.is_some()
            || self.compiled_character_check || !identical(globe, &self.globals["globe"])
            || !self.stable_embedded_printer_spelling() || !self.private_controls_current()
            || !self.library_definitions_current() || !self.region_sources_current()
            || !self.library.matches(globe) { return None; }
        // matches() above has verified the binding but the table can
        // still be edited in place. Walk the bounded snapshot in lockstep.
        let expected = self.library.comparison_registry.as_ref()?;
        let mut live = self.library.all.expected.get("comfns")
            .or_else(|| self.library.all.public_bindings().get("bel/comfns"))
            .cloned()
            .or_else(|| value_for(&symbol("bel/comfns"), globe.clone()))?;
        for (link, entry, predicate, compare) in expected {
            if !identical(&live, link) { return None; }
            let Value::Pair(cell) = link else { return None };
            let fields = cell.borrow();
            if !identical(&fields.0, entry) { return None; }
            let Value::Pair(pair) = entry else { return None };
            let parts = pair.borrow();
            if !identical(&parts.0, predicate) || !identical(&parts.1, compare) { return None; }
            live = fields.1.clone();
        }
        if !matches!(live, Value::Nil) { return None; }
        Some(())
    }

    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    pub(super) fn scheduled_binary<'a>(
        &mut self, target: &Value, left: &'a Value, right: &'a Value, stack: &Value, globe: &Value,
    ) -> Option<crate::eval::planner::BinaryWalk<'a>> {
        let Value::Pair(pair) = target else { return None };
        let (name, _) = self.library.targets.get(&Rc::as_ptr(pair))?;
        let plan = crate::eval::planner::binary_walk(name, left, right)?;
        let op = name.clone();
        if !self.integer_context_current(stack, globe) { return None; }
        identical(target, self.library.all.public_bindings().get(op.as_ref())?).then_some(plan)
    }

    // The public take wrapper calls a typed region rather than a private
    // library target. Require its exact body and the ordinary region guards.
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    pub(super) fn scheduled_first(&mut self, target: &Value, stack: &Value, globe: &Value) -> Option<()> {
        thread_local! {
            static FIRST: Value = crate::Reader::new(
                "(lit clo nil ((t n bel/whole) xs)
                   (if (or (= n (lit num (+ nil (t)) (+ nil (t)))) (bel/no xs))
                       nil (bel/cons (bel/car xs)
                           (bel/first (- n (lit num (+ (t) (t)) (+ nil (t)))) (bel/cdr xs)))))"
            ).read_one().expect("bundled first syntax");
        }
        if !FIRST.with(|source| base::aot::same_syntax(source, target))
            || !self.trusted_printer_image || !self.integer_context_current(stack, globe)
        { return None; }
        let Value::Pair(cell) = self.public_cell(&symbol("bel/first"), globe)? else { return None };
        if !identical(&cell.borrow().1, target) { return None; }
        let shadows = region_stack(stack.clone(), &self.globals["smark"], &self.globals["rbel/source-mark"])?;
        // The walker validates the whole argument incrementally before
        // exposing any result. Only the region's dependency proof is used.
        self.prepare_public_root(target, globe, shadows, Some(list([symbol("n"), symbol("xs")])))?;
        Some(())
    }

    // bel/rem passes (fn (_) (bel/no (f _ x))) to bel/keep. Check the
    // live callback and captures, including an optional comparator.
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    pub(super) fn excluded_symbol(&mut self, predicate: &Value, stack: &Value, globe: &Value) -> Option<Value> {
        use base::fields;
        let [tag, kind, env, params, body] = fields(predicate)?;
        let [arg] = fields(&params)?;
        let [negate, comparison] = fields(&body)?;
        let [function, left, right] = fields(&comparison)?;
        let [_, _, _] = fields(&env)?;
        if !identical(&tag, &symbol("lit")) || !identical(&kind, &symbol("clo"))
            || !identical(&arg, &symbol("_")) || !identical(&left, &arg)
            || !identical(&negate, &symbol("bel/no")) || !identical(&function, &symbol("f"))
            || !identical(&right, &symbol("x"))
        { return None; }
        let captures = self.search_captures(env, stack, globe, &[("=", Primitive::CompactEqual)])?;
        let key @ Value::Symbol(_) = captures.get("x")? else { return None };
        if !captures.contains_key("ys") || !identical(captures.get("f")?, self.library.all.expected.get("=")?) {
            return None;
        }
        let Value::Pair(cell) = self.compiler_public_cell(&negate, globe, usize::MAX)? else { return None };
        let no = cell.borrow().1.clone();
        let (name, root) = self.list_walk_target(&no, stack, globe)?;
        if name.as_ref() != "no" { return None; }
        root.aot.for_evaluator(self)?;
        Some(key.clone())
    }

    // symbol? aliases bel/symbol. It is a watched dependency, not a
    // standalone library target, so also verify its body before inlining.
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    pub(super) fn standard_symbol_predicate(&self, predicate: &Value) -> bool {
        thread_local! {
            static SYMBOL: Value = crate::Reader::new(
                "(lit clo nil (x) (= (type x) (quote symbol)))"
            ).read_one().expect("bundled symbol predicate");
        }
        self.library.all.expected.get("symbol").is_some_and(|f| identical(f, predicate))
            && SYMBOL.with(|source| base::aot::same_syntax(source, predicate))
    }

    // The resumable path accepts only live, verified library calls.
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    pub(super) fn list_walk_target(&mut self, target: &Value, stack: &Value, globe: &Value)
        -> Option<(Rc<str>, Rc<Closure>)>
    {
        let Value::Pair(pair) = target else { return None };
        let (name, Value::Closure(root)) = self.library.targets.get(&Rc::as_ptr(pair))? else { return None };
        if !matches!(name.as_ref(), "len" | "rev" | "snoc" | "map" | "proper" | "string" | "find" | "some" | "all" | "keep" | "pair" | "no")
            || !self.library_definitions_current() || !self.private_controls_current()
            || !self.trusted_printer_image || base::function_observer::active()
            || self.bundled_compiler.as_ref()?.dependencies != Some(self.compiler_dependencies())
            || !ordinary_stack(stack.clone(), &self.globals["smark"])
            || !identical(globe, &self.globals["globe"]) || !self.library.all.matches(globe)
            || !matches!(self.globals.get(name), Some(Value::Closure(c)) if Rc::ptr_eq(root, c))
        { return None; }
        Some((name.clone(), root.clone()))
    }

    #[cfg(rbel_startup_images)]
    fn closed_projection(&mut self, source: &Value, args: &Value, stack: &Value, globe: &Value) -> Option<Value> {
        let [value @ Value::Pair(_)] = base::fields(args)? else { return None };
        let (param, op, input) = tagged_prefix::unary_helper(source)?;
        let (name, primitive) = planner::unary_projection(&param, &op, &input)?;
        // The first public call installs syntax watches and resolves the
        // primitive. Never bypass that work or refresh a stale template here.
        self.prepared_activation_helper(source, globe)?;
        // The prepared body still resolves the quoted selector after an
        // expansion edit. A template can outlive that resolution.
        let quote = self.selector_guard(stack, globe)?;
        let (revision, resolved) = &self.primitive_resolution;
        if *revision != self.expansion_revision
            || !matches!(resolved.get("bootstrap-expand-quote"), Some(Value::Closure(c)) if Rc::ptr_eq(c, quote))
            || !matches!(resolved.get("cdr"), Some(Value::Primitive(Primitive::Cdr)))
        { return None; }
        if !self.trusted_bundled_dependencies_current() { return None; }
        self.search_captures(Value::Nil, stack, globe, &[(name, primitive)])?;
        let forms = self.library.all.expected.get("forms")?;
        if !matches!(base::aot::live_association(&Value::Symbol(op), forms.clone())?, Value::Nil) {
            return None;
        }
        let guard = self.character_guard.as_ref()?;
        if !guard.matches(globe, stack) || guard.is_table(&value) { return None; }
        // Do not look through a literal representation. Arbitrary values in
        // ordinary list cells are returned as-is, including mutable aliases.
        if let Value::Pair(cell) = &value {
            if matches!(&cell.borrow().0, Value::Symbol(tag) if tag.as_ref() == "lit") { return None; }
        }
        let result = primitive.call(self, &[value]).ok()?;
        if let Some(mut stats) = planner_stats::collect() { stats.projections += 1; }
        Some(result)
    }

    pub(super) fn fast_library(&mut self, arguments: &[Value]) -> Result<Value> {
        if !self.library_definitions_current() { return Ok(Value::Nil); }
        if let [Value::Symbol(op), stack, globe] = arguments {
            if op.as_ref() == "canonical-expansion" {
                // The dependency closure includes the public transformers and
                // their helpers; marked syntax writes invalidate this shortcut.
                // Dynamic bindings use the ordinary expansion path.
                return Ok(if self.stable_printer_spelling() && identical(globe, &self.globals["globe"])
                    && self.library.matches(globe)
                    && ordinary_stack(stack.clone(), &self.globals["smark"]) {symbol("t")} else {Value::Nil});
            }
        }
        let [Value::Pair(pair), args, stack, globe] = arguments else { return Ok(Value::Nil) };
        let target = self.library.targets.get(&Rc::as_ptr(pair)).cloned();
        let _order = match &target {
            Some((name, _)) if matches!(name.as_ref(), "<" | ">" | "<=" | ">=") =>
                crate::timing::start(crate::timing::Stage::OrderDispatch),
            _ => None,
        };
        if super::base::function_observer::active() {
            let callback = target.as_ref().is_some_and(|(name, _)| FIRST_CALLBACK.contains(&name.as_ref())
                || matches!(name.as_ref(), "mem" | "get" | "begins" | "caris"));
            // A compiled callback can itself call a selected function, even
            // when the callback is not selected. Keep those calls in Bel.
            if target.is_none() || callback
                || super::base::function_observer::selected(&Value::Pair(pair.clone()))
            {
                return Ok(Value::Nil);
            }
        }
        #[cfg(rbel_startup_images)]
        if target.is_none() {
            if let Some(value) = self.closed_projection(&arguments[0], args, stack, globe) {
                return Ok(list([value]));
            }
            if self.library.public_mem.as_ref().is_some_and(|mem| identical(mem, &arguments[0])) {
                if let Some(result) = self.symbol_membership(args, stack, globe) {
                    return Ok(list([result]));
                }
            }
            if let Some(value) = self.tree_map(&arguments[0], args, stack, globe) {
                return Ok(list([value]));
            }
        }
        #[cfg(rbel_startup_images)]
        if let Some((name, target)) = &target {
            if name.as_ref() == "keep" && planner::enabled() {
                if let Some(result) = self.keep_prefix(&arguments[0], args, stack, globe) {
                    return Ok(result);
                }
            }
            if matches!(name.as_ref(), "find" | "some") {
                if let Some(result) = self.skip_mismatches(&arguments[0], args, stack, globe) {
                    return Ok(result);
                }
                if let Some(value) = self.projected_search(args, stack, globe, target) {
                    return Ok(list([value]));
                }
            }
        }
        #[cfg(rbel_startup_images)]
        if target.as_ref().is_some_and(|(name, _)| planner::signed_predicate(name)) {
            if let Some([n]) = base::fields(args) {
                let reject = planner::non_numeric_tag(&n);
                if (reject || base::aot::negative_integer(&n).is_some())
                    && self.integer_context_current(stack, globe)
                {
                    return Ok(list([Value::truth(!reject)]));
                }
            }
        }
        if let Some((name, _)) = target.as_ref().filter(|(name, _)|
            planner::early_whole_order(name) && !base::function_observer::active())
        {
            if let Some(values) = closure_regions::bounded_list(args.clone(), 2) {
                if let [left, right] = values.as_slice() {
                    // Check each integer before the generic compact scan exhausts
                    // its shared unary budget on two large message IDs.
                    #[cfg(rbel_startup_images)]
                    if self.integer_context_current(stack, globe) {
                        let count = |arg| {
                            let whole = match name.as_ref() {
                                "<" => Self::whole_count(arg, usize::MAX),
                                _ => base::aot::whole_length(arg, usize::MAX),
                            };
                            match whole {
                                Some(n) => Some(n as i128),
                                None if planner::enabled() => base::aot::negative_integer(arg),
                                None => None,
                            }
                        };
                        if let (Some(a), Some(b)) = (count(left), count(right)) {
                            let answer = match name.as_ref() {
                                "<" => a < b,
                                "<=" => a <= b,
                                ">" => a > b,
                                ">=" => a >= b,
                                _ => return Ok(Value::Nil),
                            };
                            return Ok(list([Value::truth(answer)]));
                        }
                    }
                    if name.as_ref() == "<" && super::base::is_valid_compact_decimal(left)
                        && super::base::is_valid_compact_decimal(right)
                        && self.trusted_printer_image
                        && self.bundled_compiler.as_ref().and_then(|state| state.dependencies) == Some(self.compiler_dependencies())
                        && identical(globe, &self.globals["globe"])
                        && ordinary_stack_with_limit(stack.clone(), &self.globals["smark"], 512)
                        && self.library.all.matches(globe)
                    {
                        let live = value_for(&symbol("bel/comfns"), globe.clone()).and_then(|v| comparison_registry(&v));
                        let unchanged = self.library.comparison_registry.as_ref().zip(live.as_ref()).is_some_and(|(expected, actual)|
                            expected.len() == actual.len() && expected.iter().zip(actual).all(|(a, b)|
                                identical(&a.0, &b.0) && identical(&a.1, &b.1) && identical(&a.2, &b.2) && identical(&a.3, &b.3)));
                        if unchanged {
                            if let Some(value) = super::base::compact_decimal_less(left, right) { return Ok(list([value])); }
                        }
                    }
                }
            }
        }
        // The captured public predicate normally builds a temporary number
        // just to test its imaginary part. Use the host value only when the
        // same library and dynamic-environment guards as the ordinary bridge
        // hold; unfamiliar or invalid values replay through Bel.
        if target.as_ref().is_some_and(|(name, _)| name.as_ref() == "real") {
            if let Value::Pair(link) = args {
                let (value, tail) = link.borrow().clone();
                if matches!(tail, Value::Nil) && super::base::compact_real_candidate(&value)
                    && self.trusted_printer_image
                    && self.bundled_compiler.as_ref().and_then(|state| state.dependencies) == Some(self.compiler_dependencies())
                    && identical(globe, &self.globals["globe"])
                    && ordinary_stack_with_limit(stack.clone(), &self.globals["smark"], 512)
                    && self.library.all.matches(globe)
                {
                    if let Some(real) = super::base::compact_real(&value) {
                        return Ok(list([Value::truth(real)]));
                    }
                }
            }
        }
        let checked_root = if target.is_none() && self.character_guard.as_ref().is_some_and(|guard|
            guard.rejects_region_parameters(&Value::Pair(pair.clone()))) {
            let Some(pattern) = self.checked_traversal_pattern(&Value::Pair(pair.clone()), args, globe)
            else {
                let value = self.fold_supplied(&arguments[0], args, stack, globe);
                #[cfg(rbel_startup_images)]
                let value = value.or_else(|| self.fold_activation(&arguments[0], args, stack, globe));
                return Ok(value.map_or(Value::Nil, |value| list([value])));
            };
            Some(pattern)
        } else { None };
        // The shared source copy is executable only in the sealed image.
        // The first call always sees public Bel and its expansion history.
        let prefix = target.as_ref().is_some_and(|(name, _)| SUPPORT.contains(&name.as_ref())
            && FIRST_CALLBACK.contains(&name.as_ref()));
        let prefix = if prefix {
            let Some(input) = self.literal_predicate_scan(args, stack, globe) else { return Ok(Value::Nil) };
            Some(input)
        } else { None };
        // Equality, callback and numeric specializations predate compact
        // integers. Replay candidate-containing calls through public Bel.
        // Shape-only list operations do not inspect their elements this way.
        let callback_safe = target.as_ref().is_some_and(|(name, _)| {
            if !FIRST_CALLBACK.contains(&name.as_ref()) {
                return false;
            }
            let Value::Pair(link) = args else { return false };
            let callback = link.borrow().0.clone();
            self.library.predicate(&callback).is_some()
                || self.library.all.expected.get("idfn").is_some_and(|original| identical(&callback, original))
        });
        let optional_predicate = target.as_ref().is_some_and(|(name, _)|
            matches!(name.as_ref(), "mem" | "get" | "begins" | "caris"));
        let inspect_compact = target.as_ref().is_none_or(|(name, _)|
            NUMERIC.contains(&name.as_ref()) || SPECIALIZED.iter().any(|(entry, _)| *entry == name.as_ref()) || matches!(name.as_ref(),
            "mem" | "in" | "get" | "begins" | "caris" | "find" | "keep" | "map" | "reduce" | "all" | "some"
            | "+" | "-" | "*" | "/" | "drop" | "nth" | "<" | ">"
            | "<=" | ">=" | "number" | "real" | "int" | "whole" | "pint" | "floor"
            | "mod" | "prs"));
        // A whole unary count cannot contain a compact value, even when
        // its numerator exceeds the shared scan budget. Keep the ordinary
        // predicate and its live binding and stack checks below.
        #[cfg(rbel_startup_images)]
        let inspect_compact = inspect_compact && !target.as_ref().is_some_and(|(name, _)|
            matches!(name.as_ref(), "int" | "number")
                && matches!(base::fields(args), Some([n]) if base::aot::whole_length(&n, usize::MAX).is_some()));
        // The compact scan can exhaust its unary budget before prs reaches
        // its printer guards. A validated unary count contains no compact
        // values. Keep its length, but still check the live printer below.
        #[cfg(rbel_startup_images)]
        let printer_count = match &target {
            Some((name, _)) if name.as_ref() == "prs" && self.stable_embedded_printer_spelling() => {
                base::fields(args).and_then(|[value]| planner::long_count_text(&value))
            }
            _ => None,
        };
        #[cfg(rbel_startup_images)]
        let inspect_compact = inspect_compact && printer_count.is_none();
        let map_scan = target.as_ref().is_some_and(|(name, _)| name.as_ref() == "map");
        // A large lexical environment says nothing about whether the
        // callback can compile. Keep the original live arguments for the
        // same cycle-aware scan, but only pay for it after a successful
        // purity proof. No capture is copied, pruned or cached.
        let deferred_keep = (!callback_safe && checked_root.is_none()
            && target.as_ref().is_some_and(|(name, _)| name.as_ref() == "keep")
            && planner::defer_keep_scan(args)).then_some(args);
        let full_scan = target.as_ref().is_some_and(|(name, _)| matches!(name.as_ref(), "keep" | "reduce"));
        // A single-list map can keep ordered local assignments private
        // until every callback succeeds. Its proof checks the operands
        // actually inspected, so opaque payloads need no numeric scan.
        #[cfg(rbel_startup_images)]
        if map_scan && !callback_safe {
            if let Some(value) = self.fold_local_map(args, stack, globe) {
                return Ok(list([value]));
            }
        }
        #[cfg(rbel_startup_images)]
        if planner::enabled() && target.as_ref().is_some_and(|(name, _)| name.as_ref() == "get") {
            if let Some(answer) = self.plan_symbol_entry(args, stack, globe) {
                return Ok(answer);
            }
        }
        let compact_candidate = deferred_keep.is_none() && checked_root.is_none() && inspect_compact && !callback_safe &&
            (if map_scan { self.library.map_compact.check(args) }
             else if full_scan { super::base::contains_compact_candidate_for_full_traversal(args) }
             else { super::base::contains_compact_candidate(args) });
        #[cfg(rbel_startup_images)]
        let compact_candidate = compact_candidate && !target.as_ref().is_some_and(|(name, _)|
            base::aot::unary_inputs(name, args));
        if compact_candidate {
            // Two ordinary counts can exceed the shared scan budget.
            // Validate each operand separately before falling back to Bel.
            #[cfg(rbel_startup_images)]
            let operation = target.as_ref().map(|(name, _)| name.as_ref());
            #[cfg(rbel_startup_images)]
            if let Some(op @ ("<=" | ">=" | "+" | "-" | "*" | "/" | "mod")) = operation {
                if self.bundled_compiler.as_ref().and_then(|state| state.dependencies) == Some(self.compiler_dependencies())
                    && ordinary_stack_with_limit(stack.clone(), &self.globals["smark"], 512)
                {
                    if let Some(answer) = self.large_whole_call(op, args, globe) {
                        return Ok(list([answer]));
                    }
                }
            }
            // A compact decline never enters region preparation. Keep
            // opaque operands private and avoid a second input walk.
            #[cfg(rbel_startup_images)]
            if target.is_none() {
                return Ok(self.fold_activation(&arguments[0], args, stack, globe)
                    .map_or(Value::Nil, |value| list([value])));
            }
            #[cfg(rbel_startup_images)]
            if optional_predicate {
                if let Some((name, _)) = &target {
                    return Ok(self.opaque_binary_call(name, args, stack, globe).unwrap_or(Value::Nil));
                }
            }
            return Ok(Value::Nil);
        }
        if target.is_none() {
            if self
                .bundled_compiler
                .as_ref()
                .and_then(|state| state.dependencies)
                != Some(self.compiler_dependencies())
                || !identical(globe, &self.globals["globe"])
                || !self.library.all.matches(globe)
            {
                return Ok(Value::Nil);
            }
            let Some(shadows) = region_stack(
                stack.clone(),
                &self.globals["smark"],
                &self.globals["rbel/source-mark"],
            ) else {
                return Ok(Value::Nil);
            };
            let Some(region_args) = closure_regions::bounded_list(args.clone(), 128) else {
                return Ok(Value::Nil);
            };
            let opaque = checked_root.is_some();
            let Some(target) =
                self.prepare_public_root(&Value::Pair(pair.clone()), globe, shadows, checked_root)
            else {
                // Preparing a cold region marks reachable syntax for later
                // peer edits, even when the region itself declines. Preserve
                // those watches before compiling the procedure in slots.
                #[cfg(rbel_startup_images)]
                if let Some(value) = self.fold_activation(&arguments[0], args, stack, globe) {
                    return Ok(list([value]));
                }
                return Ok(Value::Nil);
            };
            // Only a completed scalar result is independent of the public
            // lookup graph. All other exits still need the ordinary guard.
            #[cfg(rbel_startup_images)]
            if let Value::Closure(closure) = &target {
                if let Some(value) = closure.accumulator.as_ref()
                    .and_then(|plan| plan.direct_count(self, &region_args))
                {
                    return Ok(list([value]));
                }
            }
            if !opaque && self.character_guard.as_ref().is_some_and(|guard|
                !guard.callback_retry.check(&arguments[0], ||
                    guard.region_avoids_lookup(&arguments[0], args, &self.globals))) {
                return Ok(Value::Nil);
            }
            return Ok(match self.call(target, region_args, &Scope::default(), 0) {
                Ok(value) => list([value]),
                Err(_) => Value::Nil,
            });
        }
        let (name, mut target) = target.unwrap();
        // Preserve the original narrow bridge for unfamiliar startup images.
        // Only audited bundled images may use the expanded serializer.
        if name.as_ref() == "prs" && self.trusted_printer_image {
            if let Some(Value::Closure(certified)) = self.globals.get("rbel/prs-tree-certified") {
                target = Value::Closure(certified.clone());
            }
        }
        if self.bundled_compiler.as_ref().and_then(|state| state.dependencies) != Some(self.compiler_dependencies())
            || !ordinary_stack(stack.clone(), &self.globals["smark"]) {
            return Ok(Value::Nil);
        }
        if !identical(globe, &self.globals["rbel/printer-globe"]) {
            let guard = if name.as_ref() == "prs" {
                if self.library.printer.expected.is_empty() {
                    let Some(mut reference) = symbol_bindings(self.globals["rbel/printer-globe"].clone()) else { return Ok(Value::Nil) };
                    // The private printer wraps prsymbol. Guard the public definition for prs.
                    let Some(original) = reference.get("rbel/reference-prsymbol").cloned() else { return Ok(Value::Nil) };
                    reference.insert(Rc::from("prsymbol"), original);
                    self.library.printer.expected = reachable_bindings(&reference,
                        ["bel/prs", "bel/forms", "bel/locfns", "bel/virfns"].into_iter());
                    let Some(public) = symbol_bindings(globe.clone()) else { return Ok(Value::Nil) };
                    self.library.printer.watch_public_names(&reference, &public);
                }
                &mut self.library.printer
            } else if matches!(name.as_ref(), "rdc" | "peek" | "bitc") {
                &mut self.library.characters
            } else {
                &mut self.library.all
            };
            if !identical(globe, &self.globals["globe"]) || !guard.matches(globe) {
                return Ok(Value::Nil);
            }
        }
        #[cfg(rbel_startup_images)]
        if let Some(count) = printer_count {
            return Ok(list([text_value(&count.to_string())]));
        }
        if matches!(name.as_ref(), "read" | "rdc" | "peek" | "bitc") {
            if !self.character_guard.as_ref().is_some_and(|guard| guard.permits_stream(stack, globe)) {
                return Ok(Value::Nil);
            }
            let context = vec![Value::Symbol(name), args.clone(), stack.clone(), globe.clone()];
            // This private decoder is entered only after the live dependency
            // and dynamic-stack checks above. Restore the enclosing context
            // even on error so direct calls cannot inherit its authority.
            let previous = self.character_stream_context.replace((stack.clone(), globe.clone()));
            let result = self.call(target, context, &Scope::default(), 0);
            self.character_stream_context = previous;
            return result;
        }
        let mut args = proper_list(args.clone())?;
        #[cfg(rbel_startup_images)]
        if name.as_ref() == "parseword" {
            if let Some(value) = base::aot::fraction_word(self, &args) {
                return Ok(list([value]));
            }
        }
        #[cfg(rbel_startup_images)]
        if matches!(name.as_ref(), "mod" | "/" | "*") && self.check_whole_order(globe).is_some() {
            if let Some(answer) = base::aot::whole_arithmetic(self, &args, &name) {
                return Ok(list([answer]));
            }
        }
        #[cfg(rbel_startup_images)]
        if name.as_ref() == "<=" {
            if let Some(answer) = self.whole_comparison(&args, globe) {
                return Ok(list([answer]));
            }
        }
        #[cfg(rbel_startup_images)]
        if let (Value::Closure(root), [items]) = (&target, args.as_slice()) {
            if let Some(value) = base::aot::RightInsertion::public(self, root, items) {
                return Ok(list([value]));
            }
            if !FIRST_CALLBACK.contains(&name.as_ref()) && prefix.is_none()
                && FUNCTIONS.contains(&name.as_ref())
            {
                return Ok(self.public_unary_call(root, args).map_or(Value::Nil, |v| list([v])));
            }
        }
        let predicate = match name.as_ref() {
            name if FIRST_CALLBACK.contains(&name) => Some(0),
            _ if optional_predicate && args.len() > 2 => Some(2),
            _ => None,
        };
        if let Some(index) = predicate {
            let Some(host) = args
                .get(index)
                .and_then(|arg| self.library.predicate(arg))
                .or_else(|| {
                    let shadows = region_stack(
                        stack.clone(),
                        &self.globals["smark"],
                        &self.globals["rbel/source-mark"],
                    )?;
                    args.get(index)
                        .and_then(|arg| self.pure_public_closure_with_shadows(arg, globe, shadows))
                })
            else {
                return Ok(Value::Nil);
            };
            if let Some(original) = deferred_keep {
                if base::contains_compact_candidate_for_full_traversal(original) {
                    return Ok(Value::Nil);
                }
            }
            args[index] = host;
        }
        // Only the verified library target and a proven pure predicate
        // reach this point. Preserve public fallback on any failed batch.
        #[cfg(rbel_startup_images)]
        if name.as_ref() == "keep" {
            if let [callback, items] = args.as_slice() {
                if planner::long_keep(items) && self.canonical_keep(&target) {
                    let result = self.batched_keep(&target, callback, items);
                    if let Some(mut stats) = planner_stats::collect() {
                        match &result {
                            Some((_, rows)) => {
                                stats.keep_deferred += usize::from(deferred_keep.is_some());
                                stats.keep_batched += 1;
                                stats.keep_rows += rows;
                            }
                            None => stats.keep_failed += 1,
                        }
                    }
                    return Ok(result.map_or(Value::Nil, |(value, _)| list([value])));
                }
            }
        }
        // Expanding a macro in a private source copy must not change what
        // a later, independent caller sees after a shared syntax edit.
        #[cfg(rbel_startup_images)]
        if let Some(input) = prefix {
            let answer = self.isolated_expansions(|e| match input {
                ScanInput::Characters(acc) => prefix::run(e, target, args, acc),
                ScanInput::Ordinary => e.call(target, args, &Scope::default(), 0).ok(),
            });
            #[cfg(test)]
            if answer.is_some() { self.library.scan_hits += 1; }
            return Ok(answer.map_or(Value::Nil, |v| list([v])));
        }
        // Sampling and reading validate before using coin or moving a queue
        // cursor. The other specializations are pure. A failed speculation
        // leaves public error handling in control.
        let can_decline = name.as_ref() == "prs" || SPECIALIZED.iter().any(|&(public, _)| public == name.as_ref())
            || matches!(name.as_ref(), "drop" | "nth" | "<" | ">" | "<=" | ">="
                        | "number" | "real" | "int" | "whole" | "pint");
        Ok(match self.call(target, args, &Scope::default(), 0) {
            Ok(value) if can_decline => value,
            Ok(value) => {
                #[cfg(rbel_startup_images)]
                if deferred_keep.is_some() {
                    if let Some(mut stats) = planner_stats::collect() { stats.keep_deferred += 1; }
                }
                list([value])
            }
            Err(_) => Value::Nil,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_forms_respects_shadowing_and_validates_the_whole_globe() {
        let mut library = Library::default();
        let original = list([symbol("original")]);
        let binding = |name: &str, value: Value| Value::pair(symbol(name), value);
        let plain = binding("forms", original.clone());
        let qualified = binding("bel/forms", original.clone());
        let wrong = binding("bel/forms", list([symbol("original")]));
        assert!(library.initial_forms(&Value::Nil));
        library.all.expected.insert(Rc::from("forms"), original.clone());
        assert!(!library.initial_forms(&Value::Nil));
        assert!(library.initial_forms(&list([plain.clone(), binding("forms", Value::Nil)])));
        assert!(!library.initial_forms(&list([plain, wrong.clone(), qualified.clone()])));
        assert!(library.initial_forms(&list([qualified.clone(), wrong, binding("forms", Value::Nil)])));
        assert!(!library.initial_forms(&list([qualified.clone(), symbol("bad-row")])));
        let globe = list([qualified.clone()]);
        let Value::Pair(row) = qualified else { unreachable!() };
        row.borrow_mut().1 = Value::Nil;
        assert!(!library.initial_forms(&globe));
        row.borrow_mut().1 = original;
        assert!(library.initial_forms(&globe));
        let Value::Pair(link) = &globe else { unreachable!() };
        link.borrow_mut().1 = symbol("bad-tail");
        assert!(!library.initial_forms(&globe));
        link.borrow_mut().1 = globe.clone();
        assert!(!library.initial_forms(&globe));
        link.borrow_mut().1 = Value::Nil;
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn mixed_version_scan_returns_first_visible_row() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let key = |id| list([symbol("message"), id]);
        let query = key(crate::eval::integer_value(4087));
        let row = |id: i64, version| list([key(base::json_number(&id.to_string(), true).unwrap()),
                                           crate::eval::integer_value(version)]);
        let visible = row(4087, 2);
        let rows = list((4000..4087).map(|id| row(id, 1))
            .chain([row(4087, 3), visible.clone(), row(4087, 1)]));
        for (bound, expected) in [(2, visible), (0, Value::Nil)] {
            let found = e.find_under_bound(rows.clone(), 2, &query,
                &crate::eval::integer_value(bound), &Value::Nil, &globe).unwrap();
            assert!(identical(&found, &expected));
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn scan_bound_is_lazy_and_local_to_one_search() {
        let calls = std::cell::Cell::new(0);
        let mut plan = planner::ScanBound::default();
        let read = || {
            calls.set(calls.get() + 1);
            Some(4096)
        };
        assert_eq!(calls.get(), 0);
        assert_eq!((plan.get(read), plan.get(read)), (Some(4096), Some(4096)));
        assert_eq!(calls.get(), if planner::enabled() { 1 } else { 2 });

        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let n = crate::eval::integer_value;
        let bound = n(4096);
        let key = symbol("record");
        let visible = list([key.clone(), n(4096)]);
        let rows = list([list([key.clone(), n(4097)]), visible.clone()]);
        let mut find = |wanted: &Value| e.find_under_bound(
            rows.clone(), 2, wanted, &bound, &Value::Nil, &globe);
        assert!(identical(&find(&key).unwrap(), &visible));
        let registry = value_for(&symbol("bel/comfns"), globe.clone()).unwrap();
        let Value::Pair(head) = &registry else { unreachable!() };
        let tail = head.borrow().1.clone();
        head.borrow_mut().1 = registry.clone();
        let changed = find(&key);
        head.borrow_mut().1 = tail;
        assert!(changed.is_none());
        assert!(identical(&find(&key).unwrap(), &visible));
        let [_, _, real, _] = base::fields(&bound).unwrap();
        let [_, Value::Pair(digits), _] = base::fields(&real).unwrap() else { unreachable!() };
        digits.borrow_mut().1 = Value::Nil;
        assert!(matches!(find(&key), Some(Value::Nil)));
        digits.borrow_mut().0 = symbol("bad");
        assert!(find(&key).is_none());
        assert!(matches!(find(&symbol("other")), Some(Value::Nil)));
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn raw_future_reads_final_private_invocation_for_ordinary_writers() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |text: &str| crate::Reader::new(text).read_one().unwrap();
        for (definition, arguments) in [
            ("(def raw-trial (xs) (set xs (bel/cdr xs)) (list xs))", "((a b c))"),
            ("(def raw-trial (x (o second)) (list x second))", "(a b)"),
            ("(def raw-trial (x second) (list x second))", "(a b)"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            e.runtime_call("bootstrap-evaluator", vec![read(definition)]).unwrap();
            let target = e.runtime_call("bootstrap-evaluator", vec![symbol("raw-trial")]).unwrap();
            let [_, _, env, params, body] = base::fields(&target).unwrap();
            let args = read(arguments);
            let m = list([Value::Nil, e.globals["globe"].clone()]);
            e.runtime_call("applyf", vec![target.clone(), args.clone(), Value::Nil, Value::Nil,
                Value::Nil, m.clone()]).unwrap();
            let f = e.runtime_form(read("(rbel-closure (x y z) 'name)")).unwrap();
            let callable = list([symbol("lit"), symbol("mac"), f]);
            let mark = list([e.globals["smark"].clone(), symbol("fut"), callable]);
            let stack = list([list([mark, Value::Nil])]);
            let ordinary = e.runtime_call("applyclo",
                vec![params, args.clone(), env, body, stack.clone(), Value::Nil, m.clone()]);
            let actual = e.runtime_call("applyf",
                vec![target, args, Value::Nil, stack, Value::Nil, m]);
            crate::assert_value(&ordinary.unwrap(), "list");
            crate::assert_value(&actual.unwrap(), "list");
        }
    }

    #[test]
    fn borrowed_stack_guards_preserve_shadow_set_and_source_identity() {
        let marker = list([Value::Nil]);
        let source = list([Value::Nil]);
        let site = Value::pair(source.clone(), symbol("site"));
        let frame = |cell| list([list([marker.clone(), symbol("bind"), cell])]);
        let lock = frame(Value::pair(symbol("lock"), Value::Nil));
        let stack = list([lock.clone(), frame(site.clone()),
            frame(Value::pair(symbol("err"), Value::Nil)), lock.clone()]);
        let shadows = region_stack(stack.clone(), &marker, &source).unwrap();
        assert_eq!(shadows, closure_regions::dynamic_flag("lock") | closure_regions::dynamic_flag("err"));
        let Value::Pair(site) = site else { unreachable!() };
        site.borrow_mut().0 = list([Value::Nil]);
        assert!(region_stack(stack.clone(), &marker, &source).is_none());
        assert!(ordinary_stack(stack.clone(), &marker));
        site.borrow_mut().0 = symbol("shadow");
        assert!(!ordinary_stack(stack, &marker));
        let bounded = list(std::iter::repeat_n(lock.clone(), 512));
        assert!(region_stack(bounded.clone(), &marker, &source).is_some());
        let long = Value::pair(lock.clone(), bounded);
        assert!(region_stack(long.clone(), &marker, &source).is_none());
        assert!(ordinary_stack(long, &marker));

        // Three ordinary links lead to a five-link loop. The library
        // guard has no length cutoff to rescue a missed cycle.
        let last = list([lock.clone()]);
        let cycle = Value::list(std::iter::repeat_n(lock.clone(), 4), last.clone());
        let prefix = Value::list(std::iter::repeat_n(lock, 3), cycle.clone());
        let Value::Pair(link) = &last else { unreachable!() };
        assert!(ordinary_stack(prefix.clone(), &marker));
        link.borrow_mut().1 = cycle;
        assert!(!ordinary_stack(prefix.clone(), &marker));
        assert!(region_stack(prefix.clone(), &marker, &source).is_none());
        link.borrow_mut().1 = Value::Nil;
        assert!(ordinary_stack(prefix, &marker));

        for bad in [Value::Nil, frame(Value::Nil), list([list([marker.clone()])])] {
            assert!(!ordinary_stack(list([bad.clone()]), &marker));
            assert!(region_stack(list([bad]), &marker, &source).is_none());
        }
    }

    #[test]
    fn unchanged_symbol_write_keeps_only_current_writer_and_expires_on_change() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let mut observer = Evaluator::for_stdin_document().unwrap();
        let unit = Value::pair(symbol("t"), Value::Nil);
        let Value::Pair(pair) = &unit else { unreachable!() };
        pair.compiled_syntax.set(true);
        let revision = writer.syntax_revision;
        assert!(writer.library_definitions_current() && observer.library_definitions_current());
        writer.runtime_call("xar", vec![unit.clone(), symbol("t")]).unwrap();
        assert_eq!(writer.syntax_revision, revision);
        assert!(writer.library_definitions_current());
        assert!(!observer.library_definitions_current());
        writer.runtime_call("xar", vec![unit.clone(), symbol("changed")]).unwrap();
        assert_ne!(writer.syntax_revision, revision);
        assert!(!writer.library_definitions_current());
        observer.runtime_call("xar", vec![unit.clone(), symbol("changed")]).unwrap();
        assert!(!observer.library_definitions_current());
        writer.runtime_call("xar", vec![unit, symbol("changed")]).unwrap();
        assert!(!writer.library_definitions_current());
    }

    #[test]
    fn local_restoration_only_recovers_the_writers_library_on_reattachment() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let mut observer = Evaluator::for_stdin_document().unwrap();
        writer.protect_bundled_compiler();
        let Value::Closure(helper) = writer.globals["rbel/region-dispatch"].clone() else { unreachable!() };
        let Value::Pair(body) = &helper.body else { unreachable!() };
        let original = body.borrow().1.clone();
        assert!(writer.library_definitions_current() && observer.library_definitions_current());
        writer.runtime_call("xdr", vec![helper.body.clone(), Value::Nil]).unwrap();
        assert!(!writer.library_definitions_current());
        writer.runtime_call("xdr", vec![helper.body.clone(), original]).unwrap();
        assert!(!writer.library_definitions_current());
        writer.activate_bundled_compiler(false);
        observer.activate_bundled_compiler(false);
        assert!(writer.library_definitions_current());
        assert!(!observer.library_definitions_current());
    }

    #[test]
    fn reattachment_rejects_partial_foreign_and_interrupted_restorations() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for scenario in ["unrestored", "copy", "other writer", "intervening", "later"] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut other = Evaluator::for_stdin_document().unwrap();
            // Keep the edited pair outside the compiler's required closures so
            // reattachment succeeds independently of the library guard.
            let original = list([symbol("value")]);
            let target = Value::pair(symbol("name"), original.clone());
            let Value::Pair(pair) = &target else { unreachable!() };
            pair.compiled_syntax.set(true);
            e.runtime_call("xdr", vec![target.clone(), Value::Nil]).unwrap();
            match scenario {
                "unrestored" => {}
                "copy" => { e.runtime_call("xdr", vec![target, list([symbol("value")])]).unwrap(); }
                "other writer" => { other.runtime_call("xdr", vec![target, original]).unwrap(); }
                "intervening" => {
                    other.runtime_call("xar", vec![target.clone(), symbol("changed")]).unwrap();
                    e.runtime_call("xdr", vec![target, original]).unwrap();
                }
                "later" => {
                    e.runtime_call("xdr", vec![target.clone(), original]).unwrap();
                    other.runtime_call("xar", vec![target, symbol("changed")]).unwrap();
                }
                _ => unreachable!(),
            }
            e.activate_bundled_compiler(false);
            assert!(e.bundled_compiler.as_ref().unwrap().dependencies.is_some(), "{scenario}");
            assert!(!e.library_definitions_current(), "{scenario}");
        }
    }

    #[test]
    fn optional_parameter_precheck_only_applies_with_character_guard() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.protect_bundled_compiler();
        let source = crate::Reader::new("(lit clo nil (x (o y)) (bel/no y))").read_one().unwrap();
        let call = [source, list([symbol("first")]), Value::Nil, e.globals["globe"].clone()];
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        e.character_guard = None;
        crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
    }

    #[test]
    fn changed_region_source_is_never_reused() {
        for text in [
            "(let body (list 'bel/no 'x) (let f (list 'lit 'clo nil (list 'x) body) (list (f nil) (do (bel/xar body 'bel/pair) (f nil)))))",
            "(let body (list 'bel/no 'x) (let f (list 'lit 'clo nil (list 'x) (list 'rbel/source-body (list 'site) body)) (list (f nil) (do (bel/xar body 'bel/pair) (f nil)))))",
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let form = crate::Reader::new(text).read_one().unwrap();
            crate::assert_value(&e.evaluate_bel(form).unwrap(), "(t nil)");
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut other = Evaluator::for_stdin_document().unwrap();
        e.protect_bundled_compiler();
        let body = crate::Reader::new("(bel/no x)").read_one().unwrap();
        let source = list([symbol("lit"), symbol("clo"), Value::Nil, list([symbol("x")]), body.clone()]);
        let args = [source, list([Value::Nil]), Value::Nil, e.globals["globe"].clone()];
        crate::assert_value(&e.fast_library(&args).unwrap(), "(t)");
        other.runtime_call("xar", vec![body, symbol("pair")]).unwrap();
        let result = e.fast_library(&args).unwrap();
        if !matches!(result, Value::Nil) { crate::assert_value(&result, "(nil)"); }
    }

    fn evaluate(evaluator: &mut Evaluator, source: &str) -> Value {
        evaluator.evaluate_bel(crate::Reader::new(source).read_one().unwrap()).unwrap()
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn destructured_search_resumes_on_original_suffix() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "bel/some");
        let globe = e.globals["globe"].clone();
        let rows = evaluate(&mut e, "'((a x) (b y) (b z))");
        let invoke = |e: &mut Evaluator, callback: &Value, rows: &Value| {
            e.fast_library(&[op.clone(), list([callback.clone(), rows.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let callback = evaluate(&mut e, "(let key 'b (fn ((k v)) (and (= key k) (accept v))))");
        let [callee, args] = base::fields(&invoke(&mut e, &callback, &rows)).unwrap();
        let [pred, tail] = base::fields(&args).unwrap();
        let Value::Pair(link) = &rows else { unreachable!() };
        assert!(identical(&callee, &op) && identical(&pred, &callback) && identical(&tail, &link.borrow().1));
        assert!(matches!(invoke(&mut e, &callback, &tail), Value::Nil));
        let [_, _, env, _, _] = base::fields(&callback).unwrap();
        let Value::Pair(binding) = base::aot::live_association(&symbol("key"), env).unwrap() else { unreachable!() };
        binding.borrow_mut().1 = symbol("missing");
        crate::assert_value(&invoke(&mut e, &callback, &rows), "(nil)");
        for text in ["((a))", "((a b c))", "((a . b))"] {
            let malformed = evaluate(&mut e, &format!("'{text}"));
            assert!(matches!(invoke(&mut e, &callback, &malformed), Value::Nil));
        }
        for body in ["(let = (fn args t) (fn ((k v)) (and (= key k) v)))",
                     "(let and (fn args t) (fn ((k v)) (and (= key k) v)))",
                     "(fn ((k k)) (and (= key k) t))",
                     "(fn ((k key)) (and (= key k) t))",
                     "(fn ((k (o v))) (and (= key k) v))"] {
            let pred = evaluate(&mut e, &format!("(let key 'missing {body})"));
            // Other compiled regions may accept cases this scan must decline.
            assert!(e.skip_mismatches(&op, &list([pred, rows.clone()]), &Value::Nil, &globe).is_none(), "{body}");
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn bounded_find_preserves_aliases_short_circuit_and_live_captures() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "bel/find");
        let globe = e.globals["globe"].clone();
        let body = "(fn ((k v)) (and (= key k) (<= v limit)))";
        let pred = evaluate(&mut e, &format!("(let key 'b (let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero) {body}))"));
        let rows = list([list([symbol("a"), symbol("bad")]),
            list([symbol("b"), crate::eval::integer_value(10)]),
            list([symbol("b"), crate::eval::integer_value(2)]),
            list([symbol("b"), crate::eval::integer_value(1)])]);
        let [_, newer, hit, _] = base::fields(&rows).unwrap();
        let find = |e: &mut Evaluator, f: &Value, xs: &Value| {
            e.skip_mismatches(&op, &list([f.clone(), xs.clone()]), &Value::Nil, &globe)
        };
        let [answer] = base::fields(&find(&mut e, &pred, &rows).unwrap()).unwrap();
        assert!(identical(&hit, &answer));
        let [_, _, env, _, _] = base::fields(&pred).unwrap();
        let Value::Pair(binding) = base::aot::live_association(&symbol("limit"), env).unwrap() else { unreachable!() };
        binding.borrow_mut().1 = crate::eval::integer_value(10);
        let [answer] = base::fields(&find(&mut e, &pred, &rows).unwrap()).unwrap();
        assert!(identical(&newer, &answer));
        // Both the checkpoint and the matching row exceed the old 4096 limit.
        binding.borrow_mut().1 = crate::eval::integer_value(5000);
        let recent = list([symbol("b"), crate::eval::integer_value(5001)]);
        let visible = list([symbol("b"), crate::eval::integer_value(5000)]);
        let filler = list([symbol("a"), symbol("unused")]);
        let history = Value::list(std::iter::repeat_n(filler, 5000),
            list([recent, visible.clone()]));
        let [answer] = base::fields(&find(&mut e, &pred, &history).unwrap()).unwrap();
        assert!(identical(&visible, &answer));
        let miss = evaluate(&mut e, &format!("(let key 'x (let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero) {body}))"));
        crate::assert_value(&find(&mut e, &miss, &rows).unwrap(), "(nil)");
        let shadow = evaluate(&mut e, &format!("(let <= (fn args nil) (let key 'b (let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero) {body})))"));
        assert!(find(&mut e, &shadow, &rows).is_none());
        let bad = evaluate(&mut e, "'((b broken))");
        assert!(find(&mut e, &pred, &bad).is_none());

        // The second or arm can change the next search. On the same closure,
        // admit, decline before that effect, then admit again after Bel runs it.
        let guarded = evaluate(&mut e, "(let key 'b (let flag nil
            (let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero)
              (fn ((k v . tail)) (and (= key k) (<= v limit)
                (or (bel/no flag) (do (set flag nil) nil)))))))");
        let [_, _, env, _, _] = base::fields(&guarded).unwrap();
        let Value::Pair(flag) = base::aot::live_association(&symbol("flag"), env).unwrap() else { unreachable!() };
        let one = list([hit.clone()]);
        let check = |e: &mut Evaluator| {
            let result = find(e, &guarded, &one);
            if planner::bounded_find::enabled() {
                let [answer] = base::fields(&result.unwrap()).unwrap();
                assert!(identical(&answer, &hit));
            } else { assert!(result.is_none()); }
        };
        check(&mut e);
        flag.borrow_mut().1 = symbol("t");
        assert!(find(&mut e, &guarded, &one).is_none());
        assert!(identical(&flag.borrow().1, &symbol("t")));
        let call = list([op.clone(), guarded.clone(), list([symbol("quote"), one.clone()])]);
        assert!(matches!(e.evaluate_bel(call).unwrap(), Value::Nil));
        assert!(matches!(flag.borrow().1, Value::Nil));
        check(&mut e);

        let cycle = list([hit]);
        e.runtime_call("xdr", vec![cycle.clone(), cycle.clone()]).unwrap();
        assert!(find(&mut e, &miss, &cycle).is_none());
        e.runtime_call("xdr", vec![cycle, Value::Nil]).unwrap();
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn symbol_index_limit_preserves_bounded_hits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let names = [symbol("key"), symbol("owner"), symbol("ops")];
        let tests = [
            list([symbol("bel/id"), symbol("owner"), symbol("who")]),
            list([symbol("bel/mem"), symbol("key"), symbol("wanted")]),
            list([symbol("bel/mem"), symbol("pick"), symbol("ops")]),
        ];
        let tail = list([list([symbol("blue"), symbol("a"), list([symbol("read")])])]);
        let mut rows = tail.clone();
        for _ in 0..40 {
            rows = Value::pair(list([symbol("red"), symbol("a"), list([symbol("write")])]), rows);
        }
        for size in [64, 65] {
            let keys = list((0..size).map(|i| symbol(if i == 31 { "red" } else { "blue" })));
            let captures = HashMap::from([
                ("wanted".into(), keys), ("who".into(), symbol("a")), ("pick".into(), symbol("read")),
            ]);
            let mut stats = planner_stats::Stats::default();
            let hit = e.symbol_conjunction(&tests, &names, &captures, &rows, &Value::Nil,
                                           &globe, true, Some(&mut stats)).expect("native search");
            assert!(identical(&hit, &tail));
            assert_eq!(stats.builds, usize::from(size == 64));
            assert_eq!(stats.declines, usize::from(size == 65));
            assert_eq!(stats.indexed_probes, if size == 64 { 37 } else { 0 });
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn symbol_conjunction_tracks_live_rows_and_declines_shadowed_calls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let some = evaluate(&mut e, "bel/some");
        let globe = e.globals["globe"].clone();
        let make = |e: &mut Evaluator, prefix: &str| evaluate(e, &format!(
            "(let who 'a (let wanted '(blue) (let pick 'read {prefix})))"));
        let body = "(fn ((key owner ops)) (and (bel/id owner who) (bel/mem key wanted) (bel/mem pick ops)))";
        let pred = make(&mut e, body);
        // Exercise the same callback with enough misses to promote the
        // captured list. A later call must see edits through the same alias.
        let large = evaluate(&mut e, &format!(
            "(let who 'a (let wanted '({}) (let pick 'read {body})))", "blue ".repeat(32)));
        let [_, _, env, _, _] = base::fields(&large).unwrap();
        let wanted = symbol_bindings(env).unwrap()["wanted"].clone();
        let ops = list([symbol("read")]);
        let blue = list([symbol("blue"),symbol("a"),ops.clone()]);
        let tail = list([blue.clone(), blue.clone()]);
        let rows = Value::pair(list([symbol("red"),symbol("a"),ops.clone()]),tail.clone());
        let call = |e: &mut Evaluator, f: &Value, xs: &Value| {
            e.skip_mismatches(&some, &list([f.clone(), xs.clone()]), &Value::Nil, &globe)
        };
        let mut many = tail.clone();
        for _ in 0..6 {
            many = Value::pair(list([symbol("red"), symbol("a"), ops.clone()]), many);
        }
        INDEX_BUILDS.with(|n| n.set(0));
        let [hit] = base::fields(&call(&mut e, &large, &many).unwrap()).unwrap();
        assert!(identical(&hit, &tail));
        let expected = planner::enabled();
        assert_eq!(INDEX_BUILDS.with(|n| n.get()), usize::from(expected));
        e.runtime_call("xar", vec![wanted, symbol("red")]).unwrap();
        let [hit] = base::fields(&call(&mut e, &large, &many).unwrap()).unwrap();
        assert!(identical(&hit, &many));
        assert_eq!(INDEX_BUILDS.with(|n| n.get()), usize::from(expected));
        let [found] = base::fields(&call(&mut e,&pred,&rows).unwrap()).unwrap();
        assert!(identical(&found,&tail));
        e.runtime_call("xar", vec![ops.clone(),symbol("write")]).unwrap();
        crate::assert_value(&call(&mut e,&pred,&rows).unwrap(), "(nil)");
        e.runtime_call("xdr", vec![ops.clone(),ops.clone()]).unwrap();
        assert!(call(&mut e,&pred,&rows).is_none());
        e.runtime_call("xdr", vec![ops.clone(),Value::Nil]).unwrap();
        e.runtime_call("xar", vec![ops,symbol("read")]).unwrap();
        assert!(call(&mut e,&pred,&list([list([symbol("blue")])])).is_none());
        for name in ["and", "bel/mem", "bel/id"] {
            let shadow = make(&mut e, &format!("(let {name} (fn args nil) {body})"));
            assert!(call(&mut e,&shadow,&rows).is_none());
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn projected_identity_preserves_aliases_and_reads_the_live_key() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "bel/find");
        let globe = e.globals["globe"].clone();
        let callback = evaluate(&mut e, "(let key (list 'token) (fn (row) (bel/id key (bel/car row))))");
        let [_, _, env, _, _] = base::fields(&callback).unwrap();
        let Value::Pair(binding) = base::aot::live_association(&symbol("key"), env).unwrap() else { unreachable!() };
        let key = binding.borrow().1.clone();
        let other = list([symbol("token")]);
        let first = list([other.clone()]);
        let second = list([key.clone()]);
        let suffix = list([second.clone(), list([key])]);
        let rows = Value::pair(first.clone(), suffix.clone());
        let invoke = |e: &mut Evaluator, op: &Value, callback: &Value| {
            e.fast_library(&[op.clone(), list([callback.clone(), rows.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let [hit] = base::fields(&invoke(&mut e, &op, &callback)).unwrap();
        assert!(identical(&hit, &second));
        let some = evaluate(&mut e, "bel/some");
        let [tail] = base::fields(&invoke(&mut e, &some, &callback)).unwrap();
        assert!(identical(&tail, &suffix));
        binding.borrow_mut().1 = other;
        let [hit] = base::fields(&invoke(&mut e, &op, &callback)).unwrap();
        assert!(identical(&hit, &first));
        binding.borrow_mut().1 = list([symbol("token")]);
        let [miss] = base::fields(&invoke(&mut e, &op, &callback)).unwrap();
        assert!(matches!(miss, Value::Nil));
        for name in ["bel/car", "bel/id"] {
            let shadow = evaluate(&mut e, &format!("(let {name} (fn args t) (let key 'a (fn (row) (bel/id key (bel/car row)))))"));
            assert!(matches!(invoke(&mut e, &op, &shadow), Value::Nil));
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn projected_search_rechecks_live_keys_rows_and_operators() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "bel/find");
        let globe = e.globals["globe"].clone();
        let first = list([symbol("a")]);
        let second = list([symbol("b")]);
        let rows = list([first.clone(), second.clone(), list([symbol("b")])]);
        let invoke = |e: &mut Evaluator, callback: Value| {
            e.fast_library(&[op.clone(), list([callback, rows.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let callback = evaluate(&mut e, "(let key 'b (fn (x) (= (bel/car x) key)))");
        // A match at the first row must not skip validation of the suffix.
        let Value::Pair(root) = &op else { unreachable!() };
        let target = e.library.targets[&Rc::as_ptr(root)].1.clone();
        let limit = list(vec![second.clone(); 512]);
        let cycle = list([second.clone()]);
        let Value::Pair(link) = &cycle else { unreachable!() };
        link.borrow_mut().1 = cycle.clone();
        for bad in [Value::pair(second.clone(), symbol("dotted")),
                    Value::pair(second.clone(), limit.clone()), cycle.clone()] {
            assert!(e.projected_search(&list([callback.clone(), bad]), &Value::Nil, &globe, &target).is_none());
        }
        link.borrow_mut().1 = Value::Nil;
        let at_limit = e.projected_search(&list([callback.clone(), limit]),
                                          &Value::Nil, &globe, &target).unwrap();
        assert!(identical(&at_limit, &second));
        let [hit] = base::fields(&invoke(&mut e, callback.clone())).unwrap();
        assert!(identical(&hit, &second));
        let Value::Pair(cell) = &first else { unreachable!() };
        cell.borrow_mut().0 = symbol("b");
        let [hit] = base::fields(&invoke(&mut e, callback.clone())).unwrap();
        assert!(identical(&hit, &first));
        let [_, _, env, _, _] = base::fields(&callback).unwrap();
        let Value::Pair(binding) = base::aot::live_association(&symbol("key"), env).unwrap() else { unreachable!() };
        binding.borrow_mut().1 = symbol("c");
        let [miss] = base::fields(&invoke(&mut e, callback)).unwrap();
        assert!(matches!(miss, Value::Nil));
        for name in ["bel/car", "="] {
            let shadow = evaluate(&mut e, &format!("(let {name} (fn args t) (let key 'b (fn (x) (= (bel/car x) key))))"));
            assert!(matches!(invoke(&mut e, shadow), Value::Nil));
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn predicate_scan_links_the_live_suffix_and_accumulator() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "bel/split");
        let callback = evaluate(&mut e, r"(fn (c) (bel/in c \x \X))");
        let globe = e.globals["globe"].clone();
        let old = text_value("p");
        let mut invoke = |items: Value, original: &Value| {
            let first = Value::pair(Value::Character('a'), items.clone());
            let run = prefix::RUNS.get();
            let args = [op.clone(), list([callback.clone(), first]), Value::Nil, globe.clone()];
            assert!(matches!(e.fast_library(&args).unwrap(), Value::Nil));
            let args = [op.clone(), list([callback.clone(), items, original.clone()]),
                        Value::Nil, globe.clone()];
            let [answer] = base::fields(&e.fast_library(&args).unwrap()).unwrap();
            assert_eq!(prefix::RUNS.get(), run + 1);
            base::fields::<2>(&answer).unwrap()
        };
        let tail = text_value("Xy");
        let [acc, suffix] = invoke(tail.clone(), &old);
        assert!(identical(&old, &acc) && identical(&tail, &suffix));
        let input = Value::pair(Value::Character('b'), tail.clone());
        let [acc, suffix] = invoke(input, &old);
        assert!(identical(&tail, &suffix) && !identical(&old, &acc));
        crate::assert_value(&acc, r#""pb""#);
        crate::assert_value(&old, r#""p""#);
        let [all, suffix] = invoke(text_value("bc"), &Value::Nil);
        crate::assert_value(&all, r#""bc""#);
        assert!(matches!(suffix, Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn predicate_scan_keeps_other_operands_in_the_private_vm() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let start = prefix::RUNS.get();
        let hits = e.library.scan_hits;
        let result = evaluate(&mut e, r"(bel/split (fn (c) (bel/id c \x)) '(a b \x c))");
        crate::assert_value(&result, r"((a b) (\x c))");
        assert_eq!(prefix::RUNS.get(), start);
        assert_eq!(e.library.scan_hits, hits + 1);
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn predicate_scan_runs_loaded_source_and_preserves_live_tails() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let target = evaluate(&mut e, "(let alias bel/split alias)");
        let input = text_value("abXc");
        let tail = e.runtime_call("cddr", vec![input.clone()]).unwrap();
        for source in [r"(fn (c) (bel/id c \X))", r"(fn (c) (bel/in c \x \X))"] {
            let callback = evaluate(&mut e, source);
            let expr = list([target.clone(), callback.clone(), input.clone()]);
            let hits = e.library.scan_hits;
            let [prefix, rest] = base::fields(&e.evaluate_bel(expr.clone()).unwrap()).unwrap();
            crate::assert_value(&prefix, r#""ab""#);
            assert!(identical(&rest, &tail));
            assert_eq!(e.library.scan_hits, hits + 1);
            let [fresh, _] = base::fields(&e.evaluate_bel(expr).unwrap()).unwrap();
            assert!(!identical(&fresh, &prefix));
            let acc = text_value("p");
            let at_stop = list([target.clone(), callback.clone(), tail.clone(), acc.clone()]);
            let [original, rest] = base::fields(&e.evaluate_bel(at_stop).unwrap()).unwrap();
            assert!(identical(&original, &acc) && identical(&rest, &tail));
            let supplied = list([target.clone(), callback, input.clone(), acc.clone()]);
            crate::assert_value(&e.evaluate_bel(supplied).unwrap(), r#"("pab" "Xc")"#);
            assert_eq!(e.library.scan_hits, hits + 3);
            assert!(e.library.scan.is_none());
            crate::assert_value(&acc, r#""p""#);
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn predicate_scan_preserves_a_cold_private_expansion_after_a_peer_edit() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(private) = e.globals["split"].clone() else { panic!() };
        let predicate = evaluate(&mut e, r"(fn (x) (bel/id x \c))");
        let input = text_value("abc");
        let read = |text| crate::Reader::new(text).read_one().unwrap();
        let accept = e.runtime_form(read("(rbel-closure (x) t)")).unwrap();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        let expr = list([symbol("bel/split"), predicate, input.clone()]);
        crate::assert_value(&e.evaluate_bel(expr).unwrap(), r#"("ab" "c")"#);
        assert_eq!(e.library.scan_hits, 1);
        assert!(e.library.scan.is_none());
        let Value::Pair(root) = &private.body else { panic!() };
        assert!(root.host_expansion.borrow().as_ref().is_none_or(|c| c.revision != e.expansion_revision));
        let selected = e.runtime_call("cddr", vec![private.body.clone()]).unwrap();
        peer.runtime_call("xar", vec![selected, read("(quote changed)")]).unwrap();
        crate::assert_value(&e.runtime_call("split", vec![accept, input]).unwrap(), "changed");
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn predicate_scan_keeps_effects_errors_continuations_and_observation_in_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let source = "(let log nil (list (bel/onerr 'caught
            (bel/split (fn (x) (do (set log (bel/join x log)) (bel/car x))) '((nil) bad untouched))) log))";
        crate::assert_value(&evaluate(&mut e, source), "(caught (bad (nil)))");
        let source = r#"(let log nil (list (bel/catch (bel/split (fn (x)
            (do (set log (bel/join x log)) (if (bel/id x \b) (throw 'stop)))) "abc")) log))"#;
        crate::assert_value(&evaluate(&mut e, source), r#"(stop "ba")"#);
        crate::assert_value(&evaluate(&mut e, r#"(dyn bel/snoc (fn (xs x) (list x x))
            (bel/split (fn (item) (bel/id item \b)) "abc"))"#), r#"("aa" "bc")"#);
        evaluate(&mut e, r"(def watched-stop (item) (bel/id item \b))");
        evaluate(&mut e, "(std/profile/start)");
        crate::assert_value(&evaluate(&mut e, r#"(bel/split watched-stop "abc")"#), r#"("a" "bc")"#);
        let report = crate::document_repl::bel_text(evaluate(&mut e, "(std/profile/stop)")).unwrap();
        assert!(report.contains("function\twatched-stop\t2\t2\t"), "{report}");
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn predicate_scan_rechecks_edited_activations_and_shared_dependencies() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let split = evaluate(&mut e, "bel/split");
        let callback = evaluate(&mut e, r"(let unused (fn (x y) t) (fn (item) (bel/id item \b)))");
        let [_, _, lexical, _, _] = base::fields(&callback).unwrap();
        let [cell] = base::fields(&lexical).unwrap();
        let input = text_value("abc");
        let call = [split, list([callback.clone(), input.clone()]), Value::Nil, e.globals["globe"].clone()];
        let expr = list([symbol("bel/split"), callback, input]);
        crate::assert_value(&e.evaluate_bel(expr.clone()).unwrap(), r#"("a" "bc")"#);
        assert_eq!(e.library.scan_hits, 1);
        peer.runtime_call("xar", vec![cell.clone(), symbol("bel/id")]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        crate::assert_value(&e.evaluate_bel(expr.clone()).unwrap(), r#"(nil "abc")"#);
        peer.runtime_call("xar", vec![cell, symbol("unused")]).unwrap();
        let snoc = evaluate(&mut e, "(get 'bel/snoc globe bel/id)");
        let replacement = evaluate(&mut e, "(fn (xs x) (list x x))");
        peer.runtime_call("xdr", vec![snoc, replacement]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        crate::assert_value(&e.evaluate_bel(expr).unwrap(), r#"("aa" "bc")"#);
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn cold_tuple_scan_skips_long_stored_text_before_a_short_match() {
        let e = Evaluator::for_stdin_document().unwrap();
        let key = list([symbol("owner"), text_value("one")]);
        let target = list([key.clone(), symbol("first")]);
        let prefix = |n| list([list([symbol("owner"), text_value(&"x".repeat(n))]), Value::Nil]);
        for n in [65, row_index::STORED_TEXT_LIMIT] {
            let rows = list([prefix(n), target.clone(), list([key.clone(), Value::Nil])]);
            let [hit] = base::fields(&e.tuple_entry(&key, &rows).unwrap()).unwrap();
            assert!(identical(&hit, &target));
        }
        let rows = list([prefix(row_index::STORED_TEXT_LIMIT + 1), target]);
        assert!(e.tuple_entry(&key, &rows).is_none());
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn tuple_entry_rechecks_aliases_and_preserves_first_row() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let key = list([symbol("owner"), text_value("one")]);
        let text = text_value("one");
        let first = list([list([symbol("owner"), text.clone()]), symbol("first")]);
        let second = list([key.clone(), symbol("second")]);
        let rows = list([first.clone(), second.clone()]);
        let [hit] = base::fields(&e.tuple_entry(&key, &rows).unwrap()).unwrap();
        assert!(identical(&hit, &first));
        e.runtime_call("xar", vec![text, Value::Character('O')]).unwrap();
        let [hit] = base::fields(&e.tuple_entry(&key, &rows).unwrap()).unwrap();
        assert!(identical(&hit, &second));
        crate::assert_value(&e.tuple_entry(&key, &list([first.clone()])).unwrap(), "(nil)");
        assert!(e.tuple_entry(&key, &Value::pair(second.clone(), symbol("bad"))).is_none());
        let cycle = list([second.clone()]);
        e.runtime_call("xdr", vec![cycle.clone(), cycle.clone()]).unwrap();
        assert!(e.tuple_entry(&key, &cycle).is_none());
        e.runtime_call("xdr", vec![cycle, Value::Nil]).unwrap();
        let long = list(vec![first.clone(); 704]);
        crate::assert_value(&e.tuple_entry(&key, &long).unwrap(), "(nil)");
        for rows in [Value::pair(second.clone(), long),
                     Value::list(std::iter::repeat_n(first.clone(), 704), list([second.clone()]))] {
            let [found] = base::fields(&e.tuple_entry(&key, &rows).unwrap()).unwrap();
            assert!(identical(&found, &second));
        }
        assert!(e.tuple_entry(&list([symbol("lit"),symbol("num")]), &rows).is_none());
        assert!(e.tuple_entry(&list([symbol("a"),text_value(&"x".repeat(65))]), &rows).is_none());
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn tuple_lookup_rechecks_live_keys_and_declines_supplied_predicates() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let get = evaluate(&mut e, "get");
        let key = list([symbol("owner"), text_value("one")]);
        let stored = list([symbol("owner"), text_value("one")]);
        let row = list([stored.clone(), text_value(&"x".repeat(600))]);
        let rows = list([row.clone()]);
        let mut call = [get, list([key.clone(), rows.clone()]), Value::Nil, e.globals["globe"].clone()];
        assert!(base::contains_compact_candidate(&call[1]));
        if planner::enabled() {
            let [found] = base::fields(&e.fast_library(&call).unwrap()).expect("tuple declined");
            assert!(identical(&found, &row));
            e.runtime_call("xar", vec![stored, symbol("edited")]).unwrap();
            crate::assert_value(&e.fast_library(&call).unwrap(), "(nil)");
        }
        call[1] = list([key, rows, evaluate(&mut e, "bel/id")]);
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn opaque_binary_lookup_preserves_original_rows_and_live_keys() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let get = evaluate(&mut e, "get");
        if planner::enabled() {
            let first = list([symbol("field"), text_value(&"x".repeat(600))]);
            let second = list([symbol("field"), Value::Nil]);
            let args = list([symbol("field"), list([first.clone(), second.clone()])]);
            let lookup = |e: &mut Evaluator| {
                let globe = e.globals["globe"].clone();
                let answer = e.plan_symbol_entry(&args, &Value::Nil, &globe).unwrap();
                let [row] = base::fields(&answer).unwrap();
                row
            };
            assert!(identical(&lookup(&mut e), &first));
            e.runtime_call("xar", vec![first, symbol("changed")]).unwrap();
            assert!(identical(&lookup(&mut e), &second));
        }
        let key = text_value("name");
        let payload = text_value(&"x".repeat(600));
        let first = list([key.clone(), payload]);
        let next = list([text_value("name"), symbol("next")]);
        let rows = list([list([symbol("name")]), first.clone(), next.clone()]);
        let mut call = [get, list([text_value("name"), rows.clone()]), Value::Nil, e.globals["globe"].clone()];
        assert!(base::contains_compact_candidate(&call[1]));
        let [found] = base::fields(&e.fast_library(&call).unwrap()).expect("large payload declined");
        assert!(identical(&found, &first));
        e.runtime_call("xar", vec![key, Value::Character('N')]).unwrap();
        let [found] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
        assert!(identical(&found, &next));
        call[1] = list([text_value("missing"), rows]);
        crate::assert_value(&e.fast_library(&call).unwrap(), "(nil)");

        let number = evaluate(&mut e, r#"(rbel/decimal/from-text "0.5")"#);
        let row = Value::pair(symbol("price"), number.clone());
        call[1] = list([symbol("price"), list([row.clone()])]);
        assert!(base::contains_compact_candidate(&call[1]));
        let [found] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
        assert!(identical(&found, &row));
        assert!(identical(&e.runtime_call("cdr", vec![found]).unwrap(), &number));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn opaque_binary_lookup_bounds_repeated_keys_and_rejects_cyclic_rows() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let compact = evaluate(&mut e, r#"(rbel/decimal/from-text "0.5")"#);
        let mut call = [evaluate(&mut e, "get"), Value::Nil, Value::Nil, e.globals["globe"].clone()];
        for (length, key, decline) in [
            (64, symbol("x"), true),
            (600, symbol("x"), true),
            (64, text_value("y"), false),
            (65, text_value("y"), true),
            (600, text_value("y"), true),
        ] {
            let row = list([text_value(&"x".repeat(length)), compact.clone()]);
            call[1] = list([key, list(std::iter::repeat_n(row, 128))]);
            assert!(base::contains_compact_candidate(&call[1]));
            let result = e.fast_library(&call).unwrap();
            if decline {
                assert!(matches!(result, Value::Nil), "{length}");
            } else {
                crate::assert_value(&result, "(nil)");
            }
        }

        // The outer spine has a separate budget, even for a first hit.
        // Exhaustion hands off to the public call, which returns the same row.
        let row = list([symbol("x"), compact.clone()]);
        let rows = list(std::iter::repeat_n(row.clone(), 128));
        call[1] = list([symbol("x"), rows.clone()]);
        let [found] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
        assert!(identical(&found, &row));
        let over = Value::pair(row.clone(), rows);
        call[1] = list([symbol("x"), over.clone()]);
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        let expr = list([symbol("get"), list([symbol("quote"), symbol("x")]),
            list([symbol("quote"), over])]);
        assert!(identical(&e.evaluate_bel(expr).unwrap(), &row));

        // A plain key and matching first row would otherwise succeed.
        let rows = list([list([symbol("x"), compact])]);
        call[1] = list([symbol("x"), rows.clone()]);
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Pair(_)));
        e.runtime_call("xdr", vec![rows.clone(), rows.clone()]).unwrap();
        assert!(base::contains_compact_candidate(&call[1]));
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        e.runtime_call("xdr", vec![rows, Value::Nil]).unwrap();
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn opaque_binary_lookup_declines_ambiguous_inputs_without_effects() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let get = evaluate(&mut e, "get");
        let compact = evaluate(&mut e, r#"(rbel/decimal/from-text "0.5")"#);
        let rows = list([list([symbol("a"), compact.clone()])]);
        let mut call = [get, list([symbol("a"), rows.clone()]), Value::Nil, e.globals["globe"].clone()];
        let location = list([e.globals["smark"].clone(), symbol("loc")]);
        call[2] = list([list([location])]);
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        call[2] = Value::Nil;
        let cycle = list([Value::Character('x')]);
        e.runtime_call("xdr", vec![cycle.clone(), cycle.clone()]).unwrap();
        for args in [
            list([compact.clone(), rows.clone()]),
            list([symbol("a"), list([list([compact.clone()])])]),
            list([cycle.clone(), rows.clone()]),
            list([symbol("a"), list([list([cycle.clone(), compact.clone()])])]),
            list([compact.clone(), cycle.clone()]),
            list([symbol("a"), Value::pair(symbol("bad"), rows.clone())]),
            list([symbol("a"), Value::pair(list([symbol("a"), compact]), symbol("bad"))]),
            list([symbol("a"), rows.clone(), evaluate(&mut e, "bel/id")]),
            list([Value::Character('Ω'), evaluate(&mut e, "bel/chars")]),
        ] {
            call[1] = args;
            assert!(base::contains_compact_candidate(&call[1]));
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        }
        e.runtime_call("xdr", vec![cycle, Value::Nil]).unwrap();
        let source = r#"(let rows (list (list 'a (rbel/decimal/from-text "0.5")))
                          (let events (list nil)
                            (list (bel/id (bel/car rows) (get 'b rows (fn (k v) (bel/xdr events (list k v)))))
                                  (bel/cdr events)
                                  (bel/onerr 'caught (get 'a (bel/cons 'bad rows)))
                                  (dyn = (fn args nil) (get 'a rows)))))"#;
        crate::assert_value(&evaluate(&mut e, source), "(t (a b) caught nil)");
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn opaque_binary_lookup_requires_live_public_and_private_definitions() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for helper in ["=", "bel/find", "bel/some", "rbel/plain-key", "rbel/short-key-rows"] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut other = Evaluator::for_stdin_document().unwrap();
            let row = list([symbol("a"), text_value(&"x".repeat(600))]);
            let call = [evaluate(&mut e, "get"), list([symbol("a"), list([row])]), Value::Nil, e.globals["globe"].clone()];
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Pair(_)));
            let cell = if helper.starts_with("rbel/") {
                let Value::Closure(private) = &e.globals[helper] else { unreachable!() };
                private.body.clone()
            } else {
                evaluate(&mut e, &format!("(get '{helper} globe bel/id)"))
            };
            other.runtime_call("xdr", vec![cell, Value::Nil]).unwrap();
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "{helper}");
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn compact_real_bridge_declines_after_dependency_rebinding() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let predicate = evaluate(&mut evaluator, "bel/real");
        let value = evaluate(&mut evaluator, r#"(rbel/decimal/from-text "0.5")"#);
        let globe = evaluator.globals["globe"].clone();
        let args = list([value]);
        let call = [predicate, args, Value::Nil, globe];
        let result = evaluator.fast_library(&call).unwrap();
        crate::assert_value(&result, "(t)");

        let cycle = Value::pair(list([symbol("frame")]), Value::Nil);
        let Value::Pair(cycle_pair) = &cycle else { unreachable!() };
        cycle_pair.borrow_mut().1 = cycle.clone();
        let cyclic_call = [call[0].clone(), call[1].clone(), cycle.clone(), call[3].clone()];
        assert!(matches!(evaluator.fast_library(&cyclic_call).unwrap(), Value::Nil));
        cycle_pair.borrow_mut().1 = Value::Nil;

        evaluate(&mut evaluator, "(set bel/numi (fn (value) bel/srone))");
        assert!(matches!(evaluator.fast_library(&call).unwrap(), Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn whole_order_observes_public_registry_rebinding() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let key = symbol("bel/comfns");
        let binding = association(&key, globe.clone()).unwrap();
        let table = value_for(&key, globe.clone()).unwrap();
        assert!(e.library.all.expected.get("comfns").is_none());
        assert!(identical(&table, &e.library.all.public_bindings()["bel/comfns"]));
        assert!(e.check_whole_order(&globe).is_some());
        peer.runtime_call("xdr", vec![binding.clone(), Value::Nil]).unwrap();
        assert!(e.check_whole_order(&globe).is_none());
        peer.runtime_call("xdr", vec![binding.clone(), table]).unwrap();
        assert!(e.check_whole_order(&globe).is_some());

        // Without a proof for the qualified name, consult the live cell.
        e.library.all.public.as_mut().unwrap().remove("bel/comfns");
        e.library.all.checked = None;
        assert!(e.check_whole_order(&globe).is_some());
        peer.runtime_call("xdr", vec![binding, Value::Nil]).unwrap();
        assert!(e.library.matches(&globe));
        assert!(e.check_whole_order(&globe).is_none());
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn whole_comparison_checks_every_operand_and_live_dependencies() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "<=");
        let globe = e.globals["globe"].clone();
        let args = [0, 61, 61].map(crate::eval::integer_value);
        crate::assert_value(&e.whole_comparison(&args, &globe).unwrap(), "t");
        let call = [op, list(args.clone()), Value::Nil, globe.clone()];
        crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
        let compact = evaluate(&mut e, r#"(rbel/integer/from-text "1000")"#);
        let wire = crate::eval::integer_value(1000);
        let key = |id| list([symbol("message"), id]);
        let mut lengths = base::UnaryLengths::default();
        let saved = key(compact.clone());
        let received = key(wire.clone());
        assert_eq!(base::scan_equal(&saved, &received, &mut lengths), None);
        assert_eq!(base::version_key_equal(&saved, &received, &mut lengths), Some(true));
        assert_eq!(base::version_key_equal(&received, &saved, &mut lengths), Some(true));
        assert_eq!(base::version_key_equal(&saved, &key(args[1].clone()), &mut lengths), Some(false));
        for (a, b, expected) in [(compact.clone(), wire, "t"),
                                 (compact, args[1].clone(), "nil")] {
            crate::assert_value(&e.whole_comparison_with_limit(&[a, b], &globe, usize::MAX).unwrap(), expected);
        }
        // A cyclic unary numerator must decline even past a non-cyclic prefix.
        let cyclic = crate::eval::integer_value(3);
        let [_, _, real, _] = base::fields(&cyclic).unwrap();
        let [_, digits, _] = base::fields(&real).unwrap();
        let Value::Pair(root) = &digits else { unreachable!() };
        let tail = root.borrow().1.clone();
        let Value::Pair(link) = &tail else { unreachable!() };
        let original = link.borrow().1.clone();
        link.borrow_mut().1 = tail.clone();
        assert!(e.whole_comparison_with_limit(&[args[0].clone(), cyclic], &globe, usize::MAX).is_none());
        link.borrow_mut().1 = original;
        let mut reversed = [61, 0, 61].map(crate::eval::integer_value);
        crate::assert_value(&e.whole_comparison(&reversed, &globe).unwrap(), "nil");
        reversed[2] = symbol("other");
        assert!(e.whole_comparison(&reversed, &globe).is_none());
        let registry = value_for(&symbol("bel/comfns"), globe.clone()).unwrap();
        let Value::Pair(head) = &registry else { unreachable!() };
        let tail = head.borrow().1.clone();
        head.borrow_mut().1 = registry.clone();
        assert!(e.whole_comparison(&args, &globe).is_none());
        head.borrow_mut().1 = tail;
        assert!(e.whole_comparison(&args, &globe).is_some());
        evaluate(&mut e, "(set <= (fn args 'changed))");
        assert!(e.whole_comparison(&args, &globe).is_none());
        crate::assert_value(&evaluate(&mut e, "(<= nil t t)"), "changed");
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn large_count_predicates_recheck_the_live_numerator() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let value = crate::eval::integer_value(4097);
        let args = list([value.clone()]);
        assert!(base::contains_compact_candidate(&args));
        let [_, _, real, _] = base::fields(&value).unwrap();
        let [_, mut digits, _] = base::fields(&real).unwrap();
        for _ in 0..4096 {
            let Value::Pair(cell) = digits else { unreachable!() };
            digits = cell.borrow().1.clone();
        }
        let Value::Pair(last) = digits else { unreachable!() };
        for name in ["bel/int", "rbel/integer/reference-number"] {
            let op = evaluate(&mut e, name);
            let call = [op, args.clone(), Value::Nil, globe.clone()];
            crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
            last.borrow_mut().0 = symbol("bad");
            crate::assert_value(&e.fast_library(&call).unwrap(), "nil");
            last.borrow_mut().0 = symbol("t");
            last.borrow_mut().1 = Value::Pair(last.clone());
            let cyclic = e.fast_library(&call);
            last.borrow_mut().1 = Value::Nil;
            crate::assert_value(&cyclic.unwrap(), "nil");
            crate::assert_value(&e.fast_library(&call).unwrap(), "(t)");
        }
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn large_count_arithmetic_validates_both_inputs_and_preserves_units() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let add = evaluate(&mut e, "+");
        let sub = evaluate(&mut e, "-");
        let globe = e.globals["globe"].clone();
        let call = |op: &Value, left, right| [op.clone(), list([left, right]), Value::Nil, globe.clone()];
        let n = crate::eval::integer_value;
        for (op, left, right, total) in [(&add, 2049, 2049, 4098), (&add, 1, 4097, 4098),
                                        (&sub, 3100, 3100, 0), (&sub, 4097, 4096, 1),
                                        (&sub, 3100, 3101, -1), (&sub, 0, 4097, -4097)] {
            let args = call(op, n(left), n(right));
            assert!(base::contains_compact_candidate(&args[1]));
            let [value] = base::fields(&e.fast_library(&args).unwrap()).expect("expected an integer result");
            assert_eq!(crate::eval::integer(&value), Some(total));
            let [_, _, real, imaginary] = base::fields(&value).unwrap();
            let [sign, numerator, _] = base::fields(&real).unwrap();
            crate::assert_value(&sign, if total < 0 { "-" } else { "+" });
            if total.abs() == 1 {
                assert!(identical(&numerator, &e.globals["i1"]));
            }
            for part in [real, imaginary] {
                let [_, _, denominator] = base::fields(&part).unwrap();
                assert!(identical(&denominator, &e.globals["i1"]));
            }
        }
        let compact = evaluate(&mut e, r#"(rbel/integer/from-text "4097")"#);
        for args in [call(&sub, n(4097), n(-1)), call(&add, n(4097), compact),
                     call(&add, n(4097), symbol("bad")), call(&add, n(4097), n(-1))] {
            assert!(matches!(e.fast_library(&args).unwrap(), Value::Nil));
        }
        let args = call(&add, n(2049), n(2049));
        evaluate(&mut e, "(set + (fn args 'changed))");
        assert!(matches!(e.fast_library(&args).unwrap(), Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn whole_products_bound_growth_and_preserve_shared_units() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let multiply = evaluate(&mut e, "*");
        let globe = e.globals["globe"].clone();
        let n = crate::eval::integer_value;
        let call = |args| [multiply.clone(), list(args), Value::Nil, globe.clone()];
        for (a, b) in [(2048, 2), (2, 2049), (4097, 2), (0, 4097), (64, 64),
                       (64, 65), (65, 64), (128, 64), (1, 1)] {
            let args = [n(a), n(b)];
            let product = base::aot::whole_arithmetic(&e, &args, "*").unwrap();
            assert_eq!(crate::eval::integer(&product), Some(a * b));
            let [answer] = base::fields(&e.fast_library(&call(args)).unwrap()).unwrap();
            assert_eq!(crate::eval::integer(&answer), Some(a * b));
            let [_, _, real, _] = base::fields(&answer).unwrap();
            let [_, mut units, denominator] = base::fields(&real).unwrap();
            assert!(identical(&denominator, &e.globals["i1"]));
            for _ in 1..a * b {
                let Value::Pair(cell) = units else { unreachable!() };
                units = cell.borrow().1.clone();
            }
            if a * b != 0 { assert!(identical(&units, &e.globals["i1"])); }
        }
        // 3 × 2731 is one cell beyond the speculative product budget.
        for args in [[n(3), n(2731)], [n(2731), n(3)], [n(-1), n(2)], [n(0), symbol("bad")]] {
            assert!(base::aot::whole_arithmetic(&e, &args, "*").is_none());
        }
        let args = call([n(2048), n(2)]);
        evaluate(&mut e, "(set bel/i* (fn args 'changed))");
        assert!(matches!(e.fast_library(&args).unwrap(), Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn whole_division_and_remainder_keep_fraction_and_error_fallbacks() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let divide = evaluate(&mut e, "/");
        let modulo = evaluate(&mut e, "mod");
        let globe = e.globals["globe"].clone();
        let n = crate::eval::integer_value;
        for (name, a, b, expected) in [("mod", 998, 7, 4), ("mod", 129, 2, 1),
                                       ("mod", 998, 1, 0), ("/", 998, 2, 499),
                                       ("/", 0, 7, 0), ("/", 129, 129, 1),
                                       ("mod", 4096, 7, 1), ("/", 4096, 2, 2048)] {
            let args = [n(a), n(b)];
            let direct = base::aot::whole_arithmetic(&e, &args, name).unwrap();
            assert_eq!(base::aot::whole_length(&direct, expected), Some(expected));
            let op = if name == "mod" { &modulo } else { &divide };
            let call = [op.clone(), list(args), Value::Nil, globe.clone()];
            let [answer] = base::fields(&e.fast_library(&call).unwrap()).expect("expected whole result");
            assert_eq!(base::aot::whole_length(&answer, expected), Some(expected));
            if expected == 1 {
                let [_, _, real, _] = base::fields(&answer).unwrap();
                let [_, units, _] = base::fields(&real).unwrap();
                assert!(identical(&units, &e.globals["i1"]));
            }
        }
        for (op, a, b) in [(&divide, 4097, 2), (&divide, 4097, 0), (&modulo, 4097, 0)] {
            let call = [op.clone(), list([n(a), n(b)]), Value::Nil, globe.clone()];
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        }
        for op in ["/", "mod"] {
            for args in [[n(5), n(0)], [n(-5), n(2)], [n(5), symbol("bad")]] {
                assert!(base::aot::whole_arithmetic(&e, &args, op).is_none());
            }
        }
        assert!(base::aot::whole_arithmetic(&e, &[n(5), n(2)], "/").is_none());
        let form = crate::document_repl::read_one(&mut e, "(/ 5 2)").unwrap();
        let fraction = crate::document_repl::read_one(&mut e, "5/2").unwrap();
        assert!(crate::eval::structurally_equal(&e.evaluate_bel(form).unwrap(), &fraction));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn inclusive_order_checks_each_large_operand_before_fallback() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let le = evaluate(&mut e, "<=");
        let ge = evaluate(&mut e, ">=");
        let globe = e.globals["globe"].clone();
        let call = |op: &Value, args| [op.clone(), list(args), Value::Nil, globe.clone()];
        let n = crate::eval::integer_value;
        for (a, b, expected) in [(2048, 2049, "(t)"), (2049, 2048, "(nil)"),
                                 (3100, 3100, "(t)"), (4097, 4096, "(nil)")] {
            for args in [call(&le, vec![n(a), n(b)]), call(&ge, vec![n(b), n(a)])] {
                assert!(base::contains_compact_candidate(&args[1]));
                crate::assert_value(&e.fast_library(&args).unwrap(), expected);
            }
        }
        let compact = evaluate(&mut e, r#"(rbel/integer/from-text "3101")"#);
        let range = call(&le, vec![n(0), n(3100), compact.clone()]);
        let descending = call(&ge, vec![compact, n(3100), n(0)]);
        for args in [&range, &descending] {
            crate::assert_value(&e.fast_library(args).unwrap(), "(t)");
        }
        // A false comparison cannot authorize skipping an invalid operand.
        for malformed in [call(&le, vec![n(3100), n(3098), symbol("bad")]),
                          call(&ge, vec![symbol("bad"), n(3098), n(3100)])] {
            assert!(matches!(e.fast_library(&malformed).unwrap(), Value::Nil));
        }
        let registry = value_for(&symbol("bel/comfns"), globe).unwrap();
        let Value::Pair(head) = &registry else { unreachable!() };
        let tail = head.borrow().1.clone();
        head.borrow_mut().1 = registry.clone();
        let changed = e.fast_library(&range).unwrap();
        let changed_ge = e.fast_library(&descending).unwrap();
        head.borrow_mut().1 = tail;
        assert!(matches!(changed, Value::Nil));
        assert!(matches!(changed_ge, Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn numeric_predicates_recheck_non_numeric_tags_and_live_bindings() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let saved = evaluate(&mut e, r#"'(number "1797888000000")"#);
        let call = |op, arg| [op, list([arg]), Value::Nil, globe.clone()];
        for name in ["bel/int", "rbel/integer/reference-number", "bel/real"] {
            let op = evaluate(&mut e, name);
            crate::assert_value(&e.fast_library(&call(op, saved.clone())).unwrap(), "(nil)");
        }
        let int = evaluate(&mut e, "bel/int");
        let input = call(int.clone(), saved.clone());
        e.runtime_call("xar", vec![saved.clone(), symbol("lit")]).unwrap();
        assert!(!planner::non_numeric_tag(&saved));
        assert!(matches!(e.fast_library(&input).unwrap(), Value::Nil));
        e.runtime_call("xar", vec![saved.clone(), symbol("number")]).unwrap();
        crate::assert_value(&e.fast_library(&input).unwrap(), "(nil)");
        let compact = evaluate(&mut e, r#"(rbel/integer/from-text "1797888000000")"#);
        assert!(!planner::non_numeric_tag(&compact));
        assert!(!planner::non_numeric_tag(&list([saved.clone()])));
        let mut shadowed = input.clone();
        let cell = Value::pair(symbol("bel/real"), Value::Nil);
        shadowed[2] = list([list([list([e.globals["smark"].clone(), symbol("bind"), cell])])]);
        assert!(matches!(e.fast_library(&shadowed).unwrap(), Value::Nil));
        evaluate(&mut e, "(set bel/real (fn (x) nil))");
        assert!(matches!(e.fast_library(&input).unwrap(), Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn signed_integer_consumers_check_sign_shape_and_live_registry() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let n = crate::eval::integer_value;
        let call = |op: &Value, args: Vec<Value>| [op.clone(), list(args), Value::Nil, globe.clone()];
        for name in ["bel/int", "rbel/integer/reference-number", "bel/real"] {
            let op = evaluate(&mut e, name);
            crate::assert_value(&e.fast_library(&call(&op, vec![n(-1)])).unwrap(), "(t)");
        }
        for (name, expected) in [("<", [true, false, false]), ("<=", [true, true, false]),
                                 (">", [false, false, true]), (">=", [false, true, true])] {
            let op = evaluate(&mut e, name);
            for (x, answer) in [-2, -1, 0].into_iter().zip(expected) {
                let result = e.fast_library(&call(&op, vec![n(x), n(-1)])).unwrap();
                crate::assert_value(&result, if answer { "(t)" } else { "(nil)" });
            }
        }
        for text in ["(lit num (- nil (t)) (+ nil (t)))", "(lit num (- (t) (t t)) (+ nil (t)))",
                     "(lit num (- (x) (t)) (+ nil (t)))", "(lit num (- (t) (t)) (+ (t) (t)))"] {
            let bad = crate::Reader::new(text).read_one().unwrap();
            assert!(base::aot::negative_integer(&bad).is_none(), "{text}");
        }
        let lt = evaluate(&mut e, "<");
        let registry = value_for(&symbol("bel/comfns"), globe.clone()).unwrap();
        let Value::Pair(head) = &registry else { unreachable!() };
        let tail = head.borrow().1.clone();
        head.borrow_mut().1 = registry.clone();
        let changed = e.fast_library(&call(&lt, vec![n(-1), n(0)])).unwrap();
        head.borrow_mut().1 = tail;
        assert!(matches!(changed, Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn descending_whole_order_checks_equality_and_live_registry() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let gt = evaluate(&mut e, ">");
        let ge = evaluate(&mut e, ">=");
        let globe = e.globals["globe"].clone();
        let n = crate::eval::integer_value;
        let call = |op: &Value, x| [op.clone(), list([n(x), n(2000)]), Value::Nil, globe.clone()];
        for x in [1999, 2000, 2001, 4097] {
            crate::assert_value(&e.fast_library(&call(&gt, x)).unwrap(), if x > 2000 { "(t)" } else { "(nil)" });
            crate::assert_value(&e.fast_library(&call(&ge, x)).unwrap(), if x >= 2000 { "(t)" } else { "(nil)" });
        }
        let registry = value_for(&symbol("bel/comfns"), globe.clone()).unwrap();
        let Value::Pair(head) = &registry else { unreachable!() };
        let tail = head.borrow().1.clone();
        head.borrow_mut().1 = registry.clone();
        let changed = e.fast_library(&call(&gt, 4097)).unwrap();
        head.borrow_mut().1 = tail;
        assert!(matches!(changed, Value::Nil));
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn strict_integer_order_handles_large_checkpoints_without_fallback() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = evaluate(&mut e, "<");
        let globe = e.globals["globe"].clone();
        let call = |left, right| [op.clone(), list([left, right]), Value::Nil, globe.clone()];
        for cursor in [2048, 3100, 32768] {
            for delta in [-1, 0, 1] {
                let args = call(crate::eval::integer_value(cursor + delta), crate::eval::integer_value(cursor));
                crate::assert_value(&e.fast_library(&args).unwrap(), if delta < 0 { "(t)" } else { "(nil)" });
            }
        }
        let compact = evaluate(&mut e, r#"(rbel/integer/from-text "1000000000")"#);
        let args = call(crate::eval::integer_value(3100), compact);
        crate::assert_value(&e.fast_library(&args).unwrap(), "(t)");
        let registry = value_for(&symbol("bel/comfns"), globe.clone()).unwrap();
        let Value::Pair(head) = &registry else { unreachable!() };
        let tail = head.borrow().1.clone();
        head.borrow_mut().1 = registry.clone();
        assert!(matches!(e.fast_library(&args).unwrap(), Value::Nil));
        head.borrow_mut().1 = tail;
    }

    #[test]
    #[cfg(rbel_startup_images)]
    fn compact_decimal_order_declines_after_registry_cell_mutation() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let predicate = evaluate(&mut evaluator, "<");
        let left = evaluate(&mut evaluator, r#"(rbel/decimal/from-text "0.25")"#);
        let right = evaluate(&mut evaluator, r#"(rbel/decimal/from-text "0.5")"#);
        let globe = evaluator.globals["globe"].clone();
        let call = [predicate, list([left, right]), Value::Nil, globe.clone()];
        crate::assert_value(&evaluator.fast_library(&call).unwrap(), "(t)");

        let registry = value_for(&symbol("bel/comfns"), globe).unwrap();
        let Value::Pair(first) = registry else { panic!("expected comparison table") };
        let Value::Pair(entry) = first.borrow().0.clone() else { panic!("expected comparison entry") };
        let original = entry.borrow().1.clone();
        entry.borrow_mut().1 = symbol("changed");
        assert!(matches!(evaluator.fast_library(&call).unwrap(), Value::Nil));
        entry.borrow_mut().1 = original;
        crate::assert_value(&evaluator.fast_library(&call).unwrap(), "(t)");

        // A snapshot with another handler before `real` is not canonical.
        let original_predicate = entry.borrow().0.clone();
        entry.borrow_mut().0 = symbol("changed");
        assert!(Library::prepare(&evaluator.globals).comparison_registry.is_none());
        entry.borrow_mut().0 = original_predicate;

        // Reattachment must not re-certify a table mutated by a program.
        Primitive::Xdr.call(&mut evaluator, &[Value::Pair(entry), symbol("changed")]).unwrap();
        evaluator.activate_bundled_compiler(true);
        assert!(matches!(evaluator.fast_library(&call).unwrap(), Value::Nil));
    }

    #[test]
    fn character_reader_preflight_declines_before_input_or_buffer_changes() {
        let path = std::env::temp_dir().join(format!("rbel-reader-preflight-{}", std::process::id()));
        std::fs::write(&path, b"A").unwrap();
        for missing_guard in [true, false] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let globe = e.globals["globe"].clone();
            let rdc = value_for(&symbol("bel/rdc"), globe.clone()).unwrap();
            let chars = value_for(&symbol("bel/chars"), globe.clone()).unwrap();
            let bbuf = value_for(&symbol("bel/bbuf"), globe.clone()).unwrap();
            let stream = e.streams.open(path.to_str().unwrap(), &symbol("in")).unwrap();
            let denied = e.runtime_call("rbel/fast-library", vec![symbol("character-stream-entry"), text_value("01000001"), chars.clone()]).unwrap();
            assert!(matches!(denied, Value::Nil), "no reader context must deny entry");
            if missing_guard {
                e.character_guard = None;
            } else {
                let Value::Pair(root) = chars else { panic!("chars must be a list") };
                let Value::Pair(row) = root.borrow().0.clone() else { panic!("character row") };
                // Bypass normal mutation notification deliberately so the
                // character preflight itself must catch the changed table.
                row.borrow_mut().1 = text_value("11111111");
            }
            let result = e.fast_library(&[rdc, list([stream.clone()]), Value::Nil, globe.clone()]).unwrap();
            assert!(matches!(result, Value::Nil), "reader must decline before input");
            assert!(e.character_stream_context.is_none());
            assert!(identical(&bbuf, &value_for(&symbol("bel/bbuf"), globe).unwrap()));
            let bits: String = (0..8).map(|_| match e.streams.read_bit(&stream).unwrap() {
                Value::Character(bit) => bit, _ => panic!("expected bit")
            }).collect();
            assert_eq!(bits, "01000001", "reader advanced the stream before declining");
            e.streams.close(&stream).unwrap();
        }
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn character_reader_restores_outer_context_when_private_call_errors() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let public = value_for(&symbol("bel/rdc"), globe.clone()).unwrap();
        let Value::Pair(pair) = &public else { panic!("expected public reader") };
        let failing = e.runtime_form(crate::Reader::new(
            "(rbel-closure (name args stack globe) (err 'deliberate-reader-error))",
        ).read_one().unwrap()).unwrap();
        e.library.targets.insert(Rc::as_ptr(pair), (Rc::from("rdc"), failing));
        let outer = (symbol("outer-stack"), symbol("outer-globe"));
        e.character_stream_context = Some(outer.clone());
        assert!(e.fast_library(&[public, list([Value::Stream(0)]), Value::Nil, globe]).is_err());
        let restored = e.character_stream_context.take().expect("outer context was lost");
        assert!(identical(&restored.0, &outer.0) && identical(&restored.1, &outer.1));
    }

    #[test]
    fn canonical_macros_preserve_shadowing_effect_order_and_edge_cases() {
        for reference in [false, true] {
            let mut evaluator = Evaluator::for_stdin_document().unwrap();
            if reference {
                evaluator.runtime_form(crate::Reader::new(
                    "(set rbel/canonical-let nil rbel/canonical-with nil rbel/canonical-withs nil rbel/canonical-and nil rbel/canonical-or nil rbel/canonical-do nil)",
                ).read_one().unwrap()).unwrap();
            }
            for (source, expected) in [
                ("(let x 'outer (bel/with (x 'inner y x) (list x y)))", "(inner outer)"),
                ("(let (x . y) '(a b c) (list x y))", "(a (b c))"),
                ("(bel/with (x) x)", "nil"),
                ("(bel/with nil 'first 'last)", "last"),
                ("(and)", "t"), ("(or)", "nil"), ("(do)", "nil"),
                ("(and 'first nil (bel/err 'eager))", "nil"),
                ("(or nil 'first (bel/err 'eager))", "first"),
                ("(let or (list 'lit 'mac (fn args ''lexical)) (or nil 'ignored))", "lexical"),
                ("(dyn macro-value 'dynamic (let macro-value 'lexical (and t (or nil macro-value))))", "dynamic"),
                ("(let seen nil (list (do (set seen (bel/cons 'first seen)) (set seen (bel/cons 'second seen)) 'last) seen))", "(last (second first))"),
                ("(let seen nil (list (dyn bel/uvar (fn () (let recorded (set seen (bel/cons 'expanded seen)) (list bel/vmark))) (or nil 'last)) seen))", "(last (expanded expanded))"),
            ] {
                let actual = evaluate(&mut evaluator, source);
                crate::assert_value(&actual, expected);
            }
        }
    }

    #[test]
    fn canonical_macro_guard_declines_rebound_helpers_and_mutated_transformers() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for name in ["bel/with", "bel/withs", "bel/hug", "bel/uvar", "bel/vmark", "bel/reduce", "bel/rev", "list", "fn", "bel/forms"] {
            let mut evaluator = Evaluator::for_stdin_document().unwrap();
            let globe = evaluator.globals["globe"].clone();
            let guard = vec![symbol("canonical-expansion"), Value::Nil, globe.clone()];
            crate::assert_value(&evaluator.fast_library(&guard).unwrap(), "t");
            // Replace the public dictionary value after the lookup, so the
            // assignment itself does not depend on the changed helper.
            evaluate(&mut evaluator, &format!("(bel/xdr (get '{name} globe identical?) nil)"));
            crate::assert_value(&evaluator.fast_library(&guard).unwrap(), "nil");
        }
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let globe = evaluator.globals["globe"].clone();
        evaluate(&mut evaluator, "(bel/xdr or nil)");
        crate::assert_value(&evaluator.fast_library(&[symbol("canonical-expansion"), Value::Nil, globe]).unwrap(), "nil");
    }

    #[test]
    fn canonical_macros_keep_payload_identity_and_observe_replacements() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let payload = list([symbol("shared")]);
        let quoted = list([symbol("quote"), payload.clone()]);
        for form in [
            list([symbol("or"), Value::Nil, quoted.clone()]),
            list([symbol("and"), symbol("t"), quoted.clone()]),
            list([symbol("do"), Value::Nil, quoted.clone()]),
            list([symbol("let"), symbol("x"), quoted.clone(), symbol("x")]),
            list([symbol("with"), list([symbol("x"), quoted]), symbol("x")]),
        ] {
            assert!(identical(&evaluator.evaluate_bel(form).unwrap(), &payload));
        }
        for name in ["let", "with", "and", "or", "do"] {
            let mut evaluator = Evaluator::for_stdin_document().unwrap();
            let source = format!("(mac {name} args ''replacement)");
            evaluate(&mut evaluator, &source);
            // and also has an installed named form; an alias exercises
            // ordinary macro dispatch for every replacement uniformly.
            evaluate(&mut evaluator, &format!("(set replacement-alias {name})"));
            crate::assert_value(&evaluate(&mut evaluator, "(replacement-alias ignored)"), "replacement");
        }
    }

    #[test]
    fn canonical_macro_sequence_builder_handles_long_inputs_with_tail_calls() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let count = 6000;
        let operands = list(std::iter::repeat_n(symbol("operand"), count));
        for conjunction in [false, true] {
            let mut expansion = evaluator.runtime_call("rbel/expand-sequence", vec![
                operands.clone(), if conjunction { symbol("t") } else { Value::Nil },
            ]).unwrap();
            for _ in 1..count {
                let fields = proper_list(expansion).unwrap();
                expansion = if conjunction {
                    crate::assert_value(&fields[0], "if");
                    crate::assert_value(&fields[1], "operand");
                    fields[2].clone()
                } else {
                    crate::assert_value(&fields[1], "operand");
                    let function = proper_list(fields[0].clone()).unwrap();
                    crate::assert_value(&function[0], "bel/fn");
                    function[2].clone()
                };
            }
            crate::assert_value(&expansion, "operand");
        }
    }


    #[test]
    fn canonical_macro_splices_copy_spines_and_share_original_operands() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let field = |value: Value, index: usize| proper_list(value).unwrap()[index].clone();
        for (name, source, body_index) in [
            ("let", "(x 'value 'first 'last)", 2),
            ("with", "((x 'value) 'first 'last)", 1),
            ("or", "(nil 'first 'last)", 1),
        ] {
            let arguments = crate::Reader::new(source).read_one().unwrap();
            let mac = evaluator.globals.get(format!("rbel/canonical-{name}").as_str()).unwrap().clone();
            let quote = |value| list([symbol("quote"), value]);
            let reference = evaluator.evaluate_bel(list([
                symbol("apply"), list([symbol("bel/caddr"), quote(mac.clone())]), quote(arguments.clone()),
            ])).unwrap();
            let first = field(evaluator.runtime_call("rbel/expand-canonical-macro",
                vec![mac.clone(), arguments.clone()]).unwrap(), 0);
            let second = field(evaluator.runtime_call("rbel/expand-canonical-macro",
                vec![mac, arguments.clone()]).unwrap(), 0);
            let spliced = |expansion: Value| {
                let node = if name == "or" {
                    field(field(expansion, 3), 3)
                } else { field(expansion, 0) };
                let skip = if name == "or" { 1 } else { 2 };
                let mut tail = node;
                for _ in 0..skip { let Value::Pair(pair) = tail else { panic!("expected spine") }; tail = pair.borrow().1.clone(); }
                tail
            };
            let mut original = arguments.clone();
            for _ in 0..body_index { let Value::Pair(pair) = original else { panic!("expected operands") }; original = pair.borrow().1.clone(); }
            let expected = spliced(reference);
            let actual = spliced(first);
            let repeated = spliced(second);
            assert!(!identical(&expected, &original), "reference {name} shares its splice spine");
            assert!(!identical(&actual, &original), "fast {name} shares its splice spine");
            assert!(!identical(&actual, &repeated), "fast {name} reuses generated syntax");
            let original_items = proper_list(original).unwrap();
            for expansion in [expected, actual, repeated] {
                for (item, original) in proper_list(expansion).unwrap().iter().zip(&original_items) {
                    assert!(identical(item, original), "{name} copied an operand");
                }
            }
        }
        // A lexical fn macro can return its body operand spine unchanged.
        // Mutating that result must not mutate the invocation's body cells.
        let observer = evaluate(&mut evaluator,
            "(list 'lit 'mac (fn args (list 'quote (list 'lit 'clo nil 'unused (list 'quote (bel/cdr args))))))");
        for source in ["(let x 'value 'first 'last)", "(bel/with (x 'value) 'first 'last)"] {
            let invocation = crate::Reader::new(source).read_one().unwrap();
            let mut original = invocation.clone();
            let skip = if source.starts_with("(let") { 3 } else { 2 };
            for _ in 0..skip { let Value::Pair(pair) = original else { panic!("expected invocation") }; original = pair.borrow().1.clone(); }
            let quote = |value| list([symbol("quote"), value]);
            let result = evaluator.evaluate_bel(list([
                symbol("let"), symbol("bel/fn"), quote(observer.clone()), invocation,
            ])).unwrap();
            assert!(!identical(&result, &original));
            let original_items = proper_list(original.clone()).unwrap();
            let result_items = proper_list(result.clone()).unwrap();
            assert!(result_items.iter().zip(original_items).all(|(a, b)| identical(a, &b)));
            let Value::Pair(result) = result else { panic!("expected captured body") };
            result.borrow_mut().0 = symbol("changed-generated-cell");
            crate::assert_value(&proper_list(original).unwrap()[0], "(quote first)");
        }

    }

}

#[cfg(all(test, rbel_startup_images))]
mod prs_image_bridge_tests {
    use super::*;

    fn dispatch(e: &mut Evaluator, value: Value) -> Value {
        let globe = e.globals["globe"].clone();
        let public = symbol_bindings(globe.clone()).unwrap()["bel/prs"].clone();
        e.fast_library(&[public, list([value]), Value::Nil, globe]).unwrap()
    }

    #[test]
    fn prs_formats_long_unary_counts_with_the_live_printer() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() || !planner::enabled()
            || !base::aot::has_canonical_prs_sources() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let value = integer_value(5104);
        assert!(base::contains_compact_candidate(&list([value.clone()])));
        let [text] = base::fields(&dispatch(&mut e, value.clone())).expect("long count");
        crate::assert_value(&text, r#""5104""#);
        let sealed = e.trusted_bundled_dependencies.take();
        assert!(matches!(dispatch(&mut e, value.clone()), Value::Nil));
        e.trusted_bundled_dependencies = sealed;
        e.evaluate_bel(crate::Reader::new("(set bel/prsymbol (fn (x s) nil))").read_one().unwrap()).unwrap();
        assert!(matches!(dispatch(&mut e, value), Value::Nil));
    }

    #[test]
    fn restored_images_keep_the_original_prs_bridge() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() || !base::aot::has_canonical_prs_sources() { return; }
        let mut bundled = Evaluator::for_stdin_document().unwrap();
        let plain = list([symbol("ordinary")]);
        let nested = list([text_value("abc")]);
        assert!(!matches!(dispatch(&mut bundled, nested.clone()), Value::Nil));
        let image = bundled.encode_startup(&Value::Nil).unwrap();
        let mut restored = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
        restored.seal_trusted_bundled_dependencies();
        assert!(!matches!(dispatch(&mut restored, plain), Value::Nil));
        assert!(matches!(dispatch(&mut restored, nested), Value::Nil));
    }
}

#[cfg(all(test, any(rbel_startup_images, rbel_compile_builder)))]
mod len_bridge_trial_tests {
    use super::*;

    fn enabled() -> bool { std::env::var_os("RBEL_AOT_DISABLE").is_none() }
    fn source(e: &Evaluator) -> Value {
        symbol_bindings(e.globals["globe"].clone()).unwrap()["bel/len"].clone()
    }
    fn evaluate(e: &mut Evaluator, text: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap()
    }

    #[test]
    fn len_bridge_is_the_original_parsed_body_not_a_native_algorithm() {
        if !enabled() { return }
        let e = Evaluator::for_stdin_document().unwrap();
        let public = source(&e);
        let Value::Pair(pair) = &public else { panic!("public descriptor") };
        let (name, target) = e.library.targets.get(&Rc::as_ptr(pair)).unwrap();
        assert_eq!(name.as_ref(), "len");
        let Value::Closure(host) = target else { panic!("replayed closure") };
        let parts = proper_list(public).unwrap();
        assert!(base::aot::same_syntax(&parts[3], &host.parameters));
        assert!(base::aot::same_syntax(&parts[4], &crate::document::library_body(&host.body, &e.library.reference_names)));
        // No generated native plan: execute the replayed PG body in the VM.
        assert!(host.aot.get().is_none());
    }

    #[test]
    fn len_bridge_matches_reference_and_preserves_input_spines() {
        if !enabled() { return }
        for length in [0, 8, 32] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let items = Value::list((0..length).map(|_| symbol("item")), Value::Nil);
            let original_tail = match &items { Value::Pair(p) => Some(p.borrow().1.clone()), _ => None };
            let public = source(&e);
            let Value::Pair(pair) = &public else { unreachable!() };
            let key = Rc::as_ptr(pair);
            let globe = e.globals["globe"].clone();
            let result = proper_list(e.fast_library(&[public, list([items.clone()]), Value::Nil, globe]).unwrap()).unwrap();
            assert_eq!(result.len(), 1);
            e.library.targets.remove(&key);
            let reference = e.evaluate_bel(list([symbol("bel/len"), list([symbol("quote"), items.clone()])])).unwrap();
            assert!(e.values_equal(result[0].clone(), reference).unwrap());
            if let Some(tail) = original_tail {
                let Value::Pair(p) = &items else { unreachable!() };
                assert!(identical(&tail, &p.borrow().1));
            }
        }
    }

    #[test]
    fn len_bridge_declines_rebound_transitive_helpers() {
        if !enabled() { return }
        for helper in ["bel/len", "bel/no", "bel/cdr", "compose", "bel/reduce", "bel/inc", "+", "apply", "or", "list", "bel/idfn"] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let public = source(&e);
            let globe = e.globals["globe"].clone();
            let call = [public, list([list([symbol("a")])]), Value::Nil, globe];
            assert!(!matches!(e.fast_library(&call).unwrap(), Value::Nil));
            evaluate(&mut e, &format!("(bel/xdr (get '{helper} globe bel/id) nil)"));
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "helper {helper}");
        }
    }

    #[test]
    fn len_bridge_declines_mutated_source_and_improper_inputs() {
        if !enabled() { return }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let public = source(&e);
        let globe = e.globals["globe"].clone();
        assert!(matches!(e.fast_library(&[public.clone(), list([symbol("tail")]), Value::Nil, globe.clone()]).unwrap(), Value::Nil));
        evaluate(&mut e, "(bel/xdr bel/len nil)");
        assert!(matches!(e.fast_library(&[public, list([Value::Nil]), Value::Nil, globe]).unwrap(), Value::Nil));
    }

    #[test]
    fn len_empty_and_alias_reuse_the_actual_public_zero_in_one_evaluator() {
        if !enabled() { return }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let public = source(&e);
        let fields = proper_list(public.clone()).unwrap();
        let body = proper_list(fields[4].clone()).unwrap();
        let zero = body[2].clone();
        evaluate(&mut e, "(set len-trial-alias bel/len)");
        let actual = evaluate(&mut e, "(bel/len nil)");
        let alias = evaluate(&mut e, "(len-trial-alias nil)");
        assert!(identical(&actual, &zero), "replayed zero must be the public body's literal");
        assert!(identical(&alias, &zero), "alias must return the same public zero");
        let Value::Pair(pair) = &public else { unreachable!() };
        e.library.targets.remove(&Rc::as_ptr(pair));
        let reference = evaluate(&mut e, "(bel/len nil)");
        assert!(identical(&actual, &reference));
        assert!(identical(&reference, &zero));
    }

    #[test]
    fn len_nonzero_result_freshness_matches_reference_in_one_evaluator() {
        if !enabled() { return }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let public = source(&e);
        let first = evaluate(&mut e, "(bel/len '(a b c))");
        let second = evaluate(&mut e, "(bel/len '(a b c))");
        let candidate_shared = identical(&first, &second);
        let Value::Pair(pair) = &public else { unreachable!() };
        e.library.targets.remove(&Rc::as_ptr(pair));
        let reference_first = evaluate(&mut e, "(bel/len '(a b c))");
        let reference_second = evaluate(&mut e, "(bel/len '(a b c))");
        assert_eq!(candidate_shared, identical(&reference_first, &reference_second));
        assert!(e.values_equal(first, reference_first).unwrap());
    }

    #[test]
    fn len_queued_thread_mutation_precedes_parameter_binding() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let form = crate::Reader::new(concat!(
            "(let args (list '(before)) ",
            " (let worker (fu (s r m) ",
            "   (let changed (xar args '(after after)) (mev s r m))) ",
            "  (let other (list (list (list worker) nil)) ",
            "   (= (applylit (cdr (get 'bel/len globe id)) args nil nil nil (list other globe)) ",
            "      (len '(after after))))))",
        )).read_one().unwrap();
        let result = e.runtime_form(form).unwrap();
        crate::assert_value(&result, "t");
    }


    #[test]
    fn len_improper_error_payload_matches_reference_with_nonlocal_handler() {
        if !enabled() { return }
        for argument in ["'(a . tail)", "'tail"] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let public = source(&e);
            let text = format!("(ccc (fn (escape) (dyn lock t (dyn err (fn (message) (escape (list 'caught message))) (bel/len {argument})))))");
            let candidate = evaluate(&mut e, &text);
            let Value::Pair(pair) = &public else { unreachable!() };
            e.library.targets.remove(&Rc::as_ptr(pair));
            let reference = evaluate(&mut e, &text);
            let fields = proper_list(candidate.clone()).unwrap();
            crate::assert_value(&fields[0], "caught");
            assert!(e.values_equal(candidate, reference).unwrap());
        }
    }

    #[test]
    fn len_cyclic_spine_can_be_broken_by_queued_worker_before_binding() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let form = crate::Reader::new(concat!(
            "(let xs (list 'item) ",
            " (let made-cycle (xdr xs xs) ",
            "  (let args (list xs) ",
            "   (let worker (fu (s r m) ",
            "     (let changed (xdr xs nil) (mev s r m))) ",
            "    (let other (list (list (list worker) nil)) ",
            "     (= (applylit (cdr (get 'bel/len globe id)) args nil nil nil (list other globe)) ",
            "        (len '(item))))))))",
        )).read_one().unwrap();
        let result = e.runtime_form(form).unwrap();
        crate::assert_value(&result, "t");
    }

}

#[cfg(test)]
mod withs_expansion_tests {
    use super::*;

    fn tail(value: &Value) -> Value {
        let Value::Pair(pair) = value else { panic!("expected pair") };
        pair.borrow().1.clone()
    }

    fn parse(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn evaluate(e: &mut Evaluator, text: &str) -> Value {
        e.evaluate_bel(parse(text)).unwrap()
    }
    fn reference(e: &mut Evaluator) {
        e.runtime_form(parse("(set rbel/canonical-withs nil)")).unwrap();
    }
    fn field(value: Value, index: usize) -> Value {
        proper_list(value).unwrap()[index].clone()
    }

    #[test]
    fn withs_one_layer_preserves_sequential_and_live_helper_semantics() {
        for fallback in [false, true] {
            for (source, expected) in [
                ("(bel/withs nil)", "nil"),
                ("(bel/withs nil 'first 'last)", "last"),
                ("(bel/withs (x) x)", "nil"),
                ("(bel/withs (x 'first y) (list x y))", "(first nil)"),
                ("(bel/withs (x 'first y x) (list x y))", "(first first)"),
                ("(dyn lock t (dyn err (fn (message) 'caught) (bel/withs (x 'first y x) (list x y))))", "(first first)"),
                ("(let alias bel/withs (let bel/withs (list 'lit 'mac (fn args ''shadow)) (alias (x 'first y x) y)))", "shadow"),
                ("(let alias bel/withs (let do (list 'lit 'mac (fn args ''shadow)) (alias nil 'ignored)))", "shadow"),
                ("(let alias bel/withs (let let (list 'lit 'mac (fn args ''shadow)) (alias (x 'first) x)))", "shadow"),
                ("(let alias bel/withs (dyn bel/withs (list 'lit 'mac (fn args ''shadow)) (alias (x 'first y x) y)))", "shadow"),
                ("(bel/withs (x (do (mac bel/withs args ''changed) 'first) y 'second) y)", "changed"),
            ] {
                let mut e = Evaluator::for_stdin_document().unwrap();
                if fallback { reference(&mut e); }
                crate::assert_value(&evaluate(&mut e, source), expected);
            }
        }
    }

    #[test]
    fn withs_dotted_payloads_preserve_initializer_and_error_order() {
        for (bindings, effects) in [
            ("tail", "nil"),
            ("(x . tail)", "nil"),
            ("(x (do (set seen (bel/cons 'first seen)) 'value) . tail)", "(first)"),
            ("(x (do (set seen (bel/cons 'first seen)) 'value) y . tail)", "(first)"),
        ] {
            let text = format!(
                "(ccc (fn (escape) (let seen nil (dyn err (fn (message) (escape (list 'caught seen message))) (bel/withs {bindings} 'unreachable)))))",
            );
            let mut e = Evaluator::for_stdin_document().unwrap();
            let candidate = evaluate(&mut e, &text);
            reference(&mut e);
            let original = evaluate(&mut e, &text);
            assert!(e.values_equal(candidate.clone(), original).unwrap(), "{bindings}");
            crate::assert_value(&field(candidate.clone(), 0), "caught");
            crate::assert_value(&field(candidate, 1), effects);
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let text = "(ccc (fn (escape) (dyn err (fn (message) (escape (list 'caught message))) (bel/withs))))";
        let candidate = evaluate(&mut e, text);
        reference(&mut e);
        let original = evaluate(&mut e, text);
        assert!(e.values_equal(candidate, original).unwrap());
    }

    #[test]
    fn withs_cyclic_binding_payload_does_not_prevent_first_initializer_escape() {
        for fallback in [false, true] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            if fallback { reference(&mut e); }
            // Public apply quotes macro arguments, so embed the raw cyclic
            // parameter syntax directly in the public evaluator's input AST.
            let parms = list([symbol("x"), parse("(escape 'escaped)")]);
            let Value::Pair(last) = tail(&parms) else { unreachable!() };
            last.borrow_mut().1 = parms.clone();
            let syntax = list([symbol("ccc"), list([
                symbol("fn"), list([symbol("escape")]),
                list([symbol("bel/withs"), parms, parse("'unreachable")]),
            ])]);
            let result = e.evaluate_bel(syntax);
            last.borrow_mut().1 = Value::Nil;
            crate::assert_value(&result.unwrap(), "escaped");
        }
    }

    #[test]
    fn withs_expander_admits_one_layer_with_standard_dynamic_slots() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let marker = e.globals["smark"].clone();
        let binding = |name| list([
            list([marker.clone(), symbol("bind"), entry(symbol(name), symbol("t"))]),
            Value::Nil,
        ]);
        let stack = list([binding("lock"), binding("err")]);
        crate::assert_value(&e.fast_library(&[
            symbol("canonical-expansion"), stack.clone(), globe.clone(),
        ]).unwrap(), "t");
        let mac = e.globals["rbel/canonical-withs"].clone();
        let args = parse("((x 'first y x) x y)");
        let expanded = e.runtime_call("rbel/expand-canonical-macro", vec![mac.clone(), args]).unwrap();
        crate::assert_value(&expanded, "((let x (quote first) (bel/withs (y x) x y)))");
        // Empty queued processes and the ordinary lock/err stack satisfy the
        // real applym gate; also check its result, not just an expansion helper.
        let result = e.runtime_call("applym", vec![
            mac, parse("((x 'ready) x)"), Value::Nil, stack, Value::Nil,
            list([Value::Nil, globe]),
        ]).unwrap();
        crate::assert_value(&result, "ready");
        for args in [Value::Nil, parse("(bel/atom 'body)"), parse("((x . tail) 'body)")] {
            let mac = e.globals["rbel/canonical-withs"].clone();
            crate::assert_value(&e.runtime_call("rbel/expand-canonical-macro", vec![mac, args]).unwrap(), "nil");
        }
    }

    #[test]
    fn withs_expansion_shares_remaining_bindings_and_copies_only_body_spines() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for args in ["(nil 'first 'last)", "((x 'value y 'next) 'first 'last)"] {
            let args = parse(args);
            let mac = e.globals["rbel/canonical-withs"].clone();
            let first = field(e.runtime_call("rbel/expand-canonical-macro", vec![mac.clone(), args.clone()]).unwrap(), 0);
            let second = field(e.runtime_call("rbel/expand-canonical-macro", vec![mac, args.clone()]).unwrap(), 0);
            let original = tail(&args);
            let body = |expansion| {
                let expansion = if matches!(field(args.clone(), 0), Value::Nil) {
                    expansion
                } else { field(expansion, 3) };
                let skip = if matches!(field(args.clone(), 0), Value::Nil) { 1 } else { 2 };
                let mut tail = expansion;
                for _ in 0..skip { tail = self::tail(&tail); }
                tail
            };
            let first_body = body(first.clone());
            let second_body = body(second);
            assert!(!identical(&first_body, &original));
            assert!(!identical(&first_body, &second_body));
            for copied in [first_body.clone(), second_body.clone()] {
                for (actual, expected) in proper_list(copied).unwrap().iter().zip(proper_list(original.clone()).unwrap()) {
                    assert!(identical(actual, &expected));
                }
            }
            if !matches!(field(args.clone(), 0), Value::Nil) {
                let remaining = tail(&tail(&field(args.clone(), 0)));
                assert!(identical(&field(field(first, 3), 1), &remaining));
            }
            e.call(Value::Primitive(Primitive::Xar), vec![first_body, symbol("changed")],
                &Scope::default(), 0).unwrap();
            crate::assert_value(&field(original, 0), "(quote first)");
            crate::assert_value(&field(second_body, 0), "(quote first)");
        }
    }
}

#[cfg(test)]
mod library_binding_revision_tests {
    use super::*;

    #[test]
    fn forms_proof_requires_the_current_root_and_qualified_binding() {
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut library = Library::default();
        let expected = list([symbol("original")]);
        let binding = Value::pair(symbol("bel/forms"), expected.clone());
        let globe = list([binding.clone()]);
        library.all.expected.insert(Rc::from("forms"), expected.clone());
        library.all.public = Some(HashMap::from([(Rc::from("bel/forms"), expected.clone())]));
        assert!(!library.verified_forms(&globe));
        assert!(library.matches(&globe));
        assert!(library.verified_forms(&globe));
        let shadow = Value::pair(Value::pair(symbol("bel/forms"), Value::Nil), globe.clone());
        assert!(!library.initial_forms(&shadow));

        peer.runtime_call("xdr", vec![binding.clone(), Value::Nil]).unwrap();
        assert!(!library.initial_forms(&globe));
        peer.runtime_call("xdr", vec![binding, expected.clone()]).unwrap();
        assert!(library.matches(&globe));
        peer.runtime_call("xdr", vec![globe.clone(), symbol("improper")]).unwrap();
        assert!(!library.initial_forms(&globe));

        let plain = list([Value::pair(symbol("forms"), expected),
                          Value::pair(symbol("bel/forms"), Value::Nil)]);
        library.all.public = None;
        assert!(library.matches(&plain));
        assert!(!library.initial_forms(&plain));
    }

    #[test]
    fn library_dependency_proofs_follow_spines_renames_and_expected_values() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let name = symbol("required");
        let expected = symbol("expected");
        let required = Value::pair(name.clone(), expected.clone());
        let unrelated = Value::pair(symbol("data"), symbol("before"));
        let first = list([unrelated.clone(), required.clone()]);
        let mut guard = LibraryGuard {
            expected: HashMap::from([(Rc::from("required"), expected.clone())]),
            ..LibraryGuard::default()
        };
        assert!(guard.matches(&first));
        let checked = BINDING_REVISION.get();
        e.runtime_call("xdr", vec![unrelated.clone(), symbol("after")]).unwrap();
        assert_eq!(BINDING_REVISION.get(), checked);
        assert!(guard.matches(&first));

        e.runtime_call("xar", vec![unrelated, name.clone()]).unwrap();
        assert_ne!(BINDING_REVISION.get(), checked);
        assert!(!guard.matches(&first));
        let other = list([required.clone()]);
        assert!(guard.matches(&other));
        e.runtime_call("xdr", vec![required, symbol("changed")]).unwrap();
        assert!(!guard.matches(&other));

        let repaired = Value::pair(name, expected);
        let malformed = list([symbol("not-a-row")]);
        assert!(!guard.matches(&malformed));
        e.runtime_call("xar", vec![malformed.clone(), repaired]).unwrap();
        assert!(guard.matches(&malformed));
        e.runtime_call("xdr", vec![malformed.clone(), symbol("not-a-spine")]).unwrap();
        assert!(!guard.matches(&malformed));
    }
}

#[cfg(all(test, rbel_startup_images))]
mod traversal_control_tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    // Use the original descriptor in another evaluator with its own
    // transformer. No watched Bel source or global binding is edited here.
    fn replace_conditional(e: &Evaluator, name: &str, offset: u64) {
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

    fn warm(text: &str, expected: &str) -> Option<(Evaluator, Value)> {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return None; }
        let form = read(text);
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
        }
        for _ in 0..2 {
            let answer = e.runtime_call("bootstrap-evaluator", vec![form.clone()]).unwrap();
            crate::assert_value(&answer, expected);
        }
        assert!(e.private_controls_current());
        Some((e, form))
    }

    #[test]
    fn predicate_scan_reads_both_segments_after_a_peer_edit() {
        let Some((mut e, _)) = warm(r#"(bel/split (fn (x) (bel/id x \c)) "abc")"#, r#"("ab" "c")"#)
            else { return };
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let target = e.evaluate_bel(symbol("bel/split")).unwrap();
        let f = e.evaluate_bel(read(r"(fn (x) (bel/id x \c))")).unwrap();
        let suffix = text_value("c!");
        let cursor = Value::pair(Value::Character('c'), suffix.clone());
        let original = text_value("p");
        let first = Value::pair(Value::Character('a'), cursor.clone());
        let globe = e.globals["globe"].clone();
        let call = [target.clone(), list([f.clone(), first]), Value::Nil, globe.clone()];
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        peer.runtime_call("xar", vec![cursor.clone(), Value::Character('b')]).unwrap();
        peer.runtime_call("xar", vec![original.clone(), Value::Character('z')]).unwrap();
        let call = [target, list([f, cursor, original.clone()]), Value::Nil, globe];
        let count = prefix::RUNS.get();
        let [value] = base::fields(&e.fast_library(&call).unwrap()).unwrap();
        let [acc, tail] = base::fields(&value).unwrap();
        assert_eq!(prefix::RUNS.get(), count + 1);
        crate::assert_value(&acc, r#""zb""#);
        crate::assert_value(&original, r#""z""#);
        assert!(identical(&tail, &suffix));
    }

    #[test]
    fn predicate_scan_rechecks_private_controls_between_caller_and_tail() {
        for helper in ["split", "append", "reduce"] {
            let Some((mut e, _)) = warm(r#"(bel/split (fn (x) (bel/id x \c)) "abc")"#, r#"("ab" "c")"#)
                else { return };
            let target = e.evaluate_bel(symbol("bel/split")).unwrap();
            let f = e.evaluate_bel(read(r"(fn (x) (bel/id x \c))")).unwrap();
            let cursor = text_value("bc");
            let first = Value::pair(Value::Character('a'), cursor.clone());
            let globe = e.globals["globe"].clone();
            let call = [target.clone(), list([f.clone(), first]), Value::Nil, globe.clone()];
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
            let count = prefix::RUNS.get();
            replace_conditional(&e, helper, 0);
            assert!(!e.private_controls_current(), "{helper}");
            let call = [target, list([f, cursor, text_value("a")]), Value::Nil, globe];
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "{helper}");
            assert_eq!(prefix::RUNS.get(), count);
        }
    }

    #[test]
    fn predicate_scan_replays_after_peer_replaces_the_private_traversal() {
        let expected = r#"("ab" "c")"#;
        let Some((mut e, form)) = warm(r#"(bel/split (fn (x) (bel/id x \c)) "abc")"#, expected)
            else { return };
        let before = e.library.scan_hits;
        assert!(before > 0);
        replace_conditional(&e, "split", 0);
        let value = e.runtime_call("bootstrap-evaluator", vec![form]).unwrap();
        crate::assert_value(&value, expected);
        assert_eq!(e.library.scan_hits, before);
    }

    fn check_writing_traversal(text: &str, expected: &str, writes: u64) {
        for name in ["vref", "applyprim"] {
            for offset in [0, 1] {
                let Some((mut e, form)) = warm(text, expected) else { return };
                let before = e.expansion_revision;
                replace_conditional(&e, name, offset);
                let answer = e.runtime_call("bootstrap-evaluator", vec![form]).unwrap();
                // At the current revision the displaced lookup ends the
                // public evaluation before the first assignment. A call
                // starting at an earlier revision replaces that site first.
                crate::assert_value(&answer, if offset == 0 { "nil" } else { expected });
                assert_eq!(e.expansion_revision - before, if offset == 0 { 0 } else { writes });
            }
        }
    }

    #[test]
    fn local_map_replays_after_peer_replaces_a_private_control() {
        check_writing_traversal("(let out nil (bel/map (fn (x) (if x (set out x))) '(a b)))", "(a b)", 2);
    }

    #[test]
    fn cursor_prefix_replays_after_peer_replaces_a_private_control() {
        check_writing_traversal("(let xs '(a b c) (while xs (set xs (bel/cdr xs))) (list xs))", "(nil)", 3);
    }

    #[test]
    fn cursor_loop_replays_after_peer_replaces_a_private_control() {
        check_writing_traversal("(bel/withs (xs '((a) (b)) out nil)
            (while xs (let (item tail) (list (bel/car xs) (bel/cdr xs))
                (set out (bel/join (bel/car item) out)) (set xs tail))) out)", "(b a)", 4);
    }
}

#[cfg(all(test, rbel_startup_images))]
mod symbol_membership_tests {
    use super::*;

    #[test]
    fn symbol_membership_returns_live_tails_and_declines_uncertain_inputs() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.stable_embedded_printer_spelling() { return; }
        let globe = e.globals["globe"].clone();
        let mem = value_for(&symbol("bel/mem"), globe.clone()).unwrap();
        assert!(e.mixed_route(&mem).is_none());
        let tail = list([symbol("b"), symbol("c")]);
        let rows = Value::pair(symbol("a"), tail.clone());
        let args = list([symbol("b"), rows.clone()]);
        let [result] = base::fields(&e.fast_library(&[
            mem, args.clone(), Value::Nil, globe.clone(),
        ]).unwrap()).unwrap();
        assert!(identical(&result, &tail));
        let mut lookup = |args| e.symbol_membership(&args, &Value::Nil, &globe);
        assert!(matches!(lookup(list([symbol("x"), rows.clone()])), Some(Value::Nil)));
        assert!(lookup(list([symbol("x"), rows, symbol("id")])).is_none());
        assert!(lookup(list([symbol("x"), list([list([symbol("a")])])])).is_none());
        assert!(lookup(list([symbol("x"), Value::pair(symbol("a"), symbol("b"))])).is_none());
        let Value::Pair(cell) = association(&symbol("="), globe.clone()).unwrap() else { panic!() };
        cell.borrow_mut().1 = Value::Nil;
        notify_binding_write(&cell, false);
        assert!(lookup(args).is_none());
    }
}
