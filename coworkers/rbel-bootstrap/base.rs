//! Rust-side Bel execution: primitive registration, special forms, and calls.
//!
//! The reader in bootstrap.rs installs the Bel reader and evaluator. After
//! startup, Bel handles ordinary document syntax and evaluation. The Rust evaluator runs the
//! startup forms and the closures that implement the Bel evaluator.

use super::{
    entry, identical, list, proper_list, symbol, value_for,
    Bindings, Closure, Document, Evaluator, Primitive, Rc, Result, Scope, Value,
};

use super::super::{source::Source, Pair};

pub(super) struct Program {
    pub(super) revision: u64,
    pub(super) form: ControlForm,
}

#[derive(Clone)]
pub(super) enum ControlForm {
    HostCall { function: Value, arguments: Value },
    Branch { test: Value, yes: Value, no: Value },
}

enum Step {
    Done(Value),
    Eval(Value),
    Call(Value, Vec<Value>),
}

enum Continuation {
    Operator { syntax: Rc<Pair>, operands: Vec<Value> },
    Arguments {
        callable: Value,
        pending: std::vec::IntoIter<Value>,
        evaluated: Vec<Value>,
    },
    Branch { yes: Value, no: Value },
    HostFunction { arguments: Value },
    HostArguments { callable: Value },
    Expansion { syntax: Rc<Pair>, callable: Value },
    Macro,
    Source { body: Value },
    RestoreSource(Option<Rc<Source>>),
}

struct Frame {
    continuation: Continuation,
    scope: Rc<Scope>,
    depth: usize,
}

struct Machine {
    frames: Vec<Frame>,
    scope: Rc<Scope>,
    depth: usize,
}

impl Machine {
    fn await_step(&mut self, step: Step, continuation: Continuation) -> Step {
        self.frames.push(Frame {
            continuation,
            scope: self.scope.clone(),
            depth: self.depth,
        });
        self.depth += 1;
        step
    }
}

impl ControlForm {
    fn start(self, machine: &mut Machine) -> Step {
        match self {
            Self::HostCall { function, arguments } => machine.await_step(
                Step::Eval(function), Continuation::HostFunction { arguments },
            ),
            Self::Branch { test, yes, no } => machine.await_step(
                Step::Eval(test), Continuation::Branch { yes, no },
            ),
        }
    }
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
        let form = match (name.as_ref(), operands.as_slice()) {
            ("rbel-host-call", [function, arguments]) => ControlForm::HostCall {
                function: function.clone(), arguments: arguments.clone(),
            },
            ("rbel-branch", [test, yes, no]) => ControlForm::Branch {
                test: test.clone(), yes: yes.clone(), no: no.clone(),
            },
            _ => unreachable!(),
        };
        for pair in syntax {
            pair.compiled_syntax.set(true);
        }
        Some(Self { revision, form })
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
    pub(in super::super) fn bootstrap_core(document: Document) -> Result<Self> {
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
        let mut evaluator = Self { globals, document, origin: None, block_kind: None, loaded_output: Vec::new(), expansion_revision: 0, syntax_revision: 0, primitive_resolution: (0, Bindings::new()) };
        for source in [
            include_str!("../../areas/rbel/bootstrap-core.bel"),
            include_str!("../../areas/rbel/bootstrap-control.bel"),
            include_str!("../../areas/rbel/bootstrap-fences.bel"),
        ] {
            super::super::document::read_forms(
                source,
                None,
                |form| evaluator.runtime_form(form).map(Some),
            ).expect("bundled bootstrap forms evaluate");
        }
        Ok(evaluator)
    }

    pub(super) fn bootstrap(document: Document) -> Result<Self> {
        let mut evaluator = Self::bootstrap_core(document)?;
        evaluator.start_bel()?;
        evaluator.install_reader()?;
        super::super::document::install_runtime_blocks(&mut evaluator, "rbel.rbel.md")?;
        Ok(evaluator)
    }

    pub(super) fn eval(&mut self, form: Value, lexical: &Scope, depth: usize) -> Result<Value> {
        self.run_step(Step::Eval(form), lexical, depth)
    }

    fn resolve_primitive(&mut self, value: &Value) -> Option<Value> {
        let Value::Symbol(name) = value else {
            return value_for(value, self.globals["bootstrap-primitives"].clone());
        };
        let (revision, bindings) = &mut self.primitive_resolution;
        if *revision != self.expansion_revision {
            *revision = self.expansion_revision;
            bindings.clear();
        }
        if let Some(callable) = bindings.get(name) {
            return Some(callable.clone());
        }
        let callable = value_for(value, self.globals["bootstrap-primitives"].clone())?;
        bindings.insert(name.clone(), callable.clone());
        Some(callable)
    }

    fn lookup_symbol(&self, scope: &Scope, name: &str) -> Result<Value> {
        scope.locals.get(name).cloned()
            .or_else(|| self.globals.get(name).cloned())
            .ok_or_else(|| format!("unbound symbol: {name}"))
    }

    fn next_argument(
        &self,
        machine: &mut Machine,
        callable: Value,
        mut pending: std::vec::IntoIter<Value>,
        mut evaluated: Vec<Value>,
    ) -> Result<Step> {
        while let Some(form) = pending.next() {
            if machine.depth + 1 >= 2048 {
                return Err("bootstrap evaluation depth exceeded".into());
            }
            let value = match form {
                Value::Symbol(name) => self.lookup_symbol(&machine.scope, &name)?,
                Value::Pair(ref pair) if !matches!(&pair.borrow().0,
                    Value::Symbol(tag) if tag.as_ref() == "lit") =>
                {
                    return Ok(machine.await_step(
                        Step::Eval(form),
                        Continuation::Arguments { callable, pending, evaluated },
                    ));
                }
                value => value,
            };
            evaluated.push(value);
        }
        Ok(Step::Call(callable, evaluated))
    }

    fn eval_step(&mut self, form: Value, machine: &mut Machine) -> Result<Step> {
        if machine.depth >= 2048 {
            return Err("bootstrap evaluation depth exceeded".into());
        }
        let Value::Pair(pair) = form else {
            return match form {
                Value::Symbol(name) => self.lookup_symbol(&machine.scope, &name),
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
        if let Value::Symbol(name) = &operator {
            match (name.as_ref(), operands.as_slice()) {
                ("rbel-at-source", [source, body]) => return Ok(machine.await_step(
                    Step::Eval(source.clone()), Continuation::Source { body: body.clone() },
                )),
                ("rbel-host-call", [function, arguments]) => return Ok(ControlForm::HostCall {
                    function: function.clone(), arguments: arguments.clone(),
                }.start(machine)),
                ("rbel-branch", [test, yes, no]) => return Ok(ControlForm::Branch {
                    test: test.clone(), yes: yes.clone(), no: no.clone(),
                }.start(machine)),
                ("rbel-closure", [parameters, body]) => {
                    return Ok(Step::Done(Value::Closure(Rc::new(Closure {
                        parameters: parameters.clone(),
                        body: body.clone(),
                        program: Program::compile(body, self.syntax_revision),
                        lexical: (*machine.scope).clone(),
                    }))));
                }
                ("rbel-closure", _) => return Err(format!("invalid {name} form")),
                _ => {}
            }
        }
        Ok(machine.await_step(
            Step::Eval(operator), Continuation::Operator { syntax: pair, operands },
        ))
    }

    fn apply_operator(
        &mut self,
        machine: &mut Machine,
        callable: Value,
        syntax: Rc<Pair>,
        operands: Vec<Value>,
    ) -> Result<Step> {
        match &callable {
            Value::Pair(_) => {
                let fields = proper_list(callable.clone())?;
                if let [_, Value::Symbol(tag), transformer] = fields.as_slice() {
                    match tag.as_ref() {
                        "static-mac" => {
                            if let Some((revision, previous, expansion)) = &*syntax.host_expansion.borrow() {
                                if *revision == self.expansion_revision && identical(previous, &callable) {
                                    return Ok(Step::Eval(expansion.clone()));
                                }
                            }
                            return Ok(machine.await_step(
                                Step::Call(transformer.clone(), operands),
                                Continuation::Expansion { syntax, callable },
                            ));
                        }
                        "mac" => return Ok(Step::Call(callable, operands)),
                        _ => {}
                    }
                }
            }
            Value::Closure(_) | Value::Primitive(_) => {}
            _ => return Err("expected a callable value".into()),
        }
        let evaluated = Vec::with_capacity(operands.len());
        self.next_argument(machine, callable, operands.into_iter(), evaluated)
    }

    fn resume(&mut self, machine: &mut Machine, next: Continuation, value: Value) -> Result<Step> {
        Ok(match next {
            Continuation::Operator { syntax, operands } => {
                return self.apply_operator(machine, value, syntax, operands);
            }
            Continuation::Arguments { callable, pending, mut evaluated } => {
                evaluated.push(value);
                self.next_argument(machine, callable, pending, evaluated)?
            }
            Continuation::Branch { yes, no } => {
                Step::Eval(if matches!(value, Value::Nil) { no } else { yes })
            }
            Continuation::HostFunction { arguments } => machine.await_step(
                Step::Eval(arguments), Continuation::HostArguments { callable: value },
            ),
            Continuation::HostArguments { callable } => Step::Call(callable, proper_list(value)?),
            Continuation::Expansion { syntax, callable } => {
                syntax.host_expansion.replace(Some((self.expansion_revision, callable, value.clone())));
                Step::Eval(value)
            }
            Continuation::Macro => Step::Eval(value),
            Continuation::Source { body } => {
                let origin = match value { Value::Pair(pair) => pair.source.clone(), _ => None };
                let previous = self.origin.clone();
                if let Some(origin) = origin {
                    self.origin = Some(origin);
                }
                machine.await_step(Step::Eval(body), Continuation::RestoreSource(previous))
            }
            Continuation::RestoreSource(previous) => {
                self.origin = previous;
                Step::Done(value)
            }
        })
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

    fn run_step(&mut self, step: Step, lexical: &Scope, depth: usize) -> Result<Value> {
        let origin = self.origin.clone();
        let result = self.run_machine(step, Machine {
            frames: Vec::new(),
            scope: Rc::new(lexical.clone()),
            depth,
        });
        // Errors can skip pending source restoration frames.
        self.origin = origin;
        result
    }

    fn run_machine(&mut self, mut step: Step, mut machine: Machine) -> Result<Value> {
        loop {
            step = match step {
                Step::Done(value) => {
                    let Some(frame) = machine.frames.pop() else { return Ok(value) };
                    machine.scope = frame.scope;
                    machine.depth = frame.depth;
                    self.resume(&mut machine, frame.continuation, value)?
                }
                Step::Eval(form) => self.eval_step(form, &mut machine)?,
                Step::Call(Value::Primitive(primitive), arguments) => {
                    Step::Done(primitive.call(self, &arguments)?)
                }
                Step::Call(callable @ Value::Pair(_), arguments) => {
                    let fields = proper_list(callable)?;
                    let [Value::Symbol(lit), Value::Symbol(tag), value] = fields.as_slice() else {
                        return Err("expected a callable value".into());
                    };
                    match (lit.as_ref(), tag.as_ref()) {
                        ("lit", "prim") => {
                            let primitive = self.resolve_primitive(value)
                                .ok_or("unsupported Bel primitive")?;
                            Step::Call(primitive, arguments)
                        }
                        ("lit", "mac") => machine.await_step(
                            Step::Call(value.clone(), arguments), Continuation::Macro,
                        ),
                        _ => return Err("expected a callable value".into()),
                    }
                }
                Step::Call(Value::Closure(closure), arguments) => {
                    let mut bindings = closure.lexical.clone();
                    let values = Value::list(arguments.into_iter(), Value::Nil);
                    Self::bind_parameters(closure.parameters.clone(), values, &mut bindings)?;
                    machine.scope = Rc::new(bindings);
                    match &closure.program {
                        Some(program) if program.revision == self.syntax_revision => {
                            if machine.depth >= 2048 {
                                return Err("bootstrap evaluation depth exceeded".into());
                            }
                            program.form.clone().start(&mut machine)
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
    fn nested_arguments_use_evaluator_frames() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(
            "(rbel-closure (self items)
               (rbel-branch items (id t (self self (cdr items))) t))",
        ).read_one().unwrap();
        let callable = evaluator.runtime_form(form).unwrap();
        let items = list(vec![Value::Nil; 384]);
        let result = evaluator.call(
            callable.clone(), vec![callable, items], &Scope::default(), 0,
        ).unwrap();
        assert!(identical(&result, &symbol("t")));
    }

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
