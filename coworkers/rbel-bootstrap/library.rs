//! Call the existing host copy of a public Bel list routine when both
//! environments still implement the same closed group of definitions.
use super::*;
use std::collections::HashMap;

const FUNCTIONS: &[&str] = &[
    "no", "atom", "pair", "char", "proper", "string", "mem", "in", "find",
    "get", "begins", "caris", "rev", "snap", "cadr", "cddr", "caddr",
    "append", "cons", "snoc", "all", "some", "reduce", "map", "keep",
];
const DEPENDENCIES: &[&str] = &[
    "id", "type", "car", "cdr", "join", "=", "list", "let", "fn", "and", "or",
    "apply", "case", "t", "o",
];

#[derive(Default)]
pub(super) struct Library {
    targets: HashMap<*const super::super::Pair, (Rc<str>, Value)>,
    expected: Vec<(Value, Option<Value>)>,
    checked: Option<(u64, bool)>,
}

impl Library {
    pub(super) fn prepare(globals: &GlobalBindings) -> Self {
        let mut library = Self::default();
        let Some(reference) = globals.get("rbel/printer-globe") else { return library };
        for &name in FUNCTIONS.iter().chain(DEPENDENCIES) {
            let key = symbol(name);
            let expected = value_for(&key, reference.clone());
            if let (Some(Value::Pair(callable)), Some(Value::Closure(host))) = (&expected, globals.get(name)) {
                if FUNCTIONS.contains(&name) {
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
            library.expected.push((key, expected));
        }
        library
    }

    fn matches(&mut self, revision: u64, globe: &Value) -> bool {
        if let Some((checked, valid)) = self.checked {
            if checked == revision { return valid; }
        }
        let valid = self.expected.iter().all(|(name, expected)| {
            match (value_for(name, globe.clone()), expected) {
                (Some(actual), Some(expected)) => identical(&actual, expected),
                (None, None) => true,
                _ => false,
            }
        });
        self.checked = Some((revision, valid));
        valid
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
        if !identical(globe, &self.globals["rbel/printer-globe"])
            && (!identical(globe, &self.globals["globe"]) || !self.library.matches(self.expansion_revision, globe)) {
            return Ok(Value::Nil);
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
        // These routines can allocate fresh pairs but cannot mutate or perform
        // I/O. A failed speculation leaves the public error path in control.
        Ok(match self.call(target, args, &Scope::default(), 0) {
            Ok(value) => list([value]),
            Err(_) => Value::Nil,
        })
    }
}
