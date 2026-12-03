//! Call the existing host copy of a public Bel list routine when both
//! environments still implement the same closed group of definitions.
use super::*;
use std::collections::{HashMap, HashSet};

const FUNCTIONS: &[&str] = &[
    "no", "atom", "pair", "char", "proper", "string", "mem", "in", "find",
    "get", "begins", "caris", "rev", "snap", "cadr", "cddr", "caddr",
    "append", "cons", "snoc", "all", "some", "reduce", "map", "keep",
];
const DEPENDENCIES: &[&str] = &[
    "id", "type", "car", "cdr", "join", "=", "list", "let", "fn", "and", "or",
    "apply", "case", "pcase", "symbol", "stream", "t", "o", "forms", "locfns", "virfns", "nof", "do", "sort", "len", "of", "catch",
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
    "idfn", "split", "numr", "numi", "srnum", "srden", "buildnum",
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
    targets: HashMap<*const super::super::Pair, (Rc<str>, Value)>,
    all: LibraryGuard,
    characters: LibraryGuard,
    printer: LibraryGuard,
}

#[derive(Default)]
struct LibraryGuard {
    expected: HashMap<Rc<str>, Value>,
    checked: Option<(u64, bool)>,
}

impl Library {
    pub(super) fn prepare(globals: &GlobalBindings) -> Self {
        let mut library = Self::default();
        let Some(reference) = globals.get("rbel/printer-globe") else { return library };
        let Some(bindings) = symbol_bindings(reference.clone()) else { return library };
        let roots = FUNCTIONS.iter().chain(DEPENDENCIES).chain(NUMERIC).chain(SUPPORT)
            .chain(CONSTANTS).chain(SPECIALIZED.iter().map(|(public, _)| public));
        for &name in roots.clone() {
            let expected = bindings.get(name);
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
                if NUMERIC.contains(&name) || specialized.is_some() {
                    library.targets.insert(Rc::as_ptr(callable), (Rc::from(name), Value::Closure(host.clone())));
                } else if FUNCTIONS.contains(&name) {
                    let Ok(parts) = proper_list(Value::Pair(callable.clone())) else { return Self::default() };
                    let [tag, kind, Value::Nil, parameters, body] = parts.as_slice() else { continue };
                    if identical(tag, &symbol("lit")) && identical(kind, &symbol("clo"))
                        && base::aot::same_syntax(parameters, &host.parameters)
                        && base::aot::same_syntax(body, &host.body)
                    {
                        library.targets.insert(Rc::as_ptr(callable), (Rc::from(name), Value::Closure(host.clone())));
                    }
                }
            }
        }
        // Follow names in the actual captured closures and transformers too.
        // For instance rebinding uvar changes how or expands, even though
        // none of the arithmetic bodies calls uvar directly.
        library.all.expected = reachable_bindings(&bindings, roots.copied());
        library.characters.expected = reachable_bindings(&bindings,
            ["rdc", "peek", "bitc", "forms", "locfns", "virfns"].into_iter());
        if let (Some(Value::Pair(callable)), Some(Value::Closure(host))) =
            (bindings.get("prs"), globals.get("rbel/prs-tree")) {
            library.targets.insert(Rc::as_ptr(callable), (Rc::from("prs"), Value::Closure(host.clone())));
        }
        library
    }

    pub(super) fn protect_snapshot(globals: &GlobalBindings, pending: &mut Vec<Value>) {
        let Some(mut entries) = globals.get("rbel/printer-globe").cloned() else { return };
        // The copied dictionary belongs to the renderer. Its values include
        // ordinary mutable library data such as templates. Only values used
        // by compiled closures participate in their syntax guard.
        if let Some(bindings) = symbol_bindings(entries.clone()) {
            // Bare spelling depends on the canonical reader and printer.
            // The public apply plan also depends on the installed or and reduce.
            let roots = ["prs", "print", "prsymbol", "rbel/reference-prsymbol", "saferead", "read",
                "syntax", "i10", "or", "reduce", "let", "list", "set", "do", "cadr", "locfns", "find", "some", "map", "="];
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
        pending.extend(Self::prepare(globals).all.expected.into_values());
    }

    pub(super) fn initial_forms(&self, globe: &Value) -> bool {
        self.all.expected.get("forms").is_none_or(|expected|
            symbol_bindings(globe.clone()).is_some_and(|bindings|
                bindings.get("forms").is_some_and(|actual| identical(actual, expected))))
    }

    pub(super) fn matches(&mut self, revision: u64, globe: &Value) -> bool {
        self.all.matches(revision, globe)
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

impl LibraryGuard {
    fn matches(&mut self, revision: u64, globe: &Value) -> bool {
        if let Some((checked, valid)) = self.checked {
            if checked == revision { return valid; }
        }
        let valid = !self.expected.is_empty() && symbol_bindings(globe.clone()).is_some_and(|bindings|
            self.expected.iter().all(|(name, expected)|
                bindings.get(name).is_some_and(|actual| identical(actual, expected))));
        self.checked = Some((revision, valid));
        valid
    }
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
            Value::Symbol(key) if matches!(key.as_ref(), "bbuf" | "cbuf") => {}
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

fn symbol_bindings(mut entries: Value) -> Option<HashMap<Rc<str>, Value>> {
    let mut seen = HashSet::new();
    let mut bindings = HashMap::new();
    while let Value::Pair(link) = entries {
        if !seen.insert(Rc::as_ptr(&link)) { return None; }
        let (cell, tail) = link.borrow().clone();
        let Value::Pair(cell) = cell else { return None };
        let cell = cell.borrow();
        if let Value::Symbol(name) = &cell.0 {
            bindings.entry(name.clone()).or_insert_with(|| cell.1.clone());
        }
        entries = tail;
    }
    matches!(entries, Value::Nil).then_some(bindings)
}

fn ordinary_stack(mut stack: Value, marker: &Value) -> bool {
    while let Value::Pair(link) = stack {
        let (frame, tail) = link.borrow().clone();
        let Value::Pair(frame) = frame else { return false };
        if let Value::Pair(expr) = &frame.borrow().0 {
            let expr = expr.borrow();
            if identical(&expr.0, marker) {
                let Value::Pair(kind) = &expr.1 else { return false };
                let kind = kind.borrow();
                if matches!(&kind.0, Value::Symbol(name) if name.as_ref() == "bind") {
                    let Value::Pair(rest) = &kind.1 else { return false };
                    let Value::Pair(cell) = rest.borrow().0.clone() else { return false };
                    let key = cell.borrow().0.clone();
                    if let Value::Symbol(name) = key {
                        if !matches!(name.as_ref(), "err" | "ins" | "outs" | "lock") { return false; }
                    }
                }
            }
        }
        stack = tail;
    }
    matches!(stack, Value::Nil)
}

impl Evaluator {
    pub(super) fn fast_library(&mut self, arguments: &[Value]) -> Result<Value> {
        let [Value::Pair(pair), args, stack, globe] = arguments else { return Ok(Value::Nil) };
        let Some((name, target)) = self.library.targets.get(&Rc::as_ptr(pair)).cloned() else {
            return Ok(Value::Nil);
        };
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
                        ["prs", "forms", "locfns", "virfns"].into_iter());
                }
                &mut self.library.printer
            } else if matches!(name.as_ref(), "rdc" | "peek" | "bitc") {
                &mut self.library.characters
            } else {
                &mut self.library.all
            };
            if !identical(globe, &self.globals["globe"]) || !guard.matches(self.expansion_revision, globe) {
                return Ok(Value::Nil);
            }
        }
        if matches!(name.as_ref(), "read" | "rdc" | "peek" | "bitc") {
            let context = vec![Value::Symbol(name), args.clone(), stack.clone(), globe.clone()];
            return self.call(target, context, &Scope::default(), 0);
        }
        let mut args = proper_list(args.clone())?;
        let predicate = match name.as_ref() {
            "find" | "keep" | "map" | "reduce" | "all" | "some" => Some(0),
            "mem" | "get" | "begins" | "caris" if args.len() > 2 => Some(2),
            _ => None,
        };
        if let Some(index) = predicate {
            let Some(host) = args.get(index).and_then(|arg| self.library.predicate(arg)) else {
                return Ok(Value::Nil);
            };
            args[index] = host;
        }
        // Sampling and reading validate before using coin or moving a queue
        // cursor. The other specializations are pure. A failed speculation
        // leaves public error handling in control.
        let can_decline = name.as_ref() == "prs" || SPECIALIZED.iter().any(|&(public, _)| public == name.as_ref())
            || matches!(name.as_ref(), "drop" | "nth" | "<" | ">" | "<=" | ">="
                        | "number" | "real" | "int" | "whole" | "pint");
        Ok(match self.call(target, args, &Scope::default(), 0) {
            Ok(value) if can_decline => value,
            Ok(value) => list([value]),
            Err(_) => Value::Nil,
        })
    }
}
