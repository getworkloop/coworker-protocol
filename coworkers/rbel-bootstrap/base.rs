//! Rust-side Bel execution: primitive registration, special forms, and calls.
//!
//! The reader in bootstrap.rs installs the Bel reader and evaluator. After
//! startup, Bel handles ordinary document syntax and evaluation. The Rust evaluator runs the
//! startup forms and the closures that implement the Bel evaluator.

use super::{
    entry, identical, list, proper_list, symbol, value_for,
    Bindings, Closure, Document, Evaluator, Primitive, Rc, Result, Scope, Value,
};

pub(super) struct Program {
    revision: u64,
    instructions: Vec<Instr>,
}

enum Instr {
    Eval(Value),
    HostCall,
    Branch { yes: Value, no: Value },
}

enum Step {
    Done(Value),
    Eval(Value),
    Call(Value, Vec<Value>),
}

impl Program {
    fn compile(body: &Value, revision: u64) -> Option<Self> {
        let Value::Pair(root) = body else { return None };
        let (operator, mut tail) = root.borrow().clone();
        let Value::Symbol(name) = operator else { return None };
        let arity = match name.as_ref() {
            "rbel-host-call" => 2,
            "rbel-branch" => 3,
            _ => return None,
        };

        let mut syntax = vec![Rc::clone(root)];
        let mut operands = Vec::with_capacity(arity);
        // The arity bounds traversal even if the input is a cyclic list.
        for _ in 0..arity {
            let Value::Pair(pair) = tail else { return None };
            let (operand, remaining) = pair.borrow().clone();
            operands.push(operand);
            syntax.push(pair);
            tail = remaining;
        }
        if !matches!(tail, Value::Nil) {
            return None;
        }
        let instructions = match operands.as_slice() {
            [function, arguments] => vec![
                Instr::Eval(function.clone()), Instr::Eval(arguments.clone()), Instr::HostCall,
            ],
            [test, yes, no] => vec![
                Instr::Eval(test.clone()), Instr::Branch { yes: yes.clone(), no: no.clone() },
            ],
            _ => unreachable!(),
        };
        for pair in syntax {
            pair.compiled_syntax.set(true);
        }
        Some(Self { revision, instructions })
    }

    fn run(&self, evaluator: &mut Evaluator, lexical: &Scope, depth: usize) -> Result<Step> {
        if depth >= 2048 {
            return Err("bootstrap evaluation depth exceeded".into());
        }
        // Both supported forms need at most two operands.
        let mut stack = [Value::Nil, Value::Nil];
        let mut len = 0;
        for instruction in &self.instructions {
            match instruction {
                Instr::Eval(form) => {
                    stack[len] = evaluator.eval(form.clone(), lexical, depth + 1)?;
                    len += 1;
                }
                Instr::HostCall => {
                    let [function, arguments] = stack;
                    return Ok(Step::Call(function, proper_list(arguments)?));
                }
                Instr::Branch { yes, no } => {
                    let form = if matches!(stack[0], Value::Nil) { no } else { yes };
                    return Ok(Step::Eval(form.clone()));
                }
            }
        }
        unreachable!("compiled closure must end in a result-producing instruction")
    }
}

impl Primitive {
    fn call(self, evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
        if self == Self::Load {
            let [reference] = args else { return Err("load expects one path string".into()) };
            let reference = proper_list(reference.clone())?.into_iter().map(|value| match value {
                Value::Character(character) => Ok(character),
                _ => Err("load expects a path string".into()),
            }).collect::<Result<String>>()?;
            let source = evaluator.document.resolve(&reference, evaluator.origin.as_deref())?;
            evaluator.evaluate_source(source)?;
            return Ok(Value::Nil);
        }
        if self == Self::ReplHost {
            return super::super::document_repl::host(evaluator, args);
        }
        let arity = match self {
            Self::Type | Self::Car | Self::Cdr | Self::Error => 1,
            Self::Id | Self::Join | Self::Xdr | Self::BindHost => 2,
            Self::Load | Self::ReplHost => unreachable!(),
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
                Value::Pair(_) | Value::Closure(_) | Value::Primitive(_) => "pair",
            }))),
            Self::Car | Self::Cdr => match first {
                Value::Nil => Ok(Value::Nil),
                Value::Pair(pair) => {
                    let pair = pair.borrow();
                    Ok(if self == Self::Car { pair.0.clone() } else { pair.1.clone() })
                }
                _ => Err("expected a pair".into()),
            },
            Self::Xdr => {
                let Value::Pair(pair) = first else { return Err("expected a pair".into()) };
                pair.borrow_mut().1 = second.clone();
                if pair.compiled_syntax.get() {
                    evaluator.syntax_revision += 1;
                }
                evaluator.expansion_revision += 1;
                Ok(second.clone())
            }
            Self::BindHost => {
                let [Value::Symbol(name), value] = args else {
                    return Err("rbel-bind expects a symbol and a value".into());
                };
                evaluator.globals.insert(name.clone(), value.clone());
                evaluator.expansion_revision += 1;
                Ok(value.clone())
            }
            Self::Error => Err(first.to_string()),
            Self::Join => Ok(Value::list([first.clone()].into_iter(), second.clone())),
            Self::Load | Self::ReplHost => unreachable!(),
        }
    }
}

impl Evaluator {
    pub(super) fn bootstrap(document: Document) -> Result<Self> {
        let mut globals = Bindings::new();
        let mut primitives = Vec::new();
        let mut public = Vec::new();
        for (name, primitive) in [
            ("id", Primitive::Id), ("type", Primitive::Type), ("join", Primitive::Join),
            ("car", Primitive::Car), ("cdr", Primitive::Cdr), ("err", Primitive::Error),
            ("load", Primitive::Load), ("xdr", Primitive::Xdr),
        ] {
            globals.insert(Rc::from(name), Value::Primitive(primitive));
            primitives.push(entry(symbol(name), Value::Primitive(primitive)));
            public.push(entry(symbol(name), list([symbol("lit"), symbol("prim"), symbol(name)])));
        }
        for name in ["t", "o", "apply"] {
            globals.insert(Rc::from(name), symbol(name));
            public.push(entry(symbol(name), symbol(name)));
        }
        // Live continuation frames and lexical variables keep these identities across loads.
        for name in ["smark", "vmark"] {
            globals.insert(Rc::from(name), entry(Value::Nil, Value::Nil));
        }
        globals.insert(Rc::from("rbel-bind"), Value::Primitive(Primitive::BindHost));
        globals.insert(Rc::from("bootstrap-primitives"), list(primitives));
        globals.insert(Rc::from("globe"), list(public));
        let mut evaluator = Self { globals, document, origin: None, block_kind: None, loaded_output: Vec::new(), expansion_revision: 0, syntax_revision: 0 };
        super::super::document::load_bootstrap_bindings(&mut evaluator)
            .expect("bundled bootstrap bindings evaluate");
        for source in [
            include_str!("../../areas/rbel/bootstrap-control.bel"),
            include_str!("../../areas/rbel/bootstrap-fences.bel"),
        ] {
            super::super::document::read_forms(
                source,
                None,
                |form| evaluator.runtime_form(form).map(Some),
            ).expect("bundled bootstrap forms evaluate");
        }
        evaluator.start_bel()?;
        evaluator.install_reader()?;
        super::super::document::install_block_evaluator(&mut evaluator)?;
        Ok(evaluator)
    }

    pub(super) fn eval(&mut self, form: Value, lexical: &Scope, depth: usize) -> Result<Value> {
        self.run_step(Step::Eval(form), lexical, depth)
    }

    fn eval_step(&mut self, mut form: Value, lexical: &Scope, depth: usize) -> Result<Step> {
        loop {
            if depth >= 2048 {
                return Err("bootstrap evaluation depth exceeded".into());
            }
            let Value::Pair(pair) = form else {
                return match form {
                    Value::Symbol(name) => lexical.locals.get(&name).cloned()
                        .or_else(|| self.globals.get(&name).cloned())
                        .ok_or_else(|| format!("unbound symbol: {name}")),
                    value => Ok(value),
                }.map(Step::Done);
            };
            let (operator, operands) = pair.borrow().clone();
            if matches!(&operator, Value::Symbol(name) if name.as_ref() == "lit") {
                return Ok(Step::Done(Value::Pair(pair)));
            }
            let operands = proper_list(operands)?;
            if matches!(operator, Value::Character(_)) && operands.iter().all(|v| matches!(v, Value::Character(_))) {
                return Ok(Step::Done(Value::Pair(pair)));
            }
            let next = depth + 1;
            if let Value::Symbol(name) = &operator {
                match (name.as_ref(), operands.as_slice()) {
                    ("rbel-at-source", [source_form, body]) => {
                        let source_form = self.eval(source_form.clone(), lexical, next)?;
                        let origin = match source_form { Value::Pair(pair) => pair.source.clone(), _ => None };
                        return self.at_source(origin, |evaluator| evaluator.eval(body.clone(), lexical, next)).map(Step::Done);
                    }
                    ("rbel-host-call", [function, arguments]) => {
                        let function = self.eval(function.clone(), lexical, next)?;
                        let arguments = proper_list(self.eval(arguments.clone(), lexical, next)?)?;
                        return Ok(Step::Call(function, arguments));
                    }
                    ("rbel-branch", [test, yes, no]) => {
                        let test = self.eval(test.clone(), lexical, next)?;
                        form = if matches!(test, Value::Nil) { no.clone() } else { yes.clone() };
                        continue;
                    }
                    ("rbel-closure", [parameters, body]) => {
                        return Ok(Step::Done(Value::Closure(Rc::new(Closure {
                            parameters: parameters.clone(),
                            body: body.clone(),
                            program: Program::compile(body, self.syntax_revision),
                            lexical: lexical.clone(),
                        }))));
                    }
                    ("rbel-closure", _) => {
                        return Err(format!("invalid {name} form"));
                    }
                    _ => {}
                }
            }

            let callable = self.eval(operator, lexical, next)?;
            if matches!(&callable, Value::Pair(_)) {
                let fields = proper_list(callable.clone())?;
                if let [_, Value::Symbol(tag), transformer] = fields.as_slice() {
                    if tag.as_ref() == "static-mac" {
                        let cached = pair.host_expansion.borrow().clone();
                        form = match cached {
                            Some((revision, previous, expansion))
                                if revision == self.expansion_revision && identical(&previous, &callable) => expansion,
                            _ => {
                                let expansion = self.call(transformer.clone(), operands, lexical, next)?;
                                pair.host_expansion.replace(Some((self.expansion_revision, callable, expansion.clone())));
                                expansion
                            }
                        };
                        continue;
                    }
                    if tag.as_ref() == "mac" {
                        return Ok(Step::Call(callable, operands));
                    }
                }
            }
            let arguments = match &callable {
                Value::Closure(_) | Value::Primitive(_) | Value::Pair(_) => operands
                    .into_iter()
                    .map(|form| self.eval(form, lexical, next))
                    .collect::<Result<Vec<_>>>()?,
                _ => return Err("expected a callable value".into()),
            };
            return Ok(Step::Call(callable, arguments));
        }
    }

    fn bind_parameters(mut parameters: Value, mut arguments: Value, bindings: &mut Scope) -> Result<()> {
        while let Value::Pair(parameter) = parameters {
            let (name, remaining) = parameter.borrow().clone();
            let Value::Symbol(name) = name else {
                return Err("bootstrap parameter must be a symbol".into());
            };
            let Value::Pair(argument) = arguments else {
                return Err("not enough bootstrap arguments".into());
            };
            let (value, tail) = argument.borrow().clone();
            bindings.locals.insert(name, value);
            parameters = remaining;
            arguments = tail;
        }
        match parameters {
            Value::Symbol(rest) => {
                bindings.locals.insert(rest, arguments);
                Ok(())
            }
            Value::Nil if matches!(arguments, Value::Nil) => Ok(()),
            _ => Err("invalid bootstrap argument list".into()),
        }
    }

    pub(crate) fn call(&mut self, callable: Value, arguments: Vec<Value>, lexical: &Scope, depth: usize) -> Result<Value> {
        self.run_step(Step::Call(callable, arguments), lexical, depth)
    }

    fn run_step(&mut self, mut step: Step, lexical: &Scope, depth: usize) -> Result<Value> {
        let mut scope = std::borrow::Cow::Borrowed(lexical);
        loop {
            step = match step {
                Step::Done(value) => return Ok(value),
                Step::Eval(form) => self.eval_step(form, &scope, depth)?,
                Step::Call(Value::Primitive(primitive), arguments) => {
                    return primitive.call(self, &arguments);
                }
                Step::Call(callable @ Value::Pair(_), arguments) => {
                    let fields = proper_list(callable)?;
                    let [Value::Symbol(lit), Value::Symbol(tag), value] = fields.as_slice() else {
                        return Err("expected a callable value".into());
                    };
                    match (lit.as_ref(), tag.as_ref()) {
                        ("lit", "prim") => {
                            let primitive = value_for(value, self.globals["bootstrap-primitives"].clone())
                                .ok_or("unsupported Bel primitive")?;
                            Step::Call(primitive, arguments)
                        }
                        ("lit", "mac") => {
                            Step::Eval(self.call(value.clone(), arguments, &scope, depth + 1)?)
                        }
                        _ => return Err("expected a callable value".into()),
                    }
                }
                Step::Call(Value::Closure(closure), arguments) => {
                    let mut bindings = closure.lexical.clone();
                    let values = Value::list(arguments.into_iter(), Value::Nil);
                    Self::bind_parameters(closure.parameters.clone(), values, &mut bindings)?;
                    scope = std::borrow::Cow::Owned(bindings);
                    match &closure.program {
                        Some(program) if program.revision == self.syntax_revision => {
                            program.run(self, &scope, depth)?
                        }
                        _ => Step::Eval(closure.body.clone()),
                    }
                }
                Step::Call(_, _) => return Err("expected a callable value".into()),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reader;

    #[test]
    fn closure_observes_mutated_body() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let lexical = Scope::default();
        let body = Reader::new("(rbel-branch t (lit . before) (lit . after))")
            .read_one().unwrap();
        let closure = evaluator.runtime_form(list([
            symbol("rbel-closure"), Value::Nil, body.clone(),
        ])).unwrap();
        let Value::Closure(compiled) = &closure else { panic!("expected closure") };
        assert!(compiled.program.is_some());
        assert_eq!(
            evaluator.call(closure.clone(), vec![], &lexical, 0).unwrap().to_string(),
            "(lit . before)",
        );
        let operands = Reader::new("(nil (lit . before) (lit . after))")
            .read_one().unwrap();
        Primitive::Xdr.call(&mut evaluator, &[body, operands]).unwrap();
        assert_eq!(
            evaluator.call(closure, vec![], &lexical, 0).unwrap().to_string(),
            "(lit . after)",
        );
    }

}
