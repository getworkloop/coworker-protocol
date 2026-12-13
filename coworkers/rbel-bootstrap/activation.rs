//! Run a closed procedure in fresh slots up to its return. Neither plans nor
//! argument data survive the call. An unsupported *selected* expression exits
//! to public Bel before any writes become visible. No instruction can expose a
//! lexical cell, run an unknown callback, capture control or modify public data.
use super::*;

#[path = "cursor_slots.rs"]
mod cursor_slots;

#[path = "call_group.rs"]
mod call_group;

#[cfg(test)]
thread_local! {
    static THROUGH_WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static COMPLETED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TRACE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn label(form: &Value) -> String {
    match form {
        Value::Pair(pair) => match &pair.borrow().0 {
            Value::Symbol(name) => format!("({name} ...)"),
            _ => "non-symbol operator".to_owned(),
        },
        Value::Symbol(name) => name.to_string(),
        _ => form.type_name().to_owned(),
    }
}

// All syntax walks have small independent bounds, including on cyclic forms.
fn parts(mut value: Value) -> Option<Vec<Value>> {
    let mut result = Vec::new();
    while let Value::Pair(pair) = value {
        if result.len() == 16 { return None; }
        let fields = pair.borrow();
        result.push(fields.0.clone());
        value = fields.1.clone();
    }
    matches!(value, Value::Nil).then_some(result)
}

fn head(form: &Value, operators: &[&str]) -> bool {
    matches!(form, Value::Pair(pair)
        if matches!(&pair.borrow().0, Value::Symbol(name) if operators.contains(&name.as_ref())))
}

// Leave small projections, typed traversals, rest patterns and existing
// compiled regions alone. Look only at syntax, never at the unread argument.
enum Entry { Procedure, ThroughWrite }

fn candidate(body: &Value) -> Option<Entry> {
    let body = if head(body, &["rbel/source-body"]) {
        let [_, _, expression] = fields(body)?;
        expression
    } else { body.clone() };
    let Value::Pair(pair) = &body else { return None };
    let fields = pair.borrow();
    let Value::Symbol(op) = &fields.0 else { return None };
    match op.as_ref() {
        "do" | "let" | "withs" => {
            let args = parts(fields.1.clone())?;
            if args.iter().any(|form| head(form, &["while", "set"]))
                || (op.as_ref() == "do" && args.len() >= 3 && head(&args[0], &["if"]))
            {
                return Some(Entry::Procedure);
            }
            // A let/if wrapper can finish at its child's assignment.
            // Demand a unary call on the bound value in a terminal arm.
            let [Value::Symbol(local), Value::Pair(_), branch] = args.as_slice() else { return None };
            if op.as_ref() != "let" { return None; }
            let [Value::Symbol(test), _, yes, no] = base::fields(branch)? else { return None };
            if test.as_ref() != "if" { return None; }
            [yes, no].iter().any(|arm| matches!(base::fields(arm),
                Some([Value::Symbol(_), Value::Symbol(parameter)]) if &parameter == local))
                .then_some(Entry::ThroughWrite)
        }
        _ => None,
    }
}

// A unary procedure on a very short text can pay for the complete
// speculative setup and still decline at its first loop test. Use the
// ordinary call in that case. Never walk more than the first two cells.
fn short_text_argument(args: &Value) -> bool {
    let Value::Pair(args) = args else { return false };
    let args = args.borrow();
    let (Value::Pair(first), Value::Nil) = &*args else { return false };
    let first = first.borrow();
    if !matches!(first.0, Value::Character(_)) { return false; }
    match &first.1 {
        Value::Nil => true,
        Value::Pair(second) => matches!(&*second.borrow(), (Value::Character(_), Value::Nil)),
        _ => false,
    }
}

fn local(value: &Value) -> Option<Rc<str>> {
    let name = variable(value)?;
    // Names emitted by the transformers must also be unshadowed.
    (!matches!(name.as_ref(), "withs" | "while" | "and" | "rbel/assign" | "globe"))
        .then_some(name)
}

struct Procedure {
    required: usize,
    arity: usize,
    body: Code,
}

enum Code {
    Exit { #[cfg(test)] form: String },
    Constant(Value),
    Read(usize),
    Write(usize, Box<Code>),
    Sequence(Vec<Code>),
    Branch(Vec<Code>),
    Logical(bool, Vec<Code>),
    Bind(bool, Box<Code>, Box<Code>),
    While(Box<Code>, Box<Code>),
    Primitive(Primitive, Vec<Code>),
    List(Vec<Code>),
    Cursor(Box<CursorLoop>, Vec<Rc<str>>, usize, usize),
    Bridge(bool, Value, Vec<Code>),
    Prefix(bool, Value, Vec<Code>),
    Traversal(Value, Vec<Code>),
    Call(Value, Vec<Code>),
    Projection(Value, Vec<Code>),
}

// A call with leaf arguments uses a direct handoff. With a pending call,
// reading a later variable or binding a nested result can instead expose
// the evaluator's lookup and literal dispatch. Keep that route unless a
// later assignment expires it. Ordinary projections each consume their
// own leaf operands, without a suspended argument in their own frame.
fn direct_operands(args: &[Code]) -> bool {
    let leaf = |item: &Code| matches!(item, Code::Read(_) | Code::Constant(_));
    args.iter().all(leaf) || args.iter().all(|item| match item {
        Code::Primitive(_, inputs) | Code::Bridge(_, _, inputs) => inputs.iter().all(leaf),
        _ => false,
    })
}

struct Activation<'a> {
    e: &'a mut Evaluator,
    globe: &'a Value,
    stack: &'a Value,
    projecting: bool,
    assigning: bool,
    skipped_dispatch: bool,
    skipped_primitive: bool,
    procedures: HashMap<*const crate::Pair, Rc<Procedure>>,
    before_writer: bool,
    text: Option<Value>,
    syntax_left: usize,
    steps: usize,
    writes: usize,
    iterations: usize,
}

impl Evaluator {
    pub(in crate::eval) fn fold_activation(
        &mut self, source: &Value, args: &Value, stack: &Value, globe: &Value,
    ) -> Option<Value> {
        let [_, _, captured, params, body] = fields(source)?;
        if !matches!(captured, Value::Nil) {
            return self.project_callback(source, args, stack, globe);
        }
        if !matches!(params, Value::Pair(ref p) if matches!(p.borrow().0, Value::Symbol(_))) {
            return None;
        }
        let through = matches!(candidate(&body)?, Entry::ThroughWrite);
        // A shared private expansion can change an omitted lookup or
        // statement before the first assignment or at a pending revision.
        if short_text_argument(args) || !self.private_controls_current() { return None; }
        if !self.region_sources_current()
            || !self.stable_embedded_printer_spelling() || !self.library_definitions_current()
            || !identical(globe, self.globals.get("globe")?)
            || !self.library.matches(globe) || !self.library.cursor.matches(globe)
            || !identical(self.library.cursor.expected.get("vmark")?, self.globals.get("vmark")?)
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
            || base::function_observer::active()
        {
            return None;
        }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        let args = parts(args.clone())?;
        let (answer, revision, _iterations) = self.with_expansion_history(|e| {
            let mut activation = Activation {
                e, globe, stack, projecting: false, assigning: false, skipped_dispatch: false,
                skipped_primitive: false, procedures: HashMap::new(),
                before_writer: false, text: None, syntax_left: 512, steps: 131072, writes: 0, iterations: 0,
            };
            let answer = activation.invoke(source, args, 32, through);
            #[cfg(test)]
            if TRACE.get() && answer.is_none() {
                eprintln!("activation {} declined after {} procedures, {} iterations and {} pending writes",
                    label(&body), activation.procedures.len(), activation.iterations, activation.writes);
            }
            // Ordinary control dispatch can leave shared expansions hot.
            // Only a later write expires those entries. Otherwise run the
            // original public call, including its final, failing loop test.
            if activation.writes == 0 || activation.skipped_dispatch || activation.skipped_primitive {
                return None;
            }
            let revision = activation.e.expansion_revision.checked_add(activation.writes as u64)?;
            Some((answer?, revision, activation.iterations))
        })?;
        // Each write already ran exactly once on a private cell. Only the
        // final revision and cache fills survive a successful activation.
        self.expansion_revision = revision;
        #[cfg(test)] {
            ITERATIONS.set(ITERATIONS.get() + _iterations);
            COMPLETED.set(COMPLETED.get() + 1);
            if through { THROUGH_WRITES.set(THROUGH_WRITES.get() + 1); }
        }
        Some(answer)
    }
}

fn plain_atom_or_text(value: &Value) -> bool {
    match value {
        Value::Symbol(_) | Value::Character(_) | Value::Nil => true,
        Value::Pair(_) => closure_regions::bounded_list(value.clone(), 64)
            .is_some_and(|text| text.iter().all(|ch| matches!(ch, Value::Character(_)))),
        _ => false,
    }
}

// With a mixed call the ordinary evaluator puts each unevaluated
// operand above the argument future. A symbol or character on top
// makes no_location decline. Even a bare local can then fill the
// private vref sites. Only allow a call under that continuation if
// all its arguments are leaves and its initial let establishes a
// source frame before any read in the callee. The leaf schedule is
// checked again below, since that call cannot take the leaf shortcut.
fn projection_operands(args: &[Code]) -> Option<()> {
    if args.len() > 3 || !args.iter().all(|arg|
        matches!(arg, Code::Read(_) | Code::Constant(_) | Code::Call(..)))
    { return None; }
    for pair in args.windows(2) {
        // Other symbol constants are necessarily quoted. Strings and
        // ordinary calls also put a pair expression on top.
        if !matches!(&pair[1], Code::Read(_) | Code::Constant(Value::Character(_)))
            && !matches!(&pair[1], Code::Constant(Value::Symbol(name)) if name.as_ref() == "t")
        { continue; }
        match &pair[0] {
            Code::Constant(_) => {}
            Code::Call(source, inputs) => {
                if !inputs.iter().all(|arg| matches!(arg, Code::Read(_) | Code::Constant(_))) {
                    return None;
                }
                let [_, _, _, params, mut body] = fields(source)?;
                if head(&body, &["rbel/source-body"]) { body = fields::<3>(&body)?[2].clone(); }
                // A supplied fold could enter under a different stack.
                if !head(&body, &["let"]) || inputs.len() >= parts(params)?.len() { return None; }
            }
            _ => return None,
        }
    }
    Some(())
}

impl Evaluator {
    // A captured row callback often projects a key and computes a new
    // payload by way of several closed functions. Keep the surrounding
    // traversal and its continuation in Bel. Only execute a successful,
    // expression-only path ending in a fresh list.
    fn project_callback(
        &mut self, source: &Value, args: &Value, stack: &Value, globe: &Value,
    ) -> Option<Value> {
        let [Value::Symbol(tag), Value::Symbol(kind), env, params, mut body] =
            fields(source)? else { return None };
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
        let [pattern] = fields(&params)?;
        let [left, right] = fields(&pattern)?;
        if head(&body, &["rbel/source-body"]) { body = fields::<3>(&body)?[2].clone(); }
        let [Value::Symbol(op), _, Value::Pair(_)] = fields(&body)? else { return None };
        if op.as_ref() != "list" { return None; }
        let [row] = fields(args)?;
        let [first, second] = fields(&row)?;
        let mut names = vec![local(&left)?, local(&right)?];
        if names[0] == names[1] || !self.region_sources_current()
            || self.library.projection_seal.as_ref()?.0 != COMPILED_WRITES.get()
            || !self.stable_embedded_printer_spelling() || !self.library_definitions_current()
            || !identical(globe, self.globals.get("globe")?)
            || !self.library.matches(globe) || !self.library.cursor.matches(globe)
            || !self.public_leaf_quote || !self.direct_scope || !self.public_function_constructor
            || !self.character_guard.as_ref()?.matches(globe, stack)
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
            || base::function_observer::active()
        {
            return None;
        }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        let marker = self.globals.get("vmark")?;
        if !identical(marker, self.library.cursor.expected.get("vmark")?) { return None; }
        base::aot::projection_control_ready(self, &self.library.projection_seal.as_ref()?.1)?;
        let mut slots = vec![first, second];
        for row in closure_regions::bounded_list(env, 128)? {
            let Value::Pair(pair) = row else { return None };
            let (name, value) = pair.borrow().clone();
            if matches!(&name, Value::Pair(pair) if identical(&pair.borrow().0, marker)) { continue; }
            let name = local(&name)?;
            if !names.contains(&name) {
                names.push(name);
                slots.push(value);
            }
        }
        self.with_expansion_history(|e| {
            let mut activation = Activation {
                e, globe, stack, projecting: true, assigning: false, skipped_dispatch: false,
                skipped_primitive: false, procedures: HashMap::new(),
                before_writer: false, text: None, syntax_left: 512, steps: 4096, writes: 0, iterations: 0,
            };
            let code = activation.lower(&body, &names, 28)?;
            let Code::List(arguments) = &code else { return None };
            let [Code::Read(_), Code::Call(..)] = arguments.as_slice() else { return None };
            let result = activation.run(&code, &mut slots, 48)?;
            if activation.procedures.is_empty() || activation.writes != 0 { return None; }
            Some(result)
        })
    }
}

impl Activation<'_> {
    fn binding(&mut self, key: &Value) -> Option<Value> {
        let Value::Pair(cell) = self.e.public_cell(key, self.globe)? else { return None };
        let value = cell.borrow().1.clone();
        Some(value)
    }

    fn invoke(&mut self, source: &Value, mut slots: Vec<Value>, depth: usize, through: bool) -> Option<Value> {
        let Value::Pair(pair) = source else { return None };
        let key = Rc::as_ptr(pair);
        let procedure = if let Some(procedure) = self.procedures.get(&key) {
            procedure.clone()
        } else {
            if self.procedures.len() == 16 { return None; }
            let [Value::Symbol(tag), Value::Symbol(kind), Value::Nil, pattern, body] =
                fields(source)? else { return None };
            if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
            let mut params = parts(pattern.clone())?;
            let mut required = params.len();
            if self.projecting {
                if !self.e.character_guard.as_ref()?.rejects_region_parameters(source) { return None; }
                (params, required) = base::aot::simple_optional_names(&pattern)?;
            } else if params.iter().any(|p| matches!(p, Value::Pair(_))) {
                // Only supplied, implicit-nil optional parameters. Never
                // evaluate a default or synthesize an apply rest list.
                params = base::aot::simple_optional_names(&pattern)?.0;
            }
            let mut names = Vec::new();
            for param in &params {
                let name = local(param)?;
                if names.contains(&name) { return None; }
                names.push(name);
            }
            if !(required..=names.len()).contains(&slots.len()) { return None; }
            let procedure = Rc::new(Procedure {
                required, arity: names.len(),
                body: self.lower(&body, &names, if self.projecting { 28 } else { 16 })?,
            });
            self.procedures.insert(key, procedure.clone());
            procedure
        };
        if !(procedure.required..=procedure.arity).contains(&slots.len()) { return None; }
        if self.projecting && procedure.arity == slots.len() {
            // Honor an existing supplied path before evaluating this function
            // in slots. The ordinary call cannot reach region compilation.
            let args = list(slots.iter().cloned());
            if let Some(answer) = self.e.fold_supplied(source, &args, self.stack, self.globe) {
                return Some(answer);
            }
        }
        if slots.len() < procedure.arity { slots.resize(procedure.arity, Value::Nil); }
        self.execute(&procedure.body, &mut slots, depth, through)
    }

    fn expressions(&mut self, args: &[Value], names: &[Rc<str>], depth: usize) -> Vec<Code> {
        args.iter().map(|arg| self.lower(arg, names, depth).unwrap_or_else(|| Code::Exit {
            #[cfg(test)] form: label(arg),
        })).collect()
    }

    fn bind(
        &mut self, bindings: &[Value], body: &[Value], names: &[Rc<str>], depth: usize,
    ) -> Option<Code> {
        let depth = depth.checked_sub(1)?;
        if bindings.is_empty() {
            if body.is_empty() { return None; }
            return Some(Code::Sequence(self.expressions(body, names, depth)));
        }
        let [pattern, expression, rest @ ..] = bindings else { return None };
        let init = self.lower(expression, names, depth)?;
        let mut nested = names.to_vec();
        let unpack = matches!(pattern, Value::Pair(_));
        if unpack {
            let [a, b] = fields(pattern)?;
            let (a, b) = (local(&a)?, local(&b)?);
            if a == b { return None; }
            nested.extend([a, b]);
        } else {
            nested.push(local(pattern)?);
        }
        let next = self.bind(rest, body, &nested, depth)?;
        Some(Code::Bind(unpack, Box::new(init), Box::new(next)))
    }

    fn lower(&mut self, form: &Value, names: &[Rc<str>], depth: usize) -> Option<Code> {
        self.syntax_left = self.syntax_left.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        let pair = match form {
            Value::Nil | Value::Character(_) => return Some(Code::Constant(form.clone())),
            Value::Symbol(name) if name.as_ref() == "t" => return Some(Code::Constant(form.clone())),
            Value::Symbol(name) => {
                if let Some(slot) = names.iter().rposition(|n| n == name) { return Some(Code::Read(slot)); }
                if self.projecting || !ordinary(name) || name.as_ref() == "globe" { return None; }
                return Some(Code::Constant(self.binding(form)?));
            }
            Value::Pair(pair) => pair,
            _ => return None,
        };
        let (operator, operands) = pair.borrow().clone();
        if matches!(operator, Value::Character(_)) {
            return parts(operands)?.iter().all(|v| matches!(v, Value::Character(_)))
                .then(|| Code::Constant(form.clone()));
        }
        let Value::Symbol(name) = &operator else { return None };
        if name.as_ref() == "lit" { return Some(Code::Constant(form.clone())); }
        if names.contains(name) { return None; }
        let args = parts(operands)?;
        match (name.as_ref(), args.as_slice()) {
            ("rbel/source-body", [_, body]) => return self.lower(body, names, depth),
            ("if", _) => return Some(Code::Branch(self.expressions(&args, names, depth))),
            ("quote", [constant]) if self.projecting => return Some(Code::Constant(constant.clone())),
            _ => {}
        }
        let public = self.e.library.all.expected.get("forms")?;
        if !matches!(base::aot::live_association(&operator, public.clone())?, Value::Nil) {
            return None;
        }
        let handler = base::aot::live_association(&operator, self.e.globals.get("forms")?.clone())?;
        if let Value::Pair(entry) = handler {
            // bootstrap-and is a private special form. It precedes macro
            // dispatch and returns the first nil or the actual last operand.
            if name.as_ref() != "and" || args.is_empty()
                || !identical(&entry.borrow().1, self.e.globals.get("bootstrap-and")?) {
                return None;
            }
            return Some(Code::Logical(true, self.expressions(&args, names, depth)));
        }
        let protected = self.e.library.all.expected.contains_key(name)
            || self.e.library.cursor.expected.contains_key(name);
        if protected {
            match (name.as_ref(), args.as_slice()) {
                ("get" | "=", [_, _]) if self.projecting =>
                    return Some(Code::Projection(operator.clone(), self.expressions(&args, names, depth))),
                ("set" | "while" | "or", _) if self.projecting => return None,
                ("do", [_, ..]) => return Some(Code::Sequence(self.expressions(&args, names, depth))),
                ("let", [_, _, _, ..]) => return self.bind(&args[..2], &args[2..], names, depth),
                ("withs", [bindings, body @ ..]) =>
                    return self.bind(&parts(bindings.clone())?, body, names, depth),
                ("and" | "or", [_, ..]) => return Some(Code::Logical(name.as_ref() == "and",
                    self.expressions(&args, names, depth))),
                ("set", [Value::Symbol(target), expression]) => {
                    let slot = names.iter().rposition(|n| n == target)?;
                    return Some(Code::Write(slot, Box::new(self.lower(expression, names, depth)?)));
                }
                ("while", [test, body @ ..]) if !body.is_empty() => {
                    if let Some(plan) = CursorLoop::parse(&pair.borrow().1) {
                        let x = names.iter().rposition(|name| name == &plan.x)?;
                        let y = names.iter().rposition(|name| name == &plan.y)?;
                        return Some(Code::Cursor(Box::new(plan), names.to_vec(), x, y));
                    }
                    let test = self.lower(test, names, depth)?;
                    let body = Code::Sequence(self.expressions(body, names, depth));
                    return Some(Code::While(Box::new(test), Box::new(body)));
                }
                ("list", _) => return Some(Code::List(self.expressions(&args, names, depth))),
                _ => {}
            }
            let primitive = match (name.as_ref(), args.len()) {
                ("id", 2) => Some(Primitive::Id),
                ("car", 1) => Some(Primitive::Car),
                ("cdr", 1) => Some(Primitive::Cdr),
                ("join", 2) => Some(Primitive::Join),
                _ => None,
            };
            if self.projecting && !matches!(name.as_ref(), "id") { return None; }
            if let Some(primitive) = primitive {
                return Some(Code::Primitive(primitive, self.expressions(&args, names, depth)));
            }
        }
        if !ordinary(name) { return None; }
        let source = self.binding(&operator)?;
        let Value::Pair(target) = &source else { return None };
        if let Some((resolved, host)) = self.e.library.targets.get(&Rc::as_ptr(target)) {
            if self.projecting { return None; }
            if self.before_writer && protected && resolved == name
                && matches!((resolved.as_ref(), args.len()), ("len", 1) | ("drop", 2))
            {
                let drop = name.as_ref() == "drop";
                if !identical(self.e.library.all.expected.get(name)?, &source)
                    || !identical(self.e.globals.get(if drop { "rbel/whole-drop" } else { "len" })?, host)
                { return None; }
                let host = host.clone();
                return Some(Code::Prefix(drop, host, self.expressions(&args, names, depth)));
            }
            if !matches!(resolved.as_ref(), "in" | "rev") || !protected || resolved != name {
                // Other closed helpers such as no and cadr are lowered from
                // their live public bodies by invoke, just like caller code.
                if !matches!(resolved.as_ref(), "no" | "cadr" | "cddr") { return None; }
            } else {
                let host = host.clone();
                return Some(Code::Bridge(name.as_ref() == "rev", host, self.expressions(&args, names, depth)));
            }
        }
        let [_, _, Value::Nil, params, _] = fields(&source)? else { return None };
        let args = self.expressions(&args, names, depth);
        if matches!(params, Value::Pair(ref p) if head(&p.borrow().0, &["t"])) {
            return Some(Code::Traversal(source, args));
        }
        Some(Code::Call(source, args))
    }

    // A compact decline can commit only at the second statement of a
    // fresh sequence. Do not scan a large input for an unrelated callee.
    // A first initializer forwarding the same parameter is also worth a
    // look. Use only an existing index, then recheck the selected call
    // normally, including all lexical and dynamic bindings.
    fn possible_sequence(&self, parameter: &Value, body: &Value) -> Option<()> {
        fn forms(body: &Value) -> Option<Vec<Value>> {
            let body = if head(body, &["rbel/source-body"]) {
                let [_, _, form] = fields(body)?;
                form
            } else { body.clone() };
            parts(body)
        }
        fn possible(body: &[Value]) -> bool {
            let [Value::Symbol(op), _, second, _, ..] = body else { return false };
            if op.as_ref() != "do" { return false; }
            if head(second, &["set"]) { return true; }
            matches!(fields(second), Some([Value::Symbol(branch), _, yes, no])
                if branch.as_ref() == "if" && (head(&yes, &["set"]) || head(&no, &["set"])))
        }
        let body = forms(body)?;
        if possible(&body) { return Some(()); }
        let bindings;
        let init = match body.as_slice() {
            [Value::Symbol(op), _, init, _, ..] if op.as_ref() == "let" => init,
            [Value::Symbol(op), pairs, _, ..] if op.as_ref() == "withs" => {
                bindings = parts(pairs.clone())?;
                bindings.get(1)?
            }
            _ => return None,
        };
        let [operator, input] = fields(init)?;
        if !identical(parameter, &input) { return None; }
        let Value::Pair(cell) = self.e.compiler_public_cell(&operator, self.globe, usize::MAX)?
            else { return None };
        let [_, _, Value::Nil, _, body] = fields(&cell.borrow().1)? else { return None };
        possible(&forms(&body)?).then_some(())
    }

    // This path is strictly before public region preparation. A complete
    // dependency walk may never have occurred for this particular argument.
    // Validate the omitted ordinary call again for each callee, sharing only
    // the argument identity inside this one non-escaping activation.
    fn text_argument(&mut self, source: &Value, args: &[Value]) -> Option<()> {
        let [input @ Value::Pair(_)] = args else { return None };
        let [Value::Symbol(tag), Value::Symbol(kind), Value::Nil, params, body] = fields(source)?
            else { return None };
        let [param] = fields(&params)?;
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" || local(&param).is_none()
            || self.e.character_guard.as_ref()?.rejects_region_parameters(source) { return None; }
        if let Some(original) = &self.text {
            return identical(input, original).then_some(());
        }
        self.possible_sequence(&param, &body)?;
        if !base::compact_declines_text(input) { return None; }
        self.text = Some(input.clone());
        Some(())
    }

    fn values(&mut self, args: &[Code], slots: &mut Vec<Value>, depth: usize) -> Option<Vec<Value>> {
        let values = args.iter().map(|code| self.run(code, slots, depth)).collect();
        if !direct_operands(args) { self.skipped_dispatch = true; }
        values
    }

    fn write_slot(
        &mut self, slot: usize, expr: &Code, slots: &mut Vec<Value>, depth: usize,
        destination: Option<Value>,
    ) -> Option<Value> {
        // rbel/assign dynamically binds lock over the entire RHS,
        // including any helpers called from another helper.
        let outer = std::mem::replace(&mut self.assigning, true);
        let value = self.run(expr, slots, depth);
        self.assigning = outer;
        let value = value?;
        if self.writes == 8192 { return None; }
        // A lexical location has no public owner. The installed
        // assignment path therefore writes only this fresh pair.
        // Use an empty continuation so it cannot resume user code.
        let cell = destination.unwrap_or_else(|| Value::pair(Value::Nil, Value::Nil));
        let location = list([cell.clone(), symbol("d"), Value::Nil]);
        let results = list([location, value.clone()]);
        let machine = list([Value::Nil, self.globe.clone()]);
        self.e.at_pending_writes(self.writes, |e| {
            let next = e.expansion_revision.checked_add(1)?;
            let result = e.runtime_call("rbel/assignment-write",
                vec![Value::Nil, Value::Nil, Value::Nil, results, machine]).ok()?;
            let Value::Pair(cell) = &cell else { return None };
            (e.expansion_revision == next && identical(&result, &value)
                && identical(&cell.borrow().1, &value)).then_some(())
        })?;
        *slots.get_mut(slot)? = value.clone();
        self.writes += 1;
        self.skipped_dispatch = false;
        self.skipped_primitive = false;
        Some(value)
    }

    fn run(&mut self, code: &Code, slots: &mut Vec<Value>, depth: usize) -> Option<Value> {
        self.execute(code, slots, depth, false)
    }

    // A writing tail has no caller-side work left. Only propagate this
    // requirement through the final expression of a binding or branch.
    fn execute(&mut self, code: &Code, slots: &mut Vec<Value>, depth: usize, through: bool) -> Option<Value> {
        if through && !matches!(code, Code::Bind(..) | Code::Sequence(_) | Code::Branch(_) | Code::Call(..)) {
            return None;
        }
        self.steps = self.steps.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        match code {
            Code::Exit { #[cfg(test)] form } => {
                #[cfg(test)] if TRACE.get() { eprintln!("selected unsupported {form} at depth {depth}"); }
                None
            }
            Code::Constant(value) => Some(value.clone()),
            Code::Read(slot) => slots.get(*slot).cloned(),
            Code::Write(slot, expr) => self.write_slot(*slot, expr, slots, depth, None),
            Code::Sequence(forms) => {
                let (last, prefix) = forms.split_last()?;
                for form in prefix { self.run(form, slots, depth)?; }
                self.execute(last, slots, depth, through)
            }
            Code::Logical(and, forms) => {
                let mut result = Value::Nil;
                for form in forms {
                    result = self.run(form, slots, depth)?;
                    if matches!(result, Value::Nil) == *and { break; }
                }
                self.skipped_dispatch = true;
                Some(result)
            }
            Code::Branch(forms) => {
                for arm in forms.chunks(2) {
                    if arm.len() == 1 { return self.execute(&arm[0], slots, depth, through); }
                    let test = self.run(&arm[0], slots, depth)?;
                    if !matches!(test, Value::Nil) {
                        return self.execute(&arm[1], slots, depth, through);
                    }
                }
                (!through).then_some(Value::Nil)
            }
            Code::Bind(unpack, init, body) => {
                let value = self.run(init, slots, depth)?;
                let len = slots.len();
                if *unpack {
                    let pair: [Value; 2] = fields(&value)?;
                    slots.extend(pair);
                } else {
                    slots.push(value);
                }
                let result = self.execute(body, slots, depth, through)?;
                slots.truncate(len);
                Some(result)
            }
            Code::While(test, body) => {
                while !matches!(self.run(test, slots, depth)?, Value::Nil) {
                    if self.iterations == 4096 { return None; }
                    self.iterations += 1;
                    self.run(body, slots, depth)?;
                }
                self.skipped_dispatch = true;
                Some(Value::Nil)
            }
            Code::Projection(op, args) => {
                if !args.iter().all(|arg| matches!(arg, Code::Read(_) | Code::Constant(_))) { return None; }
                let values = self.values(args, slots, depth)?;
                let [key, rows] = values.as_slice() else { return None };
                let guard = self.e.character_guard.as_ref()?;
                if guard.is_table(key) || guard.is_table(rows) || !plain_atom_or_text(key) { return None; }
                if identical(op, &symbol("get")) {
                    if !matches!(rows, Value::Nil) { return None; }
                    let source = self.e.library.all.expected.get("get")?.clone();
                    if !guard.callable("get", &source) { return None; }
                    let result = self.e.fast_library(&[source, list(values), self.stack.clone(), self.globe.clone()]).ok()?;
                    let [answer] = fields(&result)?;
                    return Some(answer);
                }
                if !plain_atom_or_text(rows) { return None; }
                base::aot::activation_primitive(self.e, op.clone(), values, self.globe)
            }
            Code::Primitive(op, args) => {
                if self.projecting {
                    if *op != Primitive::Id || !args.iter().all(|arg| matches!(arg, Code::Read(_) | Code::Constant(_))) {
                        return None;
                    }
                    let values = self.values(args, slots, depth)?;
                    return base::aot::activation_primitive(self.e, symbol("id"), values, self.globe);
                }
                let first = self.run(args.first()?, slots, depth)?;
                let result = if let Some(second) = args.get(1) {
                    let second = self.run(second, slots, depth)?;
                    op.call(self.e, &[first, second]).ok()
                } else {
                    op.call(self.e, &[first]).ok()
                };
                // A terminal primitive can leave applyprim hot after a
                // write. Only another dispatch or write covers that effect.
                self.skipped_primitive = true;
                if !direct_operands(args) { self.skipped_dispatch = true; }
                result
            }
            Code::List(args) => {
                if self.projecting && !self.procedures.is_empty() { return None; }
                let args = self.values(args, slots, depth)?;
                self.skipped_primitive = false;
                let globe = self.globe;
                self.e.at_pending_writes(self.writes, |e| {
                    base::aot::activation_primitive(e, symbol("list"), args, globe)
                })
            }
            Code::Cursor(plan, names, x, y) => {
                // At the cursor entry revision, inline closed helpers into
                // fresh registers. All predicates run before the first write.
                let globe = self.globe;
                let writes = self.e.at_pending_writes(self.writes, |evaluator|
                    cursor_slots::run(evaluator, globe, plan, names, slots, *x, *y))?;
                self.iterations += writes.len();
                let count = 2 * writes.len();
                if self.iterations > 4096 || self.writes + count > 8192 {
                    return None;
                }
                if let Some((vx, vy)) = writes.last() {
                    slots[*x] = vx.clone();
                    slots[*y] = vy.clone();
                }
                self.e.at_pending_writes(self.writes, |e| {
                    let next = e.expansion_revision.checked_add(count as u64)?;
                    let scratch = Value::pair(Value::Nil, Value::Nil);
                    for (vx, vy) in writes {
                        Primitive::Xdr.call(e, &[scratch.clone(), vx]).ok()?;
                        Primitive::Xdr.call(e, &[scratch.clone(), vy]).ok()?;
                    }
                    (e.expansion_revision == next).then_some(())
                })?;
                self.writes += count;
                // Without a write, even the initial loop test can leave
                // observable primitive resolutions at the current revision.
                self.skipped_dispatch = count == 0;
                if count != 0 { self.skipped_primitive = false; }
                Some(Value::Nil)
            }
            Code::Bridge(reverse, host, args) => {
                let values = self.values(args, slots, depth)?;
                #[cfg(test)] if TRACE.get() { eprintln!("entering {} bridge", if *reverse { "rev" } else { "in" }); }
                if *reverse {
                    let [items] = values.as_slice() else { return None };
                    // Do not call an unbounded recursive helper on a cycle.
                    closure_regions::bounded_list(items.clone(), 4096)?;
                } else if values.is_empty() || !values.iter().all(|value|
                    matches!(value, Value::Character(_) | Value::Symbol(_) | Value::Nil)) {
                    return None;
                }
                self.e.at_pending_writes(self.writes, |e|
                    e.call(host.clone(), values, &Scope::default(), 0).ok())
            }
            Code::Prefix(drop, host, args) => self.prefix(*drop, host, args, slots, depth),
            Code::Traversal(source, args) => {
                // A cold preparation may install new source watches. A
                // speculative prefix must be able to leave without them.
                if self.before_writer || self.text.is_some() { self.e.prepared_activation_helper(source, self.globe)?; }
                if self.projecting { return None; }
                let args = list(self.values(args, slots, depth)?);
                #[cfg(test)] if TRACE.get() { eprintln!("checking typed traversal"); }
                // Use the existing opaque-argument proof, including its live
                // operator, numeric, recursive-target and guard validation.
                self.e.checked_traversal_pattern(source, &args, self.globe)?;
                // Slot code excludes dynamic names. A separate region may
                // read one even through a parameter or recursive operator.
                // Give its normal shadow check the assignment binding too.
                let stack = if self.assigning {
                    let lock = Value::pair(symbol("lock"), Value::truth(true));
                    let bind = list([self.e.globals.get("smark")?.clone(), symbol("bind"), lock]);
                    Value::pair(list([bind, Value::Nil]), self.stack.clone())
                } else { self.stack.clone() };
                let call = [source.clone(), args, stack, self.globe.clone()];
                let result = self.e.at_pending_writes(self.writes, |e| e.fast_library(&call).ok())?;
                #[cfg(test)] if TRACE.get() { eprintln!("typed traversal returned {}", result.type_name()); }
                let [value] = fields(&result)?;
                Some(value)
            }
            Code::Call(source, args) => {
                if self.projecting { projection_operands(args)?; }
                let args = self.values(args, slots, depth)?;
                // Optional signatures decline before any public region preparation.
                if self.projecting { return self.invoke(source, args, depth, false); }
                let Value::Pair(pair) = source else { return None };
                let library = self.e.library.targets.contains_key(&Rc::as_ptr(pair));
                // A compact or optional caller may have missed preparation
                // while its smaller callee would install new source watches.
                // Do not erase that boundary until the caller's dependency
                // walk has already protected the callee.
                if !library && (!pair.public_syntax.get()
                    || self.e.prepared_activation_helper(source, self.globe).is_none()) {
                    self.text.as_ref()?;
                    self.text_argument(source, &args)?;
                }
                // Entry can leave lookup and application sites hot. Only
                // an actual subsequent write in the selected child expires
                // them. Keep any new flags set at the child's own return.
                let before = self.writes;
                if through {
                    if library { return None; }
                    self.skipped_dispatch = true;
                }
                let answer = self.invoke(source, args, depth, false);
                if through && self.writes == before { return None; }
                // A cold user helper can prepare a region and populate
                // primitive resolutions. Keep the original dispatch unless
                // a subsequent write expires those entries. The installed
                // library projections already have their own sealed route.
                if !library && !through {
                    self.skipped_dispatch = true;
                }
                #[cfg(test)]
                if TRACE.get() && answer.is_none() {
                    if let Some([_, _, _, _, body]) = fields(source) {
                        eprintln!("helper {} declined at depth {depth}", label(&body));
                    }
                }
                answer
            }
        }
    }
}

#[cfg(test)]
mod fresh_checks {
    use super::*;

    fn read(text: &str) -> Value {
        crate::Reader::new(text).read_one().unwrap()
    }

    #[test]
    fn activation_short_text_declines_before_preparing_a_cursor() {
        for text in [r#"("x")"#, r#"("ab")"#] {
            assert!(short_text_argument(&read(text)));
        }
        for other in [r#"("abc")"#, r#"("ab" x)"#, "(nil)", "((a b))", r#"((\x . y))"#] {
            assert!(!short_text_argument(&read(other)));
        }
        let text = read(r#""x""#);
        let Value::Pair(cell) = &text else { panic!() };
        let old = cell.replace((Value::Character('x'), text.clone()));
        assert!(!short_text_argument(&list([text.clone()])));
        cell.replace(old);
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let source = read("(lit clo nil (x) (do (set x (cdr x)) (list x)))");
        let rev = e.expansion_revision;
        assert!(e.fold_activation(&source, &read(r#"("ab")"#), &Value::Nil, &globe).is_none());
        assert_eq!(rev, e.expansion_revision);
    }

    #[test]
    fn fresh_cursor_excludes_only_definite_misses_and_returns_original_tails() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        for (predicate, text) in [("caris", r"((\z) (\a first) (\a second))"), ("id", r"(\z \a \a)")] {
            let source = read(&format!("(lit clo nil (xs items)
                (do (set xs xs)
                    (let result nil
                      (while xs (let (item more) (list (car xs) (cdr xs))
                        (set result (join (mem item items {predicate}) result))
                        (set xs more)))
                      (list result xs))))"));
            let table = read(text);
            let [head, _, _] = fields(&table).unwrap();
            let Value::Pair(root) = &table else { panic!() };
            let expected = root.borrow().1.clone();
            // U+0161 has the same low byte as 'a'. It must run an exact search.
            let keys = list(['w', 'q', '\u{161}', 'a', 'a'].map(Value::Character));
            let args = list([keys, table.clone()]);
            for baseline in [true, false] {
                REFERENCE_SUFFIX.set(baseline);
                EXCLUDED.set(0);
                let rev = e.expansion_revision;
                let answer = e.fold_activation(&source, &args, &Value::Nil, &globe).unwrap();
                REFERENCE_SUFFIX.set(false);
                let [suffixes, Value::Nil] = fields(&answer).unwrap() else { panic!() };
                let [a, b, Value::Nil, Value::Nil, Value::Nil] = fields(&suffixes).unwrap() else { panic!() };
                assert!(identical(&a, &expected) && identical(&b, &expected));
                assert_eq!(e.expansion_revision, rev + 11);
                assert_eq!(EXCLUDED.get(), if baseline { 0 } else { 1 }, "{predicate}");
            }
            let target = if predicate == "caris" { head } else { table.clone() };
            peer.runtime_call("xar", vec![target, Value::Character('q')]).unwrap();
            EXCLUDED.set(0);
            let answer = e.fold_activation(&source, &args, &Value::Nil, &globe).unwrap();
            let [suffixes, Value::Nil] = fields(&answer).unwrap() else { panic!() };
            let [_, _, _, q, Value::Nil] = fields(&suffixes).unwrap() else { panic!() };
            assert!(identical(&q, &table));
            assert_eq!(EXCLUDED.get(), 0);
        }
    }

    #[test]
    fn fresh_cursor_rechecks_the_table_after_edits_and_the_active_target_on_every_read() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let table = read(r"((\a) (\b) (\a))");
        let check = e.runtime_call("rbel/region-supplied-predicate",
            vec![symbol("mem"), table.clone(), symbol("caris")]).unwrap();
        let mut callback = Callback {
            op: symbol("mem"), items: table.clone(), predicate: symbol("caris"),
            check, answers: vec![], exclusions: None,
        };
        let key = Value::Character('z');
        assert!(matches!(callback.suffix(&e, &key), Some(Value::Nil)));
        assert!(callback.exclusions.is_some());
        assert!(callback.suffix(&e, &symbol("wrong")).is_none());
        assert!(callback.suffix(&e, &Value::Surrogate(0xd800)).is_none());
        let first = callback.suffix(&e, &Value::Character('a')).unwrap();
        assert!(identical(&first, &table));
        let [head, _, _] = fields(&table).unwrap();
        peer.runtime_call("xar", vec![head, key.clone()]).unwrap();
        assert!(identical(&callback.suffix(&e, &key).unwrap(), &table));
        callback.items = read(r"((\z) (\b) (\a))");
        assert!(callback.suffix(&e, &key).is_none());
        callback.items = table;
        let Value::Closure(target) = &e.globals["rbel/region-character-suffix"] else { panic!() };
        let plan = target.aot.take();
        assert!(callback.suffix(&e, &key).is_none());
        target.aot.set(plan);
        let value = peer.globals["rbel/region-character-suffix"].clone();
        e.globals.insert("rbel/region-character-suffix".into(), value);
        assert!(callback.suffix(&e, &key).is_none());
    }

    #[test]
    fn fresh_cursor_reuses_only_actual_suffixes() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        for table in ["items", "(list item item)"] {
            let source = read(&format!("(lit clo nil (xs items)
                (do (set xs xs)
                    (let result nil
                      (while xs (let (item more) (list (car xs) (cdr xs))
                        (set result (join (mem item {table} id) result))
                        (set xs more)))
                      (list result xs))))"));
            let items = read("(before match after)");
            let Value::Pair(head) = &items else { panic!() };
            let expected = head.borrow().1.clone();
            let before = e.expansion_revision;
            let args = list([read("(match match)"), items]);
            let answer = e.fold_activation(&source, &args, &Value::Nil, &globe)
                .expect("cursor should run in fresh slots");
            let [suffixes, Value::Nil] = fields(&answer).unwrap() else { panic!() };
            let [a, b] = fields(&suffixes).unwrap();
            assert_eq!(e.expansion_revision, before + 5);
            if table == "items" {
                assert!(identical(&a, &b) && identical(&a, &expected));
            } else {
                crate::assert_value(&a, "(match match)");
                crate::assert_value(&b, "(match match)");
                assert!(!identical(&a, &b));
            }
        }
    }

    #[test]
    fn fresh_cursor_rejects_dynamic_name_reads_and_lexical_shadows() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let args = read("(v)");
        for name in ["err", "lock", "ins", "outs", "custom"] {
            let binding = Value::pair(symbol(name), symbol("shadow"));
            let bind = list([e.globals["smark"].clone(), symbol("bind"), binding]);
            let stack = list([list([bind, Value::Nil])]);
            for code in [
                format!("(lit clo nil (x) (do (set x {name}) (list x)))"),
                format!("(lit clo nil (x) (do (set x ({name} x)) (list x)))"),
                format!("(lit clo nil ({name}) (do (set {name} {name}) (list {name})))"),
                format!("(lit clo nil (x) (do (set x x) (let {name} x (list {name}))))"),
            ] {
                let before = e.expansion_revision;
                assert!(e.fold_activation(&read(&code), &args, &stack, &globe).is_none(), "{code}");
                assert_eq!(before, e.expansion_revision);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(e: &mut Evaluator, source: &str) -> Value {
        crate::document_repl::read_one(e, source).unwrap()
    }

    fn eval(e: &mut Evaluator, source: &str) -> Value {
        let form = read(e, source);
        COMPLETED.set(0);
        e.evaluate_bel(form).unwrap()
    }

    fn attempt(e: &mut Evaluator, source: Value, args: Value) -> Option<Value> {
        let globe = e.globals["globe"].clone();
        e.fold_activation(&source, &args, &Value::Nil, &globe)
    }

    fn private_site(e: &Evaluator, owner: &str, path: &str) -> Rc<crate::Pair> {
        let Value::Closure(helper) = &e.globals[owner] else { panic!("missing {owner}") };
        let mut value = helper.body.clone();
        for direction in path.bytes() {
            let Value::Pair(link) = value else { panic!("missing {owner}/{path}") };
            let pair = link.borrow();
            value = if direction == b'a' { pair.0.clone() } else { pair.1.clone() };
        }
        let Value::Pair(site) = value else { panic!("expected {owner}/{path}") };
        site
    }

    #[test]
    fn activation_respects_private_fills_before_and_after_assignments() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let parse = |s: &str| crate::Reader::new(s).read_one().unwrap();
        for (definition, result, writes, through) in [
            ("(def trial (xs) (set xs (cdr xs)) (list xs))", "((b c d))", 1, false),
            ("(def trial (xs) (set xs (cdr xs)) (set xs (cdr xs)) (list xs))", "((c d))", 2, false),
            ("(def trial (xs) (let next (cdr xs) (if next (move-on next) (move-on xs))))",
                "((c d))", 1, true),
        ] {
            for (owner, path, op) in [
                ("vref", "", "if"),
                ("future-frame", "dadda", "quote"),
                ("applyprim", "ddda", "if"),
            ] {
                for pending in [0, writes] {
                    let mut e = Evaluator::for_stdin_document().unwrap();
                    for form in [
                        "(set trial-data '(a b c d))",
                        "(def move-on (xs) (set xs (cdr xs)) (list xs))",
                        definition, "(trial trial-data)",
                    ] { e.runtime_call("bootstrap-evaluator", vec![parse(form)]).unwrap(); }
                    let call = parse("(trial trial-data)");
                    COMPLETED.set(0);
                    THROUGH_WRITES.set(0);
                    let answer = e.runtime_call("bootstrap-evaluator", vec![call.clone()]).unwrap();
                    crate::assert_value(&answer, result);
                    assert_eq!((COMPLETED.get(), THROUGH_WRITES.get()), (1, through as usize));
                    let revision = e.expansion_revision;
                    let site = private_site(&e, owner, path);
                    let mut peer = Evaluator::for_stdin_document().unwrap();
                    let replacement = peer.runtime_form(parse("(rbel-closure args nil)")).unwrap();
                    let entry = Value::pair(symbol(&format!("bootstrap-expand-{op}")), replacement);
                    let registry = Value::pair(entry, peer.globals["bootstrap-primitives"].clone());
                    peer.runtime_call("rbel-bind", vec![symbol(op), e.globals[op].clone()]).unwrap();
                    peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
                    // Use the same operator but another transformer. First displace
                    // the warm entry, then install the wrong expansion in advance.
                    assert!(peer.expansion_revision < revision);
                    let fill = |peer: &mut Evaluator| peer.runtime_form(Value::Pair(site.clone()));
                    assert!(matches!(fill(&mut peer), Ok(Value::Nil)));
                    while peer.expansion_revision < revision + pending {
                        peer.runtime_call("xar", vec![parse("(a)"), symbol("b")]).unwrap();
                    }
                    assert!(matches!(fill(&mut peer), Ok(Value::Nil)));
                    drop(peer);
                    COMPLETED.set(0);
                    let answer = e.runtime_call("bootstrap-evaluator", vec![call]);
                    if pending != 0 { crate::assert_value(&answer.unwrap(), result); }
                    else if owner == "future-frame" { assert_eq!(answer.err().as_deref(), Some("unknown-mark")); }
                    else { assert!(matches!(answer, Ok(Value::Nil))); }
                    assert_eq!(e.expansion_revision, revision + pending);
                    assert_eq!(COMPLETED.get(), 0);
                }
            }
        }
    }

    #[test]
    fn activation_warms_private_calls_at_their_actual_write_revision() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        for (name, expression, args, expected, owner, path, replacement, changed) in [
            ("rev", "(rev x)", vec![read("(a b)")], "(b a)", "rev", "ddd", "(quote changed)", "changed"),
            ("in", "(in x x nil)", vec![symbol("a"), symbol("a"), Value::Nil],
                "(a nil)", "mem", "ddaddd", "(fn (a b) nil)", "nil"),
        ] {
            for public in [false, true] {
                let mut e = Evaluator::for_stdin_document().unwrap();
                let mut peer = Evaluator::for_stdin_document().unwrap();
                e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
                let before = e.expansion_revision;
                let source = read(&format!("(lit clo nil (x) (do (set x x) {expression}))"));
                let input = list([args[0].clone()]);
                let globe = e.globals["globe"].clone();
                COMPLETED.set(0);
                let result = if public {
                    e.runtime_call("applyf", vec![source, input, Value::Nil, Value::Nil, Value::Nil,
                        list([Value::Nil, globe])]).unwrap()
                } else {
                    let [value] = fields(&e.fast_library(&[source, input, Value::Nil, globe]).unwrap()).unwrap();
                    value
                };
                crate::assert_value(&result, expected);
                assert_eq!(COMPLETED.get(), 1);
                assert_eq!(e.expansion_revision, before + 1);
                let site = Value::Pair(private_site(&e, owner, path));
                peer.runtime_call("xar", vec![site, read(replacement)]).unwrap();
                crate::assert_value(&e.runtime_call(name, args.clone()).unwrap(), expected);
                e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
                crate::assert_value(&e.runtime_call(name, args.clone()).unwrap(), changed);
            }
        }
    }

    #[test]
    fn activation_uses_the_ordinary_post_assignment_and_list_sites() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        let source = read("(lit clo nil (x) (do (set x x) (list (rev x) (cdr x))))");
        let before = e.expansion_revision;
        let args = list([read("(a b)")]);
        let answer = attempt(&mut e, source, args.clone()).unwrap();
        crate::assert_value(&answer, "((b a) (b))");
        assert_eq!(e.expansion_revision, before + 1);
        for (owner, path) in [
            ("rbel/assignment-write", "dddadddadddadddadda"),
            ("applyprim", "ddda"),
            ("rev", ""),
        ] {
            let site = private_site(&e, owner, path);
            assert_eq!(site.host_expansion.borrow().as_ref().map(|entry| entry.revision),
                Some(e.expansion_revision), "{owner}/{path}");
        }
        // A plain mem call must not introduce a private cursor proof.
        let source = read("(lit clo nil (x) (do (set x x) (mem (car x) x id)))");
        assert!(attempt(&mut e, source, args).is_none());
        assert_eq!(e.expansion_revision, before + 1);
        let site = private_site(&e, "rbel/assignment-write", "dddadddadddadddadda");
        assert_eq!(site.host_expansion.borrow().as_ref().map(|entry| entry.revision),
            Some(e.expansion_revision));
    }

    #[test]
    fn activation_late_decline_restores_cold_and_evicted_warm_entries() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        for warm in [false, true] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            let input = read("(a b)");
            if warm { e.runtime_call("rev", vec![input.clone()]).unwrap(); }
            let site = private_site(&e, "rev", "");
            let snapshot = || (site.stable_expansion_shape.get(),
                site.host_expansion.borrow().as_ref().map(|entry| entry.revision));
            let original = snapshot();
            let revision = e.expansion_revision;
            let resolution = e.primitive_resolution.clone();
            let source = read("(lit clo nil (x) (do (set x x) (rev x) (set x x) (rev x) (quote done)))");
            assert!(attempt(&mut e, source, list([input.clone()])).is_none());
            assert_eq!(snapshot(), original);
            assert_eq!(revision, e.expansion_revision);
            assert_eq!(resolution.0, e.primitive_resolution.0);
            assert_eq!(resolution.1.len(), e.primitive_resolution.1.len());
            for (name, target) in resolution.1 {
                assert!(identical(&target, &e.primitive_resolution.1[&name]));
            }
            let tail = Value::Pair(private_site(&e, "rev", "ddd"));
            peer.runtime_call("xar", vec![tail, read("(quote changed)")]).unwrap();
            crate::assert_value(&e.runtime_call("rev", vec![input]).unwrap(),
                if warm { "(b a)" } else { "changed" });
        }
    }

    #[test]
    fn activation_finishes_installed_scanners_at_the_public_boundary() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        TRACE.set(true);
        for (program, expected, cold) in [
            (r#"(std/json/reader/string "\"abcd\",")"#, r#"("abcd" ",")"#, 1),
            (r#"(std/json/reader/number-end "-42.05e+10]")"#, r#""]""#, 0),
        ] {
            for hits in [cold, 1] {
                let answer = eval(&mut e, program);
                crate::assert_value(&answer, expected);
                assert_eq!(COMPLETED.get(), hits, "{program}");
            }
        }
        TRACE.set(false);
    }

    #[test]
    fn activation_prefix_commits_only_a_writing_terminal_call() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def pass-through (x) x)");
        eval(&mut e, "(def finish-prefix (x) (set x (cdr x)) (list x))");
        eval(&mut e, "(def choose-prefix (x)
            (let item (pass-through x)
              (if (and item (car item)) (finish-prefix item) item)))");
        let source = eval(&mut e, "choose-prefix");
        let xs = read(&mut e, "(a b c)");
        let args = list([xs.clone()]);
        let Value::Pair(items) = xs else { panic!() };
        let rest = items.borrow().1.clone();
        let call = |e: &mut Evaluator, expected: &str, writes, completed| {
            let globe = e.globals["globe"].clone();
            let before = e.expansion_revision;
            THROUGH_WRITES.set(0);
            let result = e.runtime_call("applyf", vec![source.clone(), args.clone(),
                Value::Nil, Value::Nil, Value::Nil, list([Value::Nil, globe])]).unwrap();
            crate::assert_value(&result, expected);
            assert_eq!(e.expansion_revision, before + writes);
            assert_eq!(THROUGH_WRITES.get(), completed);
            result
        };
        let [cold] = fields(&call(&mut e, "((b c))", 1, 0)).unwrap();
        assert!(identical(&cold, &rest));
        let [tail] = fields(&call(&mut e, "((b c))", 1, 1)).unwrap();
        assert!(identical(&tail, &rest));
        eval(&mut e, "(set finish-prefix (fn (x) x))");
        call(&mut e, "(a b c)", 0, 0);
        eval(&mut e, "(set finish-prefix (fn (x) (set x x) (car x)))");
        call(&mut e, "a", 1, 0);
        eval(&mut e, "(set finish-prefix (fn (x) (set x x) (list (rev x) x)))");
        call(&mut e, "((c b a) (a b c))", 1, 0);
        eval(&mut e, "(set prefix-log (list nil))");
        eval(&mut e, "(set finish-prefix (fn (x) (set x x) (xdr prefix-log (join x (cdr prefix-log))) x))");
        call(&mut e, "(a b c)", 2, 0);
        crate::assert_value(&eval(&mut e, "prefix-log"), "(nil (a b c))");
    }

    #[test]
    fn activation_prefix_crosses_a_closed_reader_call() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let form = read(&mut e, r#"(std/json/reader/object-key "\"abc\":")"#);
        for hits in [0, 1] {
            THROUGH_WRITES.set(0);
            let answer = e.runtime_call("bootstrap-evaluator", vec![form.clone()]).unwrap();
            crate::assert_value(&answer, r#"("abc" ":")"#);
            assert_eq!(THROUGH_WRITES.get(), hits);
        }
    }

    #[test]
    fn activation_decline_leaves_cold_region_resolution_to_the_public_caller() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        let form = read(r#"(std/json/reader/string "\"\"")"#);
        let answer = e.runtime_call("bootstrap-evaluator", vec![form]).unwrap();
        assert_eq!(e.primitive_resolution.0, e.expansion_revision);
        for name in ["car", "cdr", "id", "type"] {
            assert!(e.primitive_resolution.1.contains_key(name), "missing {name}");
        }
        let [value, rest] = fields(&answer).unwrap();
        assert!(matches!((value, rest), (Value::Nil, Value::Nil)));
    }

    fn current_primitives(e: &Evaluator) -> Vec<String> {
        assert_eq!(e.primitive_resolution.0, e.expansion_revision);
        let mut names: Vec<_> = e.primitive_resolution.1.keys().map(ToString::to_string).collect();
        names.sort();
        names
    }

    // A helper used before a write can be called again *after* it. Skipping
    // its first public preparation changes which primitives that second call
    // leaves warm, even when the two return values are indistinguishable.
    #[test]
    fn activation_respects_public_helper_preparation_across_writes() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (program, expected, writes, final_write) in [
            ("(list (direct '(a b)) (pick '(c d)))", "((a) c)", 1, false),
            ("(list (taker '(a b)) (helper '(c d)))", "(((b)) (c d))", 1, false),
            ("(list (select-item '((a b) c)) (pick '(c d)))", "(((b)) c)", 1, false),
            ("(list (nested '(a b)) (helper '(c d)) (pick '(c d)))", "((a) (c d) c)", 2, false),
            ("(list (ifpick '(a b)) (helper '(c d)))", "(((a b)) (c d))", 1, false),
            ("(list (taker '(a b)) (finish '(c d)))", "(((b)) ((d)))", 2, true),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            for definition in [
                "(def pick (x) (car x))",
                "(def helper (x) (if (id (car x) t) (cdr x) x))",
                "(def finish (x) (set x (cdr x)) (list x))",
                "(def direct (x) (set x (pick x)) (list x))",
                "(def taker (x) (let a (helper x) (if a (finish a) a)))",
                "(def ifpick (x) (set x (helper x)) (list x))",
                "(def select-item (x) (let a (pick x) (if a (finish a) a)))",
                "(def nested (x) (set x (helper x)) (set x (pick x)) (list x))",
            ] { eval(&mut e, definition); }
            let form = read(&mut e, program);
            for _ in 0..2 {
                let before = e.expansion_revision;
                let answer = e.runtime_call("bootstrap-evaluator", vec![form.clone()]).unwrap();
                crate::assert_value(&answer, expected);
                assert_eq!(e.expansion_revision, before + writes);
                let mut names = vec!["bootstrap-expand-if"];
                if !final_write { names.extend(["bootstrap-expand-quote", "cdr"]); }
                assert_eq!(current_primitives(&e), names, "{program}");
            }
        }
    }

    // The existing cursor loop already folds the selected helper. Preparing
    // it here would remove the *first* ordinary preparation after the loop.
    #[test]
    fn activation_cursor_keeps_folded_calls_distinct_from_public_preparation() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (subject, first, second, answers) in [
            ("(list (pick (car xs)) (cdr xs))", "(join item seen)", "more", ["nil", "(a)", "(b a)"]),
            ("(list (car xs) (cdr xs))", "(join (pick item) seen)", "more", ["nil", "(a)", "(b a)"]),
            ("(list (car xs) (cdr xs))", "(join item seen)", "(if (pick item) more nil)",
                ["nil", "((a))", "((b) (a))"]),
        ] {
            for later in ["pick", "pick-alias", "unrelated"] {
                for (turns, xs) in ["nil", "'((a))", "'((a) (b))"].iter().enumerate() {
                    let mut e = Evaluator::for_stdin_document().unwrap();
                    eval(&mut e, "(def pick (x) (car x))");
                    eval(&mut e, "(set pick-alias pick)");
                    eval(&mut e, "(def unrelated (x) (car x))");
                    eval(&mut e, &format!("(def walk (xs) (set xs xs) (let seen nil
                        (while xs (let (item more) {subject} (set seen {first}) (set xs {second})))
                        (list seen xs)))"));
                    let form = read(&mut e, &format!("(list (walk {xs}) ({later} '(c d)))"));
                    for cold in [true, false] {
                        let before = e.expansion_revision;
                        let value = e.runtime_call("bootstrap-evaluator", vec![form.clone()]).unwrap();
                        crate::assert_value(&value, &format!("(({} nil) c)", answers[turns]));
                        assert_eq!(e.expansion_revision, before + 1 + 2 * turns as u64);
                        let mut names = vec!["bootstrap-expand-if", "bootstrap-expand-quote"];
                        if cold { names.extend(["car", "cdr", "id", "type"]); }
                        else { names.push("cdr"); }
                        assert_eq!(current_primitives(&e), names, "{later} {xs} {first} {second}");
                    }
                }
            }
        }
    }

    #[test]
    fn activation_keeps_cold_helper_resolution_after_the_last_assignment() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (helper, body, expected) in [
            ("(def give (x) x)", "(give x)", "(a b)"),
            ("(def give (x) x)", "(list (give x))", "((a b))"),
            ("(def pair-of (x) (list (car x) (cdr x)))", "(pair-of x)", "(a (b))"),
            ("(def pair-of (x) (list (car x) (cdr x)))",
             "(let (a b) (pair-of x) (list (list a b) x))", "((a (b)) (a b))"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            eval(&mut e, helper);
            let source = read(&mut e, &format!("(lit clo nil (x) (do (set x x) {body}))"));
            let args = read(&mut e, "((a b))");
            let revision = e.expansion_revision;
            assert!(attempt(&mut e, source, args).is_none(), "{body}");
            assert_eq!(e.expansion_revision, revision);
            let form = read(&mut e, &format!("((fn (x) (set x x) {body}) '(a b))"));
            let answer = e.runtime_call("bootstrap-evaluator", vec![form]).unwrap();
            crate::assert_value(&answer, expected);
            assert_eq!(e.expansion_revision, revision + 1);
            assert_eq!(e.primitive_resolution.0, e.expansion_revision);
            for name in ["car", "cdr", "id", "type"] {
                assert!(e.primitive_resolution.1.contains_key(name), "{body} omitted {name}");
            }
        }
    }

    #[test]
    fn activation_keeps_the_pending_argument_dispatch_after_a_write() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (body, expected) in [
            ("(list (list x x) x)", "(((a b) (a b)) (a b))"),
            ("(let (a b) x (list (list a b) x))", "((a b) (a b))"),
            ("(list (rev x) x)", "((b a) (a b))"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let source = read(&mut e, &format!("(lit clo nil (x) (do (set x x) {body}))"));
            let args = read(&mut e, "((a b))");
            let before = e.expansion_revision;
            assert!(attempt(&mut e, source, args).is_none(), "{body}");
            assert_eq!(e.expansion_revision, before);
            let form = read(&mut e, &format!("((fn (x) (set x x) {body}) '(a b))"));
            let result = e.runtime_call("bootstrap-evaluator", vec![form]).unwrap();
            crate::assert_value(&result, expected);
            assert_eq!(e.expansion_revision, before + 1);
            let site = private_site(&e, "applylit", "dddadda");
            assert_eq!(site.host_expansion.borrow().as_ref().map(|entry| entry.revision),
                Some(e.expansion_revision), "{body}");
        }
    }

    #[test]
    fn activation_preserves_terminal_primitive_dispatch_after_assignment() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |text: &str| crate::Reader::new(text).read_one().unwrap();
        for (expr, expected) in [
            ("(car x)", "a"), ("(cdr x)", "(b)"), ("(join x nil)", "((a b))"), ("(id x x)", "t"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let source = read(&format!("((fn (x) (set x x) {expr}) '(a b))"));
            let before = e.expansion_revision;
            crate::assert_value(&e.evaluate_bel(source).unwrap(), expected);
            assert_eq!(e.expansion_revision, before + 1);
            let selected = Value::Pair(private_site(&e, "applyprim", "dddadd"));
            peer.runtime_call("xar", vec![selected, read("(mev s (cons (quote changed) r) m)")]).unwrap();
            // A compiled top-level projection can bypass applyprim entirely.
            // Probe the edited dispatch through the installed evaluator.
            let probe = |vm: &mut Evaluator| {
                vm.runtime_call("bootstrap-evaluator", vec![read("(car '(a b))")]).unwrap()
            };
            crate::assert_value(&probe(&mut e), "a");
            e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            crate::assert_value(&probe(&mut e), "changed");
        }
    }

    #[test]
    fn activation_leaves_unexpired_dispatch_and_no_write_calls_public() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (program, expected) in [
            (r#"(std/json/reader/skip-digits "1214748364,")"#, r#"",""#),
            (r#"(std/json/reader/skip-whitespace "   name")"#, r#""name""#),
            ("((fn (x) (set x x) (and x x)) '(a b))", "(a b)"),
            ("((fn (x) (set x x) (or nil x)) 'a)", "a"),
            ("((fn (x) (if nil (set x nil)) (if nil x) (rev x)) '(a b))", "(b a)"),
        ] {
            crate::assert_value(&eval(&mut e, program), expected);
            assert_eq!(COMPLETED.get(), 0, "{program}");
        }
        let source = read(&mut e, "(lit clo nil (x) (do (set x x) (and x x)))");
        let before = e.expansion_revision;
        assert!(attempt(&mut e, source, list([symbol("x")])).is_none());
        assert_eq!(e.expansion_revision, before);
    }

    #[test]
    fn activation_keeps_selected_arms_fresh_spines_and_unread_identity() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def walk-pair (xs (o limit))
            (if (id xs limit) (err 'overrun) (list (car xs) (cdr xs))))");
        eval(&mut e, "(def walk-prefix (xs stop)
            (let prefix nil
              (while (and xs (no (id xs stop)))
                (let (item rest) (walk-pair xs stop)
                  (set prefix (join (join item (car prefix)) prefix))
                  (set xs rest)))
              (list prefix xs)))");
        let source = eval(&mut e, "walk-prefix");
        let stop = Value::pair(symbol("unread"), symbol("dotted"));
        let xs = Value::pair(symbol("a"), Value::pair(symbol("b"), stop.clone()));
        let args = list([xs, stop.clone()]);
        let before = e.expansion_revision;
        TRACE.set(true);
        let first = attempt(&mut e, source.clone(), args.clone()).unwrap();
        assert_eq!(e.expansion_revision - before, 4);
        let second = attempt(&mut e, source, args).unwrap();
        TRACE.set(false);
        let [prefix, remaining] = fields(&first).unwrap();
        let [another, _] = fields(&second).unwrap();
        crate::assert_value(&prefix, "((b a) (a))");
        assert!(identical(&stop, &remaining));
        assert!(!identical(&prefix, &another));
        let [Value::Pair(head), tail] = fields(&prefix).unwrap() else { panic!() };
        assert!(identical(&head.borrow().1, &tail));
    }

    #[test]
    fn activation_propagates_assignment_lock_to_typed_helpers() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def typed-lock (n|whole lock) lock)");
        eval(&mut e, "(def typed-count (lock|whole xs) lock)");
        eval(&mut e, "(def typed-indirect (x) (typed-lock 1 x))");
        eval(&mut e, "(def assign-lock (x) (set x (typed-lock 1 x)) x)");
        eval(&mut e, "(def assign-count (x) (set x (typed-count 1 x)) x)");
        eval(&mut e, "(def assign-indirect (x) (set x (typed-indirect x)) x)");
        // Warm the same region without a shadow. A cached target still
        // needs the new dynamic guard when entered under an assignment.
        let helper = eval(&mut e, "typed-lock");
        let args = list([eval(&mut e, "1"), symbol("outer")]);
        let globe = e.globals["globe"].clone();
        assert!(e.checked_traversal_pattern(&helper, &args, &globe).is_some());
        crate::assert_value(&e.fast_library(&[helper, args, Value::Nil, globe]).unwrap(), "(outer)");
        for name in ["assign-lock", "assign-count", "assign-indirect"] {
            let source = eval(&mut e, name);
            let before = e.expansion_revision;
            assert!(attempt(&mut e, source, list([symbol("outer")])).is_none(), "{name}");
            assert_eq!(e.expansion_revision, before);
            crate::assert_value(&eval(&mut e, &format!("({name} 'outer)")), "t");
        }
        // Leaving the RHS releases the implicit binding.
        eval(&mut e, "(def after-write (x) (set x (car x)) (typed-lock 1 x))");
        let source = eval(&mut e, "after-write");
        let answer = attempt(&mut e, source, list([list([symbol("outer")])])).unwrap();
        crate::assert_value(&answer, "outer");
    }

    #[test]
    fn activation_declines_before_effects_or_escaping_locations() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set walk-effects (list nil))");
        eval(&mut e, "(def walk-next (xs)
            (if (and (cdr xs) (no (cdr (cdr xs))))
                (xdr walk-effects (join xs (cdr walk-effects))))
            (cdr xs))");
        eval(&mut e, "(def walk (xs) (while xs (set xs (walk-next xs))) xs)");
        let source = eval(&mut e, "walk");
        let args = read(&mut e, "((a halt c))");
        let before = e.expansion_revision;
        assert!(attempt(&mut e, source, args).is_none());
        assert_eq!(e.expansion_revision, before);
        crate::assert_value(&eval(&mut e, "walk-effects"), "(nil)");
        crate::assert_value(&eval(&mut e, "(walk '(a halt c))"), "nil");
        crate::assert_value(&eval(&mut e, "walk-effects"), "(nil (halt c))");
        crate::assert_value(&eval(&mut e,
            "(catch (dyn walk-next (fn (x) (throw (car x))) (walk '(saved))))"), "saved");
        for expression in [
            "(fn (x) (set x nil) (where x))",
            "(fn (x) (set x nil) scope)",
            "(fn (x) (set x nil) (fn () x))",
            "(fn (x) (set x nil) (ccc (fn (k) k)))",
            "(fn (x) (set walk-effects x) x)",
            "(fn (x (o y (xar walk-effects t))) (set x y) x)",
            "(let outer nil (fn (x) (set outer x) outer))",
        ] {
            let source = eval(&mut e, expression);
            let before = e.expansion_revision;
            assert!(attempt(&mut e, source, list([symbol("x")])).is_none(), "{expression}");
            assert_eq!(e.expansion_revision, before);
        }
    }

    #[test]
    fn activation_leaves_peer_region_invalidation_and_rewarming_to_bel() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def peek-step (x) (car x))");
        let helper = eval(&mut e, "peek-step");
        let [_, _, _, _, body] = fields(&helper).unwrap();
        let body = if head(&body, &["rbel/source-body"]) {
            let [_, _, form] = fields(&body).unwrap();
            form
        } else { body };
        let source = read(&mut e, "(lit clo nil (x) (do (set x (peek-step x)) (list x)))");
        let args = read(&mut e, "((a b))");
        let form = read(&mut e, "((fn (x) (set x (peek-step x)) (list x)) '(a b))");
        let warm = read(&mut e, "(peek-step '(a b))");
        crate::assert_value(&e.runtime_call("bootstrap-evaluator", vec![warm]).unwrap(), "a");
        assert!(matches!(&body, Value::Pair(pair) if pair.public_syntax.get()));
        crate::assert_value(&e.runtime_call("bootstrap-evaluator", vec![form.clone()]).unwrap(), "(a)");
        crate::assert_value(&attempt(&mut e, source.clone(), args.clone()).unwrap(), "(a)");
        let before = e.expansion_revision;
        let syntax = e.public_syntax_revision;
        peer.runtime_call("xar", vec![body.clone(), symbol("cdr")]).unwrap();
        assert!(!e.region_sources_current());
        assert!(attempt(&mut e, source, args).is_none());
        assert_eq!((e.expansion_revision, e.public_syntax_revision), (before, syntax));
        for expected in ["((b))", "((b))", "(a)"] {
            if expected == "(a)" {
                peer.runtime_call("xar", vec![body.clone(), symbol("car")]).unwrap();
            }
            let result = e.runtime_call("bootstrap-evaluator", vec![form.clone()]).unwrap();
            crate::assert_value(&result, expected);
            let site = private_site(&e, "applylit", "dddadda");
            assert_eq!(site.host_expansion.borrow().as_ref().map(|entry| entry.revision),
                Some(e.expansion_revision));
        }
        assert!(e.public_syntax_revision > syntax);
        assert_eq!(e.expansion_revision, before + 3);
    }

    #[test]
    fn activation_installs_cold_region_watches_before_inline_calls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (params, extra) in [
            ("(x)", ""), ("(x (o unused))", "nil"), ("(x unused)", "'(lit num foreign)"),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            eval(&mut e, "(def peek-step (x) (car x))");
            eval(&mut e, &format!("(def peek-outer {params} (set x (peek-step x)) (list x))"));
            let helper = eval(&mut e, "peek-step");
            let [_, _, _, _, body] = fields(&helper).unwrap();
            let body = if head(&body, &["rbel/source-body"]) {
                let [_, _, form] = fields(&body).unwrap();
                form
            } else { body };
            let form = read(&mut e, &format!("(peek-outer '(a b) {extra})"));
            crate::assert_value(&e.runtime_call("bootstrap-evaluator", vec![form]).unwrap(), "(a)");
            assert!(matches!(&body, Value::Pair(pair) if pair.public_syntax.get()));
            peer.runtime_call("xar", vec![body, symbol("cdr")]).unwrap();
            assert!(!e.region_sources_current());
        }
    }

    #[test]
    fn activation_passes_only_immediately_destructured_lists_in_slots() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        use cursor_slots::{FIRST, SECOND, SPLITS, TESTS};
        let mut e = Evaluator::for_stdin_document().unwrap();
        let counts = || (TESTS.get(), FIRST.get(), SECOND.get(), SPLITS.get());
        TESTS.set(0); FIRST.set(0); SECOND.set(0); SPLITS.set(0);
        crate::assert_value(&eval(&mut e, r#"(std/json/reader/string "\"abcd\",")"#), r#"("abcd" ",")"#);
        assert_eq!(counts(), (5, 4, 4, 4));
        eval(&mut e, "(def slot-step (xs (o stop))
            (let item (car xs)
              (if (id item stop)
                (do (xdr slot-log (join item (cdr slot-log))) (list item (cdr xs)))
                (list item (cdr xs)))))");
        eval(&mut e, "(def slot-loop (xs stop)
            (set xs xs)
            (let out nil
              (while xs
                (let (item rest) (slot-step xs stop)
                  (set out (list item out))
                  (set xs (if (id (car out) item) rest nil))))
              (list out xs)))");
        eval(&mut e, "(set slot-log (list nil))");
        let source = eval(&mut e, "slot-loop");
        let args = read(&mut e, "((a b c) halt)");
        let before = e.expansion_revision;
        TESTS.set(0); FIRST.set(0); SECOND.set(0); SPLITS.set(0);
        let value = attempt(&mut e, source.clone(), args).unwrap();
        crate::assert_value(&value, "((c (b (a nil))) nil)");
        assert_eq!(counts(), (4, 3, 3, 3));
        assert_eq!(e.expansion_revision, before + 7);
        let before = e.expansion_revision;
        for arg in ["(nil halt)", "((a halt c) halt)"] {
            let args = read(&mut e, arg);
            assert!(attempt(&mut e, source.clone(), args).is_none(), "{arg}");
            assert_eq!(e.expansion_revision, before, "{arg}");
        }
        crate::assert_value(&eval(&mut e, "slot-log"), "(nil)");
        crate::assert_value(&eval(&mut e, "(slot-loop '(a halt c) 'halt)"), "((c (halt (a nil))) nil)");
        crate::assert_value(&eval(&mut e, "slot-log"), "(nil halt)");
    }

    #[test]
    fn activation_rechecks_live_helper_body_edited_by_another_evaluator() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def walk-step (xs) (list (car xs) (cdr xs)))");
        eval(&mut e, "(def walk-all (xs)
            (let seen nil
              (while xs (let (x rest) (walk-step xs) (set seen x) (set xs rest)))
              xs))");
        let source = eval(&mut e, "walk-all");
        let args = read(&mut e, "((a b))");
        let helper = eval(&mut e, "walk-step");
        let [_, _, _, _, body] = fields(&helper).unwrap();
        let body = if head(&body, &["rbel/source-body"]) {
            let [_, _, form] = fields(&body).unwrap();
            form
        } else { body };
        assert!(matches!(attempt(&mut e, source.clone(), args.clone()), Some(Value::Nil)));
        peer.runtime_call("xar", vec![body, symbol("where")]).unwrap();
        assert!(attempt(&mut e, source, args).is_none());
    }
}

#[cfg(test)]
mod projection_tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn eval(e: &mut Evaluator, source: &str) -> Value {
        e.runtime_call("bootstrap-evaluator", vec![read(source)]).unwrap()
    }

    fn fixture() -> (Evaluator, Value) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set projection-events (list (list 'one 'two)))");
        eval(&mut e, "(def projection-get (rows k (o d)) (let row (get k rows) (if row (cadr row) d)))");
        eval(&mut e, r#"(def projection-child (input (o rows))
            (if (id input 'bad) (err 'bad))
            (if (id input 'mutate) (xar projection-events (cdr (car projection-events)))
                (withs ((tag data) input expected (projection-get rows "tag"))
              (if (and expected (= tag expected)) (err 'unexpected))
              (if (= tag "leaf") data (err 'unknown)))))"#);
        eval(&mut e, "(set projection-row (let rows nil (fn ((k v)) (list k (projection-child v (projection-get (projection-get rows 'props) k))))))");
        eval(&mut e, r#"(map projection-row '((a ("leaf" value)) (b ("leaf" second))))"#);
        eval(&mut e, "(if 'x (if (and t t) t nil))");
        let callback = eval(&mut e, "projection-row");
        (e, callback)
    }

    fn project(e: &mut Evaluator, callback: &Value, args: &Value) -> Option<Value> {
        let globe=e.globals["globe"].clone();
        e.fold_activation(callback,args,&Value::Nil,&globe)
    }

    #[test]
    fn projection_preserves_private_caller_at_raw_future() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for variable in ["name", "arguments"] {
            let (mut e, callback) = fixture();
            let args = read(r#"((a ("leaf" value)))"#);
            let body = e.runtime_form(read(&format!("(rbel-closure (x y z) '{variable})"))).unwrap();
            let callable = list([symbol("lit"), symbol("mac"), body]);
            let marker = list([e.globals["smark"].clone(), symbol("fut"), callable]);
            let stack = list([list([marker, Value::Nil])]);
            let globe = e.globals["globe"].clone();
            let call = vec![callback.clone(), args.clone(), Value::Nil, stack.clone(), Value::Nil,
                list([Value::Nil, globe.clone()])];
            let admitted = e.fold_activation(&callback, &args, &stack, &globe).is_some();
            let actual = e.runtime_call("applyf", call.clone());
            let _seal = e.library.projection_seal.take();
            let ordinary = e.runtime_call("applyf", call);
            assert!(!admitted, "the final private call must keep its scope");
            let ordinary = ordinary.unwrap();
            crate::assert_value(&ordinary, if variable == "name" { "list" } else { "(a value)" });
            assert!(crate::eval::structurally_equal(&ordinary, &actual.unwrap()));
        }
    }

    #[test]
    fn projection_same_revision_static_descriptor_peer() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, callback) = fixture();
        let args = read(r#"((a ("leaf" v)))"#);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let site = private_site(&e, "okparms", "");
        let who = e.globals["if"].clone();
        let other = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
        let registry = Value::pair(Value::pair(symbol("bootstrap-expand-if"), other),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), who.clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision >= e.expansion_revision {
            e.runtime_call("xar", vec![read("(unrelated)"), symbol("new")]).unwrap();
        }
        eval(&mut e, r#"(map projection-row '((a ("leaf" value)) (b ("leaf" second))))"#);
        eval(&mut e, "(if 'x (if (and t t) t nil))");
        assert!(project(&mut e, &callback, &args).is_some());
        let revision = e.expansion_revision;
        assert!(peer.expansion_revision < revision);
        // First displace the original entry, then fill at the same
        // revision using the same callable with a different transformer.
        let run = |peer: &mut Evaluator| peer.eval(Value::Pair(site.clone()), &Scope::default(), 0);
        assert!(matches!(run(&mut peer), Ok(Value::Nil)));
        while peer.expansion_revision < revision {
            peer.runtime_call("xar", vec![read("(unrelated)"), symbol("new")]).unwrap();
        }
        assert!(matches!(run(&mut peer), Ok(Value::Nil)));
        {
            let cache = site.host_expansion.borrow();
            let entry = cache.as_ref().unwrap();
            assert_eq!(entry.revision, revision);
            assert!(identical(&entry.callable, &who));
            assert!(matches!(entry.form, Value::Nil));
        }
        assert!(project(&mut e, &callback, &args).is_none());
        let globe = e.globals["globe"].clone();
        let call = |e: &mut Evaluator| e.runtime_call("applyf", vec![
            callback.clone(), args.clone(), Value::Nil, Value::Nil, Value::Nil,
            list([Value::Nil, globe.clone()]),
        ]).err();
        assert_eq!(call(&mut e).as_deref(), Some("bad-clo"));
        e.library.projection_seal.take();
        assert_eq!(call(&mut e).as_deref(), Some("bad-clo"));
    }

    #[test]
    fn projection_rechecks_private_case_sites() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        fn quote(form: &Value) -> Option<Value> {
            let Value::Pair(p) = form else { return None };
            let (head, tail) = p.borrow().clone();
            if matches!(&head, Value::Symbol(name) if name.as_ref() == "quote") {
                let [_, arg] = fields(form)?;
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
            let (mut e, callback) = fixture();
            let args = read(r#"((a ("leaf" v)))"#);
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let helper = if target == "case" {
                let [_, _, Value::Closure(transformer)] = fields(&e.globals[target]).unwrap() else { unreachable!() };
                transformer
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
            eval(&mut e, r#"(map projection-row '((a ("leaf" value)) (b ("leaf" second))))"#);
            eval(&mut e, "(if 'x (if (and t t) t nil))");
            assert!(project(&mut e, &callback, &args).is_some());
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
                    "join" => {}
                    _ => assert!(matches!(entry.form, Value::Nil)),
                }
            }
            let projected = project(&mut e, &callback, &args);
            let globe = e.globals["globe"].clone();
            let call = |e: &mut Evaluator| e.runtime_call("applyf", vec![
                callback.clone(), args.clone(), Value::Nil, Value::Nil, Value::Nil,
                list([Value::Nil, globe.clone()]),
            ]);
            let actual = call(&mut e);
            e.library.projection_seal.take();
            let normal = call(&mut e);
            let show = |v:&std::result::Result<Value,String>| match v {
                Ok(value) => { crate::assert_value(value, "(a v)"); "row".to_owned() },
                Err(msg) => msg.clone(),
            };
            eprintln!("PROJECTION_PEER site={target} edit={edit} admitted={} actual={:?} normal={:?}", projected.is_some(), show(&actual), show(&normal));
            if let Some(v) = &projected { crate::assert_value(v, "(a v)"); }
            let expected = match (target, edit) {
                ("bootstrap-case-thunks" | "bootstrap-case-value", "quote") => "row",
                (_, "cdr") => "expected a proper list",
                _ => "expected a callable value",
            };
            assert_eq!(show(&normal), expected, "{target} {edit}");
            if show(&actual) != expected || (normal.is_err() && projected.is_some()) {
                differences.push((target, edit));
            }
        }
        assert!(differences.is_empty(), "skipped displaced expansions {differences:?}");
    }

    #[test]
    fn projection_keeps_opaque_aliases_and_rejects_cold_control() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, callback) = fixture();
        let payload = read("(mutable)");
        let key = read(r#""same""#);
        let row = list([key.clone(), list([read(r#""leaf""#), payload.clone()])]);
        let args = list([row]);
        let first = project(&mut e, &callback, &args).expect("warm callback should compile");
        let second = project(&mut e, &callback, &args).unwrap();
        assert!(!identical(&first, &second));
        let [k, v] = fields(&first).unwrap();
        assert!(identical(&k, &key) && identical(&v, &payload));
        e.runtime_call("xar", vec![payload, symbol("changed")]).unwrap();
        assert!(project(&mut e, &callback, &args).is_none());
        crate::assert_value(&v, "(changed)");
    }

    #[test]
    fn projection_declines_before_effects_and_rechecks_nested_sources() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, callback) = fixture();
        let args=read(r#"((a ("leaf" v)))"#);
        assert!(project(&mut e, &callback, &args).is_some());
        for text in [r#"((a ("other" v)))"#, "((a bad))", "((a))", "((a b . c))", "((a b) extra)"] {
            assert!(project(&mut e, &callback, &read(text)).is_none(), "{text}");
        }
        let child=eval(&mut e,"projection-child");
        let [_,_,_,_,body]=fields(&child).unwrap();
        let mut peer=Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![body,symbol("xar")]).unwrap();
        assert!(project(&mut e, &callback, &args).is_none());
    }
    #[test]
    fn projection_declines_displaced_private_validation_and_expansion_sites() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, callback) = fixture();
        let args = read(r#"((a ("leaf" v)))"#);
        assert!(project(&mut e, &callback, &args).is_some());
        let revision = e.expansion_revision;
        let nested = private_site(&e, "okparms", "dddddddddada");
        let quote = private_site(&e, "bootstrap-or-form", "dada");
        // A different cache owner at the same revision is still a miss.
        let original = nested.host_expansion.take().unwrap();
        assert!(project(&mut e, &callback, &args).is_none());
        nested.host_expansion.replace(Some(original));
        let old = std::mem::replace(&mut nested.host_expansion.borrow_mut().as_mut().unwrap().callable,
            e.globals["quote"].clone());
        assert!(project(&mut e, &callback, &args).is_none());
        nested.host_expansion.borrow_mut().as_mut().unwrap().callable = old;
        let immediate = quote.host_expansion.borrow();
        let target = &immediate.as_ref().unwrap().immediate_call.as_ref().unwrap().target;
        let saved = target.take();
        assert!(project(&mut e, &callback, &args).is_none());
        target.set(saved);
        drop(immediate);
        assert!(project(&mut e, &callback, &args).is_some());
        let mut peer = Evaluator::for_stdin_document().unwrap();
        if peer.expansion_revision == revision {
            peer.runtime_call("xar", vec![read("(old)"), symbol("new")]).unwrap();
        }
        let helper = e.globals["okparms"].clone();
        let Value::Closure(owner) = &helper else { panic!() };
        let Value::Pair(root) = owner.body.clone() else { panic!() };
        peer.call(helper, vec![read("((k v))")], &Scope::default(), 0).unwrap();
        assert_eq!(root.host_expansion.borrow().as_ref().unwrap().revision, peer.expansion_revision);
        assert!(project(&mut e, &callback, &args).is_none());
        assert_eq!(root.host_expansion.borrow().as_ref().unwrap().revision, peer.expansion_revision);
        assert_eq!(e.expansion_revision, revision);
    }

    #[test]
    fn projection_reads_each_capture_and_runs_a_declined_effect_once() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, callback) = fixture();
        let [_, _, lexical, _, _] = fields(&callback).unwrap();
        let cell = base::aot::live_association(&symbol("rows"), lexical).unwrap();
        let args = read(r#"((a ("leaf" v)))"#);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let table = eval(&mut e, "chars");
        assert!(project(&mut e, &callback, &args).is_some());
        peer.runtime_call("xdr", vec![cell.clone(), table]).unwrap();
        assert!(project(&mut e, &callback, &args).is_none());
        peer.runtime_call("xdr", vec![cell.clone(), read(r#"(("tag" "leaf"))"#)]).unwrap();
        assert!(project(&mut e, &callback, &args).is_none());
        peer.runtime_call("xdr", vec![cell, Value::Nil]).unwrap();
        assert!(project(&mut e, &callback, &args).is_some());
        assert!(project(&mut e, &callback, &read("((a mutate))")).is_none());
        crate::assert_value(&eval(&mut e, "projection-events"), "((one two))");
        crate::assert_value(&eval(&mut e, "(projection-row '(a mutate))"), "(a (two))");
        crate::assert_value(&eval(&mut e, "projection-events"), "((two))");
    }

    fn private_site(e: &Evaluator, name: &str, path: &str) -> Rc<crate::Pair> {
        let Value::Closure(owner) = &e.globals[name] else { panic!() };
        let mut current = owner.body.clone();
        for step in path.bytes() {
            let Value::Pair(pair) = current else { panic!() };
            current = if step == b'a' { pair.borrow().0.clone() } else { pair.borrow().1.clone() };
        }
        let Value::Pair(site) = current else { panic!() };
        site
    }

    #[test]
    fn projection_direct_quote_requires_a_warm_target_and_observes_peer_displacement() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, callback) = fixture();
        let args = read(r#"((a ("leaf" v)))"#);
        let site = private_site(&e, "applylit", "dddadddadddadadda");
        let target = || site.host_expansion.borrow().as_ref().unwrap()
            .immediate_call.as_ref().unwrap().target.get();
        assert!(target() == Some(Primitive::Cdr));
        site.host_expansion.borrow().as_ref().unwrap()
            .immediate_call.as_ref().unwrap().target.set(None);
        assert!(project(&mut e, &callback, &args).is_none());
        assert!(target().is_none());
        let form = Value::Pair(site.clone());
        e.eval(form.clone(), &Scope::default(), 0).unwrap();
        assert!(target() == Some(Primitive::Cdr));
        assert!(project(&mut e, &callback, &args).is_some());
        assert!(target() == Some(Primitive::Cdr));
        let mut peer = Evaluator::for_stdin_document().unwrap();
        if peer.expansion_revision == e.expansion_revision {
            peer.runtime_call("xar", vec![read("(old)"), symbol("new")]).unwrap();
        }
        peer.eval(form, &Scope::default(), 0).unwrap();
        assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, peer.expansion_revision);
        assert!(project(&mut e, &callback, &args).is_none());
        assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, peer.expansion_revision);
    }

    #[test]
    fn projection_interpreted_helpers_keep_the_original_image_seal() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for name in ["okparms", "bootstrap-case-thunks"] {
            let (mut e, callback) = fixture();
            let args = read(r#"((a ("leaf" v)))"#);
            assert!(project(&mut e, &callback, &args).is_some());
            let Value::Closure(owner) = &e.globals[name] else { panic!() };
            assert!(owner.aot.get().is_none());
            let site = private_site(&e, name, "");
            assert!(site.compiled_syntax.get());
            let original = site.borrow().0.clone();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            peer.runtime_call("xar", vec![Value::Pair(site.clone()), symbol("quote")]).unwrap();
            assert!(project(&mut e, &callback, &args).is_none());
            let (mut fresh, fresh_callback) = fixture();
            assert!(project(&mut fresh, &fresh_callback, &args).is_some());
            e.activate_bundled_compiler(false);
            assert!(project(&mut e, &callback, &args).is_none());
            peer.runtime_call("xar", vec![Value::Pair(site), original]).unwrap();
            // The shared clock invalidates the new proof too. Only a new
            // image can authenticate the restored source again.
            assert!(project(&mut fresh, &fresh_callback, &args).is_none());
            e.activate_bundled_compiler(false);
            assert!(project(&mut e, &callback, &args).is_none());
        }
    }

    #[test]
    fn projection_mixed_vref_peer() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def live-inner (rows key (o d)) (let r (get key rows) (if r (cadr r) d)))");
        eval(&mut e, "(def live-value (x (o option)) (if (id x 'unused) (xar x t) x))");
        eval(&mut e, "(def live-second (one two (o three)) (if (id one 'unused) (xar one t) two))");
        eval(&mut e, r#"(def live-warm (v (o tag) (o rev))
            (if (id tag 'invalid) (err 'invalid))
            (if (id tag t) (set tag nil))
            (withs (kind v expected (live-inner tag "type"))
              (if (and expected (= expected kind)) (err 'unexpected))
              (let item (if (= kind "tree") (list kind) kind)
                (if (= kind "tree") (err 'tree))
                (let callback (live-inner rev 'read) (if callback (callback item) item)))))"#);
        eval(&mut e, r#"(set live-row (let state nil (fn ((k v))
            (list k (live-warm v (live-inner (live-inner state "properties") k)
                                 (live-inner (live-inner state 'props) k))))))"#);
        eval(&mut e, "(map live-row '((a some) (b other) (c third)))");
        let root = private_site(&e, "vref", "");
        let hot = |e: &Evaluator| root.host_expansion.borrow().as_ref()
            .is_some_and(|entry| entry.revision == e.expansion_revision);
        assert!(!hot(&e));
        let answer = eval(&mut e,
            "(let state nil (map (fn ((k v)) (list k (live-second (live-value v) k))) '((a x))))");
        crate::assert_value(&answer, "((a a))");
        assert!(hot(&e));
        let alternative = private_site(&e, "vref", "ddd");
        peer.runtime_call("xar", vec![Value::Pair(alternative),
            read("(mev stack (cons 'edited results) machine)")]).unwrap();
        crate::assert_value(&eval(&mut e, "(list id t (if t t))"), "((lit prim id) t t)");
    }

    #[test]
    fn projection_preserves_missing_and_displaced_private_resolutions() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for key in ["host-expand-pattern-fn", "bootstrap-expand-if", "bootstrap-expand-let",
                    "bootstrap-expand-quote", "join", "cdr", "car", "type", "id"] {
            let (mut e, callback) = fixture();
            let args = read(r#"((a ("leaf" v)))"#);
            let saved = e.primitive_resolution.1.remove(key);
            let optional = matches!(key, "bootstrap-expand-let" | "type" | "id" | "car");
            let result = project(&mut e, &callback, &args);
            assert_eq!(result.is_some(), optional, "{key}");
            assert!(!e.primitive_resolution.1.contains_key(key), "{key}");
            let replacement = match key {
                "host-expand-pattern-fn" => e.globals["bootstrap-expand-if"].clone(),
                "bootstrap-expand-if" | "bootstrap-expand-let" | "bootstrap-expand-quote" =>
                    e.globals["host-expand-pattern-fn"].clone(),
                "join" => Value::Primitive(Primitive::Car),
                _ => Value::Primitive(Primitive::Join),
            };
            e.primitive_resolution.1.insert(Rc::from(key), replacement.clone());
            assert!(project(&mut e, &callback, &args).is_none(), "{key}");
            assert!(identical(&e.primitive_resolution.1[key], &replacement));
            e.primitive_resolution.1.remove(key);
            if optional {
                let seal = e.library.projection_seal.take();
                let globe = e.globals["globe"].clone();
                let ordinary = e.runtime_call("applyf", vec![callback.clone(), args.clone(), Value::Nil,
                    Value::Nil, Value::Nil, list([Value::Nil, globe])]).unwrap();
                e.library.projection_seal = seal;
                crate::assert_value(&ordinary, "(a v)");
                assert!(!e.primitive_resolution.1.contains_key(key), "{key}");
            }
            if let Some(saved) = saved { e.primitive_resolution.1.insert(Rc::from(key), saved); }
        }
    }

    #[test]
    fn projection_observer_and_live_alias() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        use crate::eval::base::function_observer;
        let (mut e, callback) = fixture();
        let args = read(r#"((a ("leaf" v)))"#);
        assert!(project(&mut e, &callback, &args).is_some());
        {
            let _guard = function_observer::EvaluationScope::enter(&e.profile_control);
            function_observer::interactive_start(&e, Value::Nil).unwrap();
            function_observer::refresh(&e);
            assert!(function_observer::active());
            assert!(project(&mut e, &callback, &args).is_none());
            function_observer::interactive_stop(&e).unwrap();
        }
        assert!(project(&mut e, &callback, &args).is_some());
        let child=eval(&mut e,"projection-child");
        let globe=e.globals["globe"].clone();
        let cell=base::aot::live_association(&symbol("projection-child"),globe).unwrap();
        let mut peer=Evaluator::for_stdin_document().unwrap();
        let alias=eval(&mut e, "projection-get");
        peer.runtime_call("xdr",vec![cell.clone(),alias]).unwrap();
        assert!(project(&mut e, &callback, &args).is_none());
        peer.runtime_call("xdr",vec![cell,child]).unwrap();
        crate::assert_value(&eval(&mut e, r#"(projection-row '(a ("leaf" v)))"#),"(a v)");
    }
}
