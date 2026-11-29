use super::{Reader, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;

type Bindings = HashMap<Rc<str>, Value>;
type Result<T> = std::result::Result<T, String>;

pub(super) struct Closure {
    parameters: Value,
    body: Value,
    lexical: Bindings,
    transformer: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Primitive {
    Id,
    Type,
    Join,
    Car,
    Cdr,
    Error,
}

pub(super) struct Evaluator {
    globals: Bindings,
    document: Option<Document>,
}

#[derive(Clone)]
struct Document {
    root: PathBuf,
    chain: Vec<PathBuf>,
}

pub(super) struct ImportedFunction {
    evaluator: Rc<RefCell<Evaluator>>,
    function: Value,
}

fn quote(value: Value) -> Value {
    Value::list([Value::Symbol(Rc::from("quote")), value].into_iter(), Value::Nil)
}

fn preserve_document_scope(value: Value, evaluator: &Rc<RefCell<Evaluator>>) -> Value {
    let Value::Pair(pair) = &value else { return value };
    let (head, tail) = pair.borrow().clone();
    if matches!(&head, Value::Symbol(name) if name.as_ref() == "lit") {
        if matches!(&tail, Value::Pair(rest) if matches!(&rest.borrow().0, Value::Symbol(tag) if tag.as_ref() == "clo")) {
            let function = Value::Imported(Rc::new(ImportedFunction {
                evaluator: evaluator.clone(), function: value,
            }));
            return Value::list(
                [Value::Symbol(Rc::from("lit")), Value::Symbol(Rc::from("prim")), function].into_iter(),
                Value::Nil,
            );
        }
        return value;
    }
    let scoped_head = preserve_document_scope(head.clone(), evaluator);
    let scoped_tail = preserve_document_scope(tail.clone(), evaluator);
    if identical(&head, &scoped_head) && identical(&tail, &scoped_tail) {
        value
    } else {
        Value::list([scoped_head].into_iter(), scoped_tail)
    }
}

pub(super) fn proper_list(mut value: Value) -> Result<Vec<Value>> {
    let mut items = Vec::new();
    while let Value::Pair(pair) = value {
        let (head, tail) = &*pair.borrow();
        items.push(head.clone());
        value = tail.clone();
    }
    if !matches!(value, Value::Nil) {
        return Err("expected a proper list".into());
    }
    Ok(items)
}

fn bind(pattern: &Value, value: &Value, bindings: &mut Bindings) -> Result<()> {
    match (pattern, value) {
        (Value::Nil, Value::Nil) => Ok(()),
        (Value::Symbol(name), _) => {
            bindings.insert(name.clone(), value.clone());
            Ok(())
        }
        (Value::Pair(pattern), Value::Pair(value)) => {
            let (head_pattern, tail_pattern) = &*pattern.borrow();
            let (head, tail) = &*value.borrow();
            bind(head_pattern, head, bindings)?;
            bind(tail_pattern, tail, bindings)
        }
        _ => Err("argument does not match parameter pattern".into()),
    }
}

fn identical(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Nil, Value::Nil) => true,
        (Value::Symbol(a), Value::Symbol(b)) => a == b,
        (Value::Character(a), Value::Character(b)) => a == b,
        (Value::Pair(a), Value::Pair(b)) => Rc::ptr_eq(a, b),
        (Value::Closure(a), Value::Closure(b)) => Rc::ptr_eq(a, b),
        (Value::Primitive(a), Value::Primitive(b)) => a == b,
        (Value::Imported(a), Value::Imported(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

impl Primitive {
    fn call(self, args: &[Value]) -> Result<Value> {
        let arity = match self {
            Self::Type | Self::Car | Self::Cdr | Self::Error => 1,
            Self::Id | Self::Join => 2,
        };
        if args.len() > arity {
            return Err("too many arguments to bootstrap primitive".into());
        }
        let first = args.first().unwrap_or(&Value::Nil);
        let second = args.get(1).unwrap_or(&Value::Nil);
        match self {
            Self::Id => Ok(if identical(first, second) {
                Value::Symbol(Rc::from("t"))
            } else {
                Value::Nil
            }),
            Self::Type => Ok(Value::Symbol(Rc::from(match first {
                Value::Nil | Value::Symbol(_) => "symbol",
                Value::Character(_) => "char",
                Value::Pair(_) | Value::Closure(_) | Value::Primitive(_) | Value::Imported(_) => "pair",
            }))),
            Self::Car | Self::Cdr => match first {
                Value::Nil => Ok(Value::Nil),
                Value::Pair(pair) => {
                    let pair = pair.borrow();
                    Ok(if self == Self::Car { pair.0.clone() } else { pair.1.clone() })
                }
                _ => Err("expected a pair".into()),
            },
            Self::Error => Err(first.to_string()),
            Self::Join => Ok(Value::list([first.clone()].into_iter(), second.clone())),
        }
    }
}

impl Evaluator {
    pub(super) fn load() -> Result<Self> {
        let mut evaluator = Self {
            document: None,
            globals: [
                ("t", Value::Symbol(Rc::from("t"))),
                ("id", Value::Primitive(Primitive::Id)),
                ("type", Value::Primitive(Primitive::Type)),
                ("join", Value::Primitive(Primitive::Join)),
                ("car", Value::Primitive(Primitive::Car)),
                ("cdr", Value::Primitive(Primitive::Cdr)),
                ("o", Value::Symbol(Rc::from("o"))),
                ("apply", Value::Symbol(Rc::from("apply"))),
                ("err", Value::Primitive(Primitive::Error)),
            ]
            .into_iter()
            .map(|(name, value)| (Rc::from(name), value))
            .collect(),
        };
        evaluator.load_definitions(&[
            "no", "atom", "all", "some", "reduce", "cons", "append", "snoc", "list", "map", "=", "pair", "char",
            "proper", "string", "mem", "in", "cadr", "cddr", "caddr", "find", "begins", "caris", "keep", "get", "rev", "snap",
            "literal", "variable", "isa", "bel",
            "mev", "sched", "ev", "vref", "inwhere", "lookup", "binding", "evmark",
            "evcall", "evcall2", "applym", "applyf", "applylit", "okenv", "okparms",
            "oktoparm", "applyclo", "pass", "typecheck", "destructure",
        ])?;
        let mut support = Reader::new(include_str!("call-bootstrap.bel"));
        loop {
            support.skip_trivia();
            if support.input.peek().is_none() {
                break;
            }
            evaluator.eval(support.read_form(0)?, &Bindings::new(), 0)?;
        }
        super::check::visit_blocks(include_str!("../../areas/rbel/rbel.rbel.md"), |kind, _, body| {
            if matches!(kind, super::check::BlockKind::Runtime) {
                let mut reader = Reader::new(body);
                while { reader.skip_trivia(); reader.input.peek().is_some() } {
                    evaluator.eval(reader.read_form(0)?, &Bindings::new(), 0)?;
                }
            }
            Ok(())
        })?;
        evaluator.initialize_bel_environment();
        Ok(evaluator)
    }

    fn resolve_source(mut path: PathBuf, root: &Path) -> Result<PathBuf> {
        path = path.canonicalize().map_err(|error| format!("source {}: {error}", path.display()))?;
        if !path.starts_with(root) {
            return Err(format!("source read denied: {}", path.display()));
        }
        if path.is_dir() {
            path = path.join("MAIN.rbel.md").canonicalize()
                .map_err(|error| format!("source {}: {error}", path.display()))?;
        }
        if !path.starts_with(root) {
            return Err(format!("source read denied: {}", path.display()));
        }
        if !path.is_file() {
            return Err(format!("expected a regular source file: {}", path.display()));
        }
        Ok(path)
    }

    pub(super) fn for_document(path: &Path) -> Result<Self> {
        let path = path.canonicalize().map_err(|error| format!("{}: {error}", path.display()))?;
        let root = std::env::current_dir().ok().filter(|root| path.starts_with(root))
            .unwrap_or_else(|| path.parent().expect("document has a parent").to_owned());
        let mut evaluator = Self::load()?;
        evaluator.document = Some(Document { root, chain: vec![path] });
        Ok(evaluator)
    }

    fn import(&self, reference: Value) -> Result<Value> {
        let document = self.document.as_ref().ok_or("import needs a source document")?;
        let reference: String = proper_list(reference)?.into_iter().map(|value| match value {
            Value::Character(character) => Ok(character),
            _ => Err("import expects a path string"),
        }).collect::<std::result::Result<_, _>>()?;
        let relative = Path::new(&reference);
        let current = document.chain.last().unwrap();
        if relative.is_absolute() || reference.is_empty() || reference.contains("://") || reference.starts_with('~') {
            return Err(format!("import expects a relative document path: {reference}"));
        }
        let path = current.parent().unwrap().join(relative);
        let path = Self::resolve_source(path, &document.root)
            .map_err(|error| format!("import {error}"))?;
        if document.chain.contains(&path) {
            return Err(format!("cyclic import: {}", path.display()));
        }
        let source = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        let mut context = document.clone();
        context.chain.push(path.clone());
        let mut child = Self::load()?;
        child.document = Some(context);
        let value = super::check::load_document_code(&mut child, &source, |_| {})
            .map_err(|error| format!("{}:{error}", path.display()))?
            .ok_or_else(|| format!("{}: imported document has no value", path.display()))?;
        Ok(preserve_document_scope(value, &Rc::new(RefCell::new(child))))
    }

    fn initialize_bel_environment(&mut self) {
        let symbol = |name: &str| Value::Symbol(Rc::from(name));
        let list = |items: Vec<Value>| Value::list(items.into_iter(), Value::Nil);
        let entry = |name: &str, value: Value| Value::list([symbol(name)].into_iter(), value);

        let mut globals = Vec::new();
        let mut primitives = Vec::new();
        for name in ["id", "type", "join", "car", "cdr", "=", "list"] {
            primitives.push(entry(name, self.globals[name].clone()));
            globals.push(entry(name, list(vec![symbol("lit"), symbol("prim"), symbol(name)])));
        }
        for name in ["no", "atom"] {
            let Value::Closure(closure) = &self.globals[name] else { unreachable!() };
            globals.push(entry(name, list(vec![
                symbol("lit"), symbol("clo"), Value::Nil,
                closure.parameters.clone(), closure.body.clone(),
            ])));
        }

        let quote = self.globals["bootstrap-quote"].clone();
        let conjunction = self.globals["bootstrap-and"].clone();
        let let_from = self.globals["rbel-let-from"].clone();
        let import = self.globals["rbel-import"].clone();
        let mark = list(vec![Value::Nil]);
        let marks = Value::list([mark.clone()].into_iter(), self.globals["evmark"].clone());
        for (name, value) in [
            ("globe", list(globals)),
            ("bootstrap-primitives", list(primitives)),
            ("forms", list(vec![marks, entry("quote", quote), entry("and", conjunction), entry("let-from", let_from), entry("import", import)])),
            ("smark", mark),
            ("locfns", Value::Nil),
            ("vmark", list(vec![Value::Nil])),
        ] {
            self.globals.insert(Rc::from(name), value);
        }
    }

    fn load_definitions(&mut self, names: &[&str]) -> Result<()> {
        let (_, source) = include_str!("../../areas/rbel/bel.rbel.md")
            .split_once("\n## Bel in Bel.")
            .ok_or("missing Bel source section")?;
        let mut pending = names.iter().peekable();
        for block in source.split("\n```rbel code\n").skip(1) {
            let (mut code, _) = block.split_once("\n```").ok_or("unclosed Bel code block")?;
            while let Some(name) = pending.peek() {
                let prefix = format!("(def {name} ");
                let Some(offset) = code
                    .match_indices(&prefix)
                    .map(|(offset, _)| offset)
                    .find(|offset| *offset == 0 || code.as_bytes()[offset - 1] == b'\n')
                else {
                    break;
                };
                let mut reader = Reader::new(&code[offset..]);
                let definition = reader.read_form(0).map_err(|error| format!("{name}: {error}"))?;
                self.eval(definition, &Bindings::new(), 0)?;
                code = &code[offset + prefix.len()..];
                pending.next();
            }
            if pending.peek().is_none() {
                return Ok(());
            }
        }
        match pending.peek() {
            Some(name) => Err(format!("missing Bel definition: {name}")),
            None => Ok(()),
        }
    }

    pub(super) fn evaluate_bel(&mut self, form: Value) -> Result<Value> {
        let entry = self.globals.get("bel").cloned().ok_or("missing Bel entry point")?;
        self.call(entry, vec![form], &Bindings::new(), 0)
            .map_err(|error| format!("Bel evaluator: {error}"))
    }

    pub(super) fn load_document_form(&mut self, form: Value) -> Result<(Value, bool)> {
        if let Value::Pair(pair) = &form {
            let (operator, operands) = pair.borrow().clone();
            if let Value::Symbol(operator) = operator {
                match operator.as_ref() {
                    "def" => {
                        let operands = proper_list(operands)?;
                        let [Value::Symbol(name), parameters, body] = operands.as_slice() else {
                            return Err("def expects a name, parameters, and a body".into());
                        };
                        let closure = Value::list(
                            [
                                Value::Symbol(Rc::from("lit")), Value::Symbol(Rc::from("clo")),
                                Value::Nil, parameters.clone(), body.clone(),
                            ].into_iter(),
                            Value::Nil,
                        );
                        self.bind_global(name.clone(), closure.clone());
                        return Ok((closure, false));
                    }
                    "set" => {
                        let operands = proper_list(operands)?;
                        if operands.is_empty() || operands.len() % 2 != 0 {
                            return Err("set expects name and value pairs".into());
                        }
                        let mut value = Value::Nil;
                        for pair in operands.chunks_exact(2) {
                            let Value::Symbol(name) = &pair[0] else {
                                return Err("set expects a symbol".into());
                            };
                            value = self.evaluate_bel(pair[1].clone())?;
                            self.bind_global(name.clone(), value.clone());
                        }
                        return Ok((value, false));
                    }
                    _ => {}
                }
            }
        }
        self.evaluate_bel(form).map(|value| (value, true))
    }

    pub(super) fn bind_global(&mut self, name: Rc<str>, value: Value) {
        let cell = Value::list([Value::Symbol(name)].into_iter(), value);
        let globals = self.globals.get_mut("globe").expect("Bel globals initialized");
        *globals = Value::list([cell].into_iter(), globals.clone());
    }

    pub(super) fn values_equal(&mut self, actual: Value, expected: Value) -> Result<bool> {
        let equality = self.globals["="].clone();
        self.call(equality, vec![actual, expected], &Bindings::new(), 0)
            .map(|value| !matches!(value, Value::Nil))
    }

    fn eval(&mut self, form: Value, lexical: &Bindings, depth: usize) -> Result<Value> {
        if depth >= 2048 {
            return Err("bootstrap evaluation depth exceeded".into());
        }
        let Value::Pair(pair) = form else {
            return match form {
                Value::Symbol(name) => lexical
                    .get(&name)
                    .or_else(|| self.globals.get(&name))
                    .cloned()
                    .ok_or_else(|| format!("unbound symbol: {name}")),
                value => Ok(value),
            };
        };
        let (operator, operands) = pair.borrow().clone();
        let operands = proper_list(operands)?;
        let next = depth + 1;
        if let Value::Symbol(name) = &operator {
            match (name.as_ref(), operands.as_slice()) {
                ("quote", [value]) => return Ok(value.clone()),
                ("rbel-host-import", [reference]) => {
                    let reference = self.eval(reference.clone(), lexical, next)?;
                    return self.import(reference);
                }
                ("rbel-host-call", [function, arguments]) => {
                    let Value::Imported(function) = self.eval(function.clone(), lexical, next)? else {
                        return Err("unsupported Bel primitive".into());
                    };
                    let arguments = proper_list(self.eval(arguments.clone(), lexical, next)?)?;
                    let call = Value::list(
                        std::iter::once(quote(function.function.clone()))
                            .chain(arguments.into_iter().map(quote)).collect::<Vec<_>>().into_iter(),
                        Value::Nil,
                    );
                    let mut evaluator = function.evaluator.try_borrow_mut()
                        .map_err(|_| "reentrant imported function call")?;
                    let value = evaluator.evaluate_bel(call)?;
                    return Ok(preserve_document_scope(value, &function.evaluator));
                }
                ("quasiquote", [value]) => return self.quasiquote(value, lexical, next),
                ("if" | "aif", clauses) => {
                    let mut pairs = clauses.chunks_exact(2);
                    for pair in &mut pairs {
                        let condition = self.eval(pair[0].clone(), lexical, next)?;
                        if !matches!(condition, Value::Nil) {
                            if name.as_ref() == "aif" {
                                let mut local = lexical.clone();
                                local.insert(Rc::from("it"), condition);
                                return self.eval(pair[1].clone(), &local, next);
                            }
                            return self.eval(pair[1].clone(), lexical, next);
                        }
                    }
                    return match pairs.remainder() {
                        [otherwise] => self.eval(otherwise.clone(), lexical, next),
                        _ => Ok(Value::Nil),
                    };
                }
                ("or" | "and", forms) => {
                    let conjunction = name.as_ref() == "and";
                    let mut value = if conjunction { Value::Symbol(Rc::from("t")) } else { Value::Nil };
                    for form in forms {
                        value = self.eval(form.clone(), lexical, next)?;
                        if matches!(value, Value::Nil) == conjunction {
                            break;
                        }
                    }
                    return Ok(value);
                }
                ("fu", [parameters, body]) => {
                    let future = Value::Closure(Rc::new(Closure {
                        parameters: parameters.clone(),
                        body: body.clone(),
                        lexical: lexical.clone(),
                        transformer: false,
                    }));
                    let frame = Value::list(
                        [self.globals["smark"].clone(), Value::Symbol(Rc::from("fut")), future]
                            .into_iter(),
                        Value::Nil,
                    );
                    return Ok(Value::list([frame, Value::Nil].into_iter(), Value::Nil));
                }
                ("case", [key, clauses @ ..]) => {
                    let key = self.eval(key.clone(), lexical, next)?;
                    let mut pairs = clauses.chunks_exact(2);
                    for pair in &mut pairs {
                        if identical(&key, &pair[0]) {
                            return self.eval(pair[1].clone(), lexical, next);
                        }
                    }
                    return match pairs.remainder() {
                        [otherwise] => self.eval(otherwise.clone(), lexical, next),
                        _ => Ok(Value::Nil),
                    };
                }
                ("let", [pattern, expression, body]) => {
                    let value = self.eval(expression.clone(), lexical, next)?;
                    let mut local = lexical.clone();
                    self.bind_parameters(pattern, &value, &mut local, next)?;
                    return self.eval(body.clone(), &local, next);
                }
                ("apply", [function, args @ .., tail]) => {
                    let callable = self.eval(function.clone(), lexical, next)?;
                    let mut values = args.iter()
                        .map(|arg| self.eval(arg.clone(), lexical, next))
                        .collect::<Result<Vec<_>>>()?;
                    values.extend(proper_list(self.eval(tail.clone(), lexical, next)?)?);
                    return self.call(callable, values, lexical, next);
                }
                ("set", values) if values.len() % 2 == 0 => {
                    let mut result = Value::Nil;
                    for pair in values.chunks_exact(2) {
                        let Value::Symbol(name) = &pair[0] else {
                            return Err("set expects a symbol".into());
                        };
                        result = self.eval(pair[1].clone(), lexical, next)?;
                        self.globals.insert(name.clone(), result.clone());
                    }
                    return Ok(result);
                }
                ("def" | "mac", [Value::Symbol(binding), parameters, body]) => {
                    let value = Value::Closure(Rc::new(Closure {
                        parameters: parameters.clone(),
                        body: body.clone(),
                        lexical: Bindings::new(),
                        transformer: name.as_ref() == "mac",
                    }));
                    self.globals.insert(binding.clone(), value.clone());
                    return Ok(value);
                }
                ("fn", [parameters, body]) => {
                    return Ok(Value::Closure(Rc::new(Closure {
                        parameters: parameters.clone(),
                        body: body.clone(),
                        lexical: lexical.clone(),
                        transformer: false,
                    })));
                }
                ("quote" | "set" | "def" | "mac" | "fn", _) => {
                    return Err(format!("invalid {name} form"));
                }
                _ => {}
            }
        }

        let callable = self.eval(operator, lexical, next)?;
        let arguments = match &callable {
            Value::Closure(closure) if closure.transformer => operands,
            Value::Closure(_) | Value::Primitive(_) => operands
                .into_iter()
                .map(|form| self.eval(form, lexical, next))
                .collect::<Result<Vec<_>>>()?,
            _ => return Err("expected a callable value".into()),
        };
        self.call(callable, arguments, lexical, next)
    }

    fn quasiquote(&mut self, form: &Value, lexical: &Bindings, depth: usize) -> Result<Value> {
        let Value::Pair(pair) = form else { return Ok(form.clone()) };
        let (head, tail) = &*pair.borrow();
        if matches!(head, Value::Symbol(name) if name.as_ref() == "unquote") {
            let operands = proper_list(tail.clone())?;
            if let [expression] = operands.as_slice() {
                return self.eval(expression.clone(), lexical, depth);
            }
            return Err("invalid unquote form".into());
        }
        let head = self.quasiquote(head, lexical, depth)?;
        let tail = self.quasiquote(tail, lexical, depth)?;
        Ok(Value::list([head].into_iter(), tail))
    }

    fn bind_parameters(&mut self, pattern: &Value, values: &Value, bindings: &mut Bindings, depth: usize) -> Result<()> {
        let Value::Pair(pattern) = pattern else { return bind(pattern, values, bindings) };
        let (head, tail) = &*pattern.borrow();
        let actual = match values {
            Value::Pair(pair) => pair.borrow().clone(),
            Value::Nil => (Value::Nil, Value::Nil),
            _ => return Err("argument does not match parameter pattern".into()),
        };
        if let Value::Pair(parameter) = head {
            let (tag, _) = &*parameter.borrow();
            if matches!(tag, Value::Symbol(name) if name.as_ref() == "o") {
                let fields = proper_list(head.clone())?;
                let (parameter, default) = match fields.as_slice() {
                    [_, parameter] => (parameter, Value::Nil),
                    [_, parameter, default] => (parameter, default.clone()),
                    _ => return Err("invalid optional parameter".into()),
                };
                let value = if matches!(values, Value::Nil) {
                    self.eval(default, bindings, depth)?
                } else {
                    actual.0
                };
                self.bind_parameters(parameter, &value, bindings, depth)?;
                return self.bind_parameters(tail, &actual.1, bindings, depth);
            }
        }
        if matches!(values, Value::Nil) {
            return Err("argument does not match parameter pattern".into());
        }
        self.bind_parameters(head, &actual.0, bindings, depth)?;
        self.bind_parameters(tail, &actual.1, bindings, depth)
    }

    fn call(&mut self, callable: Value, arguments: Vec<Value>, lexical: &Bindings, next: usize) -> Result<Value> {
        match callable {
            Value::Primitive(primitive) => primitive.call(&arguments),
            Value::Closure(closure) => {
                let mut bindings = closure.lexical.clone();
                let values = Value::list(arguments.into_iter(), Value::Nil);
                self.bind_parameters(&closure.parameters, &values, &mut bindings, next)?;
                let result = self.eval(closure.body.clone(), &bindings, next)?;
                if closure.transformer {
                    return self.eval(result, lexical, next);
                }
                Ok(result)
            }
            _ => Err("expected a callable value".into()),
        }
    }
}
