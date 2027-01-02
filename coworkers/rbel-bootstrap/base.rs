//! Rust-side Bel execution: primitive registration, special forms, and calls.
//!
//! The reader in bootstrap.rs installs the Bel reader and evaluator. After
//! startup, Bel handles ordinary document syntax and evaluation. The Rust evaluator runs the
//! startup forms and the closures that implement the Bel evaluator.

use super::{
    entry, identical, list, proper_list, read_list_into, symbol, text_value, value_for,
    Bindings, Closure, Document, Evaluator, GlobalBindings, Primitive, Rc, Result, Scope, Value,
};

use super::super::{source::{Source, SourceContext, SourceSite}, HostExpansion, ImmediateCall, Pair};

#[path = "execution.rs"]
mod execution;

#[path = "function_observer.rs"]
pub(super) mod function_observer;

#[cfg(any(rbel_startup_images, rbel_compile_builder))]
#[path = "aot.rs"]
pub(super) mod aot;

#[cfg(test)]
#[path = "large_integer_tests.rs"]
mod large_integer_tests;

pub(super) struct Program {
    pub(super) revision: u64,
    form: ControlForm,
    compiled_at: u64,
}

#[derive(Clone)]
enum ControlForm {
    HostCall { function: Value, arguments: Value },
    Branch { test: Value, yes: Value, no: Value },
    Template { call: Rc<TemplateCall>, revision: u64 },
}

const TEMPLATE_CALL_LIMIT: usize = 64;

#[cfg(all(test, rbel_startup_images))]
std::thread_local! {
    static REPL_FIELD_BINDING_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(all(test, rbel_startup_images))]
std::thread_local! {
    static FIXED_QUASIQUOTE_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

struct TemplateCall {
    source: Value,
    callable: Value,
    name: Rc<str>,
    target: std::cell::Cell<Option<(u64, Primitive)>>,
    left: TemplateOperand,
    right: TemplateOperand,
}

struct TemplateOperand {
    source: Value,
    nested: Option<Rc<TemplateCall>>,
}

// Even a pure private call can fill shared expansion sites. After a peer
// edits syntax, another VM can observe both a fill and the entry it evicted.
// Save only actual cache changes, never a copy of the syntax graph.
#[cfg(rbel_startup_images)]
pub(super) struct ExpansionHistory(Vec<ExpansionChange>);

#[cfg(rbel_startup_images)]
enum ExpansionChange {
    Site(Rc<Pair>, bool, Option<Box<HostExpansion>>),
    Immediate(Rc<Pair>),
    Template(Rc<TemplateCall>, Option<(u64, Primitive)>),
}

#[cfg(rbel_startup_images)]
impl Evaluator {
    // Only for synchronous, read-only, non-reentrant private calls. A
    // speculative attempt must finish before performing any real writes.
    fn record_expansions<T>(
        &mut self, keep_success: bool, attempt: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<T> {
        if self.library.expansion_history.is_some() { return None; }
        let resolution = self.primitive_resolution.clone();
        self.library.expansion_history = Some(ExpansionHistory(Vec::new()));
        let result = attempt(self);
        let history = self.library.expansion_history.take().expect("read-only call");
        self.finish_region_attempt(keep_success && result.is_some());
        if !keep_success || result.is_none() {
            self.primitive_resolution = resolution;
            // Reverse order matters when a filled immediate target was then
            // displaced by a newer expansion at the very same site.
            for change in history.0.into_iter().rev() {
                match change {
                    ExpansionChange::Site(site, stable, previous) => {
                        site.host_expansion.replace(previous);
                        site.stable_expansion_shape.set(stable);
                    }
                    ExpansionChange::Immediate(site) => {
                        let entry = site.host_expansion.borrow();
                        let call = entry.as_ref().and_then(|e| e.immediate_call.as_ref());
                        call.expect("restored immediate site").target.set(None);
                    }
                    ExpansionChange::Template(call, previous) => call.target.set(previous),
                }
            }
            // The thread-wide invalidation clock remains monotonic.
        }
        result
    }

    pub(super) fn with_expansion_history<T>(
        &mut self, attempt: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<T> {
        self.record_expansions(true, attempt)
    }

    pub(super) fn isolated_expansions<T>(
        &mut self, attempt: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<T> {
        self.record_expansions(false, attempt)
    }

    pub(super) fn at_pending_writes<T>(
        &mut self, count: usize, call: impl FnOnce(&mut Self) -> Option<T>,
    ) -> Option<T> {
        self.library.expansion_history.as_ref()?;
        let start = self.expansion_revision;
        self.expansion_revision = start.checked_add(count as u64)?;
        let result = call(self);
        self.expansion_revision = start;
        result
    }
}

impl TemplateOperand {
    fn compile(source: Value, fuel: &mut usize) -> Self {
        let nested = TemplateCall::compile(&source, fuel);
        Self { source, nested }
    }

    fn start(&self, revision: u64) -> Step {
        if let Some(nested) = &self.nested {
            Step::Template(nested.clone(), revision)
        } else {
            Step::Eval(self.source.clone())
        }
    }
}

impl TemplateCall {
    fn compile(source: &Value, fuel: &mut usize) -> Option<Rc<Self>> {
        if *fuel == 0 { return None; }
        let split = |value: &Value| match value {
            Value::Pair(pair) => {
                let (head, tail) = pair.borrow().clone();
                Some((head, tail, pair.clone()))
            }
            _ => None,
        };
        let (callable, operands, root) = split(source)?;
        let (Value::Symbol(literal), fields, tag1) = split(&callable)? else { return None };
        if literal.as_ref() != "lit" { return None; }
        let (Value::Symbol(tag), fields, tag2) = split(&fields)? else { return None };
        if tag.as_ref() != "prim" { return None; }
        let (Value::Symbol(name), Value::Nil, tag3) = split(&fields)? else { return None };
        let (left, operands, arg1) = split(&operands)?;
        let (right, Value::Nil, arg2) = split(&operands)? else { return None; };
        *fuel -= 1;
        for pair in [root, tag1, tag2, tag3, arg1, arg2] {
            pair.compiled_syntax.set(true);
        }
        Some(Rc::new(Self {
            source: source.clone(), callable, name,
            target: std::cell::Cell::new(None),
            left: TemplateOperand::compile(left, fuel),
            right: TemplateOperand::compile(right, fuel),
        }))
    }
}

struct Fold {
    target: Rc<Closure>,
    function: Value,
    state: Value,
    items: Value,
    tail_operand: Value,
    dependencies: super::CompilerDependencies,
}

#[cfg(all(feature = "scheduling", rbel_startup_images))]
#[path = "scheduling/equality.rs"]
mod equality;

#[cfg(all(feature = "scheduling", rbel_startup_images))]
#[path = "scheduling/map.rs"]
pub(super) mod map;

enum Step {
    #[cfg(feature = "scheduling")]
    Await(Box<scheduling::Call>),
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    MapScan(Box<map::Scan>, Rc<Closure>, Vec<Value>),
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    FlatEqual(Box<equality::Scan>),
    #[cfg(feature = "scheduling")]
    Symbol(Box<symbols::Scan>),
    #[cfg(feature = "scheduling")]
    SymbolText(Box<symbols::SymbolText>),
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    ListWalk(Box<aot::lists::Walk>),
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    Append(Box<aot::lists::Append>),
    Fold(Box<Fold>),
    Done(Value),
    Eval(Value),
    Call(Value, Vec<Value>),
    Template(Rc<TemplateCall>, u64),
    AtSource { source: Value, action: Box<Step> },
}

enum Argument {
    Ready(Value),
    Evaluate(Value),
}

#[cfg(rbel_startup_images)]
pub(super) struct ImageLetMacros {
    binding: Value,
    function: Value,
}

#[cfg(rbel_startup_images)]
impl ImageLetMacros {
    pub(super) fn certify(evaluator: &mut Evaluator) -> Option<Self> {
        // These exact two native expanders run before the source initializer.
        // Attaching a native plan already validates its source and empty capture.
        // Both shortcuts rely on the compiled helper emitting a plain rbel-closure.
        if !evaluator.library.canonical_host_if(&evaluator.globals) { return None; }
        let read = |text| crate::Reader::new(text).read_one().ok();
        let macro_target = |e: &mut Evaluator, name, descriptor, target| {
            let binding = e.globals.get(name)?.clone();
            if !matches_syntax(&binding, &read(descriptor)?, &mut 16)
                || !aot::protected_macro_binding(e, &binding, target)
            { return None; }
            let registered = e.resolve_primitive(&symbol(target))?;
            let Value::Closure(closure) = &registered else { return None };
            if !identical(&registered, e.globals.get(target)?)
                || closure.aot.for_evaluator(e).is_none() { return None; }
            Some((binding, closure.clone()))
        };
        let (binding, expander) = macro_target(evaluator, "let",
            "(lit mac (lit prim bootstrap-expand-let))", "bootstrap-expand-let")?;
        if !matches_syntax(&expander.body,
            &read("(join (join 'fn (join (join pattern nil) (join body nil))) (join value nil))")?,
            &mut 64) || !matches_syntax(&expander.parameters, &read("(pattern value body)")?, &mut 8)
        { return None; }
        let (function, target) = macro_target(evaluator, "fn",
            "(lit static-mac (lit prim host-expand-pattern-fn))", "host-expand-pattern-fn")?;
        aot::certified_simple_fn_plan(target.aot.for_evaluator(evaluator)).then_some(Self { binding, function })
    }
}

enum Continuation {
    Fold(Box<Fold>),
    #[cfg(rbel_startup_images)]
    Construct(Value, Vec<Value>),
    Operator { syntax: Rc<Pair>, operands: Vec<Value>, operand_revision: u64 },
    Arguments {
        callable: Value,
        operands: Vec<Value>,
        index: usize,
    },
    Branch { yes: Value, no: Value },
    #[cfg(rbel_startup_images)]
    LetBody { name: Rc<str>, body: Value },
    TemplateLeft { call: Rc<TemplateCall>, revision: u64 },
    TemplateRight { call: Rc<TemplateCall>, revision: u64, left: Value },
    HostFunction { arguments: Value },
    HostArguments { callable: Value },
    Expansion { syntax: Rc<Pair>, callable: Value, starting_revision: u64 },
    Macro,
    Source { body: Value },
    RestoreSource(SourceContext),
}

struct Frame {
    continuation: Continuation,
    scope: Rc<Scope>,
    depth: usize,
}

#[cfg(feature = "scheduling")]
#[path = "scheduling/evaluation.rs"]
mod scheduling;
#[cfg(feature = "scheduling")]
pub use scheduling::{Evaluation, Turn};

#[cfg(feature = "scheduling")]
#[path = "scheduling/symbols.rs"]
mod symbols;
#[cfg(feature = "scheduling")]
pub use symbols::{SymbolRead, SymbolTurn, Cleanup};

enum MachineExit {
    Done(Value),
    #[cfg(feature = "scheduling")]
    Suspended(Box<scheduling::Pending>),
}

struct Machine {
    frames: Vec<Frame>,
    operand_buffers: Option<Vec<Vec<Value>>>,
    scope: Rc<Scope>,
    depth: usize,
}

impl Machine {
    fn read_operands(&mut self, syntax: Value) -> Result<Vec<Value>> {
        let buffers = self.operand_buffers.get_or_insert_with(Vec::new);
        let mut operands = buffers.pop().unwrap_or_default();
        read_list_into(syntax, &mut operands)?;
        Ok(operands)
    }

    fn recycle_operands(&mut self, mut operands: Vec<Value>) {
        let Some(buffers) = &mut self.operand_buffers else { return; };
        if buffers.len() < 16 && (1..=8).contains(&operands.capacity()) {
            operands.clear();
            buffers.push(operands);
        }
    }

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
    fn decode_branch(operands: &Value) -> Option<Self> {
        let Value::Pair(test) = operands else { return None };
        let test = test.borrow();
        let Value::Pair(yes) = &test.1 else { return None };
        let yes = yes.borrow();
        let Value::Pair(no) = &yes.1 else { return None };
        let no = no.borrow();
        if !matches!(no.1, Value::Nil) {
            return None;
        }
        Some(Self::Branch {
            test: test.0.clone(),
            yes: yes.0.clone(),
            no: no.0.clone(),
        })
    }

    fn start(self, machine: &mut Machine) -> Step {
        match self {
            Self::HostCall { function, arguments } => machine.await_step(
                Step::Eval(function), Continuation::HostFunction { arguments },
            ),
            Self::Branch { test, yes, no } => machine.await_step(
                Step::Eval(test), Continuation::Branch { yes, no },
            ),
            Self::Template { call, revision } => Step::Template(call, revision),
        }
    }
}

impl Program {
    // VM-only closures can share source with another evaluator just as
    // native plans do. After a possible edit, compare only decoded fields.
    // Keep the original stamp even on a match, as a replacement spine
    // with identical operands can introduce unmarked cells. The original
    // program bounds the walk even if the new syntax contains cycles.
    pub(super) fn matches_private_source(&self, body: &Value) -> bool {
        if self.compiled_at != u64::MAX && self.compiled_at == crate::PROGRAM_WRITES.get()
            && !matches!(body, Value::Pair(pair) if pair.private_source.get())
        { return true; }
        // A fresh equal spine is still unsafe. An earlier argument can
        // write to it before a nested call starts. Without a syntax mark
        // that write would not trigger the VM's mid-call revision check.
        fn decoded<const N: usize>(value: &Value) -> Option<[Value; N]> {
            fields_if(value, |link| link.compiled_syntax.get())
        }
        fn template(call: &TemplateCall) -> bool {
            let Some([operator, left, right]) = decoded(&call.source) else { return false };
            let Some([literal, tag, name]) = decoded(&operator) else { return false };
            identical(&operator, &call.callable) && compact_named(&literal, "lit")
                && compact_named(&tag, "prim") && compact_named(&name, &call.name)
                && identical(&left, &call.left.source) && identical(&right, &call.right.source)
                && [&call.left, &call.right].iter().all(|arg|
                    arg.nested.as_deref().is_none_or(template))
        }
        match &self.form {
            ControlForm::Branch { test, yes, no } => decoded(body).is_some_and(|[op, t, y, n]|
                compact_named(&op, "rbel-branch") && identical(&t, test)
                    && identical(&y, yes) && identical(&n, no)),
            ControlForm::HostCall { function, arguments } => decoded(body).is_some_and(|[op, f, args]|
                compact_named(&op, "rbel-host-call") && identical(&f, function) && identical(&args, arguments)),
            ControlForm::Template { call, .. } => template(call),
        }
    }

    #[cfg(rbel_startup_images)]
    fn may_compile(body: &Pair) -> bool {
        // Computed operators can build a primitive template. Both control
        // forms also mark source pairs while constructing the closure.
        !matches!(&body.borrow().0, Value::Symbol(name)
            if !matches!(name.as_ref(), "rbel-host-call" | "rbel-branch"))
    }

    pub(super) fn compile(body: &Value, revision: u64) -> Option<Self> {
        let Value::Pair(root) = body else { return None };
        let (operator, mut tail) = root.borrow().clone();
        let Value::Symbol(name) = operator else {
            let mut fuel = TEMPLATE_CALL_LIMIT;
            let call = TemplateCall::compile(body, &mut fuel)?;
            return Some(Self {
                revision, form: ControlForm::Template { call, revision },
                compiled_at: crate::PROGRAM_WRITES.get(),
            });
        };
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
        Some(Self { revision, form, compiled_at: crate::PROGRAM_WRITES.get() })
    }
}

// Compare a live callable to a private copy of an audited syntax tree.
// The node budget also bounds cyclic or malformed patterns from runtime code.
fn matches_syntax(actual: &Value, expected: &Value, budget: &mut usize) -> bool {
    if identical(actual, expected) { return true; }
    let (Value::Pair(actual), Value::Pair(expected)) = (actual, expected) else { return false };
    if *budget == 0 { return false; }
    *budget -= 1;
    let (actual, expected) = (actual.borrow(), expected.borrow());
    matches_syntax(&actual.0, &expected.0, budget) && matches_syntax(&actual.1, &expected.1, budget)
}

// Optional evaluator metadata can be absent from a program's cyclic dictionary.
// Inspect each association-list link once, preserving the first matching cell.
fn binding_before_cycle(key: &Value, mut entries: Value) -> Value {
    let mut visited = std::collections::HashSet::new();
    while let Value::Pair(link) = entries {
        if !visited.insert(Rc::as_ptr(&link)) { break; }
        let (cell, tail) = link.borrow().clone();
        if let Value::Pair(pair) = &cell {
            if identical(key, &pair.borrow().0) { return cell; }
        }
        entries = tail;
    }
    Value::Nil
}

fn region_prefix_arguments(evaluator: &mut Evaluator, mut plan: Value, subject: &Value) -> Result<Value> {
    let mut arguments = Vec::new();
    for _ in 0..=48 {
        let Value::Pair(cell) = plan else {
            return if matches!(plan, Value::Nil) { Ok(list(arguments)) }
                else { Err("invalid compiled binding plan".into()) };
        };
        let (step, rest) = cell.borrow().clone();
        let Value::Pair(step) = step else { return Err("invalid compiled binding step".into()); };
        let (operation, mut path) = step.borrow().clone();
        let Value::Symbol(operation) = operation else { return Err("invalid compiled binding operation".into()); };
        let mut directions = [false; 24];
        let mut length = 0;
        while let Value::Pair(link) = path {
            let (direction, tail) = link.borrow().clone();
            *directions.get_mut(length).ok_or("compiled binding projection too deep")? = !matches!(direction, Value::Nil);
            length += 1;
            path = tail;
        }
        if !matches!(path, Value::Nil) { return Err("invalid compiled binding projection".into()); }
        let mut value = subject.clone();
        for &first in directions[..length].iter().rev() {
            value = pair_field(&value, first)?;
        }
        match operation.as_ref() {
            "pair" if value.type_name() != "pair" => return Primitive::Error.call(evaluator, &[symbol("underargs")]),
            "empty" if !matches!(value, Value::Nil) => return Primitive::Error.call(evaluator, &[symbol("overargs")]),
            "pair" | "empty" => {}
            "bind" => arguments.push(value),
            _ => return Err("invalid compiled binding operation".into()),
        }
        plan = rest;
    }
    Err("compiled binding plan too long".into())
}

fn try_character_lookup(evaluator: &mut Evaluator, args: &[Value], stream: bool) -> Option<Value> {
    let mut guard = evaluator.character_guard.take()?;
    let result = if stream { guard.lookup_stream(args) } else { guard.lookup(args) };
    evaluator.character_guard = Some(guard);
    let (value, changed) = result?;
    if let Some(pair) = changed {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        super::character_guard::note_region_write(&pair);
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        super::library::notify_binding_write(&pair, false);
        if pair.compiled_syntax.get() { evaluator.syntax_revision += 1; }
        if pair.public_syntax.get() {
            evaluator.public_syntax_revision += 1;
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            evaluator.note_local_region_syntax_write();
        }
        evaluator.expansion_revision += 1;
    }
    Some(value)
}

impl Primitive {
    fn is_effect_free(self) -> bool {
        matches!(self, Self::Id | Self::Type | Self::Car | Self::Cdr | Self::Join)
    }

    pub(super) fn call(self, evaluator: &mut Evaluator, args: &[Value]) -> Result<Value> {
        if self == Self::CompactEqual {
            if args.len() > 1 {
                let comparison = match args {
                    [left, right] => compare_compact_aware(left, right),
                    values => compare_many_compact_aware(values),
                };
                match comparison {
                    CompactComparison::NumericEqual => return Ok(Value::truth(true)),
                    CompactComparison::NumericDifferent => return Ok(Value::Nil),
                    CompactComparison::ResourceLimit => return Err("exact arithmetic resource limit".into()),
                    CompactComparison::Equal if evaluator.trusted_bundled_dependencies_current() => return Ok(Value::truth(true)),
                    CompactComparison::Different if evaluator.trusted_bundled_dependencies_current() => return Ok(Value::Nil),
                    _ => {}
                }
            }
            return evaluator.runtime_call("=", args.to_vec());
        }
        if self == Self::UnicodeCharOrder {
            let [a, b, chars] = args else { return Err("rbel/unicode-char-order expects three arguments".into()) };
            let codepoint = |value: &Value| match value {
                Value::Character(c) => Some(*c as u32),
                Value::Surrogate(c) => Some(*c as u32),
                _ => None,
            };
            return match (codepoint(a), codepoint(b)) {
                (Some(a), Some(b)) if super::super::streams::standard_characters_intact(chars.clone()) => {
                    Ok(list([Value::truth(a < b)]))
                }
                _ => Ok(Value::Nil),
            };
        }
        if self == Self::UnicodeStreamEntry {
            let [query, chars, mode] = args else {
                return Err("rbel/unicode-stream-entry expects three arguments".into());
            };
            return super::super::streams::unicode_stream_entry(query, chars, mode);
        }
        if self == Self::FastLibrary {
            if let [Value::Symbol(operation), callable, arguments, stack, globe] = args {
                if operation.as_ref() == "character-pending-start" {
                    let call = [callable.clone(), arguments.clone(), stack.clone(), globe.clone()];
                    return Ok(evaluator.character_guard.as_mut().and_then(|guard| guard.pending_start(&call)).unwrap_or(Value::Nil));
                }
            }
            if let [Value::Symbol(operation), callable, arguments, stack, globe, token] = args {
                if operation.as_ref() == "character-pending-finish" {
                    let call = [callable.clone(), arguments.clone(), stack.clone(), globe.clone()];
                    let valid = evaluator.character_guard.as_mut().is_some_and(|guard| guard.pending_finish(token, &call));
                    if !valid { return Ok(Value::Nil); }
                    let result = try_character_lookup(evaluator, &call, false);
                    return Ok(result.unwrap_or(Value::Nil));
                }
            }
            if let [Value::Symbol(operation), bits, table] = args {
                if operation.as_ref() == "character-stream-entry" {
                    let Some((stack, globe)) = evaluator.character_stream_context.clone() else { return Ok(Value::Nil) };
                    let Some(guard) = evaluator.character_guard.as_ref() else { return Ok(Value::Nil) };
                    let Some(virtual_match) = guard.has_matching_virtual_bits(bits) else { return Ok(Value::Nil) };
                    if !virtual_match && super::character_guard::complete_scalar_bits(bits.clone()).is_none() { return Ok(Value::Nil); }
                    let Some(gets) = guard.binding("bel/gets") else { return Ok(Value::Nil) };
                    let call = [gets, list([bits.clone(), table.clone()]), stack, globe];
                    return Ok(try_character_lookup(evaluator, &call, true).unwrap_or(Value::Nil));
                }
            }
            if let Some(value) = try_character_lookup(evaluator, args, false) { return Ok(value); }
            if let [Value::Symbol(operation), value] = args {
                if operation.as_ref() == "data-cell" {
                    return Ok(if matches!(value, Value::Pair(pair) if !pair.compiled_syntax.get() && !pair.public_syntax.get()) {
                        symbol("t")
                    } else { Value::Nil });
                }
                if operation.as_ref() == "wait-input" {
                    evaluator.streams.wait_for_input(value)?;
                    return Ok(Value::Nil);
                }
            }
            if let [Value::Symbol(operation), actual, expected] = args {
                if operation.as_ref() == "find-binding" {
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    if let Some(cell) = evaluator.public_cell(actual, expected) { return Ok(cell); }
                    return Ok(binding_before_cycle(actual, expected.clone()));
                }
                if operation.as_ref() == "matches-syntax" {
                    return Ok(if matches_syntax(actual, expected, &mut 512) { symbol("t") } else { Value::Nil });
                }
            }
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            return evaluator.fast_library(args);
            #[cfg(not(any(rbel_startup_images, rbel_compile_builder)))]
            return Ok(Value::Nil);
        }
        if self == Self::ReadResource {
            let [path] = args else { return Err("expected one resource alias".into()) };
            let alias = super::super::document_repl::bel_text(path.clone())?;
            let source = evaluator.document.resource(&alias, evaluator.origin.resource_owner.as_deref())?;
            return Ok(text_value(&source.read()?));
        }
        if self == Self::BindResources {
            let [bindings] = args else { return Err("bind-resources expects a list".into()) };
            let entries = proper_list(bindings.clone())?.into_iter().map(|entry| {
                let pair = proper_list(entry)?;
                let [Value::Symbol(alias), Value::Symbol(id)] = pair.as_slice() else {
                    return Err("expected (~name resource-id) symbols".into());
                };
                Ok((alias.to_string(), id.to_string()))
            }).collect::<Result<Vec<_>>>()?;
            evaluator.document.bind_resources(evaluator.origin.file.as_deref(), entries)?;
            return Ok(Value::Nil);
        }
        if matches!(self, Self::Load | Self::Require | Self::Loaded) {
            let [reference] = args else { return Err("load expects one path string".into()) };
            let reference = proper_list(reference.clone())?.into_iter().map(|value| match value {
                Value::Character(character) => Ok(character),
                _ => Err("load expects a path string".into()),
            }).collect::<Result<String>>()?;
            let Some(source) = evaluator.document.resolve_request(
                &reference, evaluator.origin.file.as_deref(), self != Self::Load,
            )? else {
                return Ok(if self == Self::Loaded { symbol("t") } else { Value::Nil });
            };
            if self == Self::Loaded { return Ok(Value::Nil); }
            evaluator.evaluate_source(source)?;
            return Ok(Value::Nil);
        }
        if self == Self::ReplHost {
            return super::super::document_repl::host(evaluator, args);
        }
        if self == Self::SourceMetadata {
            return match args {
                [Value::Symbol(operation), value] if operation.as_ref() == "location" => {
                    Ok(value.source_site().and_then(|site| {
                        let file = site.file.as_ref()?;
                        let line = site.line.map_or(Value::Nil, |line| text_value(&line.to_string()));
                        Some(list([text_value(&file.path().to_string_lossy()), line]))
                    }).unwrap_or(Value::Nil))
                }
                [Value::Symbol(operation), value] if operation.as_ref() == "located-p" => {
                    Ok(if value.source_site().is_some() { symbol("t") } else { Value::Nil })
                }
                [Value::Symbol(operation), left, right] if operation.as_ref() == "same-file" => {
                    fn file(value: &Value) -> Option<&Source> {
                        value.source_site()?.file.as_deref()
                    }
                    Ok(if file(left) == file(right) { symbol("t") } else { Value::Nil })
                }
                [Value::Symbol(operation), value @ Value::Pair(pair), origin] if operation.as_ref() == "remember" => {
                    pair.source.get_or_init(|| origin.source_site().cloned()
                        .unwrap_or_else(|| Rc::new(SourceSite { file: None, line: None })));
                    Ok(value.clone())
                }
                [Value::Symbol(operation), call, origin] if operation.as_ref() == "copy-site" => {
                    let site = origin.source_site().cloned()
                        .unwrap_or_else(|| Rc::new(SourceSite { file: None, line: None }));
                    Ok(call.clone().with_source(site))
                }
                _ => Err("invalid source metadata operation".into()),
            };
        }
        let arity = match self {
            Self::Type | Self::Car | Self::Cdr | Self::Error | Self::Sym | Self::Nom | Self::Rdb | Self::Cls | Self::Stat | Self::Sys | Self::ReadLine | Self::Subprocess | Self::Trace | Self::CompactIs | Self::CompactCandidate | Self::DecimalIs | Self::ExactIs | Self::ExactFormat | Self::ExactMaterialize | Self::ExactDecimalText | Self::CharFromCodepoint | Self::CharCodepoint | Self::ReplaceFiles | Self::Printable => 1,
            Self::Coin => 0,
            Self::Snapshot | Self::Id | Self::Join | Self::Xdr | Self::Xar | Self::Wrb | Self::Ops | Self::PrimitiveResult | Self::BindHost | Self::FileMatches | Self::WriteText | Self::RegionBindPrefix | Self::Capability | Self::CompactMembership | Self::ExactArithmetic | Self::ExactPart | Self::ExactCompare => 2,
            Self::Load | Self::Require | Self::Loaded | Self::BindResources | Self::ReadResource | Self::ReplHost | Self::SourceMetadata | Self::FastLibrary | Self::CompactEqual | Self::UnicodeStreamEntry | Self::UnicodeCharOrder => unreachable!(),
        };
        if args.len() > arity {
            return Err("too many arguments to bootstrap primitive".into());
        }
        let first = args.first().unwrap_or(&Value::Nil);
        let second = args.get(1).unwrap_or(&Value::Nil);
        match self {
            Self::CharFromCodepoint => {
                let number = exact_number(first, 100_000)
                    .ok_or("rbel/char-from-codepoint expects an integer")?;
                let (imaginary_negative, imaginary, imaginary_denominator) = number.imaginary.parts();
                let (negative, digits, denominator) = number.real.parts();
                if imaginary_negative || imaginary != "0" || imaginary_denominator != "1" || negative || denominator != "1" {
                    return Err("rbel/char-from-codepoint expects a nonnegative integer".into());
                }
                let codepoint = digits.parse::<u32>().ok().filter(|n| *n <= 0x10ffff)
                    .ok_or("rbel/char-from-codepoint: code point exceeds U+10FFFF")?;
                if (0xD800..=0xDFFF).contains(&codepoint) {
                    return Ok(Value::Surrogate(codepoint as u16));
                }
                Ok(Value::Character(char::from_u32(codepoint).ok_or("invalid code point")?))
            }
            Self::CharCodepoint => {
                let codepoint = match first {
                    Value::Character(character) => *character as u32,
                    Value::Surrogate(character) => *character as u32,
                    _ => return Err("rbel/char-codepoint expects a character".into()),
                };
                let digits = codepoint.to_string();
                if codepoint < 1000 {
                    let numerator = list(std::iter::repeat_n(symbol("t"), codepoint as usize));
                    let one = list([symbol("t")]);
                    Ok(list([symbol("lit"), symbol("num"),
                        list([symbol("+"), numerator, one.clone()]),
                        list([symbol("+"), Value::Nil, one])]))
                } else {
                    Ok(list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
                        list([symbol("foreign-integer"), text_value(&digits)])]))
                }
            }
            Self::Id => Ok(Value::truth(identical(first, second))),
            Self::Type => Ok(first.type_symbol()),
            Self::Car | Self::Cdr => pair_field(first, self == Self::Car),
            Self::Xar | Self::Xdr => {
                let Value::Pair(pair) = first else { return Err("expected a pair".into()) };
                if let Some(group) = evaluator.exports.get(&Rc::as_ptr(pair)).filter(|_| self == Self::Xdr).cloned() {
                    group.borrow_mut().retain(|weak| {
                        if let Some(cell) = weak.upgrade() {
                            evaluator.write_field(&cell, false, second);
                            true
                        } else {
                            evaluator.exports.remove(&weak.as_ptr());
                            false
                        }
                    });
                } else {
                    evaluator.write_field(pair, self == Self::Xar, second);
                }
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
            Self::PrimitiveResult => {
                let arguments = proper_list(second.clone())?;
                if matches!(first, Value::Primitive(Self::Error)) && arguments.len() <= 1 {
                    let message = arguments.into_iter().next().unwrap_or(Value::Nil);
                    return Ok(entry(Value::Nil, message));
                }
                let value = match first {
                    Value::Primitive(primitive) => primitive.call(evaluator, &arguments),
                    _ => evaluator.call(first.clone(), arguments, &Scope::default(), 0),
                };
                Ok(match value {
                    Ok(value) => entry(symbol("t"), value),
                    Err(message) => entry(Value::Nil, symbol(&message)),
                })
            }
            Self::Wrb => {
                let value = evaluator.streams.write_bit(first, second)?;
                evaluator.repl_output(false)?;
                Ok(value)
            },
            Self::FileMatches => files::matches(first, second),
            Self::ReplaceFiles => files::replace(first),
            Self::Printable => {
                let text = super::super::document_repl::bel_text(first.clone())?;
                Ok(Value::truth(text.chars().all(super::super::document_repl::printable)))
            }
            Self::WriteText => {
                let text = super::super::document_repl::bel_text(first.clone())?;
                super::super::trace::observe(evaluator.trace.as_ref(), "io/write-text",
                    || evaluator.streams.write_text(&text, second))?;
                evaluator.repl_output(false)?;
                Ok(Value::Nil)
            }
            Self::RegionBindPrefix => {
                let [Value::Pair(plan), subject] = args else {
                    return Err("compiled binding expects a literal plan and subject".into());
                };
                let (literal, steps) = plan.borrow().clone();
                if !matches!(literal, Value::Symbol(name) if name.as_ref() == "lit") {
                    return Err("invalid compiled binding literal".into());
                }
                region_prefix_arguments(evaluator, steps, subject)
            }
            Self::Snapshot => {
                #[cfg(all(rbel_startup_images, unix))]
                return super::snapshot::dispatch(evaluator, first, second);
                #[cfg(not(all(rbel_startup_images, unix)))]
                Ok(Value::Nil)
            }
            Self::ReadLine => evaluator.streams.read_line(first),
            Self::Subprocess => super::super::subprocess::request(&mut evaluator.streams, first, evaluator.trace.as_ref()),
            Self::Trace => {
                let fields = proper_list(first.clone())?;
                match fields.as_slice() {
                    [Value::Symbol(operation)] if operation.as_ref() == "stamp" =>
                        Ok(text_value(&super::super::trace::stamp())),
                    [Value::Symbol(operation), path] if operation.as_ref() == "start" => {
                        if evaluator.trace.is_some() { return Err("a trace is already running".into()); }
                        let path = if matches!(path, Value::Nil) { None } else {
                            Some(super::super::document_repl::bel_text(path.clone())?)
                        };
                        evaluator.trace = Some(super::super::trace::Trace::create(path.as_deref().map(std::path::Path::new))?);
                        Ok(Value::Nil)
                    }
                    [Value::Symbol(operation)] if operation.as_ref() == "stop" => {
                        let trace = evaluator.trace.take().ok_or("no trace is running")?;
                        let output = trace.stop()?;
                        Ok(if output.is_empty() { Value::Nil } else { text_value(&output) })
                    }
                    [Value::Symbol(operation), path] if operation.as_ref() == "profile-start" => {
                        function_observer::interactive_start(evaluator, path.clone())?;
                        Ok(Value::Nil)
                    }
                    [Value::Symbol(operation)] if operation.as_ref() == "profile-stop" => {
                        let output = function_observer::interactive_stop(evaluator)?;
                        Ok(if output.is_empty() { Value::Nil } else { text_value(&output) })
                    }
                    _ => Err("expected stamp, start, stop, profile-start or profile-stop".into()),
                }
            }
            Self::Capability => {
                let name = match first {
                    Value::Symbol(name) => name.to_string(),
                    _ => super::super::document_repl::bel_text(first.clone())
                        .map_err(|_| "capability name must be text or a symbol".to_string())?,
                };
                if let Some(callback) = evaluator.capabilities.get(name.as_str()).cloned() {
                    callback(second.clone()).map_err(|error| format!("host capability {name}: {error}"))
                } else if name == "log/encode-entry" {
                    super::super::log_entry::encode(second)
                } else if name == "log/decode-entry" {
                    super::super::log_entry::decode(second)
                } else if matches!(name.as_str(), "json/encode" | "json/decode") {
                    super::super::trace::observe(evaluator.trace.as_ref(), &name, ||
                        super::super::json::schema::call(&name, second))
                } else {
                    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
                    { super::super::wasm_host::call(&name, second.clone()) }
                    #[cfg(not(all(target_os = "wasi", rbel_wasm_embed)))]
                    { Err(format!("missing host capability: {name}")) }
                }
            },
            Self::Rdb => evaluator.streams.read_bit(first),
            Self::Ops => evaluator.streams.open(&super::super::document_repl::bel_text(first.clone())?, second),
            Self::Cls => evaluator.streams.close(first),
            Self::Stat => evaluator.streams.status(first),
            Self::Sym => {
                let name = super::super::document_repl::bel_text(first.clone())?;
                Ok(if name == "nil" { Value::Nil } else { symbol(&name) })
            }
            Self::Nom => match first {
                Value::Nil => Ok(super::text_value("nil")),
                Value::Symbol(name) => Ok(super::text_value(name)),
                _ => Err("nom expects a symbol".into()),
            },
            Self::Sys => {
                let command = super::super::document_repl::bel_text(first.clone())?;
                #[cfg(target_os = "wasi")]
                { let _ = command; Err("sys: subprocesses are unavailable on WASI".into()) }
                #[cfg(not(target_os = "wasi"))]
                {
                    let status = std::process::Command::new("sh").args(["-c", &command]).status()
                        .map_err(|e| format!("sys: {e}"))?;
                    if status.success() { Ok(Value::Nil) } else { Err(format!("sys: {status}")) }
                }
            }
            Self::CompactIs => Ok(Value::truth(is_valid_compact(first))),
            Self::DecimalIs => Ok(Value::truth(is_valid_compact_decimal(first))),
            Self::ExactIs => Ok(Value::truth(is_valid_exact(first))),
            Self::ExactArithmetic => exact_arithmetic_call(evaluator, first, second),
            Self::ExactFormat => Ok(super::text_value(&exact_format(first)?)),
            Self::ExactPart => exact_part(evaluator, first, second),
            Self::ExactCompare => exact_compare(first, second),
            Self::ExactMaterialize => exact_materialize(evaluator, first),
            Self::ExactDecimalText => exact_decimal_text(evaluator, first),
            Self::CompactCandidate => Ok(Value::truth(contains_compact_candidate(first))),
            Self::CompactMembership => Ok(Value::truth(membership_requires_public(first, second))),
            Self::Coin => {
                use std::hash::BuildHasher;
                let bits = std::collections::hash_map::RandomState::new().hash_one(0u8);
                Ok(if bits & 1 == 1 { symbol("t") } else { Value::Nil })
            }
            Self::Error => Err(evaluator.error_text(first.clone())),
            Self::Join => Ok(Value::pair(first.clone(), second.clone())),
            Self::Load | Self::Require | Self::Loaded | Self::BindResources | Self::ReadResource | Self::ReplHost | Self::SourceMetadata | Self::FastLibrary | Self::CompactEqual | Self::UnicodeStreamEntry | Self::UnicodeCharOrder => unreachable!(),
        }
    }
}

#[inline]
fn pair_field(value: &Value, head: bool) -> Result<Value> {
    match value {
        Value::Nil => Ok(Value::Nil),
        Value::Pair(pair) => {
            let fields = pair.borrow();
            Ok(if head { fields.0.clone() } else { fields.1.clone() })
        }
        _ => Err("expected a pair".into()),
    }
}

// This conservative optimization check follows pair identity so cyclic data
// terminates. A possible candidate or an exhausted budget declines the fast
// path; validation and the result belong to the public language functions.
const COMPACT_LIMIT: usize = 512;

pub(super) fn contains_compact_candidate(value: &Value) -> bool {
    scan_compact_candidate(value, Some(COMPACT_LIMIT))
}

// These callback operations visit their complete input. One exact, cycle-aware
// scan avoids a budget cliff while keeping unknown callbacks on the public path
// whenever any compact candidate can be reached.
pub(super) fn contains_compact_candidate_for_full_traversal(value: &Value) -> bool {
    scan_compact_candidate(value, None)
}

// A positive result is an exact tag reachable from a particular callback.
// No callback or list is retained. Pair edits through any live alias or
// evaluator on the thread invalidate the observation.
#[derive(Default)]
pub(super) struct MapCompact {
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    clean_tail: Option<(std::rc::Weak<Pair>, u64)>,
    #[cfg(all(feature = "scheduling", rbel_startup_images))]
    dispatch: Option<(Value, map::Inspection)>,
    #[cfg(rbel_startup_images)]
    tag: Option<(std::rc::Weak<Pair>, u64)>,
}

// These walks never call the evaluator or run user code. Share marks only
// across the elements of one walk and clear them even on early returns.
#[derive(Default)]
pub(super) struct ScanMarks {
    pairs: Vec<Rc<Pair>>,
    count_small: bool,
}
impl ScanMarks {
    // Counting skips marks on the private denominator. Limit that shortcut
    // to one bounded walk or the unbounded walks of a single map. With
    // reusable marks a later bounded walk can see the exposed denominator.
    fn for_one_walk() -> Self {
        Self { pairs: Vec::new(), count_small: true }
    }

    pub(super) fn visit(&mut self, pair: &Rc<Pair>) -> bool {
        if pair.compact_seen.replace(true) { return false; }
        self.pairs.push(pair.clone());
        true
    }
}
impl Drop for ScanMarks {
    fn drop(&mut self) {
        for pair in &self.pairs { pair.compact_seen.set(false); }
    }
}

impl MapCompact {
    pub(super) fn check(&mut self, arguments: &Value) -> bool {
        let Some([callback, mut input]) = fields(arguments) else {
            return map_inputs_may_contain_compact(arguments);
        };
        let Value::Pair(first) = &input else { return !matches!(input, Value::Nil) };
        let mut checkpoint = Rc::as_ptr(first);
        #[cfg(rbel_startup_images)]
        if let (Value::Pair(root), Some((known, writes))) = (&callback, &self.tag) {
            if known.as_ptr() == Rc::as_ptr(root)
                && *writes != u64::MAX && *writes == crate::SYNTAX_WRITES.get()
            { return true; }
        }
        let mut values = ScanMarks::for_one_walk();
        #[cfg(all(feature = "scheduling", rbel_startup_images))]
        let checked = self.scheduled_check(arguments, &callback);
        #[cfg(not(all(feature = "scheduling", rbel_startup_images)))]
        let checked: Option<bool> = None;
        // A synchronous map can defer numeric validation to the compiled
        // callback's operand bridges. The library still requires a pure
        // region before calling it and falls back to public Bel on failure.
        // Never bypass a budgeted dispatch or the row checks below.
        #[cfg(all(feature = "scheduling", rbel_startup_images))]
        let synchronous = self.dispatch.is_none();
        #[cfg(all(not(feature = "scheduling"), rbel_startup_images))]
        let synchronous = true;
        #[cfg(rbel_startup_images)]
        let checked = checked.or_else(|| {
            if synchronous && super::planner::enabled()
                && matches!(fields(&callback), Some([tag, kind, Value::Pair(_), _, _])
                    if identical(&tag, &symbol("lit")) && identical(&kind, &symbol("clo")))
            {
                Some(false)
            } else { None }
        });
        if let Some(decline) = checked {
            if decline { return true; }
        } else if scan_compact_candidate_with_seen(&callback, None, &mut values) {
            #[cfg(rbel_startup_images)]
            if let Value::Pair(root) = callback {
                self.tag = Some((Rc::downgrade(&root), crate::SYNTAX_WRITES.get()));
            }
            return true;
        }
        // A single spine needs only Brent's cycle check. Keep it
        // separate from element graphs, which can refer to later rows.
        // The original arguments keep the checkpoint alive.
        let mut links = 0usize;
        while let Value::Pair(cell) = input {
            let row = cell.borrow();
            if scan_compact_candidate_with_seen(&row.0, None, &mut values) { return true; }
            if let Value::Pair(tail) = &row.1 {
                if Rc::as_ptr(tail) == checkpoint { return true; }
                links += 1;
                if links.is_power_of_two() { checkpoint = Rc::as_ptr(tail); }
            }
            input = row.1.clone();
        }
        !matches!(input, Value::Nil)
    }
}

// Map stops when the first input list ends. Inspect only the callback and the
// element tuples that can actually be passed to it, not unused longer tails.
pub(super) fn map_inputs_may_contain_compact(arguments: &Value) -> bool {
    let Value::Pair(first) = arguments else { return true };
    let (callback, mut rest) = first.borrow().clone();
    let mut arguments_seen = std::collections::HashSet::new();
    let mut lists = Vec::new();
    while let Value::Pair(pair) = rest {
        if !arguments_seen.insert(Rc::as_ptr(&pair)) { return true; }
        let (head, tail) = pair.borrow().clone();
        lists.push(head);
        rest = tail;
    }
    if !matches!(rest, Value::Nil) { return true; }
    if lists.is_empty() { return false; }
    let mut seen = std::collections::HashSet::new();
    let mut value_seen = ScanMarks::for_one_walk();
    let mut checked_callback = false;
    loop {
        if lists.iter().any(|value| matches!(value, Value::Nil)) { return false; }
        let mut ids = Vec::with_capacity(lists.len());
        let mut elements = Vec::with_capacity(lists.len());
        let mut tails = Vec::with_capacity(lists.len());
        for value in &lists {
            let Value::Pair(pair) = value else { return true };
            ids.push(Rc::as_ptr(pair));
            let (head, tail) = pair.borrow().clone();
            elements.push(head);
            tails.push(tail);
        }
        if !seen.insert(ids) { return true; }
        if !checked_callback {
            if scan_compact_candidate_with_seen(&callback, None, &mut value_seen) { return true; }
            checked_callback = true;
        }
        if elements.iter().any(|element| scan_compact_candidate_with_seen(element, None, &mut value_seen)) { return true; }
        lists = tails;
    }
}

fn scan_compact_candidate(value: &Value, scan_limit: Option<usize>) -> bool {
    scan_compact_candidate_with_seen(value, scan_limit, &mut ScanMarks::for_one_walk())
}

fn scan_compact_candidate_with_seen(value: &Value, scan_limit: Option<usize>, seen: &mut ScanMarks) -> bool {
    compact_scan::<false>(value, scan_limit, seen)
}

// Run the same bounded walk with the actual outer argument cell. Here
// only exhaustion along a plain character prefix is evidence. Opaque
// data, a short text or an early cycle must not admit a new helper.
#[cfg(rbel_startup_images)]
pub(super) fn compact_declines_text(input: &Value) -> bool {
    if !matches!(input, Value::Pair(_)) { return false; }
    compact_scan::<true>(&list([input.clone()]), Some(COMPACT_LIMIT), &mut ScanMarks::default())
}

pub(super) const UNARY_LIMIT: usize = 4096;

// The two lookahead cells are dependencies even across a batch boundary.
#[inline]
fn compact_tag(tail: &Value, watch: impl Fn(&Pair)) -> bool {
    let Value::Pair(second) = tail else { return false };
    watch(second);
    let (kind, rest) = &*second.borrow();
    if !matches!(kind, Value::Symbol(s) if s.as_ref() == "num") { return false; }
    let Value::Pair(third) = rest else { return false };
    watch(third);
    let tagged = matches!(&third.borrow().0, Value::Symbol(s) if s.as_ref() == "foreign");
    tagged
}

fn compact_scan<const TEXT: bool>(
    value: &Value, scan_limit: Option<usize>, seen: &mut ScanMarks,
) -> bool {

    fn named(value: &Value, expected: &str) -> bool {
        matches!(value, Value::Symbol(name) if name.as_ref() == expected)
    }
    let Value::Pair(root) = value else { return false };
    let mut pending = Vec::new();
    let mut next = Some(root.clone());
    let mut ordinary_pairs = 0usize;
    let mut unary_pairs = 0usize;
    while let Some(pair) = next.take().or_else(|| pending.pop()) {
        // The original graph stays live throughout this walk. Besides this
        // cursor, a join or cycle entry has at least two owning edges (the
        // root counts as one). Map also retains the original argument lists
        // while scanning cloned elements. Only these joins need deduplication.
        if Rc::strong_count(&pair) > 2 && !seen.visit(&pair) { continue; }
        // The entire deferred tail consists of character cells. No tail
        // alias can exist before force. Respect the original scalar-count
        // budget and the root-identity deduplication immediately above.
        if let crate::PairParts::Text(text) = &*pair.parts.borrow() {
            if let Some(limit) = scan_limit {
                let left = limit.saturating_sub(ordinary_pairs);
                if text.len() > left.saturating_mul(4) { return true; }
                let cells = text.chars().count();
                if cells > left { return true; }
                ordinary_pairs += cells;
            }
            continue;
        }
        // Before either field is read, a saved integer has no interior
        // aliases. integer_value builds four outer cells, two three-cell
        // components and one unary denominator shared by both components.
        // The text walk must still inspect the head of a non-character cell.
        if !TEXT && seen.count_small {
            if let crate::PairParts::Small(n) = &*pair.parts.borrow() {
                if let Some(limit) = scan_limit {
                    ordinary_pairs += 10;
                    unary_pairs += usize::from(n.unsigned_abs()) + 1;
                    if ordinary_pairs > limit || unary_pairs > UNARY_LIMIT {
                        return true;
                    }
                }
                continue;
            }
        }
        let (head, tail) = &*pair.borrow();
        if TEXT && ordinary_pairs != 0 && !matches!(head, Value::Character(_)) {
            return false;
        }
        if named(head, "t") {
            unary_pairs += 1;
            if scan_limit.is_some() && unary_pairs > UNARY_LIMIT { return true; }
        } else {
            ordinary_pairs += 1;
            if scan_limit.is_some_and(|limit| ordinary_pairs > limit) { return true; }
            if named(head, "lit") && compact_tag(tail, |_| {}) { return true; }
            if let Value::Pair(child) = head { pending.push(child.clone()); }
        }
        if let Value::Pair(child) = tail { next = Some(child.clone()); }
    }
    false
}

pub(super) fn fields<const N: usize>(value: &Value) -> Option<[Value; N]> {
    fields_if(value, |_| true)
}

fn fields_if<const N: usize>(value: &Value, accept: impl Fn(&Pair) -> bool) -> Option<[Value; N]> {
    let mut rest = value.clone();
    let mut out = std::array::from_fn(|_| Value::Nil);
    for item in &mut out {
        let Value::Pair(pair) = rest else { return None };
        if !accept(&pair) { return None; }
        let (head, tail) = pair.borrow().clone();
        *item = head;
        rest = tail;
    }
    matches!(rest, Value::Nil).then_some(out)
}
fn compact_named(value: &Value, name: &str) -> bool {
    matches!(value, Value::Symbol(value) if value.as_ref() == name)
}

#[path = "decimal_equality.rs"]
mod decimal_equality;

// The kernel is also used by the conversion and dispatch work below.
#[path = "exact_arithmetic.rs"]
pub(super) mod exact_arithmetic;

#[derive(Clone, Copy)]
pub(super) enum ComponentSharing { Absolute, Inverse, IdentityNumerator }

// Convert the representations already accepted by the runtime into exact
// components. Ordinary numbers are mutable and can contain cyclic or invalid
// lists, so validate every component rather than assuming bootstrap shape.
fn exact_number(value: &Value, max_decimal_power: usize) -> Option<exact_arithmetic::Complex> {
    use exact_arithmetic::{Complex, Rational};
    fn unary_count(mut value: Value) -> Option<String> {
        let mut seen = std::collections::HashSet::new();
        let mut length = 0usize;
        while let Value::Pair(pair) = value {
            if !seen.insert(Rc::as_ptr(&pair)) { return None; }
            let (head, tail) = pair.borrow().clone();
            if !compact_named(&head, "t") { return None; }
            length = length.checked_add(1)?;
            value = tail;
        }
        matches!(value, Value::Nil).then(|| length.to_string())
    }
    fn component(value: &Value) -> Option<Rational> {
        let [sign, numerator, denominator] = fields(value)?;
        let negative = if compact_named(&sign, "-") { true }
            else if compact_named(&sign, "+") { false } else { return None; };
        Rational::from_parts(negative, &unary_count(numerator)?, &unary_count(denominator)?)
    }
    fn exact_component(value: &Value) -> Option<Rational> {
        fn text(mut value: Value) -> Option<String> {
            let mut seen = std::collections::HashSet::new();
            let mut result = String::new();
            while let Value::Pair(pair) = value {
                if !seen.insert(Rc::as_ptr(&pair)) { return None; }
                let (head, tail) = pair.borrow().clone();
                let Value::Character(character) = head else { return None };
                result.push(character);
                value = tail;
            }
            matches!(value, Value::Nil).then_some(result)
        }
        let [sign, numerator, denominator] = fields(value)?;
        let negative = if compact_named(&sign, "-") { true }
            else if compact_named(&sign, "+") { false } else { return None; };
        let numerator = text(numerator)?;
        let denominator = text(denominator)?;
        Rational::from_parts(negative, &numerator, &denominator)
    }
    let zero = || Rational::from_parts(false, "0", "1").unwrap();
    if is_valid_compact(value) {
        let text = comparison_integer_text(value, None)?;
        let (negative, digits) = text.strip_prefix('-').map_or((false, text.as_str()), |s| (true, s));
        return Some(Complex { real: Rational::from_parts(negative, digits, "1")?, imaginary: zero() });
    }
    if is_valid_compact_decimal(value) {
        let [_, _, _, _, descriptor] = fields(value)?;
        let [_, text] = fields(&descriptor)?;
        let text = super::super::document_repl::bel_text(text).ok()?;
        return Some(Complex { real: Rational::from_decimal(&text, max_decimal_power)?, imaginary: zero() });
    }
    if let Some([lit, num, foreign, kind, descriptor]) = fields(value) {
        if compact_named(&lit, "lit") && compact_named(&num, "num") &&
            compact_named(&foreign, "foreign") && compact_named(&kind, "exact") {
            let [tag, real, imaginary] = fields(&descriptor)?;
            if !compact_named(&tag, "foreign-exact") { return None; }
            return Some(Complex { real: exact_component(&real)?, imaginary: exact_component(&imaginary)? });
        }
    }
    let [lit, num, real, imaginary] = fields(value)?;
    if !compact_named(&lit, "lit") || !compact_named(&num, "num") { return None; }
    Some(Complex { real: component(&real)?, imaginary: component(&imaginary)? })
}

// The library bridge uses this only after proving the public real predicate
// and its dependencies unchanged. Decline inputs that the public path would
// reject, including decimals beyond the current expansion limit.
pub(super) fn compact_real_candidate(value: &Value) -> bool {
    let Some([lit, num, foreign, kind, _]) = fields(value) else { return false };
    compact_named(&lit, "lit") && compact_named(&num, "num") && compact_named(&foreign, "foreign")
        && (compact_named(&kind, "integer") || compact_named(&kind, "decimal") || compact_named(&kind, "exact"))
}

pub(super) fn compact_real(value: &Value) -> Option<bool> {
    if !is_valid_compact(value) && !is_valid_compact_decimal(value) && !is_valid_exact(value) {
        return None;
    }
    let number = exact_number(value, 100_000)?;
    let zero = exact_arithmetic::Rational::from_parts(false, "0", "1")?;
    Some(number.imaginary == zero)
}

fn exact_value(value: &exact_arithmetic::Complex) -> Value {
    fn component(value: &exact_arithmetic::Rational) -> Value {
        let (negative, numerator, denominator) = value.parts();
        list([symbol(if negative { "-" } else { "+" }), super::text_value(&numerator), super::text_value(&denominator)])
    }
    list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("exact"),
          list([symbol("foreign-exact"), component(&value.real), component(&value.imaginary)])])
}

pub(crate) fn json_number(text: &str, integer: bool) -> Result<Value> {
    use exact_arithmetic::{Complex, Rational};
    let real = Rational::from_decimal(text, 100_000).ok_or("JSON number exceeds arithmetic limits")?;
    let (negative, digits, denominator) = real.parts();
    if denominator == "1" {
        let signed = if negative { format!("-{digits}") } else { digits };
        return Ok(super::integer_from_digits(&signed));
    }
    if integer { return Err("expected an integer".into()); }
    Ok(exact_value(&Complex { real, imaginary: Rational::from_parts(false, "0", "1").unwrap() }))
}

pub(crate) fn json_number_text(value: &Value) -> Result<String> {
    let number = exact_number(value, 100_000).ok_or("expected JSON number")?;
    if number.imaginary.parts().1 != "0" { return Err("expected real number".into()); }
    number.real.finite_decimal_text().ok_or_else(|| "nonterminating JSON number".into())
}

// Incrementing a compact checkpoint can produce a foreign exact value.
// Preserve the integer-only contract of the tagged JSON writer.
pub(crate) fn exact_integer_text(value: &Value) -> Option<String> {
    if let Some(text) = compact_integer_text(value) { return Some(text); }
    let [_, _, _, kind, _] = fields(value)?;
    if !compact_named(&kind, "exact") { return None; }
    let number = exact_number(value, 0)?;
    let (negative, digits, denominator) = number.real.parts();
    if denominator != "1" || number.imaginary.parts().1 != "0" { return None; }
    Some(if negative { format!("-{digits}") } else { digits })
}

fn is_valid_exact(value: &Value) -> bool {
    let Some([lit, num, foreign, kind, _]) = fields(value) else { return false };
    compact_named(&lit, "lit") && compact_named(&num, "num") && compact_named(&foreign, "foreign") &&
        compact_named(&kind, "exact") && exact_number(value, 0).is_some()
}

fn exact_arithmetic_call(evaluator: &mut Evaluator, operation: &Value, arguments: &Value) -> Result<Value> {
    use exact_arithmetic::{Complex, Rational};
    let Value::Symbol(op) = operation else { return Err("expected exact arithmetic operation".into()) };
    let inputs = super::proper_list(arguments.clone())?;
    let numbers = inputs.iter().map(|value| exact_number(value, 100_000)
        .ok_or_else(|| "invalid number or exact arithmetic resource limit".to_owned()))
        .collect::<Result<Vec<_>>>()?;
    let zero = || Rational::from_parts(false, "0", "1").unwrap();
    let one = || Rational::from_parts(false, "1", "1").unwrap();
    let origin = || Complex { real: zero(), imaginary: zero() };
    let unity = || Complex { real: one(), imaginary: zero() };
    let result = match op.as_ref() {
        "+" => numbers.iter().fold(origin(), |a, b| a.add(b)),
        "*" => numbers.iter().fold(unity(), |a, b| a.multiply(b)),
        "-" if numbers.is_empty() => origin(),
        "-" if numbers.len() == 1 => origin().subtract(&numbers[0]),
        "-" => numbers[1..].iter().fold(numbers[0].clone(), |a, b| a.subtract(b)),
        "/" if numbers.is_empty() => unity(),
        "/" => {
            let product = numbers[1..].iter().fold(unity(), |a, b| a.multiply(b));
            numbers[0].divide(&product).ok_or("division by zero")?
        }
        "inv" if numbers.len() == 1 => origin().subtract(&numbers[0]),
        "abs" if numbers.len() == 1 => Complex { real: numbers[0].real.absolute(), imaginary: zero() },
        "recip" if numbers.len() == 1 => unity().divide(&numbers[0]).ok_or("division by zero")?,
        "floor" | "ceil" if numbers.len() == 1 => {
            if numbers[0].imaginary != zero() { return Err("expected real number".into()); }
            Complex { real: if op.as_ref() == "floor" { numbers[0].real.floor() } else { numbers[0].real.ceil() }, imaginary: zero() }
        }
        _ => return Err("unknown exact arithmetic operation".into()),
    };
    let output = exact_value(&result);
    let identity_index = |identity: &Complex| {
        let mut nonidentity = numbers.iter().enumerate().filter(|(_, value)| *value != identity);
        match (nonidentity.next(), nonidentity.next()) {
            (Some((index, _)), None) => Some(index),
            (None, None) => inputs.iter().position(|value| is_valid_compact(value) || is_valid_compact_decimal(value) || is_valid_exact(value)),
            _ => None,
        }
    };
    let sharing = match op.as_ref() {
        "abs" if inputs.len() == 1 => Some((0, ComponentSharing::Absolute)),
        "inv" if inputs.len() == 1 => Some((0, ComponentSharing::Inverse)),
        "-" if inputs.len() == 1 => Some((0, ComponentSharing::Inverse)),
        "+" => identity_index(&origin()).map(|index| (index, ComponentSharing::IdentityNumerator)),
        "*" => identity_index(&unity()).map(|index| (index, ComponentSharing::IdentityNumerator)),
        "-" if numbers.len() > 1 && numbers[1..].iter().all(|value| value == &origin()) =>
            Some((0, ComponentSharing::IdentityNumerator)),
        "/" if !numbers.is_empty() && numbers[1..].iter().all(|value| value == &unity()) =>
            Some((0, ComponentSharing::IdentityNumerator)),
        _ => None,
    };
    if let Some((index, kind)) = sharing.filter(|(index, kind)| {
        !matches!(kind, ComponentSharing::IdentityNumerator) ||
            numbers[*index].real.parts().1 == "1" || numbers[*index].imaginary.parts().1 == "1"
    }) {
        if let (Value::Pair(input), Value::Pair(result)) = (&inputs[index], &output) {
            evaluator.component_aliases.retain(|(source, result, _)| source.strong_count() != 0 && result.strong_count() != 0);
            evaluator.component_aliases.push((Rc::downgrade(input), Rc::downgrade(result), kind));
            // An ordinary input is already a live Bel list; wire the result
            // now so later mutations are visible even if its root is dropped.
            if !is_valid_compact(&inputs[index]) && !is_valid_compact_decimal(&inputs[index]) && !is_valid_exact(&inputs[index]) {
                materialize_linked_components(evaluator, &output)?;
            }
        }
    }
    Ok(output)
}

const MAX_MATERIALIZED_UNITS: usize = 100_000;

fn exact_bel_component(value: &exact_arithmetic::Rational) -> Result<Value> {
    fn unary(text: &str) -> Result<Value> {
        let count = text.parse::<usize>().map_err(|_| "number component is too large to materialize")?;
        if count > MAX_MATERIALIZED_UNITS { return Err("number component is too large to materialize".into()); }
        let mut value = Value::Nil;
        for _ in 0..count { value = Value::pair(symbol("t"), value); }
        Ok(value)
    }
    let (negative, numerator, denominator) = value.parts();
    Ok(list([symbol(if negative { "-" } else { "+" }), unary(&numerator)?, unary(&denominator)?]))
}

// Materialize related arithmetic results together only when a caller asks for
// their Bel list components. This preserves the sharing of those components.
fn materialize_linked_components(evaluator: &mut Evaluator, target: &Value) -> Result<()> {
    let Value::Pair(target) = target else { return Ok(()) };
    let links = std::mem::take(&mut evaluator.component_aliases);
    let source = links.iter().find_map(|(source, result, _)| {
        let source = source.upgrade()?;
        let result = result.upgrade()?;
        (Rc::ptr_eq(&source, target) || Rc::ptr_eq(&result, target)).then_some(source)
    });
    let Some(source) = source else { evaluator.component_aliases = links; return Ok(()) };
    let mut group = Vec::new();
    for link in links {
        if link.0.upgrade().is_some_and(|candidate| Rc::ptr_eq(&candidate, &source)) {
            group.push(link);
        } else { evaluator.component_aliases.push(link); }
    }
    let source_value = Value::Pair(source.clone());
    let Some(source_number) = exact_number(&source_value, 100_000) else { return Ok(()) };
    let zero = exact_arithmetic::Rational::from_parts(false, "0", "1").unwrap();
    let zero_number = exact_arithmetic::Complex { real: zero.clone(), imaginary: zero.clone() };
    let mut valid = Vec::new();
    for (_, result, kind) in group {
        let Some(result) = result.upgrade() else { continue };
        let result_value = Value::Pair(result.clone());
        let expected = match kind {
            ComponentSharing::Absolute => exact_arithmetic::Complex { real: source_number.real.absolute(), imaginary: zero.clone() },
            ComponentSharing::Inverse => zero_number.subtract(&source_number),
            ComponentSharing::IdentityNumerator => source_number.clone(),
        };
        if exact_number(&result_value, 100_000).as_ref() == Some(&expected) {
            valid.push((result, kind, expected));
        }
    }
    if valid.is_empty() { return Ok(()) }
    // The group has been removed, so this may safely materialize an ancestor
    // in a chain of aliases without recurring back to the same group.
    if let Err(error) = exact_part(evaluator, &symbol("numr"), &source_value) {
        for (result, kind, _) in &valid {
            evaluator.component_aliases.push((Rc::downgrade(&source), Rc::downgrade(result), *kind));
        }
        return Err(error);
    }
    let [_, _, real, imaginary] = fields(&source_value).ok_or("invalid numeric value")?;
    for (result, kind, expected) in valid {
        fn inverted_component(original: &Value, expected: &exact_arithmetic::Rational) -> Result<Value> {
            let [_, numerator, denominator] = fields(original).ok_or("invalid numeric component")?;
            let (negative, _, _) = expected.parts();
            Ok(list([symbol(if negative { "-" } else { "+" }), numerator, denominator]))
        }
        fn identity_component(original: &Value, expected: &exact_arithmetic::Rational) -> Result<Value> {
            let fresh = exact_bel_component(expected)?;
            if expected.parts().1 != "1" { return Ok(fresh); }
            let [_, numerator, _] = fields(original).ok_or("invalid numeric component")?;
            if !matches!(fields(&numerator), Some([Value::Symbol(ref digit)]) if digit.as_ref() == "t") {
                return Ok(fresh);
            }
            let [sign, _, denominator] = fields(&fresh).ok_or("invalid numeric component")?;
            Ok(list([sign, numerator, denominator]))
        }
        let (new_real, new_imaginary) = match kind {
            ComponentSharing::Absolute => {
                let tail = pair_field(&real, false)?;
                let zero = evaluator.globals.get("srzero").cloned().ok_or("missing zero component")?;
                (Value::pair(symbol("+"), tail), zero)
            },
            ComponentSharing::Inverse =>
                (inverted_component(&real, &expected.real)?, inverted_component(&imaginary, &expected.imaginary)?),
            ComponentSharing::IdentityNumerator =>
                (identity_component(&real, &expected.real)?, identity_component(&imaginary, &expected.imaginary)?),
        };
        let second = result.borrow().1.clone();
        Primitive::Xdr.call(evaluator, &[second, list([new_real, new_imaginary])])?;
        materialize_linked_components(evaluator, &Value::Pair(result.clone()))?;
    }
    materialize_linked_components(evaluator, &Value::Pair(target.clone()))
}

fn exact_part(evaluator: &mut Evaluator, operation: &Value, value: &Value) -> Result<Value> {
    if compact_named(operation, "numr") || compact_named(operation, "numi") {
        materialize_linked_components(evaluator, value)?;
    }
    let number = exact_number(value, 100_000).ok_or("invalid number or exact arithmetic resource limit")?;
    if compact_named(operation, "integer") {
        let (_, _, denominator) = number.real.parts();
        let zero = exact_arithmetic::Rational::from_parts(false, "0", "1").unwrap();
        return Ok(Value::truth(number.imaginary == zero && denominator == "1"));
    }
    if compact_named(operation, "numr") || compact_named(operation, "numi") {
        let foreign = is_valid_compact(value) || is_valid_compact_decimal(value) || is_valid_exact(value);
        if foreign {
            let original_decimal = if is_valid_compact_decimal(value) {
                let [_, _, _, _, descriptor] = fields(value).ok_or("invalid decimal")?;
                let [_, text] = fields(&descriptor).ok_or("invalid decimal")?;
                Some(super::super::document_repl::bel_text(text)?)
            } else { None };
            let real = exact_bel_component(&number.real)?;
            let imaginary = exact_bel_component(&number.imaginary)?;
            let Value::Pair(root) = value else { return Err("invalid numeric value".into()) };
            let second = root.borrow().1.clone();
            if !matches!(second, Value::Pair(_)) { return Err("invalid numeric value".into()); }
            Primitive::Xdr.call(evaluator, &[second, list([real.clone(), imaginary.clone()])])?;
            if let Some(text) = original_decimal {
                evaluator.materialized_decimals.retain(|_, (weak, _, _)| weak.strong_count() != 0);
                evaluator.materialized_decimals.insert(Rc::as_ptr(root) as usize,
                    (Rc::downgrade(root), text, number));
            }
            return Ok(if compact_named(operation, "numr") { real } else { imaginary });
        }
        let [_, _, real, imaginary] = fields(value).ok_or("invalid numeric value")?;
        return Ok(if compact_named(operation, "numr") { real } else { imaginary });
    }
    let component = if compact_named(operation, "real") { number.real }
        else if compact_named(operation, "imaginary") { number.imaginary }
        else { return Err("unknown exact number part".into()); };
    let zero = exact_arithmetic::Rational::from_parts(false, "0", "1").unwrap();
    Ok(exact_value(&exact_arithmetic::Complex { real: component, imaginary: zero }))
}

fn exact_compare(left: &Value, right: &Value) -> Result<Value> {
    let left = exact_number(left, 100_000).ok_or("invalid number or exact arithmetic resource limit")?;
    let right = exact_number(right, 100_000).ok_or("invalid number or exact arithmetic resource limit")?;
    let zero = exact_arithmetic::Rational::from_parts(false, "0", "1").unwrap();
    if left.imaginary != zero || right.imaginary != zero { return Err("incomparable".into()); }
    Ok(Value::truth(left.real.compare(&right.real) == std::cmp::Ordering::Less))
}

pub(super) fn compact_decimal_less(left: &Value, right: &Value) -> Option<Value> {
    if !is_valid_compact_decimal(left) || !is_valid_compact_decimal(right) { return None; }
    exact_compare(left, right).ok()
}

fn exact_materialize(evaluator: &mut Evaluator, value: &Value) -> Result<Value> {
    if !is_valid_compact(value) && !is_valid_compact_decimal(value) && !is_valid_exact(value) {
        return Ok(value.clone());
    }
    exact_part(evaluator, &symbol("numr"), value)?;
    Ok(value.clone())
}

fn exact_decimal_text(evaluator: &Evaluator, value: &Value) -> Result<Value> {
    let Value::Pair(root) = value else { return Ok(Value::Nil) };
    let Some((weak, original_text, original_value)) = evaluator.materialized_decimals.get(&(Rc::as_ptr(root) as usize)) else {
        return Ok(Value::Nil);
    };
    if !weak.upgrade().is_some_and(|saved| Rc::ptr_eq(&saved, root)) { return Ok(Value::Nil); }
    let Some(current) = exact_number(value, 100_000) else { return Ok(Value::Nil) };
    let text = if &current == original_value {
        Some(original_text.clone())
    } else {
        let zero = exact_arithmetic::Rational::from_parts(false, "0", "1").unwrap();
        if current.imaginary == zero { current.real.finite_decimal_text() } else { None }
    };
    Ok(text.map_or(Value::Nil, |text| list([super::text_value(&text)])))
}

fn exact_format(value: &Value) -> Result<String> {
    let value = exact_number(value, 100_000).ok_or("invalid number or exact arithmetic resource limit")?;
    fn magnitude(numerator: &str, denominator: &str) -> String {
        if denominator == "1" { numerator.to_owned() } else { format!("{numerator}/{denominator}") }
    }
    let (real_negative, real_numerator, real_denominator) = value.real.parts();
    let (imag_negative, imag_numerator, imag_denominator) = value.imaginary.parts();
    let mut output = String::new();
    if real_numerator != "0" || imag_numerator == "0" {
        if real_negative { output.push('-'); }
        output.push_str(&magnitude(&real_numerator, &real_denominator));
    }
    if imag_numerator != "0" {
        output.push(if imag_negative { '-' } else { '+' });
        if imag_numerator != "1" || imag_denominator != "1" {
            output.push_str(&magnitude(&imag_numerator, &imag_denominator));
        }
        output.push('i');
    }
    Ok(output)
}

fn decimal_descriptor(value: &Value) -> Option<decimal_equality::Decimal> {
    let [lit, num, foreign, kind, descriptor] = fields(value)?;
    if !compact_named(&lit, "lit") || !compact_named(&num, "num") ||
        !compact_named(&foreign, "foreign") || !compact_named(&kind, "decimal") { return None; }
    let [tag, mut chars] = fields(&descriptor)?;
    if !compact_named(&tag, "foreign-decimal") { return None; }
    let mut seen = std::collections::HashSet::new();
    let mut text = String::new();
    while let Value::Pair(pair) = chars {
        if !seen.insert(Rc::as_ptr(&pair)) { return None; }
        let (head, tail) = pair.borrow().clone();
        let Value::Character(ch) = head else { return None; };
        text.push(ch);
        chars = tail;
    }
    if !matches!(chars, Value::Nil) { return None; }
    decimal_equality::Decimal::from_json(&text)
}

pub(super) fn is_valid_compact_decimal(value: &Value) -> bool {
    decimal_descriptor(value).is_some()
}

// Return exact text for either integer representation; ordinary numbers are mutable.
fn comparison_integer_text(value: &Value, mut cache: Option<&mut UnaryLengths>) -> Option<String> {
    if let Some(text) = compact_integer_text(value) { return Some(text); }
    let [lit, num, real, imaginary] = fields(value)?;
    if !compact_named(&lit, "lit") || !compact_named(&num, "num") { return None; }
    fn component(value: &Value, cache: Option<&mut UnaryLengths>) -> Option<(bool, usize)> {
        let [sign, mut numerator, denominator] = fields(value)?;
        let negative = if compact_named(&sign, "-") { true }
            else if compact_named(&sign, "+") { false } else { return None; };
        let [one] = fields(&denominator)?;
        if !compact_named(&one, "t") { return None; }
        if let (Some(lengths), Value::Pair(root)) = (cache, &numerator) {
            return Some((negative, lengths.length_with_limit(root, usize::MAX)?));
        }
        let mut seen = std::collections::HashSet::new();
        let mut count = 0usize;
        while let Value::Pair(pair) = numerator {
            if !seen.insert(Rc::as_ptr(&pair)) { return None; }
            let (head, tail) = pair.borrow().clone();
            if !compact_named(&head, "t") { return None; }
            count = count.checked_add(1)?;
            numerator = tail;
        }
        if !matches!(numerator, Value::Nil) { return None; }
        Some((negative, count))
    }
    let (negative, magnitude) = component(&real, cache.as_deref_mut())?;
    if component(&imaginary, cache)?.1 != 0 { return None; }
    Some(if negative && magnitude != 0 { format!("-{magnitude}") } else { magnitude.to_string() })
}

fn comparison_numeric_value(value: &Value) -> Option<decimal_equality::Decimal> {
    if let Some(decimal) = decimal_descriptor(value) { return Some(decimal); }
    if let Some(text) = comparison_integer_text(value, None) { return decimal_equality::Decimal::from_json(&text); }
    fn count(mut value: Value) -> Option<usize> {
        let mut seen = std::collections::HashSet::new();
        let mut count = 0usize;
        while let Value::Pair(pair) = value {
            if !seen.insert(Rc::as_ptr(&pair)) { return None; }
            let (head, tail) = pair.borrow().clone();
            if !compact_named(&head, "t") { return None; }
            count = count.checked_add(1)?;
            value = tail;
        }
        matches!(value, Value::Nil).then_some(count)
    }
    let [lit, num, real, imaginary] = fields(value)?;
    if !compact_named(&lit, "lit") || !compact_named(&num, "num") { return None; }
    let [sign, numerator, denominator] = fields(&real)?;
    let negative = if compact_named(&sign, "-") { true } else if compact_named(&sign, "+") { false } else { return None };
    let [imag_sign, imag_numerator, imag_denominator] = fields(&imaginary)?;
    if !(compact_named(&imag_sign, "+") || compact_named(&imag_sign, "-")) ||
        count(imag_numerator)? != 0 || count(imag_denominator)? == 0 { return None; }
    decimal_equality::Decimal::from_rational(negative, count(numerator)?, count(denominator)?)
}
pub(super) fn is_valid_compact(value: &Value) -> bool {
    compact_integer_text(value).is_some()
}

pub(crate) fn compact_integer_text(value: &Value) -> Option<String> {
    bounded_compact_integer_text(value, usize::MAX)
}

pub(super) fn bounded_compact_integer_text(value: &Value, limit: usize) -> Option<String> {
    let [lit, num, foreign, imaginary, descriptor] = fields(value)?;
    if !compact_named(&lit, "lit") || !compact_named(&num, "num") || !compact_named(&foreign, "foreign")
        || !compact_named(&imaginary, "integer") { return None; }
    let [tag, mut chars] = fields(&descriptor)?;
    if !compact_named(&tag, "foreign-integer") { return None; }
    let mut seen = std::collections::HashSet::new();
    let mut text = String::new();
    while let Value::Pair(pair) = chars {
        if text.len() >= limit || !seen.insert(Rc::as_ptr(&pair)) { return None; }
        let (head, tail) = pair.borrow().clone();
        let Value::Character(ch) = head else { return None };
        text.push(ch);
        chars = tail;
    }
    if !matches!(chars, Value::Nil) { return None; }
    let (negative, digits) = text.strip_prefix('-').map_or((false, text.as_str()), |rest| (true, rest));
    (!digits.is_empty() && digits.bytes().all(|ch| ch.is_ascii_digit())
        && !(digits.starts_with('0') && (digits.len() > 1 || negative))).then_some(text)
}

// Follow the reference equality's car-before-cdr comparisons and stop at the
// first mismatch. This avoids walking an unexamined tail while comparing
// compact integers by value when reached. Cycles and opaque host
// values are replayed through the original equality implementation.
enum CompactComparison { Equal, Different, NumericEqual, NumericDifferent, ResourceLimit, Replay }

fn equality_atom(value: &Value) -> bool {
    matches!(value, Value::Nil | Value::Symbol(_) | Value::Character(_)
        | Value::Stream(_) | Value::Process(_) | Value::Deadline(_))
}

// Unary numerators often recur across comparisons. A weak identity cannot
// match a recycled cell. Any watched edit invalidates the lengths, including
// edits through another evaluator sharing the same graph.
#[derive(Default)]
pub(super) struct UnaryLengths {
    revision: u64,
    entries: std::collections::HashMap<*const Pair, (std::rc::Weak<Pair>, usize)>,
}

impl UnaryLengths {
    pub(super) fn length(&mut self, root: &Rc<Pair>) -> Option<usize> {
        self.length_with_limit(root, UNARY_LIMIT)
    }

    // Mixed version keys already admit arbitrarily long numerators. Keep
    // ordinary equality and indexing bounded even after a mixed cache hit.
    fn length_with_limit(&mut self, root: &Rc<Pair>, limit: usize) -> Option<usize> {
        #[cfg(rbel_startup_images)]
        let revision = crate::UNARY_WRITES.get();
        #[cfg(not(rbel_startup_images))]
        let revision = u64::MAX;
        if revision != self.revision || revision == u64::MAX {
            self.entries.clear();
            self.revision = revision;
        }
        let address = Rc::as_ptr(root);
        if let Some((_, n)) = self.entries.get(&address) { return (*n <= limit).then_some(*n); }
        let mut cursor = root.clone();
        let mut checkpoint = None;
        for n in 1..=limit {
            if limit == usize::MAX {
                let address = Rc::as_ptr(&cursor);
                if checkpoint == Some(address) { return None; }
                if n.is_power_of_two() { checkpoint = Some(address); }
            }
            cursor.character_watch.set(cursor.character_watch.get() | crate::UNARY_WATCH);
            let parts = cursor.borrow();
            if !compact_named(&parts.0, "t") { return None; }
            match &parts.1 {
                Value::Nil => {
                    if self.entries.len() >= 2048 { self.entries.clear(); }
                    self.entries.insert(address, (Rc::downgrade(root), n));
                    return Some(n);
                }
                Value::Pair(next) => {
                    let next = next.clone();
                    drop(parts);
                    cursor = next;
                }
                _ => return None,
            }
        }
        None
    }
}

#[cfg(test)]
fn simple_equal(left: &Value, right: &Value) -> Option<bool> {
    scan_equal(left, right, &mut UnaryLengths::default())
}

// Structural comparison for a certified binary equality call. Walk cars
// first, as the public definition does. Budget every visit, including
// shared tails, so cycles decline even when both roots are identical.
pub(super) fn scan_equal(left: &Value, right: &Value, cache: &mut UnaryLengths) -> Option<bool> {
    scan_pairs::<false>(left, right, cache)
}

// Only the guarded version search compares recovered IDs with wire IDs by value.
pub(super) fn version_key_equal(left: &Value, right: &Value, cache: &mut UnaryLengths) -> Option<bool> {
    scan_pairs::<true>(left, right, cache)
}

fn scan_pairs<const VERSION_KEY: bool>(left: &Value, right: &Value, cache: &mut UnaryLengths) -> Option<bool> {
    fn foreign(parts: &(Value, Value)) -> bool {
        if !compact_named(&parts.0, "lit") { return false; }
        let Value::Pair(rest) = &parts.1 else { return false };
        let rest = rest.borrow();
        compact_named(&rest.0, "num") &&
            matches!(&rest.1, Value::Pair(next) if compact_named(&next.borrow().0, "foreign"))
    }
    fn walk<const VERSION_KEY: bool>(a: &Value, b: &Value, fuel: &mut usize, depth: usize, cache: &mut UnaryLengths) -> Option<bool> {
        let mut owned = None;
        loop {
            let (a, b) = match &owned { Some((x, y)) => (x, y), None => (a, b) };
            *fuel = fuel.checked_sub(1)?;
            let (Value::Pair(x), Value::Pair(y)) = (a, b) else {
                return (equality_atom(a) || equality_atom(b)).then(|| identical(a, b));
            };
            let (left, right) = (x.borrow(), y.borrow());
            if foreign(&left) || foreign(&right) {
                if !VERSION_KEY { return None; }
                // Decline decimals, malformed descriptors and cyclic numbers.
                return Some(comparison_integer_text(a, Some(cache))? == comparison_integer_text(b, Some(cache))?);
            }
            if compact_named(&left.0, "t") && compact_named(&right.0, "t") {
                return Some(cache.length(x)? == cache.length(y)?);
            }
            if equality_atom(&left.0) || equality_atom(&right.0) {
                *fuel = fuel.checked_sub(1)?;
                if !identical(&left.0, &right.0) { return Some(false); }
            } else {
                if depth == 0 { return None; }
                if !walk::<VERSION_KEY>(&left.0, &right.0, fuel, depth - 1, cache)? { return Some(false); }
            }
            // Short paths can borrow both tails. Bound the extra frames
            // across the whole comparison using the same monotonically
            // decreasing fuel. Long spines retain the iterative cursor.
            if *fuel > 1024 - 16 {
                return walk::<VERSION_KEY>(&left.1, &right.1, fuel, depth, cache);
            }
            let next = (left.1.clone(), right.1.clone());
            drop((left, right));
            owned = Some(next);
        }
    }
    walk::<VERSION_KEY>(left, right, &mut 1024, 32, cache)
}

fn compact_root(value: &Value) -> bool {
    matches!(value, Value::Pair(pair) if compact_named(&pair.borrow().0, "lit"))
        && (is_valid_compact(value) || is_valid_compact_decimal(value) || is_valid_exact(value))
}

fn compare_compact_aware(left: &Value, right: &Value) -> CompactComparison {
    let mut pending = vec![(left.clone(), right.clone())];
    let mut seen = std::collections::HashSet::new();
    let mut numeric = false;
    while let Some((left, right)) = pending.pop() {
        if compact_root(&left) || compact_root(&right) {
            numeric = true;
            if is_valid_exact(&left) || is_valid_exact(&right) {
                let a = exact_number(&left, 100_000);
                let b = exact_number(&right, 100_000);
                if (a.is_none() && is_valid_compact_decimal(&left)) ||
                   (b.is_none() && is_valid_compact_decimal(&right)) { return CompactComparison::ResourceLimit; }
                if a.zip(b).is_some_and(|(a, b)| a == b) { continue; }
                return CompactComparison::NumericDifferent;
            }
            if comparison_numeric_value(&left).zip(comparison_numeric_value(&right))
                .is_some_and(|(left, right)| left == right) { continue; }
            return CompactComparison::NumericDifferent;
        }
        if equality_atom(&left) || equality_atom(&right) {
            if !identical(&left, &right) { return if numeric { CompactComparison::NumericDifferent } else { CompactComparison::Different }; }
            continue;
        }
        let (Value::Pair(a), Value::Pair(b)) = (&left, &right) else { return CompactComparison::Replay };
        if !seen.insert((Rc::as_ptr(a), Rc::as_ptr(b))) {
            // A leaf cannot be its own ancestor. Its first visit already
            // compared both atoms, even when a later branch shares it.
            let fields = a.borrow();
            if equality_atom(&fields.0) && equality_atom(&fields.1) { continue; }
            return CompactComparison::Replay;
        }
        let (left_head, left_tail) = a.borrow().clone();
        let (right_head, right_tail) = b.borrow().clone();
        pending.push((left_tail, right_tail));
        pending.push((left_head, right_head));
    }
    if numeric { CompactComparison::NumericEqual } else { CompactComparison::Equal }
}

// Certify only the comparisons membership actually reaches. A compact
// value, a cyclic/improper input, or an unfamiliar calling shape replays the
// public operation. Comparisons stop at the first match, as `mem` does.
fn membership_requires_public(mode: &Value, arguments: &Value) -> bool {
    let Value::Pair(first) = arguments else { return true };
    let (needle, mut items) = first.borrow().clone();
    match mode {
        Value::Symbol(name) if name.as_ref() == "in" => {}
        Value::Symbol(name) if name.as_ref() == "mem" => {
            let Value::Pair(second) = items else { return true };
            let (values, remaining) = second.borrow().clone();
            if !matches!(remaining, Value::Nil) { return true; }
            items = values;
        }
        _ => return true,
    }
    let mut seen = std::collections::HashSet::new();
    loop {
        match items {
            Value::Nil => return false,
            Value::Pair(pair) => {
                if !seen.insert(Rc::as_ptr(&pair)) { return true; }
                let (item, tail) = pair.borrow().clone();
                // Compiled membership must defer to public numeric equality.
                if contains_compact_candidate(&needle) || contains_compact_candidate(&item) { return true; }
                match compare_compact_aware(&needle, &item) {
                    CompactComparison::Equal => return false,
                    CompactComparison::Different => items = tail,
                    CompactComparison::NumericEqual | CompactComparison::NumericDifferent | CompactComparison::ResourceLimit | CompactComparison::Replay => return true,
                }
            }
            _ => return true,
        }
    }
}

// Variadic Bel equality compares all heads together before any tails. Keep
// that ordering rather than reducing the inputs pairwise.
fn compare_many_compact_aware(values: &[Value]) -> CompactComparison {
    let mut pending = vec![values.to_vec()];
    let mut seen = std::collections::HashSet::new();
    let mut numeric = false;
    while let Some(values) = pending.pop() {
        if values.iter().any(equality_atom) {
            for value in &values[1..] {
                if compact_root(&values[0]) || compact_root(value) {
                    return CompactComparison::NumericDifferent;
                }
                if !identical(&values[0], value) { return if numeric { CompactComparison::NumericDifferent } else { CompactComparison::Different }; }
            }
            continue;
        }
        if values.iter().any(compact_root) {
            numeric = true;
            if values.iter().any(is_valid_exact) {
                let converted: Vec<_> = values.iter().map(|value| exact_number(value, 100_000)).collect();
                if values.iter().zip(&converted).any(|(value, number)| number.is_none() && is_valid_compact_decimal(value)) {
                    return CompactComparison::ResourceLimit;
                }
                let Some(first) = &converted[0] else { return CompactComparison::NumericDifferent; };
                if converted[1..].iter().any(|other| other.as_ref() != Some(first)) { return CompactComparison::NumericDifferent; }
                continue;
            }
            let Some(first) = comparison_numeric_value(&values[0]) else { return CompactComparison::NumericDifferent; };
            if values[1..].iter().any(|value| comparison_numeric_value(value).as_ref() != Some(&first)) {
                return CompactComparison::NumericDifferent;
            }
            continue;
        }
        let mut ids = Vec::with_capacity(values.len());
        let mut heads = Vec::with_capacity(values.len());
        let mut tails = Vec::with_capacity(values.len());
        for value in &values {
            let Value::Pair(pair) = value else { return CompactComparison::Replay };
            ids.push(Rc::as_ptr(pair));
            let (head, tail) = pair.borrow().clone();
            heads.push(head);
            tails.push(tail);
        }
        if !seen.insert(ids) { return CompactComparison::Replay; }
        pending.push(tails);
        pending.push(heads);
    }
    if numeric { CompactComparison::NumericEqual } else { CompactComparison::Equal }
}

enum CachedStep {
    Eval(Value),
    CallPrimitive(Rc<str>, Value),
}

impl ImmediateCall {
    // The operator and its single operand must both be explicit literals.
    // Bounded reads let all other forms reach normal evaluation, including
    // forms that contain malformed or cyclic lists.
    pub(super) fn from_form(form: &Value) -> Option<Box<Self>> {
        fn split(value: &Value) -> Option<(Value, Value)> {
            let Value::Pair(pair) = value else { return None };
            Some(pair.borrow().clone())
        }
        let (callable, operands) = split(form)?;
        let (operand, Value::Nil) = split(&operands)? else { return None };
        let (Value::Symbol(operand_tag), _) = split(&operand)? else { return None };
        if operand_tag.as_ref() != "lit" { return None; }
        let (Value::Symbol(literal), fields) = split(&callable)? else { return None };
        let (Value::Symbol(tag), fields) = split(&fields)? else { return None };
        let (Value::Symbol(name), Value::Nil) = split(&fields)? else { return None };
        if literal.as_ref() != "lit" || tag.as_ref() != "prim" { return None; }
        Some(Box::new(Self { name, operand, target: std::cell::Cell::new(None) }))
    }
}

impl Evaluator {
    fn write_field(&mut self, pair: &Rc<Pair>, car: bool, value: &Value) {
        super::character_guard::CharacterGuard::note_write(pair, car);
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        let unchanged = pair.compiled_syntax.get()
            && self.library.before_syntax_write(pair, car, value);
        #[cfg(not(any(rbel_startup_images, rbel_compile_builder)))]
        let unchanged = false;
        if car { pair.borrow_mut().0 = value.clone(); }
        else { pair.borrow_mut().1 = value.clone(); }
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        {
            super::library::notify_binding_write(pair, car);
            if unchanged { self.library.accept_unchanged_write(); }
        }
        if pair.compiled_syntax.get() && !unchanged {
            self.syntax_revision += 1;
        }
        if pair.public_syntax.get() {
            self.public_syntax_revision += 1;
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            self.note_local_region_syntax_write();
        }
        self.expansion_revision += 1;
    }

    pub(in super::super) fn install_compact_equality(&mut self) -> Result<()> {
        let reference = match self.globals.get("=") {
            Some(Value::Closure(reference)) => reference.clone(),
            _ => return Err("missing reference equality closure".into()),
        };
        for entry in proper_list(self.globals["bootstrap-primitives"].clone())? {
            if let Value::Pair(cell) = entry {
                let is_equal = matches!(&cell.borrow().0, Value::Symbol(name) if name.as_ref() == "=");
                if is_equal {
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    super::character_guard::note_region_write(&cell);
                    cell.borrow_mut().1 = Value::Primitive(Primitive::CompactEqual);
                    self.reference_equality = Some(reference);
                    self.primitive_resolution = (self.expansion_revision, Bindings::new());
                    return Ok(());
                }
            }
        }
        Err("missing equality primitive".into())
    }

    pub(in super::super) fn bootstrap_core(document: Document) -> Result<Self> {
        let mut globals = GlobalBindings::default();
        let mut primitives = Vec::new();
        let mut public = Vec::new();
        let builtin = Rc::new(SourceSite {
            file: Some(Rc::new(Source::Bundled("bel.rbel.md"))), line: None,
        });
        for (name, primitive) in [
            ("id", Primitive::Id), ("type", Primitive::Type), ("join", Primitive::Join),
            ("car", Primitive::Car), ("cdr", Primitive::Cdr), ("err", Primitive::Error),
            ("bind-resources", Primitive::BindResources),
            ("rbel/loader/read-resource", Primitive::ReadResource),
            ("require", Primitive::Require), ("rbel/loader/loaded?", Primitive::Loaded),
            ("bel/load", Primitive::Load), ("xdr", Primitive::Xdr), ("xar", Primitive::Xar),
            ("sym", Primitive::Sym), ("nom", Primitive::Nom), ("wrb", Primitive::Wrb),
            ("rdb", Primitive::Rdb), ("ops", Primitive::Ops), ("cls", Primitive::Cls),
            ("stat", Primitive::Stat), ("coin", Primitive::Coin), ("sys", Primitive::Sys),
            ("rbel/subprocess", Primitive::Subprocess),
            ("rbel/capability", Primitive::Capability), ("rbel/trace", Primitive::Trace),
            ("rbel/integer/native-compact?", Primitive::CompactIs),
            ("rbel/decimal/native-compact?", Primitive::DecimalIs),
            ("rbel/exact/native?", Primitive::ExactIs),
            ("rbel/exact/native-arithmetic", Primitive::ExactArithmetic),
            ("rbel/exact/native-format", Primitive::ExactFormat),
            ("rbel/exact/native-part", Primitive::ExactPart),
            ("rbel/exact/native-compare", Primitive::ExactCompare),
            ("rbel/exact/native-materialize", Primitive::ExactMaterialize),
            ("rbel/exact/native-decimal-text", Primitive::ExactDecimalText),
            ("rbel/char-from-codepoint", Primitive::CharFromCodepoint),
            ("rbel/file-matches?", Primitive::FileMatches),
            ("rbel/replace-files", Primitive::ReplaceFiles),
            ("rbel/printable?", Primitive::Printable),
            ("rbel/char-codepoint", Primitive::CharCodepoint),
            ("rbel/unicode-stream-entry", Primitive::UnicodeStreamEntry),
            ("rbel/unicode-char-order", Primitive::UnicodeCharOrder),
        ] {
            globals.insert(Rc::from(name), Value::Primitive(primitive));
            primitives.push(entry(symbol(name), Value::Primitive(primitive)));
            public.push(entry(symbol(name), list([symbol("lit"), symbol("prim"), symbol(name)]))
                .with_source(builtin.clone()));
        }
        for name in ["t", "o", "apply"] {
            globals.insert(Rc::from(name), symbol(name));
            public.push(entry(symbol(name), symbol(name)).with_source(builtin.clone()));
        }
        for (name, value) in [
            ("ins", Value::Nil), ("outs", Value::Nil), ("chars", super::super::streams::characters()),
            ("rbel/args", Value::Nil),
            ("rbel/executable", Value::Nil),
            ("rbel/stdin", Value::Stream(super::super::streams::STDIN)),
            ("rbel/stdout", Value::Stream(super::super::streams::STDOUT)),
            ("rbel/stderr", Value::Stream(super::super::streams::STDERR)),
        ] {
            globals.insert(Rc::from(name), value.clone());
            let site = if name.starts_with("rbel/") {
                Rc::new(SourceSite { file: Some(Rc::new(Source::Bundled("rbel.rbel.md"))), line: None })
            } else {
                builtin.clone()
            };
            public.push(entry(symbol(name), value).with_source(site));
        }
        // Live continuation frames and lexical variables keep these identities across loads.
        for name in ["smark", "vmark"] {
            let marker = entry(Value::Nil, Value::Nil);
            globals.insert(Rc::from(name), marker.clone());
            public.push(entry(symbol(name), marker).with_source(builtin.clone()));
        }
        globals.insert(Rc::from("rbel/fast-library"), Value::Primitive(Primitive::FastLibrary));
        globals.insert(Rc::from("rbel/integer/contains-candidate"), Value::Primitive(Primitive::CompactCandidate));
        globals.insert(Rc::from("rbel/integer/native-equal"), Value::Primitive(Primitive::CompactEqual));
        globals.insert(Rc::from("rbel/primitive-result"), Value::Primitive(Primitive::PrimitiveResult));
        globals.insert(Rc::from("rbel/snapshot"), Value::Primitive(Primitive::Snapshot));
        globals.insert(Rc::from("rbel/read-line"), Value::Primitive(Primitive::ReadLine));
        globals.insert(Rc::from("rbel/write-text"), Value::Primitive(Primitive::WriteText));
        globals.insert(Rc::from("rbel-bind"), Value::Primitive(Primitive::BindHost));
        globals.insert(Rc::from("rbel/source"), Value::Primitive(Primitive::SourceMetadata));
        globals.insert(Rc::from("bootstrap-source-marker"), Value::pair(Value::Nil, Value::Nil).with_source(builtin));
        globals.insert(Rc::from("bootstrap-primitives"), list(primitives));
        globals.insert(Rc::from("globe"), list(public));
        let mut evaluator = Self {
            #[cfg(rbel_startup_images)]
            image_let: None,
            #[cfg(rbel_startup_images)]
            short_circuit: None,
            #[cfg(rbel_startup_images)]
            fixed_quasiquote: None,
            #[cfg(rbel_startup_images)]
            binding_template: None,
            #[cfg(rbel_startup_images)]
            public_leaf_quote: false,
            #[cfg(rbel_startup_images)]
            public_function_constructor: false,
            #[cfg(rbel_startup_images)]
            direct_scope: false,
            #[cfg(rbel_startup_images)]
            text_entry_index: None,
            #[cfg(rbel_startup_images)]
            private_case: None,
            #[cfg(rbel_startup_images)]
            repl_field_bindings: None,
            #[cfg(all(rbel_startup_images, unix))]
            snapshots: Default::default(),
            trace: None, profile_control: Default::default(), streams: Default::default(), character_guard: None, compiled_character_check: false, character_stream_context: None, capabilities: Default::default(),
            #[cfg(feature = "scheduling")]
            checkpoint: None,
            #[cfg(feature = "scheduling")]
            request_capabilities: Default::default(),
            globals, reference_equality: None, reference_example_result: None, materialized_decimals: Default::default(), component_aliases: Default::default(), document, bel_source: false, origin: Default::default(), document_locals: None, document_namespace: Default::default(), exports: Default::default(), block_kind: None, loaded_output: Vec::new(), formatting: false, printer_seen: None, expansion_revision: 0, bundled_compiler: None, trusted_bundled_dependencies: None, private_sources: Default::default(), trusted_printer_image: false,
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            compiled_literals: Vec::new(),
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            public_plan: None,
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            public_cells: None,
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            library: Default::default(),
            syntax_revision: 0, public_syntax_revision: 0, primitive_resolution: (0, Bindings::new()) };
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
        super::super::document::install_runtime_blocks(&mut evaluator, "rbel.rbel.md")?;
        evaluator.activate_bundled_compiler(false);
        Ok(evaluator)
    }

    pub(super) fn eval(&mut self, form: Value, lexical: &Scope, depth: usize) -> Result<Value> {
        // The cached expansion still consumes one level of evaluation.
        if depth < 2047 {
            if let Some(result) = self.try_immediate_expansion(&form, lexical, &mut None)? {
                return Ok(result);
            }
        }
        self.run_step(Step::Eval(form), lexical, depth, None)
    }

    // A public plan may already hold its callable and only immediate
    // static expansions. Prepare those operands as a group, before
    // allocating any evaluation frames. The ordinary call still checks
    // arity, live dependencies, character tables and the actual target.
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn public_plan_step(&mut self, plan: Value) -> Step {
        let scope = Scope::default();
        if let Some((callable, arguments)) = self.prepared_operands(&plan, &scope) {
            return Step::Call(callable, arguments);
        }
        Step::Eval(plan)
    }

    #[cfg(all(test, any(rbel_startup_images, rbel_compile_builder)))]
    fn eval_public_plan(&mut self, plan: Value) -> Result<Value> {
        let step = self.public_plan_step(plan);
        self.run_step(step, &Scope::default(), 0, None)
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn prepared_operands(&mut self, plan: &Value, scope: &Scope) -> Option<(Value, Vec<Value>)> {
        let Value::Pair(call) = plan else { return None };
        let (target, mut rest) = call.borrow().clone();
        if !matches!(target, Value::Closure(_)) { return None; }
        let mut arguments = Vec::new();
        let mut previous = None;
        while let Value::Pair(link) = rest {
            if arguments.len() == 8 { return None; }
            let (form, tail) = link.borrow().clone();
            // Only effect-free, literal primitive calls can succeed here.
            // Each expansion checks its revision and live transformer.
            // Reuse the last binding just for this uninterrupted sequence.
            arguments.push(self.try_immediate_expansion(&form, scope, &mut previous).ok()??);
            rest = tail;
        }
        matches!(rest, Value::Nil).then_some((target, arguments))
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

    fn lookup_symbol(&self, scope: &Scope, name: &Rc<str>) -> Result<Value> {
        scope.get(name).cloned()
            .or_else(|| self.globals.lookup(name))
            .ok_or_else(|| format!("unbound symbol: {name}"))
    }

    fn prepare_argument(&mut self, machine: &Machine, form: Value) -> Result<Argument> {
        if machine.depth + 1 >= 2048 {
            return Err("bootstrap evaluation depth exceeded".into());
        }
        Ok(match form {
            Value::Symbol(name) => Argument::Ready(self.lookup_symbol(&machine.scope, &name)?),
            Value::Pair(ref pair) if !matches!(&pair.borrow().0,
                Value::Symbol(tag) if tag.as_ref() == "lit") =>
            {
                // A private branch in operand position runs at depth + 1.
                // Decode the live spine before its test, just like eval_step.
                // Only a synchronous test can precede a direct return here.
                if matches!(&pair.borrow().0, Value::Symbol(op) if op.as_ref() == "rbel-branch")
                    && !pair.stable_expansion_shape.get() && machine.depth < 2048 - 11
                    && self.trace.is_none() && !function_observer::active()
                {
                    let branch = ControlForm::decode_branch(&pair.borrow().1);
                    if let Some(ControlForm::Branch { test, yes, no }) = branch {
                        if let Some(value) = self.try_native_expression(&test, &machine.scope, 8, machine.depth < 1799)? {
                            let selected = if matches!(value, Value::Nil) { no } else { yes };
                            return Ok(match selected {
                                Value::Symbol(name) => Argument::Ready(self.lookup_symbol(&machine.scope, &name)?),
                                // Preserve the argument continuation and the
                                // selected operation, including source forms.
                                Value::Pair(_) => Argument::Evaluate(selected),
                                other => Argument::Ready(other),
                            });
                        }
                    }
                }
                let immediate = if machine.depth < 2048 - 10 {
                    match self.try_immediate_expansion(&form, &machine.scope, &mut None)? {
                        Some(value) => Some(value),
                        None => self.try_native_expression(&form, &machine.scope, 8, machine.depth < 1800)?,
                    }
                } else { None };
                match immediate {
                    Some(value) => Argument::Ready(value),
                    None => Argument::Evaluate(form),
                }
            }
            value => Argument::Ready(value),
        })
    }

    fn next_argument(
        &mut self,
        machine: &mut Machine,
        callable: Value,
        mut operands: Vec<Value>,
        mut index: usize,
    ) -> Result<Step> {
        while index < operands.len() {
            let form = std::mem::replace(&mut operands[index], Value::Nil);
            operands[index] = match self.prepare_argument(machine, form)? {
                Argument::Ready(value) => value,
                Argument::Evaluate(form) => return Ok(machine.await_step(
                    Step::Eval(form), Continuation::Arguments { callable, operands, index },
                )),
            };
            index += 1;
        }
        match callable {
            Value::Primitive(primitive) => {
                self.finish_native_call(machine, primitive, operands)
            }
            callable => Ok(Step::Call(callable, operands)),
        }
    }

    #[inline]
    fn finish_native_call(
        &mut self, machine: &mut Machine, primitive: Primitive, arguments: Vec<Value>,
    ) -> Result<Step> {
        let step = self.native_step(primitive, &arguments)?;
        machine.recycle_operands(arguments);
        Ok(step)
    }

    fn native_step(&mut self, primitive: Primitive, arguments: &[Value]) -> Result<Step> {
        #[cfg(feature = "scheduling")]
        if let Some(step) = scheduling::begin_request(self, primitive, arguments) {
            return Ok(step);
        }
        #[cfg(feature = "scheduling")]
        if let Some(result) = symbols::begin(primitive, arguments) {
            return result;
        }
        #[cfg(all(feature = "scheduling", rbel_startup_images))]
        if let (Primitive::PrimitiveResult, [Value::Primitive(Primitive::CompactEqual), operands]) = (primitive, arguments) {
            if let Some(step) = equality::begin(self, operands) {
                return Ok(step);
            }
        }
        primitive.call(self, arguments).map(Step::Done)
    }

    // These native operations cannot run user code or mutate the evaluator.
    // An unsupported leaf falls back to the normal plan before any effects.
    fn resolve_template_primitive(&mut self, name: &Rc<str>) -> Option<Primitive> {
        let Value::Primitive(primitive) = self.resolve_primitive(&Value::Symbol(name.clone()))? else {
            return None;
        };
        primitive.is_effect_free().then_some(primitive)
    }

    fn try_template_operand(
        &mut self, operand: &TemplateOperand, scope: &Scope,
        previous_operator: &mut Option<(Rc<str>, Value)>,
    ) -> Result<Option<Value>> {
        if let Some(nested) = &operand.nested {
            return self.try_template(nested, scope, previous_operator);
        }
        let Value::Pair(pair) = &operand.source else {
            return match &operand.source {
                Value::Symbol(name) => self.lookup_symbol(scope, name).map(Some),
                value => Ok(Some(value.clone())),
            };
        };
        let Value::Symbol(operator) = &pair.borrow().0 else { return Ok(None) };
        if operator.as_ref() == "lit" { return Ok(Some(operand.source.clone())); }
        self.try_immediate_expansion(&operand.source, scope, previous_operator)
    }

    // Reuse a stable expansion only when its live operator still matches.
    // As with templates, a single pure primitive on an explicit literal
    // needs neither a new machine nor an argument continuation.
    #[inline]
    fn try_immediate_expansion(
        &mut self, form: &Value, scope: &Scope,
        previous_operator: &mut Option<(Rc<str>, Value)>,
    ) -> Result<Option<Value>> {
        let Value::Pair(pair) = form else { return Ok(None) };
        if !pair.stable_expansion_shape.get() { return Ok(None); }
        let Value::Symbol(operator) = &pair.borrow().0 else { return Ok(None) };
        if operator.as_ref() == "lit" { return Ok(None); }
        let cache = pair.host_expansion.borrow();
        let Some(cached) = cache.as_ref() else { return Ok(None); };
        let Some(call) = cached.immediate_call.as_ref() else { return Ok(None); };
        if cached.revision != self.expansion_revision { return Ok(None); }
        if !matches!(previous_operator, Some((name, _)) if name == operator) {
            let Ok(value) = self.lookup_symbol(scope, operator) else { return Ok(None); };
            *previous_operator = Some((operator.clone(), value));
        }
        let Some((_, current)) = previous_operator else { return Ok(None); };
        if !identical(&cached.callable, current) { return Ok(None); }
        let target = match call.target.get() {
            Some(target) => target,
            None => {
                let Some(target) = self.resolve_template_primitive(&call.name) else { return Ok(None); };
                #[cfg(rbel_startup_images)]
                if let Some(history) = &mut self.library.expansion_history {
                    history.0.push(ExpansionChange::Immediate(pair.clone()));
                }
                #[cfg(rbel_startup_images)]
                self.note_private_control_fill(pair);
                call.target.set(Some(target));
                target
            }
        };
        target.call(self, std::slice::from_ref(&call.operand)).map(Some)
    }

    #[inline]
    fn template_target(&mut self, call: &Rc<TemplateCall>) -> Option<Primitive> {
        let target = match call.target.get() {
            Some((revision, target)) if revision == self.expansion_revision => target,
            _ => {
                let target = self.resolve_template_primitive(&call.name)?;
                // A shared template can lose a previously proven target
                // when another evaluator runs it at a different revision.
                #[cfg(rbel_startup_images)]
                crate::note_syntax_write();
                #[cfg(rbel_startup_images)]
                if let Some(history) = &mut self.library.expansion_history {
                    history.0.push(ExpansionChange::Template(call.clone(), call.target.get()));
                }
                #[cfg(rbel_startup_images)]
                if let Value::Pair(site) = &call.source { self.note_private_control_fill(site); }
                call.target.set(Some((self.expansion_revision, target)));
                target
            }
        };
        Some(target)
    }

    // The eager template interpreter already tried the warm prefix.
    // Its first miss leaves all remaining target cells untouched. Follow
    // the VM fallback instead, at the actual depths and with the same
    // operator lookup after both arguments. No guessed primitive target
    // or result survives a source change.
    #[cfg(rbel_startup_images)]
    fn cold_template(
        &mut self, machine: &mut Machine, call: &Rc<TemplateCall>, revision: u64,
        scope: &Rc<Scope>, boundary: usize,
    ) -> Result<Step> {
        let depth = machine.depth;
        let mut left = None;
        for operand in [&call.left, &call.right] {
            machine.depth = depth + 1;
            let step = if let Some(child) = &operand.nested {
                if self.syntax_revision == revision && child.name.as_ref() == "join" {
                    self.cold_template(machine, child, revision, scope, boundary)?
                } else {
                    operand.start(revision)
                }
            } else {
                match &operand.source {
                    Value::Symbol(name) => Step::Done(self.lookup_symbol(scope, name)?),
                    Value::Pair(pair) => {
                        let simple = matches!(&pair.borrow().0, Value::Symbol(name)
                            if name.as_ref() == "lit" || name.as_ref() == "quote");
                        if simple {
                            // Eval on a warm quote uses the current operator.
                            // On a miss its actual Expansion continuation owns
                            // the fill, without preparing an immediate target.
                            self.eval_step(operand.source.clone(), machine)?
                        } else {
                            Step::Eval(operand.source.clone())
                        }
                    }
                    value => Step::Done(value.clone()),
                }
            };
            let value = match step {
                Step::Done(value) if machine.frames.len() == boundary => value,
                step => {
                    // Insert beneath any live operand or expansion frames.
                    // Each caller adds just its own unconsumed continuation.
                    let continuation = match left {
                        Some(left) => Continuation::TemplateRight { call: call.clone(), revision, left },
                        None => Continuation::TemplateLeft { call: call.clone(), revision },
                    };
                    machine.frames.insert(boundary, Frame { continuation, scope: scope.clone(), depth });
                    return Ok(step);
                }
            };
            machine.depth = depth;
            if !Rc::ptr_eq(&machine.scope, scope) { machine.scope = scope.clone(); }
            if let Some(first) = left {
                return self.finish_template(call, revision, first, value);
            }
            left = Some(value);
        }
        unreachable!()
    }

    #[inline]
    fn finish_template(
        &mut self, call: &TemplateCall, revision: u64, left: Value, value: Value,
    ) -> Result<Step> {
        if revision != self.syntax_revision {
            return Ok(Step::Call(call.callable.clone(), vec![left, value]));
        }
        let target = self.resolve_primitive(&Value::Symbol(call.name.clone()))
            .ok_or("unsupported Bel primitive")?;
        Ok(match target {
            Value::Primitive(primitive) => Step::Done(primitive.call(self, &[left, value])?),
            other => Step::Call(other, vec![left, value]),
        })
    }

    fn try_template(
        &mut self, call: &Rc<TemplateCall>, scope: &Scope,
        previous_operator: &mut Option<(Rc<str>, Value)>,
    ) -> Result<Option<Value>> {
        let Some(left) = self.try_template_operand(&call.left, scope, previous_operator)? else { return Ok(None); };
        let Some(right) = self.try_template_operand(&call.right, scope, previous_operator)? else { return Ok(None); };
        let Some(target) = self.template_target(call) else { return Ok(None); };
        if target == Primitive::Join {
            Ok(Some(Value::pair(left, right)))
        } else {
            target.call(self, &[left, right]).map(Some)
        }
    }

    // Immutable primitive expressions and compiler-certified unary reads
    // can be prepared in the caller. Other names retain ordinary dispatch.
    fn try_native_expression(
        &mut self, form: &Value, scope: &Scope, depth: usize, allow_reads: bool,
    ) -> Result<Option<Value>> {
        if depth == 0 { return Ok(None); }
        let Value::Pair(pair) = form else {
            return match form {
                Value::Symbol(name) => self.lookup_symbol(scope, name).map(Some),
                constant => Ok(Some(constant.clone())),
            };
        };
        let pair = pair.borrow();
        let Value::Symbol(name) = &pair.0 else { return Ok(None); };
        match name.as_ref() {
            "lit" => return Ok(Some(form.clone())),
            "rbel-at-source" | "rbel-host-call" | "rbel-branch" | "rbel-closure" | "rbel-accumulator-closure" => return Ok(None),
            _ => {}
        }
        let primitive = match self.lookup_symbol(scope, name) {
            Ok(Value::Primitive(primitive)) => primitive,
            #[cfg(rbel_startup_images)]
            Ok(Value::Closure(closure)) if allow_reads => {
                let Value::Pair(input) = &pair.1 else { return Ok(None) };
                let input = input.borrow();
                if !matches!(input.1, Value::Nil) { return Ok(None); }
                let Some(read) = aot::unary_read(self, &closure) else { return Ok(None) };
                let Some(value) = self.try_native_expression(&input.0, scope, depth - 1, allow_reads)?
                    else { return Ok(None) };
                #[cfg(test)]
                aot::UNARY_READS.set(aot::UNARY_READS.get() + 1);
                return read(self, &[value]).map(Some);
            }
            _ => return Ok(None),
        };
        if !primitive.is_effect_free() {
            return Ok(None);
        }
        let Value::Pair(first) = &pair.1 else { return Ok(None); };
        let first = first.borrow();
        let tail = match &first.1 {
            Value::Nil => None,
            Value::Pair(second) if matches!(second.borrow().1, Value::Nil) => Some(second.borrow()),
            _ => return Ok(None),
        };
        let Some(left) = self.try_native_expression(&first.0, scope, depth - 1, allow_reads)? else { return Ok(None); };
        if let Some(right) = tail {
            let Some(right) = self.try_native_expression(&right.0, scope, depth - 1, allow_reads)? else { return Ok(None); };
            primitive.call(self, &[left, right]).map(Some)
        } else {
            primitive.call(self, &[left]).map(Some)
        }
    }

    fn start_control(&mut self, form: ControlForm, machine: &mut Machine) -> Result<Step> {
        if machine.depth < 2048 - 10 {
            if let ControlForm::Branch { test, yes, no } = &form {
                if let Some(result) = self.try_native_expression(test, &machine.scope, 8, machine.depth < 1800)? {
                    return Ok(Step::Eval(if matches!(result, Value::Nil) { no } else { yes }.clone()));
                }
            }
        }
        Ok(form.start(machine))
    }

    fn start_closure(&self, machine: &Machine, parameters: Value, body: Value) -> Step {
        let program = Program::compile(&body, self.syntax_revision)
            .map(std::cell::OnceCell::from).unwrap_or_default();
        Step::Done(Value::Closure(Rc::new(Closure {
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            aot: Default::default(),
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            accumulator: None,
            parameters, body, program, lexical: machine.scope.clone(),
        })))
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
        let parts = pair.borrow();
        if matches!(&parts.0, Value::Symbol(name) if name.as_ref() == "lit") {
            drop(parts);
            return Ok(Step::Done(Value::Pair(pair)));
        }
        // A previous static expansion can be reused before decoding its
        // operands if the transformer did not change the syntax on that miss.
        if pair.stable_expansion_shape.get() {
            let cached_action = {
                let cache = pair.host_expansion.borrow();
                match (&parts.0, cache.as_ref()) {
                    (Value::Symbol(name), Some(cached))
                        if cached.revision == self.expansion_revision &&
                            self.lookup_symbol(&machine.scope, name).is_ok_and(|current| identical(&cached.callable, &current)) =>
                    {
                        if machine.depth + 1 >= 2048 {
                            return Err("bootstrap evaluation depth exceeded".into());
                        }
                        if let Some(call) = &cached.immediate_call {
                            Some(CachedStep::CallPrimitive(call.name.clone(), call.operand.clone()))
                        } else {
                            Some(CachedStep::Eval(cached.form.clone()))
                        }
                    }
                    _ => None,
                }
            };
            match cached_action {
                Some(CachedStep::CallPrimitive(name, operand)) => {
                    drop(parts);
                    let target = self.resolve_primitive(&Value::Symbol(name))
                        .ok_or("unsupported Bel primitive")?;
                    return match target {
                        Value::Primitive(primitive) => self.native_step(primitive, &[operand]),
                        other => Ok(Step::Call(other, vec![operand])),
                    };
                }
                Some(CachedStep::Eval(form)) => return Ok(Step::Eval(form)),
                None => {}
            }
        }
        let (operator, operands) = parts.clone();
        drop(parts);
        if matches!(&operator, Value::Symbol(name) if name.as_ref() == "rbel-branch") {
            if let Some(branch) = ControlForm::decode_branch(&operands) {
                return self.start_control(branch, machine);
            }
        }
        let operands = machine.read_operands(operands)?;
        if matches!(operator, Value::Character(_) | Value::Surrogate(_))
            && operands.iter().all(|v| matches!(v, Value::Character(_) | Value::Surrogate(_))) {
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
                #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                ("rbel-accumulator-closure", [parameters, body, Value::Closure(metadata)]) => {
                    return Ok(Step::Done(Value::Closure(Rc::new(Closure {
                        aot: Default::default(),
                        accumulator: metadata.accumulator.clone(),
                        parameters: parameters.clone(),
                        body: body.clone(),
                        program: Program::compile(body, self.syntax_revision).map(std::cell::OnceCell::from).unwrap_or_default(),
                        lexical: machine.scope.clone(),
                    }))));
                }
                ("rbel-closure", [parameters, body]) => {
                    return Ok(self.start_closure(machine, parameters.clone(), body.clone()));
                }
                ("rbel-closure", _) => return Err(format!("invalid {name} form")),
                _ => {}
            }
        }
        if let Value::Symbol(name) = &operator {
            if machine.depth + 1 >= 2048 {
                return Err("bootstrap evaluation depth exceeded".into());
            }
            let callable = self.lookup_symbol(&machine.scope, name)?;
            #[cfg(rbel_startup_images)]
            if name.as_ref() == "rbel/repl-let" && pair.compiled_syntax.get() {
                if let Some((scope, body)) = self.lower_repl_field_bindings(&callable, &operands, machine) {
                    #[cfg(test)]
                    REPL_FIELD_BINDING_HITS.with(|hits| hits.set(hits.get() + 1));
                    machine.recycle_operands(operands);
                    if let Some(current) = Rc::get_mut(&mut machine.scope) {
                        *current = scope;
                    } else {
                        machine.scope = Rc::new(scope);
                    }
                    return Ok(Step::Eval(body));
                }
            }
            #[cfg(rbel_startup_images)]
            if name.as_ref() == "case" && pair.restored && pair.compiled_syntax.get() {
                if let Some(arm) = self.private_case.as_ref().and_then(|plan|
                    plan.select(self, &callable, &operands, &machine.scope, machine.depth))
                {
                    #[cfg(test)]
                    PRIVATE_CASE_HITS.with(|hits| hits.set(hits.get() + 1));
                    machine.recycle_operands(operands);
                    return Ok(Step::Eval(arm));
                }
            }
            #[cfg(rbel_startup_images)]
            if name.as_ref() == "quasiquote" && pair.restored && pair.compiled_syntax.get() {
                if let Some(value) = self.lower_fixed_quasiquote(&callable, &operands, machine) {
                    machine.recycle_operands(operands);
                    return Ok(Step::Done(value));
                }
            }
            #[cfg(rbel_startup_images)]
            if name.as_ref() == "let" && pair.restored {
                if let [Value::Symbol(binding), initializer, body @ Value::Pair(body_pair)] = operands.as_slice() {
                    if self.image_let_eligible(&callable, body_pair, machine) {
                        #[cfg(test)]
                        IMAGE_LET_HITS.with(|n| n.set(n.get() + 1));
                        let (binding, initializer, body) = (binding.clone(), initializer.clone(), body.clone());
                        machine.recycle_operands(operands);
                        return Ok(match self.prepare_argument(machine, initializer)? {
                            Argument::Ready(value) => Self::enter_let_body(machine, binding, value, body),
                            Argument::Evaluate(form) => machine.await_step(Step::Eval(form),
                                Continuation::LetBody { name: binding, body }),
                        });
                    }
                }
            }
            #[cfg(rbel_startup_images)]
            if name.as_ref() == "and" && (2..=12).contains(&operands.len())
                && machine.depth + 1 < 1900 && self.trusted_bundled_dependencies_current()
                && self.private_controls_current()
            {
                if let Some(macros) = &self.short_circuit {
                    let conditional = machine.scope.get("if").or_else(|| self.globals.get("if"));
                    if identical(&callable, &macros.conjunction)
                        && conditional.is_some_and(|value| identical(value, &macros.conditional))
                    {
                        // The native and and if expanders would produce a branch at
                        // this depth without running the caller. Capture the same
                        // fresh suffix spine and shared operand values before its
                        // predicate runs. Ordinary Eval will resolve the suffix's
                        // operator again, including after mutation or rebinding.
                        #[cfg(test)]
                        SHORT_CIRCUIT_HITS.with(|n| n.set(n.get() + 1));
                        let branch = ControlForm::Branch {
                            test: operands[0].clone(),
                            yes: Value::pair(operator, list(operands[1..].iter().cloned())),
                            no: Value::Nil,
                        };
                        machine.recycle_operands(operands);
                        return self.start_control(branch, machine);
                    }
                }
            }
            #[cfg(rbel_startup_images)]
            if matches!(name.as_ref(), "if" | "fn") {
                if let Some(step) = aot::direct_control(self, machine, name, &pair, &callable, &operands) {
                    machine.recycle_operands(operands);
                    return aot::enter_expanded_control(self, machine, step);
                }
            }
            return self.apply_operator(machine, callable, pair, operands, self.expansion_revision);
        }
        Ok(machine.await_step(
            Step::Eval(operator), Continuation::Operator {
                syntax: pair, operands, operand_revision: self.expansion_revision,
            },
        ))
    }

    #[cfg(rbel_startup_images)]
    fn lower_repl_field_bindings(
        &self, callable: &Value, operands: &[Value], machine: &Machine,
    ) -> Option<(Scope, Value)> {
        let plan = self.repl_field_bindings.as_ref()?;
        if machine.depth >= 1800 || !identical(callable, &plan.operator)
            || self.bundled_compiler.as_ref()?.dependencies != Some(self.compiler_dependencies())
        { return None; }
        let scope = &machine.scope;
        if scope.get("let").is_some_and(|value| !identical(value, &plan.binding.binding))
            || scope.get("fn").is_some_and(|value| !identical(value, &plan.binding.function))
            || scope.get("car").is_some_and(|value| !matches!(value, Value::Primitive(Primitive::Car)))
            || scope.get("cdr").is_some_and(|value| !matches!(value, Value::Primitive(Primitive::Cdr)))
        { return None; }
        let [names, Value::Symbol(initializer), body] = operands else { return None };
        // The innermost generated let constructs a closure over this body.
        // Let the VM perform any observable source marking and run its plan.
        if matches!(body, Value::Pair(pair) if Program::may_compile(pair)) { return None; }
        let source = scope.get(initializer)?;
        let mut names = names.clone();
        let mut fields = source.clone();
        let mut pending = Vec::new();
        while let Value::Pair(pair) = names {
            if pending.len() == 6 { return None; }
            let (Value::Symbol(name), next) = pair.borrow().clone() else { return None };
            if matches!(name.as_ref(), "repl-fields" | "let" | "fn" | "car" | "cdr")
                || pending.iter().any(|(bound, _)| bound == &name)
            { return None; }
            pending.push((name, pair_field(&fields, true).ok()?));
            if !matches!(next, Value::Nil) { fields = pair_field(&fields, false).ok()?; }
            names = next;
        }
        if pending.len() < 2 || !matches!(names, Value::Nil) { return None; }
        let mut scope = (**scope).clone();
        scope.insert(plan.hidden.clone(), source.clone());
        for (name, value) in pending { scope.insert(name, value); }
        Some((scope, body.clone()))
    }

    #[cfg(rbel_startup_images)]
    fn lower_fixed_quasiquote(&self, callable: &Value, operands: &[Value], machine: &Machine) -> Option<Value> {
        let plan = self.fixed_quasiquote.as_ref()?;
        if machine.depth >= 1800 || !self.trusted_bundled_dependencies_current()
            || !self.private_controls_current() || !identical(callable, &plan.operator)
            || machine.scope.get("quote").is_some_and(|local| !identical(local, &plan.quote))
        { return None; }
        let [Value::Pair(template)] = operands else { return None };
        let template = template.borrow();
        let (literal @ Value::Symbol(name), Value::Pair(tail)) = &*template else { return None };
        if name.as_ref() == "unquote" { return None; }
        let tail = tail.borrow();
        let (Value::Pair(substitution), Value::Nil) = &*tail else { return None };
        let substitution = substitution.borrow();
        let (Value::Symbol(operator), Value::Pair(input)) = &*substitution else { return None };
        if operator.as_ref() != "unquote" { return None; }
        let input = input.borrow();
        let (Value::Symbol(variable), Value::Nil) = &*input else { return None };
        let value = machine.scope.get(variable)?.clone();
        #[cfg(test)]
        FIXED_QUASIQUOTE_HITS.with(|hits| hits.set(hits.get() + 1));
        // An interned literal and a bound symbol have no intervening effects.
        // Keep their identities and allocate both output cells on every call.
        Some(list([literal.clone(), value]))
    }

    #[cfg(rbel_startup_images)]
    fn image_let_eligible(&self, callable: &Value, body: &Rc<Pair>, machine: &Machine) -> bool {
        let Some(macros) = &self.image_let else { return false };
        // The original let and fn expanders enter the AOT tier at d+1 and d+2.
        if machine.depth + 2 >= 1900 || !self.trusted_bundled_dependencies_current()
            || !self.private_controls_current() || !body.restored || !identical(callable, &macros.binding)
        { return false; }
        let function = machine.scope.get("fn").or_else(|| self.globals.get("fn"));
        if !function.is_some_and(|value| identical(value, &macros.function)) { return false; }
        // Program::compile returns None for these body roots. Other roots may
        // mark mutable syntax before the initializer runs and get a saved plan.
        !Program::may_compile(body)
    }

    #[cfg(rbel_startup_images)]
    fn enter_let_body(machine: &mut Machine, name: Rc<str>, value: Value, body: Value) -> Step {
        Rc::make_mut(&mut machine.scope).insert(name, value);
        Step::Eval(body)
    }

    fn apply_operator(
        &mut self,
        machine: &mut Machine,
        callable: Value,
        syntax: Rc<Pair>,
        operands: Vec<Value>,
        operand_revision: u64,
    ) -> Result<Step> {
        match &callable {
            Value::Pair(_) => {
                let fields = proper_list(callable.clone())?;
                if let [_, Value::Symbol(tag), transformer] = fields.as_slice() {
                    match tag.as_ref() {
                        "static-mac" => {
                            // Operator evaluation may have rewritten the source operands after
                            // we captured them. Use that capture once, without caching its expansion.
                            if operand_revision != self.expansion_revision {
                                return Ok(machine.await_step(
                                    Step::Call(transformer.clone(), operands), Continuation::Macro,
                                ));
                            }
                            if let Some(cached) = &*syntax.host_expansion.borrow() {
                                if cached.revision == self.expansion_revision && identical(&cached.callable, &callable) {
                                    return Ok(Step::Eval(cached.form.clone()));
                                }
                            }
                            #[cfg(rbel_startup_images)]
                            if let Some(expansion) = aot::literal_expansion(
                                self, &callable, transformer, &operands, machine.depth,
                            ) {
                                let frame = Continuation::Expansion {
                                    syntax, callable, starting_revision: operand_revision,
                                };
                                let action = self.resume(machine, frame, expansion)?;
                                // A newly filled site dispatches its literal cdr
                                // through Eval. Do not initialize an immediate
                                // operand target until a later argument read.
                                if matches!(self.resolve_primitive(&symbol("cdr")),
                                    Some(Value::Primitive(Primitive::Cdr)))
                                {
                                    #[cfg(test)] LITERAL_FILLS.set(LITERAL_FILLS.get() + 1);
                                    let value = operands[0].clone();
                                    machine.recycle_operands(operands);
                                    return Ok(Step::Done(value));
                                }
                                return Ok(action);
                            }
                            return Ok(machine.await_step(
                                Step::Call(transformer.clone(), operands),
                                Continuation::Expansion { syntax, callable, starting_revision: self.expansion_revision },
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
        self.next_argument(machine, callable, operands, 0)
    }

    fn resume(&mut self, machine: &mut Machine, next: Continuation, value: Value) -> Result<Step> {
        Ok(match next {
            #[cfg(rbel_startup_images)]
            Continuation::Construct(callable, heads) => aot::counted::finish(self, machine, callable, heads, value),
            Continuation::Fold(mut fold) => {
                if self.compiler_dependencies() == fold.dependencies {
                    fold.items = pair_field(&fold.items, false)?;
                    fold.state = value;
                    Step::Fold(fold)
                } else {
                    // Resume the original remaining operand in the fold's lexical scope.
                    let mut bindings = (*fold.target.lexical).clone();
                    bindings.insert(Rc::from("function"), fold.function.clone());
                    bindings.insert(Rc::from("state"), fold.state);
                    bindings.insert(Rc::from("items"), fold.items);
                    machine.scope = Rc::new(bindings);
                    let operands = vec![fold.function, value, fold.tail_operand];
                    self.next_argument(machine, Value::Closure(fold.target), operands, 2)?
                }
            }
            Continuation::Operator { syntax, operands, operand_revision } => {
                return self.apply_operator(machine, value, syntax, operands, operand_revision);
            }
            Continuation::Arguments { callable, mut operands, index } => {
                operands[index] = value;
                self.next_argument(machine, callable, operands, index + 1)?
            }
            #[cfg(rbel_startup_images)]
            Continuation::LetBody { name, body } => Self::enter_let_body(machine, name, value, body),
            Continuation::Branch { yes, no } => {
                Step::Eval(if matches!(value, Value::Nil) { no } else { yes })
            }
            Continuation::TemplateLeft { call, revision } => {
                machine.await_step(call.right.start(revision),
                    Continuation::TemplateRight { call, revision, left: value })
            }
            Continuation::TemplateRight { call, revision, left } =>
                self.finish_template(&call, revision, left, value)?,
            Continuation::HostFunction { arguments } => machine.await_step(
                Step::Eval(arguments), Continuation::HostArguments { callable: value },
            ),
            Continuation::HostArguments { callable } => Step::Call(callable, proper_list(value)?),
            Continuation::Expansion { syntax, callable, starting_revision } => {
                #[cfg(rbel_startup_images)]
                crate::note_syntax_write();
                #[cfg(rbel_startup_images)]
                self.note_private_control_fill(&syntax);
                let _stable = syntax.stable_expansion_shape.replace(starting_revision == self.expansion_revision);
                let immediate_call = syntax.stable_expansion_shape.get().then(|| ImmediateCall::from_form(&value)).flatten();
                let _previous = syntax.host_expansion.replace(Some(Box::new(HostExpansion {
                    revision: self.expansion_revision, callable, form: value.clone(), immediate_call,
                })));
                #[cfg(rbel_startup_images)]
                if let Some(history) = &mut self.library.expansion_history {
                    history.0.push(ExpansionChange::Site(syntax, _stable, _previous));
                }
                Step::Eval(value)
            }
            Continuation::Macro => Step::Eval(value),
            Continuation::Source { body } => self.start_source_action(machine, value, Step::Eval(body)),
            Continuation::RestoreSource(previous) => {
                self.origin = previous;
                Step::Done(value)
            }
        })
    }

    fn bind_parameters(mut parameters: Value, arguments: &mut Vec<Value>, bindings: &mut Scope) -> Result<()> {
        let mut arguments = arguments.drain(..);
        while let Value::Pair(parameter) = parameters {
            let (name, remaining) = parameter.borrow().clone();
            let Value::Symbol(name) = name else {
                return Err("bootstrap parameter must be a symbol".into());
            };
            let value = arguments.next().ok_or("not enough bootstrap arguments")?;
            bindings.insert(name, value);
            parameters = remaining;
        }
        match parameters {
            Value::Symbol(rest) => {
                bindings.insert(rest, Value::list(arguments, Value::Nil));
                Ok(())
            }
            Value::Nil if arguments.len() == 0 => Ok(()),
            _ => Err("invalid bootstrap argument list".into()),
        }
    }

    pub(crate) fn call(&mut self, callable: Value, mut arguments: Vec<Value>, lexical: &Scope, depth: usize) -> Result<Value> {
        // An atomic body cannot schedule another expression. Bind in the
        // captured scope first, including arity checks, shadowing and fresh
        // rest lists. Keep observers and special dispatch on the machine.
        if let Value::Closure(closure) = &callable {
            if !matches!(closure.body, Value::Pair(_)) && depth < 2048
                && closure.program.get().is_none() && !function_observer::active()
                && !self.compiled_character_check
            {
                #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                let plain = closure.aot.get().is_none() && closure.accumulator.is_none();
                #[cfg(not(any(rbel_startup_images, rbel_compile_builder)))]
                let plain = true;
                if plain {
                    let mut scope;
                    let lexical = if matches!(closure.parameters, Value::Nil) && arguments.is_empty() {
                        &*closure.lexical
                    } else {
                        scope = (*closure.lexical).clone();
                        Self::bind_parameters(closure.parameters.clone(), &mut arguments, &mut scope)?;
                        &scope
                    };
                    return match &closure.body {
                        Value::Symbol(name) => self.lookup_symbol(lexical, name),
                        value => Ok(value.clone()),
                    };
                }
            }
        }
        self.run_step(Step::Call(callable, arguments), lexical, depth, None)
    }

    // The public library retries a failed private call in Bel. Only the
    // original speculative root can replace that recursion with a loop.
    #[cfg(rbel_startup_images)]
    pub(super) fn public_unary_call(&mut self, root: &Rc<Closure>, args: Vec<Value>) -> Result<Value> {
        self.run_step(Step::Call(Value::Closure(root.clone()), args), &Scope::default(), 0, Some(root))
    }

    fn run_step(&mut self, step: Step, lexical: &Scope, depth: usize,
                public_root: Option<&Rc<Closure>>) -> Result<Value> {
        let origin = self.origin.clone();
        #[cfg(rbel_startup_images)]
        let scan = self.library.scan.take();
        let result = self.run_machine(step, Machine {
            frames: Vec::new(),
            operand_buffers: None,
            scope: Rc::new(lexical.clone()),
            depth,
        }, public_root);
        // Errors can skip pending source restoration frames.
        self.origin = origin;
        // Nested private calls cannot lend a recursion hint to their caller.
        #[cfg(rbel_startup_images)]
        { self.library.scan = scan; }
        result
    }

    fn start_source_action(&mut self, machine: &mut Machine, value: Value, action: Step) -> Step {
        let Value::Pair(pair) = value else { return action };
        let Some(site) = pair.source.get() else {
            return action;
        };
        if self.origin.file == site.file {
            return action;
        }
        let previous = self.origin.enter(site.file.clone());
        // Adjacent restorations have no intervening evaluation that can observe the
        // intermediate origin. Keep the outer restoration in a tail call.
        if matches!(machine.frames.last(), Some(Frame {
            continuation: Continuation::RestoreSource(_), ..
        })) {
            return action;
        }
        machine.await_step(action, Continuation::RestoreSource(previous))
    }

    #[inline]
    fn run_machine(&mut self, step: Step, machine: Machine,
                   public_root: Option<&Rc<Closure>>) -> Result<Value> {
        match self.drive(step, machine, public_root, #[cfg(feature = "scheduling")] None)? {
            MachineExit::Done(value) => Ok(value),
            #[cfg(feature = "scheduling")]
            MachineExit::Suspended(_) => unreachable!("unbudgeted machine"),
        }
    }

    fn drive(&mut self, mut step: Step, mut machine: Machine,
             _public_root: Option<&Rc<Closure>>,
             #[cfg(feature = "scheduling")] mut turn: Option<&mut scheduling::Budget>) -> Result<MachineExit> {
        #[cfg(rbel_startup_images)]
        let mut fold_proof = aot::ApplicationFoldProof::default();
        #[cfg(rbel_startup_images)]
        let mut declined_tail = None;
        #[cfg(all(feature = "scheduling", rbel_startup_images))]
        if let Some(saved) = &mut turn {
            fold_proof = std::mem::take(&mut saved.fold);
            declined_tail = saved.tail.take();
        }
        loop {
            // Cooperative deadline for long-lived native readers. Check the
            // clock infrequently and leave ordinary evaluators unbudgeted.
            #[cfg(all(rbel_startup_images, unix))]
            if let Some(deadline) = self.snapshots.deadline {
                self.snapshots.ticks = self.snapshots.ticks.wrapping_add(1);
                if self.snapshots.ticks == 0 && std::time::Instant::now() >= deadline {
                    return Err("snapshot reader deadline exceeded".into());
                }
            }
            #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
            super::super::wasm_host::charge_step()?;
            #[cfg(feature = "scheduling")]
            if let Some(budget) = &mut turn {
                if budget.remaining == 0 || matches!(step, Step::Await(_)) {
                    return Ok(MachineExit::Suspended(Box::new(scheduling::Pending {
                        step, machine,
                        #[cfg(rbel_startup_images)]
                        fold: fold_proof,
                        #[cfg(rbel_startup_images)]
                        tail: declined_tail,
                        #[cfg(rbel_startup_images)]
                        append: budget.append.take(),
                    })));
                }
                budget.remaining -= 1;
            }
            #[cfg(all(feature = "scheduling", rbel_startup_images))]
            // Finish the guard before re-entering the original application.
            // Its ordinary live checks still run. No callback has run yet.
            let map_result = if let Step::MapScan(mut scan, target, args) = step {
                let was_reused = scan.reused_tail;
                let Some(found) = scan.advance() else {
                    if !was_reused && scan.reused_tail {
                        turn.as_mut().expect("scheduled map").remaining = 0;
                    }
                    step = Step::MapScan(scan, target, args);
                    continue;
                };
                step = Step::Call(Value::Closure(target), args);
                Some(found)
            } else { None };
            // A declined append already tried its native plan. Restore the
            // original call and enter the ordinary body in this dispatch,
            // otherwise the next turn would restart the same scan.
            #[cfg(all(feature = "scheduling", rbel_startup_images))]
            let append_declined = if let Step::Append(copy) = step {
                match copy.advance(&mut turn.as_mut().expect("scheduled append").append) {
                    Ok(next) => { step = next; continue; }
                    Err(original) => { step = original; true }
                }
            } else { false };
            #[cfg(all(any(rbel_startup_images, rbel_compile_builder), not(all(feature = "scheduling", rbel_startup_images))))]
            let append_declined = false;
            step = match step {
                #[cfg(feature = "scheduling")]
                Step::Await(_) => return Err("request capability requires HostScheduler".into()),
                #[cfg(all(feature = "scheduling", rbel_startup_images))]
                Step::Append(_) | Step::MapScan(..) => unreachable!(),
                #[cfg(feature = "scheduling")]
                Step::Symbol(scan) => scan.advance()?,
                #[cfg(feature = "scheduling")]
                Step::SymbolText(text) => text.advance(),
                #[cfg(all(feature = "scheduling", rbel_startup_images))]
                Step::ListWalk(walk) => walk.advance(self),
                #[cfg(all(feature = "scheduling", rbel_startup_images))]
                Step::FlatEqual(scan) => scan.resume(self)?,
                Step::AtSource { source, action } => self.start_source_action(&mut machine, source, *action),
                Step::Done(value) => {
                    let Some(frame) = machine.frames.pop() else { return Ok(MachineExit::Done(value)) };
                    machine.scope = frame.scope;
                    machine.depth = frame.depth;
                    self.resume(&mut machine, frame.continuation, value)?
                }
                Step::Fold(fold) => {
                    if matches!(fold.items, Value::Nil) {
                        Step::Done(fold.state)
                    } else {
                        let args = vec![fold.state.clone(), pair_field(&fold.items, true)?];
                        machine.await_step(Step::Call(fold.function.clone(), args), Continuation::Fold(fold))
                    }
                }
                Step::Eval(form) => self.eval_step(form, &mut machine)?,
                Step::Template(call, revision) => {
                    if revision != self.syntax_revision {
                        Step::Eval(call.source.clone())
                    } else {
                        if machine.depth + 1 >= 2048 {
                            return Err("bootstrap evaluation depth exceeded".into());
                        }
                        machine.await_step(call.left.start(revision),
                            Continuation::TemplateLeft { call, revision })
                    }
                }
                Step::Call(Value::Primitive(primitive), arguments) => {
                    self.finish_native_call(&mut machine, primitive, arguments)?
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
                            match primitive {
                                Value::Primitive(primitive) => {
                                    self.finish_native_call(&mut machine, primitive, arguments)?
                                }
                                callable => Step::Call(callable, arguments),
                            }
                        }
                        ("lit", "mac") => machine.await_step(
                            Step::Call(value.clone(), arguments), Continuation::Macro,
                        ),
                        _ => return Err("expected a callable value".into()),
                    }
                }
                Step::Call(Value::Closure(closure), mut arguments) => {
                    #[cfg(feature = "scheduling")]
                    if turn.is_some() && arguments.len() == 3 {
                        if let Some((flag, hook)) = &self.checkpoint {
                            // A tail call across document boundaries can retain
                            // source restoration but no pending computation.
                            if flag.get() && machine.frames.iter().all(|frame|
                                matches!(frame.continuation, Continuation::RestoreSource(_)))
                                && matches!(self.globals.get("mev"),
                                Some(Value::Closure(current)) if Rc::ptr_eq(current, &closure)) {
                                flag.set(false);
                                arguments.push(hook.clone());
                                step = Step::Call(self.globals["rbel/checkpoint"].clone(), arguments);
                                continue;
                            }
                        }
                    }
                    function_observer::step(&closure, &arguments);
                    #[cfg(rbel_startup_images)]
                    if arguments.len() == 3 && matches!(&arguments[0], Value::Closure(f)
                        if Rc::ptr_eq(f, &closure)) {
                        aot::counted::enter(self, &closure, &mut arguments, &mut machine)?;
                    }
                    // The operator of an immediate application may be a fold
                    // that produces a chain of short-lived wrapper closures.
                    #[cfg(rbel_startup_images)]
                    if matches!(closure.parameters, Value::Symbol(_)) && (2..=8).contains(&arguments.len()) {
                        if let Some(action) = aot::try_application_fold(
                            self, &closure, &arguments, &mut machine, &mut fold_proof, _public_root,
                        ) {
                            machine.recycle_operands(arguments);
                            step = action;
                            continue;
                        }
                    }
                    // The host's example checker normally calls reference
                    // equality directly. Handle compact comparisons once at
                    // this boundary; keep the original function for all
                    // other values and for any rebound equality/checker.
                    if arguments.len() == 2 && self.reference_example_result.as_ref()
                        .is_some_and(|reference| Rc::ptr_eq(reference, &closure)) &&
                        matches!((self.globals.get("="), &self.reference_equality),
                            (Some(Value::Closure(current)), Some(reference)) if Rc::ptr_eq(current, reference)) {
                        if let Ok(expectation) = proper_list(arguments[1].clone()) {
                            if let [Value::Symbol(kind), expected] = expectation.as_slice() {
                                if kind.as_ref() == "equal" || kind.as_ref() == "different" {
                                    let equal = match compare_compact_aware(&arguments[0], expected) {
                                        CompactComparison::NumericEqual => Some(true),
                                        CompactComparison::NumericDifferent => Some(false),
                                        CompactComparison::ResourceLimit => return Err("exact arithmetic resource limit".into()),
                                        _ => None,
                                    };
                                    if let Some(equal) = equal {
                                        let value = if equal == (kind.as_ref() == "equal") {
                                            list([symbol("checked"), arguments[0].clone()])
                                        } else {
                                            let message = self.runtime_call("rbel/expectation-error", arguments.clone())?;
                                            list([symbol("mismatch"), message])
                                        };
                                        machine.recycle_operands(arguments);
                                        step = Step::Done(value);
                                        continue;
                                    }
                                }
                            }
                        }
                    }
                    if self.compiled_character_check && arguments.len() == 2
                        && self.character_guard.as_ref().is_some_and(|guard| guard.is_table(&arguments[1]))
                        && ["get", "gets"].iter().any(|name| matches!(self.globals.get(*name),
                            Some(Value::Closure(target)) if Rc::ptr_eq(target, &closure))) {
                        return Err("rbel-character-lookup-declined".into());
                    }
                    #[cfg(rbel_startup_images)]
                    if self.compiled_character_check && arguments.len() == 2
                        && matches!(&arguments[0], Value::Closure(owner) if Rc::ptr_eq(owner, &closure))
                    {
                        let _ = aot::counted::advance_selected_tail(self, &closure, &mut arguments, machine.depth);
                    }
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    if machine.depth < 1800 {
                        if let Some(action) = aot::try_argument_future(self, &closure, &arguments)
                            .or_else(|| aot::try_operator_future(self, &closure, &arguments))
                        {
                            machine.recycle_operands(arguments);
                            step = action;
                            continue;
                        }
                    }
                    #[cfg(rbel_startup_images)]
                    if let [items] = arguments.as_slice() {
                        if let Some(result) = self.private_case.as_ref().and_then(|plan|
                            plan.parameters(self, &closure, items, machine.depth))
                        {
                            machine.recycle_operands(arguments);
                            step = Step::Done(result);
                            continue;
                        }
                        if let Some(result) = aot::RightInsertion::execute(
                            self, &closure, items, machine.depth, &mut declined_tail,
                        ) {
                            machine.recycle_operands(arguments);
                            step = Step::Done(result);
                            continue;
                        }
                    }
                    #[cfg(rbel_startup_images)]
                    if let Some(plan) = &self.fixed_quasiquote {
                        if Rc::ptr_eq(&closure, &plan.expander)
                            && machine.depth < 1700
                            && self.trusted_bundled_dependencies_current()
                            && self.private_controls_current()
                        {
                            if let [template] = arguments.as_slice() {
                                if let Some(expansion) = plan.compile_small_template(template) {
                                    machine.recycle_operands(arguments);
                                    step = Step::Done(expansion);
                                    continue;
                                }
                            }
                        }
                    }
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    if let Some(plan) = &closure.accumulator {
                        if let Some(value) = plan.run(self, &arguments, &closure.lexical, machine.depth) {
                            machine.recycle_operands(arguments);
                            step = Step::Done(value);
                            continue;
                        }
                    }
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    if let Some(plan) = closure.aot.for_evaluator(self) {
                        if !append_declined && (plan.arity.0..=plan.arity.1).contains(&arguments.len()) && machine.depth < 1900
                        {
                            if let Some(result) = plan.execute_turn(
                                self, &closure, &arguments, &mut machine,
                                #[cfg(all(feature = "scheduling", rbel_startup_images))]
                                turn.as_deref_mut(),
                                #[cfg(all(feature = "scheduling", rbel_startup_images))]
                                map_result,
                            )? {
                                machine.recycle_operands(arguments);
                                step = result;
                                continue;
                            }
                        }
                    }
                    let bindings = if matches!(closure.parameters, Value::Nil) && arguments.is_empty() {
                        None
                    } else {
                        let mut bindings = (*closure.lexical).clone();
                        Self::bind_parameters(closure.parameters.clone(), &mut arguments, &mut bindings)?;
                        Some(bindings)
                    };
                    let program = closure.program.get()
                        .filter(|program| program.revision == self.syntax_revision);
                    let program = program.filter(|p| p.matches_private_source(&closure.body));
                    if let Some(program) = program {
                        if machine.depth >= 2048 {
                            return Err("bootstrap evaluation depth exceeded".into());
                        }
                        // A template has at most this many nested calls and one
                        // extra step for a prepared expansion. Near the depth
                        // limit, the normal VM checks each step in source order.
                        if machine.depth < 2048 - (TEMPLATE_CALL_LIMIT + 1) {
                            if let ControlForm::Template { call, .. } = &program.form {
                                if let Some(value) = self.try_template(call, bindings.as_ref().unwrap_or(&closure.lexical), &mut None)? {
                                    step = Step::Done(value);
                                    continue;
                                }
                            }
                        }
                    }
                    machine.recycle_operands(arguments);
                    if let Some(bindings) = bindings {
                        if let Some(scope) = Rc::get_mut(&mut machine.scope) {
                            *scope = bindings;
                        } else {
                            machine.scope = Rc::new(bindings);
                        }
                    } else {
                        machine.scope = closure.lexical.clone();
                    }
                    match program {
                        #[cfg(rbel_startup_images)]
                        Some(Program { form: ControlForm::Template { call, revision }, .. })
                            if call.name.as_ref() == "join" && *revision == self.syntax_revision
                                && machine.depth < 2048 - (TEMPLATE_CALL_LIMIT + 1)
                                && self.trace.is_none() && !function_observer::active() =>
                        {
                            // Pin the original lexical scope as a real frame
                            // would. A nonlocal exit rebuilds the pending part.
                            let scope = machine.scope.clone();
                            let boundary = machine.frames.len();
                            #[cfg(test)] COLD_TREES.set(COLD_TREES.get() + 1);
                            self.cold_template(&mut machine, call, *revision, &scope, boundary)?
                        }
                        Some(program) => self.start_control(program.form.clone(), &mut machine)?,
                        None => Step::Eval(closure.body.clone()),
                    }
                }
                Step::Call(_, _) => return Err("expected a callable value".into()),
            };
        }
    }

}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static LITERAL_FILLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static IMAGE_LET_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PRIVATE_CASE_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static SHORT_CIRCUIT_HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}


#[cfg(all(test, rbel_startup_images))]
mod linked_literal_tests {
    use super::*;

    fn read(text:&str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    #[test]
    fn linked_literal_publishes_the_shared_source_and_the_original_operand() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let payload = read("(err should-not-run)");
        let form = list([symbol("quote"), payload.clone()]);
        let Value::Pair(site) = &form else { panic!() };
        LITERAL_FILLS.set(0);
        let selected = e.runtime_form(form.clone()).unwrap();
        assert!(identical(&selected, &payload));
        assert_eq!(LITERAL_FILLS.get(), 1);
        let Value::Closure(expander) = &e.primitive_resolution.1["bootstrap-expand-quote"] else { panic!() };
        let [_, shared, _] = fields(&expander.body).unwrap();
        let expansion = {
            let cache = site.host_expansion.borrow();
            let entry = cache.as_ref().unwrap();
            let [op, operand] = fields(&entry.form).unwrap();
            assert!(identical(&op, &shared));
            assert!(identical(&pair_field(&operand, false).unwrap(), &payload));
            assert!(entry.immediate_call.as_ref().unwrap().target.get() == None);
            assert!(identical(&entry.callable, &e.globals["quote"]));
            entry.form.clone()
        };
        let argument = e.try_immediate_expansion(&form, &Scope::default(), &mut None).unwrap().unwrap();
        assert!(identical(&argument, &payload));
        let revision = e.expansion_revision;
        let failed: Option<()> = e.with_expansion_history(|e| {
            e.at_pending_writes(2, |e| {
                assert!(identical(&e.runtime_form(form.clone()).unwrap(), &payload));
                let cache = site.host_expansion.borrow();
                let entry = cache.as_ref().unwrap();
                assert_eq!(entry.revision, revision + 2);
                assert!(!identical(&entry.form, &expansion));
                assert!(entry.immediate_call.as_ref().unwrap().target.get() == None);
                Some(())
            })?;
            None
        });
        assert!(failed.is_none());
        let cache = site.host_expansion.borrow();
        let entry = cache.as_ref().unwrap();
        assert_eq!(entry.revision, revision);
        assert!(identical(&entry.form, &expansion));
        assert!(entry.immediate_call.as_ref().unwrap().target.get() == Some(Primitive::Cdr));
        assert_eq!(LITERAL_FILLS.get(), 2);
    }

    #[test]
    fn linked_literal_respects_real_primitive_cache_and_peer_body_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let alternate = e.runtime_form(read("(rbel-closure (x) (lit . alternate))")).unwrap();
        assert!(identical(&e.runtime_form(read("(quote original)")).unwrap(), &symbol("original")));
        let key = Rc::<str>::from("bootstrap-expand-quote");
        let saved = e.primitive_resolution.1.insert(key.clone(), alternate).unwrap();
        LITERAL_FILLS.set(0);
        crate::assert_value(&e.runtime_form(read("(quote ignored)")).unwrap(), "(lit . alternate)");
        e.primitive_resolution.1.insert(key, saved.clone());
        e.primitive_resolution.1.insert("cdr".into(), Value::Primitive(Primitive::Car));
        crate::assert_value(&e.runtime_form(read("(quote ignored)")).unwrap(), "lit");
        e.primitive_resolution.1.insert("cdr".into(), Value::Primitive(Primitive::Cdr));
        let Value::Closure(expander) = saved else { panic!() };
        peer.runtime_call("xar", vec![expander.body.clone(), symbol("id")]).unwrap();
        assert!(matches!(e.runtime_form(read("(quote ignored)")), Ok(Value::Nil)));
        assert_eq!(LITERAL_FILLS.get(), 0);
    }

    #[test]
    fn linked_literal_honors_registry_aliases_and_the_original_resolution_lifetime() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let registry = proper_list(e.globals["bootstrap-primitives"].clone()).unwrap();
        let cell = registry.into_iter().find(|entry| pair_field(entry, true)
            .is_ok_and(|name| identical(&name, &symbol("cdr")))).unwrap();
        LITERAL_FILLS.set(0);
        crate::assert_value(&e.runtime_form(read("(quote initial)")).unwrap(), "initial");
        assert_eq!(LITERAL_FILLS.get(), 1);
        let old = e.expansion_revision;
        peer.runtime_call("xdr", vec![cell, Value::Primitive(Primitive::Car)]).unwrap();
        assert_eq!(e.expansion_revision, old);
        // A fresh site still sees this evaluator's already resolved cdr.
        crate::assert_value(&e.runtime_form(read("(quote current)")).unwrap(), "current");
        // A real local edit expires that resolution. The peer change now wins.
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        crate::assert_value(&e.runtime_form(read("(quote ignored)")).unwrap(), "lit");
        assert_eq!(LITERAL_FILLS.get(), 1);
    }

    #[test]
    fn linked_literal_keeps_same_revision_peer_expansions_and_observed_calls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let other = peer.runtime_form(read(r"(rbel-closure args \Z)")).unwrap();
        let entry = Value::pair(symbol("bootstrap-expand-quote"), other);
        let registry = Value::pair(entry, peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("quote"), e.globals["quote"].clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        let site = read("(quote original)");
        LITERAL_FILLS.set(0);
        crate::assert_value(&e.runtime_form(site.clone()).unwrap(), "original");
        while peer.expansion_revision <= e.expansion_revision {
            peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Character('Z'))));
        while e.expansion_revision < peer.expansion_revision {
            e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        assert!(matches!(e.runtime_form(site.clone()), Ok(Value::Character('Z'))));
        assert_eq!(LITERAL_FILLS.get(), 1);
        e.runtime_call("xar", vec![read("(x)"), symbol("y")]).unwrap();
        crate::assert_value(&e.runtime_form(site).unwrap(), "original");
        assert_eq!(LITERAL_FILLS.get(), 2);
        let _guard = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(function_observer::active());
        let answer = e.runtime_form(read("(quote observed)"));
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        crate::assert_value(&answer.unwrap(), "observed");
        assert_eq!(LITERAL_FILLS.get(), 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reader;

    #[cfg(rbel_startup_images)]
    #[test]
    fn cold_constructor_fallback_rechecks_a_displaced_warm_prefix() {
        let read = |text| crate::Reader::new(text).read_one().unwrap();
        let mut owner = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let other = Value::pair(Value::pair(symbol("join"), Value::Primitive(Primitive::Id)),
                                peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), other]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("quote"),
            read("(lit static-mac (lit prim bootstrap-expand-quote))")]).unwrap();
        for _ in 0..2 {
            owner.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap();
        }
        let revision = owner.expansion_revision;
        assert_eq!(peer.expansion_revision, revision);
        let f = owner.runtime_form(read(
            "(rbel-closure (x) ((lit prim join) ((lit prim join) x x) (quote end)))")).unwrap();
        let run = |e: &mut Evaluator| e.call(f.clone(), vec![symbol("held")], &Scope::default(), 0).unwrap();
        let Value::Closure(g) = &f else { unreachable!() };
        let ControlForm::Template { call, .. } = &g.program.get().unwrap().form else { unreachable!() };
        let prefix = call.left.nested.as_ref().unwrap();
        assert!(matches!(run(&mut peer), Value::Nil));
        assert!(matches!(prefix.target.get(), Some((at, Primitive::Id)) if at == revision));
        assert!(call.target.get().is_none());

        // The prefix's prepared target survives, but a miss on the right
        // makes the VM repeat the *whole* constructor with live operators.
        let inspect = |value: &Value| {
            let head = pair_field(value, true).unwrap();
            assert!(identical(&pair_field(&head, true).unwrap(), &symbol("held")));
            assert!(identical(&pair_field(&head, false).unwrap(), &symbol("held")));
            assert!(identical(&pair_field(value, false).unwrap(), &symbol("end")));
        };
        let rolled = owner.isolated_expansions(|e| Some(run(e))).unwrap();
        inspect(&rolled);
        inspect(&run(&mut owner));
        assert!(call.target.get().is_none());
        assert!(matches!(prefix.target.get(), Some((at, Primitive::Id)) if at == revision));
        // Once the right leaf is current, ordinary prepared reuse wins.
        let prepared = run(&mut owner);
        assert!(identical(&pair_field(&prepared, true).unwrap(), &symbol("t")));
        assert!(identical(&pair_field(&prepared, false).unwrap(), &symbol("end")));
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn unrelated_evaluator_edit_preserves_warmed_template() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut third = Evaluator::for_stdin_document().unwrap();
        let read = |s| crate::Reader::new(s).read_one().unwrap();
        let registry = Value::pair(Value::pair(symbol("join"), Value::Primitive(Primitive::Id)),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        assert_eq!(e.expansion_revision, peer.expansion_revision);
        let f = e.runtime_form(read("(rbel-closure nil ((lit prim join) t nil))")).unwrap();
        let run = |vm: &mut Evaluator| vm.call(f.clone(), vec![], &Scope::default(), 0).unwrap();
        crate::assert_value(&run(&mut e), "(t)");
        crate::assert_value(&run(&mut peer), "(t)");
        let Value::Closure(g) = third.runtime_form(read("(rbel-closure nil (rbel-branch t t nil))")).unwrap() else { unreachable!() };
        third.runtime_call("xar", vec![g.body.clone(), symbol("rbel-branch")]).unwrap();
        crate::assert_value(&run(&mut peer), "(t)");
    }

    #[test]
    fn compact_walk_counts_deferred_integers_once_at_both_limits() {
        use crate::{eval::integer_value, log_entry, PairParts};

        for n in [-999_i16, -1, 0, 1, 999] {
            let raw = text_value(&format!(r#"["integer","{n}"]"#));
            let saved = log_entry::decode(&raw).unwrap();
            let eager = integer_value(i64::from(n));
            let shared = |v: &Value| Value::pair(v.clone(), v.clone());
            let left = shared(&saved);
            let right = shared(&eager);
            for limit in [Some(10), Some(11), Some(12), None] {
                let got = scan_compact_candidate(&left, limit);
                assert_eq!(got, scan_compact_candidate(&right, limit));
                assert_eq!(got, limit == Some(10));
            }

            // The numerator and the shared denominator must fit exactly.
            let room = UNARY_LIMIT - usize::from(n.unsigned_abs()) - 1;
            for count in [room - 1, room, room + 1] {
                let pad = |v: &Value| Value::list(std::iter::repeat_n(symbol("t"), count), v.clone());
                let got = contains_compact_candidate(&pad(&left));
                assert_eq!(got, contains_compact_candidate(&pad(&right)));
                assert_eq!(got, count > room);
                assert!(!contains_compact_candidate_for_full_traversal(&pad(&left)));
            }
            let Value::Pair(cell) = &saved else { unreachable!() };
            assert!(matches!(*cell.parts.borrow(), PairParts::Small(m) if m == n));
            assert!(!cell.compact_seen.get());
        }
    }

    #[test]
    fn compact_walk_rechecks_saved_integers_after_alias_edits() {
        let decode = |n| {
            crate::log_entry::decode(&text_value(&format!(r#"["integer","{n}"]"#))).unwrap()
        };
        for n in [-1000, 1000] {
            assert!(contains_compact_candidate_for_full_traversal(&decode(n)));
        }
        // If a caller keeps marks across bounded walks, a denominator
        // exposed between them must be recognized as already visited.
        let zero = decode(0);
        let mut seen = ScanMarks::default();
        assert!(!scan_compact_candidate_with_seen(&zero, None, &mut seen));
        let [_, _, real, _] = fields(&zero).unwrap();
        let [_, _, unit] = fields(&real).unwrap();
        let digits = Value::list(std::iter::repeat_n(symbol("t"), UNARY_LIMIT), unit);
        assert!(!scan_compact_candidate_with_seen(&digits, Some(0), &mut seen));
        drop(seen);
        assert!(contains_compact_candidate(&digits));

        let saved = decode(-7);
        let graph = list([saved.clone(), saved.clone()]);
        assert!(!contains_compact_candidate(&graph));
        let Value::Pair(alias) = &saved else { unreachable!() };
        let tail = alias.borrow().1.clone();
        alias.borrow_mut().1 = saved.clone();
        assert!(!scan_compact_candidate(&graph, Some(3)));
        alias.borrow_mut().1 = list([symbol("num"), symbol("foreign")]);
        assert!(contains_compact_candidate_for_full_traversal(&graph));
        alias.borrow_mut().1 = tail;
        assert!(!contains_compact_candidate(&graph));
        assert_eq!(crate::eval::integer(&saved), Some(-7));
    }

    #[test]
    fn compact_walk_counts_shared_cells_once_at_both_limits() {
        let tail = list((0..511).map(|_| Value::Character('x')));
        let shared = Value::pair(tail.clone(), tail);
        assert!(!contains_compact_candidate(&shared));
        assert!(contains_compact_candidate(&list([shared])));

        let tail = list((0..4096).map(|_| symbol("t")));
        let shared = Value::pair(tail.clone(), tail);
        assert!(!contains_compact_candidate(&shared));
        assert!(contains_compact_candidate(&Value::pair(symbol("t"), shared)));
    }

    #[test]
    fn compact_walk_deduplicates_a_shared_parent_across_map_roots() {
        let parent = Value::pair(symbol("inner"), text_value("single-owner tail"));
        let left = list([parent.clone()]);
        let right = list([parent]);
        let mut seen = ScanMarks::default();
        assert!(!scan_compact_candidate_with_seen(&left, None, &mut seen));
        // Only the new root counts against the second scan's budget.
        assert!(!scan_compact_candidate_with_seen(&right, Some(1), &mut seen));
        drop(seen);
        assert!(!map_inputs_may_contain_compact(&list([symbol("f"), list([left, right])])));
    }

    #[test]
    fn compact_walk_rechecks_a_nested_cycle_for_live_edits() {
        let entry = list([symbol("outer"), symbol("t")]);
        let Value::Pair(cell) = &entry else { unreachable!() };
        let Value::Pair(last) = cell.borrow().1.clone() else { unreachable!() };
        last.borrow_mut().1 = entry.clone();
        drop(last);
        let root = list([entry]);
        assert!(!scan_compact_candidate(&root, Some(2)));
        assert!(scan_compact_candidate(&root, Some(1)));
        let Value::Pair(link) = &root else { unreachable!() };
        let Value::Pair(cell) = link.borrow().0.clone() else { unreachable!() };
        cell.borrow_mut().1 = Value::pair(symbol("lit"),
            Value::pair(symbol("num"), Value::pair(symbol("foreign"), symbol("malformed"))));
        assert!(contains_compact_candidate(&root));
    }

    #[test]
    fn codepoints_round_trip_and_invalid_inputs_fail() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let number = |e: &mut Evaluator, text: &str| e.evaluate_bel(Reader::new(&format!("(rbel/integer/from-text \"{text}\")")).read_one().unwrap()).unwrap();
        for (spelling, expected) in [("0", '\0'), ("65", 'A'), ("233", 'é'),
            ("8364", '€'), ("55295", '\u{d7ff}'), ("57344", '\u{e000}'),
            ("128512", '😀'), ("1114111", '\u{10ffff}')] {
            let input = number(&mut evaluator, spelling);
            let character = Primitive::CharFromCodepoint.call(&mut evaluator, &[input]).unwrap();
            assert!(identical(&character, &Value::Character(expected)), "{spelling}");
            let result = Primitive::CharCodepoint.call(&mut evaluator, &[character]).unwrap();
            let value = exact_number(&result, 100_000).unwrap();
            assert_eq!(value.real.parts(), (false, spelling.to_string(), "1".into()));
        }
        for spelling in ["-1", "1114112", "99999999999999999999999999999"] {
            let input = number(&mut evaluator, spelling);
            assert!(Primitive::CharFromCodepoint.call(&mut evaluator, &[input]).is_err(), "{spelling}");
        }
        assert!(Primitive::CharFromCodepoint.call(&mut evaluator, &[text_value("65")]).is_err());
        let fraction = evaluator.evaluate_bel(Reader::new("(/ (rbel/integer/from-text \"1\") (rbel/integer/from-text \"2\"))").read_one().unwrap()).unwrap();
        assert!(Primitive::CharFromCodepoint.call(&mut evaluator, &[fraction]).is_err());
        assert!(Primitive::CharCodepoint.call(&mut evaluator, &[symbol("not-a-character")]).is_err());
    }

    #[test]
    fn surrogate_codepoints_are_characters_in_ordinary_strings() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let run = |e: &mut Evaluator, source: &str| e.evaluate_bel(Reader::new(source).read_one().unwrap()).unwrap();
        for (spelling, code) in [("55296", 0xD800), ("57343", 0xDFFF)] {
            let character = run(&mut evaluator, &format!("(rbel/char-from-codepoint (rbel/integer/from-text \"{spelling}\"))"));
            assert!(identical(&character, &Value::Surrogate(code)));
            assert!(identical(&Primitive::Type.call(&mut evaluator, &[character.clone()]).unwrap(), &symbol("char")));
            let result = Primitive::CharCodepoint.call(&mut evaluator, &[character]).unwrap();
            assert_eq!(exact_number(&result, 100_000).unwrap().real.parts(), (false, spelling.to_string(), "1".into()));
        }
        for items in [vec![Value::Surrogate(0xD800), Value::Surrogate(0xDFFF)],
            vec![Value::Character('a'), Value::Surrogate(0xD800), Value::Character('😀')],
            vec![Value::Surrogate(0xD800), Value::Character('a')]] {
            let input = list(items.clone());
            let evaluated = evaluator.runtime_form(input).unwrap();
            let actual = proper_list(evaluated).unwrap();
            assert_eq!(actual.len(), items.len());
            assert!(actual.iter().zip(items.iter()).all(|(a,b)| identical(a,b)));
        }
        let result = run(&mut evaluator, "(let s (list (rbel/char-from-codepoint (rbel/integer/from-text \"55296\")) (rbel/char-from-codepoint (rbel/integer/from-text \"57343\"))) (rbel/integer/to-text (rbel/char-codepoint (bel/cadr s))))");
        assert_eq!(super::super::super::document_repl::bel_text(result).unwrap(), "57343");
    }

    #[test]
    fn host_capability_calls_are_scoped_and_report_failures() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.capabilities.insert("test.echo".into(), Rc::new(|value| Ok(value)));
        evaluator.capabilities.insert("test.failure".into(), Rc::new(|_| Err("offline".into())));
        let run = |evaluator: &mut Evaluator, source: &str| {
            evaluator.evaluate_bel(Reader::new(source).read_one().unwrap())
        };
        let output = run(&mut evaluator, "(rbel/capability \"test.echo\" 'hello)").unwrap();
        assert!(identical(&output, &symbol("hello")));
        let error = match run(&mut evaluator, "(rbel/capability \"test.missing\" 'hello)") {
            Err(error) => error, Ok(_) => panic!("missing binding succeeded")
        };
        assert!(error.contains("missing host capability: test.missing"), "{error}");
        let error = match run(&mut evaluator, "(rbel/capability \"test.failure\" 'hello)") {
            Err(error) => error, Ok(_) => panic!("host failure succeeded")
        };
        assert!(error.contains("host capability test.failure: offline"), "{error}");
        let mut other = Evaluator::for_stdin_document().unwrap();
        assert!(run(&mut other, "(rbel/capability \"test.echo\" 'hello)").is_err());
    }

    #[test]
    fn fixed_primitive_symbols_keep_their_name_across_private_rebindings() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let closure = evaluator.runtime_form(Reader::new("(rbel-closure nil nil)").read_one().unwrap()).unwrap();
        evaluator.globals.insert("t".into(), symbol("changed"));
        evaluator.globals.insert("pair".into(), symbol("changed"));
        evaluator.globals.insert("symbol".into(), Value::Nil);
        let cases = [
            (Value::Nil, "symbol"),
            (symbol("any"), "symbol"),
            (Value::Character('x'), "char"),
            (Value::Stream(0), "stream"),
            (Value::pair(symbol("x"), Value::Nil), "pair"),
            (Value::Primitive(Primitive::Id), "pair"),
            (closure, "pair"),
        ];
        for (value, expected) in cases {
            assert_eq!(value.type_name(), expected);
            let kind = Primitive::Type.call(&mut evaluator, &[value]).unwrap();
            assert!(identical(&kind, &symbol(expected)));
        }
        let yes = Primitive::Id.call(&mut evaluator, &[symbol("value"), symbol("value")]).unwrap();
        assert!(identical(&yes, &symbol("t")));
        let no = Primitive::Id.call(&mut evaluator, &[symbol("value"), symbol("different")]).unwrap();
        assert!(matches!(no, Value::Nil));
    }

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
    fn tail_calls_can_change_source_without_growing_the_frame_stack() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let form = Reader::new(
            "(rbel-closure (self items current next)
               (rbel-at-source current
                 (rbel-branch items
                   (self self (cdr items) next current)
                   t)))",
        ).read_one().unwrap();
        let callable = evaluator.runtime_form(form).unwrap();
        let source_marker = |source| {
            let mut reader = Reader::new("(marker)");
            reader.source = Some(Rc::new(Source::Bundled(source)));
            reader.read_one().unwrap()
        };
        let items = list(vec![Value::Nil; 2048]);
        let result = evaluator.call(
            callable.clone(),
            vec![callable, items, source_marker("base.bel"), source_marker("bel.rbel.md")],
            &Scope::default(),
            0,
        ).unwrap();
        assert!(identical(&result, &symbol("t")));
        assert!(evaluator.source().is_none());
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
        assert!(compiled.program.get().is_some());
        crate::assert_value(
            &evaluator.call(closure.clone(), vec![], &lexical, 0).unwrap(),
            "(lit . before)",
        );
        let operands = Reader::new("(nil (lit . before) (lit . after))")
            .read_one().unwrap();
        Primitive::Xdr.call(&mut evaluator, &[body, operands]).unwrap();
        crate::assert_value(
            &evaluator.call(closure, vec![], &lexical, 0).unwrap(),
            "(lit . after)",
        );
    }

}

#[cfg(test)]
#[test]
fn changed_operand_list_still_gets_validated_on_static_cache_hit() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let form = crate::Reader::new("(static-probe t)").read_one().unwrap();
    evaluator.globals.insert("probe-body".into(), form.clone());
    let transformer_source =
        "(fn ignored (let changed (xdr probe-body 'dotted) '(quote first)))";
    let transformer = evaluator.runtime_form(crate::Reader::new(transformer_source)
        .read_one().unwrap()).unwrap();
    evaluator.globals.insert("static-probe".into(), list([
        symbol("lit"), symbol("static-mac"), transformer,
    ]));

    crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "first");
    assert_eq!(evaluator.runtime_form(form).err().unwrap(), "expected a proper list");
}

#[cfg(test)]
#[test]
fn prepared_immediate_expansion_rechecks_scope_depth_and_revision() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    let parse = |text| crate::Reader::new(text).read_one().unwrap();
    let transformer = e.runtime_form(parse("(fn ignored '((lit prim cdr) (lit . ready)))")).unwrap();
    e.globals.insert("ready-probe".into(), list([symbol("lit"), symbol("static-mac"), transformer]));
    let form = parse("(ready-probe)");
    let scope = Scope::default();
    crate::assert_value(&e.runtime_form(form.clone()).unwrap(), "ready");
    crate::assert_value(&e.try_immediate_expansion(&form, &scope, &mut None).unwrap().unwrap(), "ready");
    crate::assert_value(&e.runtime_form(list([symbol("join"), form.clone(), Value::Nil])).unwrap(), "(ready)");
    assert_eq!(e.eval(form.clone(), &scope, 2047).err().unwrap(), "bootstrap evaluation depth exceeded");
    let mut shadow = Scope::default();
    shadow.insert("ready-probe".into(), e.runtime_form(parse("(fn ignored 'shadow)")).unwrap());
    assert!(e.try_immediate_expansion(&form, &shadow, &mut None).unwrap().is_none());
    crate::assert_value(&e.eval(form.clone(), &shadow, 0).unwrap(), "shadow");
    e.expansion_revision += 1;
    assert!(e.try_immediate_expansion(&form, &scope, &mut None).unwrap().is_none());
}

#[cfg(test)]
#[test]
fn prepared_expansion_calls_the_live_primitive() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let transformer = evaluator.runtime_form(parse(
        "(fn ignored '((lit prim prepared-probe) (lit . original)))",
    )).unwrap();
    evaluator.globals.insert("static-probe".into(), list([
        symbol("lit"), symbol("static-mac"), transformer,
    ]));
    let table = Value::list(
        [entry(symbol("prepared-probe"), Value::Primitive(Primitive::Cdr))].into_iter(),
        evaluator.globals["bootstrap-primitives"].clone(),
    );
    evaluator.call(Value::Primitive(Primitive::BindHost),
        vec![symbol("bootstrap-primitives"), table], &Scope::default(), 0).unwrap();
    let form = parse("(static-probe)");
    for _ in 0..2 {
        crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "original");
    }
    let Value::Pair(pair) = &form else { unreachable!() };
    assert!(pair.host_expansion.borrow().as_ref().unwrap().immediate_call.is_some());

    let replacement = evaluator.runtime_form(parse("(fn (value) 'changed)")).unwrap();
    let registry = Value::list(
        [entry(symbol("prepared-probe"), replacement)].into_iter(),
        evaluator.globals["bootstrap-primitives"].clone(),
    );
    evaluator.call(Value::Primitive(Primitive::BindHost),
        vec![symbol("bootstrap-primitives"), registry], &Scope::default(), 0).unwrap();
    for _ in 0..2 {
        crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "changed");
    }
}

#[cfg(all(test, rbel_startup_images))]
thread_local! {
    static COLD_TREES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(all(test, rbel_startup_images))]
mod cold_constructor_tests {
    use super::*;

    fn read(source: &str) -> Value { crate::Reader::new(source).read_one().unwrap() }

    #[test]
    fn cold_constructor_distinguishes_first_fill_from_prepared_reuse() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        if !e.trusted_printer_image { return; }
        let builder = e.runtime_form(read(
            "(rbel-closure (x) ((lit prim join) (quote tag) ((lit prim join) x (quote nil))))")).unwrap();
        let Value::Closure(f) = &builder else { unreachable!() };
        let ControlForm::Template { call, .. } = &f.program.get().unwrap().form else { unreachable!() };
        let tail = call.right.nested.as_ref().unwrap();
        let input = read("(payload)");
        let invoke = |e: &mut Evaluator| e.call(builder.clone(), vec![input.clone()], &Scope::default(), 0);
        COLD_TREES.set(0);
        let first = invoke(&mut e).unwrap();
        let [tag, returned] = fields(&first).unwrap();
        assert!(identical(&tag, &symbol("tag")) && identical(&input, &returned));
        assert_eq!(COLD_TREES.get(), 1);
        for prepared in [false, true] {
            if prepared {
                let second = invoke(&mut e).unwrap();
                assert!(!identical(&first, &second));
                let [_, returned] = fields(&second).unwrap();
                assert!(identical(&returned, &input));
            }
            assert_eq!(COLD_TREES.get(), 1);
            for item in [call, tail] {
                assert_eq!(item.target.get().is_some(), prepared);
            }
            for quote in [&call.left.source, &tail.right.source] {
                let Value::Pair(site) = quote else { unreachable!() };
                let cache = site.host_expansion.borrow();
                let entry = cache.as_ref().unwrap();
                assert_eq!(entry.revision, e.expansion_revision);
                let target = entry.immediate_call.as_ref().unwrap().target.get();
                assert_eq!(target.is_some(), prepared);
                if prepared { assert!(matches!(target, Some(Primitive::Cdr))); }
            }
        }
    }

    #[test]
    fn cold_constructor_resumes_both_effectful_operands_in_scope() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let builder = e.runtime_form(read(
            "(rbel-closure (quote x) ((lit prim join) (quote x) ((lit prim join) (quote x) nil)))")).unwrap();
        let change = e.runtime_form(read(
            "(rbel-closure (p) (let old (car p) (let ignored (xar p (cdr p)) old)))")).unwrap();
        let input = read("(first . second)");
        let start = e.expansion_revision;
        let result = e.call(builder, vec![change, input], &Scope::default(), 0).unwrap();
        assert_eq!(e.expansion_revision, start + 2);
        crate::assert_value(&result, "(first second)");
    }

    #[test]
    fn cold_constructor_keeps_a_pending_rewrite_of_a_later_leaf() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let builder = e.runtime_form(read(
            "(rbel-closure (slot) ((lit prim join) (quote before)
                ((lit prim join) (xar slot (quote changed)) ((lit prim join) (quote after) nil))))")).unwrap();
        let Value::Closure(f) = &builder else { unreachable!() };
        let [_, _, second] = fields(&f.body).unwrap();
        let [_, _, third] = fields(&second).unwrap();
        let [_, quote, _] = fields(&third).unwrap();
        let slot = pair_field(&quote, false).unwrap();
        let start = e.expansion_revision;
        let result = e.call(builder, vec![slot], &Scope::default(), 0).unwrap();
        assert_eq!(e.expansion_revision, start + 1);
        let [first, _, last] = fields(&result).unwrap();
        assert!(identical(&first, &symbol("before")) && identical(&last, &symbol("changed")));
    }
}

#[cfg(test)]
#[test]
fn template_plan_reads_callable_again_after_argument_mutates_it() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let before = evaluator.runtime_form(parse("(fn args 'before)")).unwrap();
    let after = evaluator.runtime_form(parse("(fn args 'after)")).unwrap();
    let registry = Value::list(
        [entry(symbol("template-before"), before), entry(symbol("template-after"), after)].into_iter(),
        evaluator.globals["bootstrap-primitives"].clone(),
    );
    evaluator.call(Value::Primitive(Primitive::BindHost),
        vec![symbol("bootstrap-primitives"), registry], &Scope::default(), 0).unwrap();
    let body = parse("((lit prim template-before) (xdr template-tag '(template-after)) nil)");
    let fields = proper_list(body.clone()).unwrap();
    let Value::Pair(operator) = &fields[0] else { unreachable!() };
    let tag = operator.borrow().1.clone();
    evaluator.globals.insert("template-tag".into(), tag);
    let closure = evaluator.runtime_form(list([symbol("rbel-closure"), Value::Nil, body])).unwrap();
    let Value::Closure(compiled) = &closure else { unreachable!() };
    assert!(matches!(compiled.program.get().unwrap().form, ControlForm::Template { .. }));
    crate::assert_value(&evaluator.call(closure, vec![], &Scope::default(), 0).unwrap(), "after");
}

#[cfg(test)]
#[test]
fn vm_source_alias_nested_operand_reads_the_current_spine_after_the_left_operand() {
    let read = |s| crate::Reader::new(s).read_one().unwrap();
    for nested in [false, true] {
        for fresh in [false, true] {
            for compiled in [false, true] {
                let mut e = Evaluator::for_stdin_document().unwrap();
                let mut peer = Evaluator::for_stdin_document().unwrap();
                let body = if nested {
                    read("((lit prim join) (xar slot (lit . new)) ((lit prim join) (lit . old) nil))")
                } else {
                    read("((lit prim join) (xar slot (lit . new)) (lit . old))")
                };
                let call = e.runtime_form(list([symbol("rbel-closure"), read("(slot)"), body.clone()])).unwrap();
                let Value::Closure(f) = &call else { unreachable!() };
                assert!(f.program.get().is_some());
                // The uncompiled route has the exact same body and captured scope.
                let call = if compiled { call.clone() } else { Value::Closure(Rc::new(Closure {
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    aot: Default::default(),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    accumulator: None,
                    parameters: f.parameters.clone(), body: body.clone(), lexical: f.lexical.clone(),
                    program: Default::default(),
                })) };
                let operands = pair_field(&body, false).unwrap();
                let second = pair_field(&operands, false).unwrap();
                let owner = if nested { pair_field(&second, true).unwrap() } else { operands };
                let mut slot = pair_field(&owner, false).unwrap();
                if fresh {
                    slot = Value::pair(pair_field(&slot, true).unwrap(), pair_field(&slot, false).unwrap());
                    peer.runtime_call("xdr", vec![owner, slot.clone()]).unwrap();
                }
                let before = pair_field(&slot, true).unwrap();
                let actual = e.call(call, vec![slot.clone()], &Scope::default(), 0).unwrap();
                let first = pair_field(&actual, true).unwrap();
                assert!(identical(&first, &pair_field(&slot, true).unwrap()));
                // The outer right slot was captured before running the left
                // operand. An inner call will only read its operands afterwards.
                let rest = pair_field(&actual, false).unwrap();
                let item = if nested { pair_field(&rest, true).unwrap() } else { rest };
                let expected = if nested { &first } else { &before };
                assert!(identical(&item, expected), "nested={nested} fresh={fresh} compiled={compiled}");
            }
        }
    }
}

#[cfg(test)]
#[test]
fn unsupported_template_operand_preserves_every_macro_effect() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let hits = parse("(nil)");
    evaluator.globals.insert("template-hits".into(), hits.clone());
    let transformer = evaluator.runtime_form(parse(
        "(fn (syntax) (let written (xdr template-hits (join 'hit (cdr template-hits))) syntax))",
    )).unwrap();
    evaluator.globals.insert("template-record".into(), list([
        symbol("lit"), symbol("mac"), transformer,
    ]));
    let builder = evaluator.runtime_form(parse(
        "(fn (x) ((lit prim join) ((lit prim join) x nil) (template-record nil)))",
    )).unwrap();
    let Value::Closure(compiled) = &builder else { unreachable!() };
    assert!(matches!(compiled.program.get().unwrap().form, ControlForm::Template { .. }));
    let mut outputs = Vec::new();
    for _ in 0..2 {
        outputs.push(evaluator.call(builder.clone(), vec![symbol("item")], &Scope::default(), 0).unwrap());
    }
    crate::assert_value(&hits, "(nil hit hit)");
    crate::assert_value(&outputs[0], "((item))");
    crate::assert_value(&outputs[1], "((item))");
    assert!(!identical(&outputs[0], &outputs[1]));
}

#[cfg(test)]
#[test]
fn closure_argument_binding_preserves_rest_lists_and_arity_errors() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();

    let form = parse("((rbel-closure (head . rest) rest) 'first 'second 'third)");
    crate::assert_value(&evaluator.runtime_form(form).unwrap(), "(second third)");

    for (source, error) in [
        ("((rbel-closure (item) item))", "not enough bootstrap arguments"),
        ("((rbel-closure nil nil) 'extra)", "invalid bootstrap argument list"),
        ("((rbel-closure ((invalid)) nil))", "bootstrap parameter must be a symbol"),
    ] {
        assert_eq!(evaluator.runtime_form(parse(source)).err().unwrap(), error, "{source}");
    }
}

#[cfg(test)]
#[test]
fn compiled_template_preserves_evaluation_depth_limit() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let mut body = String::from("t");
    for _ in 0..64 {
        body = format!("((lit prim join) {body} nil)");
    }
    let source = format!("(rbel-closure nil {body})");
    let form = crate::Reader::new(&source).read_one().unwrap();
    let callable = evaluator.runtime_form(form).unwrap();
    let scope = Scope::default();

    let compiled = evaluator.call(callable.clone(), vec![], &scope, 1982).unwrap();
    let fallback = evaluator.call(callable.clone(), vec![], &scope, 1983).unwrap();
    assert!(crate::eval::structurally_equal(&compiled, &fallback));
    assert_eq!(
        evaluator.call(callable, vec![], &scope, 1984).err().unwrap(),
        "bootstrap evaluation depth exceeded",
    );

    let source = "(rbel-closure nil ((lit prim join) missing ((lit prim join) t nil)))";
    let form = crate::Reader::new(source).read_one().unwrap();
    let callable = evaluator.runtime_form(form).unwrap();
    assert_eq!(
        evaluator.call(callable, vec![], &scope, 2046).err().unwrap(),
        "unbound symbol: missing",
    );
}

#[cfg(test)]
#[test]
fn symbol_operator_preserves_lexical_lookup_and_error_order() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let source = "((rbel-closure (action) (action t))
                   (rbel-closure (ignored) (lit . local)))";
    crate::assert_value(&evaluator.runtime_form(parse(source)).unwrap(), "(lit . local)");

    let scope = Scope::default();
    let cases = [
        ("(missing)", 0, "unbound symbol: missing"),
        ("(missing)", 2047, "bootstrap evaluation depth exceeded"),
        ("(missing . tail)", 2047, "expected a proper list"),
    ];
    for (source, depth, error) in cases {
        assert_eq!(evaluator.eval(parse(source), &scope, depth).err().unwrap(), error);
    }
}

#[cfg(test)]
#[test]
fn branch_test_preserves_live_macro_and_runs_only_selected_branch() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let hits = parse("(nil)");
    let transformer = evaluator.runtime_form(parse(
        "(fn (syntax) (let written (xdr branch-hits (join 'hit (cdr branch-hits))) syntax))",
    )).unwrap();
    let branch = parse("(rbel-branch (id t (branch-probe t)) (lit . chosen) (err 'wrong-branch))");
    let callable = evaluator.runtime_form(list([symbol("rbel-closure"), Value::Nil, branch])).unwrap();

    evaluator.globals.insert("branch-hits".into(), hits.clone());
    evaluator.globals.insert("branch-probe".into(), list([
        symbol("lit"), symbol("mac"), transformer,
    ]));
    for _ in 0..2 {
        let value = evaluator.call(callable.clone(), vec![], &Scope::default(), 0).unwrap();
        crate::assert_value(&value, "(lit . chosen)");
    }
    crate::assert_value(&hits, "(nil hit hit)");
}

#[cfg(test)]
#[test]
fn closures_keep_captured_bindings_and_ordered_rest_arguments() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let captured = parse("((rbel-closure (saved)
                             ((rbel-closure (read) ((rbel-closure (saved) (read)) 'changed))
                              (rbel-closure nil saved))) 'original)");
    crate::assert_value(&evaluator.runtime_form(captured).unwrap(), "original");
    let arguments = parse("((rbel-closure (first second . rest) (list first second rest))
                              (id t t) (join 'x nil) 'last)");
    crate::assert_value(&evaluator.runtime_form(arguments).unwrap(), "(t (x) (last))");
}


#[cfg(all(test, rbel_startup_images))]
#[test]
fn prepared_operands_use_live_expansions_and_leave_effects_to_the_vm() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let scope = Scope::default();
    let f = e.runtime_form(parse("(rbel-closure (x y) y)")).unwrap();
    let first = parse("(quote left)");
    let data = list([symbol("shared")]);
    let payload = list([data.clone()]);
    let second = Value::pair(symbol("quote"), payload.clone());
    let form = list([f.clone(), first.clone(), second.clone()]);
    assert!(e.prepared_operands(&form, &scope).is_none());
    assert!(identical(&data, &e.eval_public_plan(form.clone()).unwrap()));
    let (operator, args) = e.prepared_operands(&form, &scope).expect("two warm operands");
    assert!(identical(&operator, &f));
    assert_eq!(args.len(), 2);
    assert!(identical(&data, &args[1]));
    let mut local = Scope::default();
    local.insert("quote".into(), Value::Nil);
    assert!(e.prepared_operands(&form, &local).is_none());

    let effect = list([f.clone(), first.clone(), list([
        symbol("xar"), second, parse("(quote changed)"),
    ])]);
    assert!(e.prepared_operands(&effect, &scope).is_none());
    crate::assert_value(&data, "(shared)");
    e.eval_public_plan(effect).unwrap();
    crate::assert_value(&data, "(changed)");
    e.runtime_call("xar", vec![payload, symbol("replaced")]).unwrap();
    assert!(e.prepared_operands(&form, &scope).is_none());
    crate::assert_value(&e.eval_public_plan(form).unwrap(), "replaced");
    let dotted = Value::pair(f, Value::pair(first, symbol("tail")));
    assert_eq!(e.eval_public_plan(dotted).err().unwrap(), "expected a proper list");
}

#[cfg(test)]
#[test]
fn callable_values_preserve_argument_order_identity_and_depth() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let mut scope = Scope::default();
    let cell = list([symbol("before")]);
    scope.insert("box".into(), cell.clone());
    let f = e.runtime_form(parse("(rbel-closure (x y) y)")).unwrap();
    let read = list([Value::Primitive(Primitive::Car), symbol("box")]);
    let body = list([f.clone(), parse("(xar box 'after)"), read.clone()]);
    crate::assert_value(&e.eval(body, &scope, 0).unwrap(), "after");
    let body = list([f.clone(), Value::Nil, symbol("box")]);
    assert!(identical(&cell, &e.eval(body, &scope, 0).unwrap()));
    let fail = list([f.clone(), symbol("no-first-argument"), parse("(xar box 'wrong)")]);
    assert!(e.eval(fail, &scope, 0).err().unwrap().contains("no-first-argument"));
    crate::assert_value(&e.eval(read.clone(), &scope, 0).unwrap(), "after");
    for operator in [f, Value::Primitive(Primitive::Car)] {
        let form = list([operator.clone(), parse("(xar box 'wrong)")]);
        assert_eq!(e.eval(form, &scope, 2047).err().unwrap(), "bootstrap evaluation depth exceeded");
        let dotted = Value::pair(operator, symbol("dotted"));
        assert_ne!(e.eval(dotted, &scope, 2047).err().unwrap(), "bootstrap evaluation depth exceeded");
    }
    crate::assert_value(&e.eval(read, &scope, 0).unwrap(), "after");
}

#[cfg(test)]
#[test]
fn atomic_closure_calls_bind_live_parameters_and_return_fresh_rest() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let capture = e.runtime_form(parse(
        "((rbel-closure (key) (rbel-closure (other . tail) key)) 'captured)",
    )).unwrap();
    let Value::Closure(c) = &capture else { unreachable!() };
    let parameters = c.parameters.clone();
    let mut caller = Scope::default();
    caller.insert("key".into(), symbol("caller"));
    let call = |e: &mut Evaluator, f: &Value| e.call(
        f.clone(), vec![symbol("first"), symbol("second")], &caller, 0,
    );
    crate::assert_value(&call(&mut e, &capture).unwrap(), "captured");
    {
        let _guard = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(function_observer::active());
        crate::assert_value(&call(&mut e, &capture).unwrap(), "captured");
        function_observer::interactive_stop(&e).unwrap();
    }
    e.runtime_call("xar", vec![parameters.clone(), symbol("key")]).unwrap();
    crate::assert_value(&call(&mut e, &capture).unwrap(), "first");
    e.runtime_call("xdr", vec![parameters.clone(), symbol("key")]).unwrap();
    let rest = call(&mut e, &capture).unwrap();
    crate::assert_value(&rest, "(second)");
    assert!(!identical(&rest, &call(&mut e, &capture).unwrap()));
    e.runtime_call("xar", vec![parameters, Value::Nil]).unwrap();
    assert_eq!(call(&mut e, &capture).err().unwrap(), "bootstrap parameter must be a symbol");
    let fixed = e.runtime_form(parse("(rbel-closure (x) x)")).unwrap();
    assert_eq!(call(&mut e, &fixed).err().unwrap(), "invalid bootstrap argument list");
    assert_eq!(e.call(fixed, vec![symbol("ok")], &caller, 2048).err().unwrap(),
               "bootstrap evaluation depth exceeded");
}

#[cfg(test)]
#[test]
fn nullary_closures_use_their_own_live_bindings_and_keep_errors() {
    let mut e = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let mut caller = Scope::default();
    caller.insert("leaf-key".into(), symbol("caller"));
    let read = e.runtime_form(parse("(rbel-closure nil leaf-key)")).unwrap();
    let captured = e.runtime_form(parse(
        "((rbel-closure (a b leaf-key) (rbel-closure nil leaf-key)) nil nil (join 'first nil))",
    )).unwrap();
    let call = |e: &mut Evaluator, f: &Value| e.call(f.clone(), Vec::new(), &caller, 0);
    assert!(call(&mut e, &read).err().unwrap().contains("unbound symbol"));
    for (source, word) in [
        ("(rbel-bind 'leaf-key 'before)", "before"),
        ("(rbel-bind 'leaf-key 'after)", "after"),
    ] {
        e.runtime_form(parse(source)).unwrap();
        crate::assert_value(&call(&mut e, &read).unwrap(), word);
    }
    let first = call(&mut e, &captured).unwrap();
    e.runtime_call("xar", vec![first.clone(), symbol("changed")]).unwrap();
    let second = call(&mut e, &captured).unwrap();
    assert!(identical(&first, &second));
    crate::assert_value(&second, "(changed)");
    assert!(e.call(read.clone(), vec![Value::Nil], &caller, 0).is_err());
    assert_eq!(e.call(read.clone(), Vec::new(), &caller, 2048).err().unwrap(),
               "bootstrap evaluation depth exceeded");
    crate::assert_value(&e.call(read, Vec::new(), &caller, 2047).unwrap(), "after");
    let missing = e.runtime_form(parse("(rbel-closure (x) x)")).unwrap();
    assert!(call(&mut e, &missing).is_err());
    let constant = e.runtime_form(parse("(rbel-closure nil nil)")).unwrap();
    assert!(matches!(call(&mut e, &constant).unwrap(), Value::Nil));
}

#[cfg(test)]
#[test]
fn global_symbol_cache_preserves_lexical_shadowing_and_live_rebinding() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let name = "cache-probe";
    evaluator.runtime_form(parse("(rbel-bind 'cache-probe 'before)")).unwrap();
    let form = parse(name);
    crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "before");

    let mut scope = Scope::default();
    scope.insert(Rc::from(name), symbol("local"));
    crate::assert_value(&evaluator.eval(form.clone(), &scope, 0).unwrap(), "local");

    evaluator.runtime_form(parse("(rbel-bind 'cache-probe 'after)")).unwrap();
    crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "after");
    crate::assert_value(&evaluator.eval(form, &scope, 0).unwrap(), "local");
}

#[cfg(test)]
#[test]
fn native_argument_tree_preserves_effects_and_error_order_on_fallback() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let parse = |source| crate::Reader::new(source).read_one().unwrap();
    let hits = parse("(nil)");
    let transformer = evaluator.runtime_form(parse(
        "(fn (syntax) (let changed (xdr argument-hits (join 'hit (cdr argument-hits))) syntax))",
    )).unwrap();
    evaluator.globals.insert("argument-hits".into(), hits.clone());
    evaluator.globals.insert("argument-probe".into(), list([
        symbol("lit"), symbol("mac"), transformer,
    ]));

    let form = parse("(list (id t t) (id (id t t) (argument-probe t)) (id t t))");
    for _ in 0..2 {
        crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "(t t t)");
    }
    let error = parse("(list (id missing (argument-probe t)))");
    assert_eq!(evaluator.runtime_form(error).err().unwrap(), "unbound symbol: missing");
    crate::assert_value(&hits, "(nil hit hit)");
}

#[cfg(test)]
#[test]
fn computed_macro_operator_mutation_does_not_cache_captured_operands() {
    for static_macro in [false, true] {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let parse = |source| crate::Reader::new(source).read_one().unwrap();
        let callable = if static_macro {
            let transformer = evaluator.runtime_form(parse("(fn (operand) operand)")).unwrap();
            list([symbol("lit"), symbol("static-mac"), transformer])
        } else {
            evaluator.globals["and"].clone()
        };
        let arguments = list([parse("'old")]);
        let phase = list([symbol("t")]);
        let mut scope = Scope::default();
        scope.insert("arguments".into(), arguments.clone());
        scope.insert("phase".into(), phase);
        scope.insert("selected".into(), callable);
        let choose = evaluator.eval(parse(
            "(fn () (let changed
                (if (car phase)
                    (let rewritten (xar arguments '(quote new)) (xar phase nil)))
                selected))",
        ), &scope, 0).unwrap();
        let syntax = Value::list([list([choose])].into_iter(), arguments);
        let Value::Pair(pair) = &syntax else { unreachable!() };

        crate::assert_value(&evaluator.runtime_form(syntax.clone()).unwrap(), "old");
        assert!(pair.host_expansion.borrow().is_none());
        crate::assert_value(&evaluator.runtime_form(syntax.clone()).unwrap(), "new");
        if static_macro {
            assert!(pair.host_expansion.borrow().is_some());
        }
        crate::assert_value(&evaluator.runtime_form(syntax).unwrap(), "new");
    }
}

#[cfg(all(test, rbel_startup_images))]
mod repl_field_binding_tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn native() -> bool {
        aot::has_generated_native_entries() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }
    fn evaluator() -> Evaluator {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        evaluator.load_repl().unwrap();
        assert_eq!(evaluator.repl_field_bindings.is_some(), native());
        evaluator
    }
    fn hits() -> usize { REPL_FIELD_BINDING_HITS.with(|hits| hits.replace(0)) }
    fn protected_form(text: &str) -> Value {
        let form = read(text);
        let Value::Pair(root) = &form else { panic!("expected form") };
        root.compiled_syntax.set(true);
        form
    }

    #[test]
    fn compiled_repl_fields_share_the_input_and_preserve_missing_fields() {
        let mut evaluator = evaluator();
        let input = read("((held) right)");
        let mut scope = Scope::default();
        scope.insert("source".into(), input.clone());
        let form = protected_form(
            "(rbel/repl-let (one two three) source (list repl-fields one two three))");
        hits();
        let output = evaluator.eval(form, &scope, 0).unwrap();
        assert_eq!(hits(), usize::from(native()));
        let values = proper_list(output.clone()).unwrap();
        assert!(identical(&values[0], &input));
        assert!(identical(&values[1], &pair_field(&input, true).unwrap()));
        crate::assert_value(&output, "(((held) right) (held) right nil)");
    }

    #[test]
    fn compiled_repl_fields_observe_shadowing_and_keep_errors_before_the_body() {
        let mut evaluator = evaluator();
        let mut scope = Scope::default();
        scope.insert("source".into(), read("(left right)"));
        let changed = evaluator.runtime_form(read("(rbel-closure (value) 'changed)")).unwrap();
        let mut shadow = scope.clone();
        shadow.insert("car".into(), changed);
        hits();
        let form = protected_form("(rbel/repl-let (one two) source (list one two))");
        crate::assert_value(&evaluator.eval(form, &shadow, 0).unwrap(), "(changed changed)");
        assert_eq!(hits(), 0);

        let touched = read("(before)");
        scope.insert("touched".into(), touched.clone());
        scope.insert("source".into(), read("(left . improper)"));
        let form = protected_form("(rbel/repl-let (one two) source (xar touched 'ran))");
        assert!(evaluator.eval(form, &scope, 0).is_err());
        assert_eq!(hits(), 0);
        crate::assert_value(&touched, "(before)");
    }

    #[test]
    fn compiled_repl_fields_decline_an_alternate_restored_builder() {
        let mut seed = evaluator();
        let replacement = seed.runtime_form(read("(rbel-closure (names fields body) '(quote alternate))")).unwrap();
        seed.globals.insert("rbel/repl-bind-fields".into(), replacement);
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let (mut restored, _) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        restored.activate_bundled_compiler(true);
        assert!(restored.repl_field_bindings.is_none());
        let mut scope = Scope::default();
        scope.insert("source".into(), read("(left right)"));
        hits();
        let form = protected_form("(rbel/repl-let (one two) source (list one two))");
        crate::assert_value(&restored.eval(form, &scope, 0).unwrap(), "alternate");
        assert_eq!(hits(), 0);
    }

    #[test]
    fn compiled_repl_fields_preserve_observable_body_compilation() {
        let mut seed = evaluator();
        let form = read("(rbel/repl-let (one two) source
            (rbel-branch t (rbel/fast-library 'data-cell body-alias) 'unexpected))");
        let body = proper_list(form.clone()).unwrap()[3].clone();
        seed.globals.insert("private-field-probe".into(), form);
        // Restore an executable body shared with the mutable dictionary. The
        // outer call is protected while this body can still acquire a mark.
        seed.globals.insert("globe".into(), body);
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let (mut restored, _) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        restored.activate_bundled_compiler(true);
        let form = restored.globals["private-field-probe"].clone();
        let body = proper_list(form.clone()).unwrap()[3].clone();
        let Value::Pair(root) = &form else { panic!() };
        let Value::Pair(body_pair) = &body else { panic!() };
        assert!(identical(&body, &restored.globals["globe"]));
        assert!(!body_pair.compiled_syntax.get());
        if native() {
            assert!(root.compiled_syntax.get() && restored.repl_field_bindings.is_some());
        }
        let mut scope = Scope::default();
        scope.insert("source".into(), read("(left right)"));
        scope.insert("body-alias".into(), body.clone());
        hits();
        let result = restored.eval(form, &scope, 0).unwrap();
        assert!(matches!(result, Value::Nil), "the compiled body observes its own marked spine");
        assert!(body_pair.compiled_syntax.get());
        assert_eq!(hits(), 0);
    }

    #[test]
    fn compiled_repl_fields_preserve_body_depth_at_the_cutoff() {
        let mut evaluator = evaluator();
        let form = protected_form("(rbel/repl-let (one two) source (list one two))");
        let mut scope = Scope::default();
        scope.insert("source".into(), read("(left right)"));
        for depth in [1799, 1800, 2046, 2047, 2048] {
            hits();
            let result = evaluator.eval(form.clone(), &scope, depth);
            assert_eq!(hits(), usize::from(native() && depth < 1800));
            let plan = evaluator.repl_field_bindings.take();
            let ordinary = evaluator.eval(form.clone(), &scope, depth);
            evaluator.repl_field_bindings = plan;
            match (result, ordinary) {
                (Ok(result), Ok(expected)) => assert!(aot::same_syntax(&result, &expected)),
                (Err(error), Err(expected)) => assert_eq!(error, expected),
                _ => panic!("different result at depth {depth}"),
            }
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod fixed_quasiquote_tests {
    use super::*;

    fn read(source: &str) -> Value { crate::Reader::new(source).read_one().unwrap() }
    fn native() -> bool {
        aot::has_generated_native_entries() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }
    fn hits() -> usize { FIXED_QUASIQUOTE_HITS.with(|hits| hits.replace(0)) }

    fn restored_probe(mut seed: Evaluator) -> (Evaluator, Value) {
        seed.globals.insert("private-quasiquote-probe".into(),
            read("(quasiquote (prefix (unquote item)))"));
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut evaluator = Evaluator::restore_library(Document::stdin().unwrap(), &image).unwrap();
        evaluator.seal_trusted_bundled_dependencies();
        let probe = evaluator.globals["private-quasiquote-probe"].clone();
        (evaluator, probe)
    }


    // Simulate a different primitive registry resolving an *identical*
    // private static descriptor at the owning evaluator's current revision.
    pub(super) fn displace(e: &mut Evaluator, mut peer: Evaluator, name: &str, site: Value) {
        let descriptor = e.globals[name].clone();
        let alternate = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
        let registry = Value::pair(Value::pair(symbol(&format!("bootstrap-expand-{name}")), alternate),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol(name), descriptor.clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision >= e.expansion_revision {
            e.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
        }
        let revision = e.expansion_revision;
        assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Nil)));
        while peer.expansion_revision < revision {
            peer.runtime_call("xar", vec![read("(unused)"), symbol("new")]).unwrap();
        }
        assert_eq!(peer.expansion_revision, revision);
        assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Nil)));
        let Value::Pair(pair) = site else { unreachable!() };
        let cache = pair.host_expansion.borrow();
        let entry = cache.as_ref().unwrap();
        assert_eq!(entry.revision, revision);
        assert!(identical(&entry.callable, &descriptor) && matches!(entry.form, Value::Nil));
    }

    #[test]
    fn fixed_quasiquote_tracks_peer_if_at_current_revision() {
        if !native() { return; }
        let (mut e, probe) = restored_probe(Evaluator::for_stdin_document().unwrap());
        let peer = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        scope.insert("item".into(), symbol("held"));
        let large = read("(quasiquote (prefix (unquote item) suffix))");
        hits();
        crate::assert_value(&e.eval(probe.clone(), &scope, 0).unwrap(), "(prefix held)");
        crate::assert_value(&e.eval(large.clone(), &scope, 0).unwrap(), "(prefix held suffix)");
        assert_eq!(hits(), 1);
        let body = e.fixed_quasiquote.as_ref().unwrap().expander.body.clone();
        displace(&mut e, peer, "if", body);
        let mut mismatches = Vec::new();
        for reattach in [false, true] {
            if reattach { e.activate_bundled_compiler(false); }
            for (label, form) in [("fixed", &probe), ("expander", &large)] {
                hits();
                let actual = e.eval(form.clone(), &scope, 0).unwrap();
                let admitted = hits();
                let plan = e.fixed_quasiquote.take();
                let normal = e.eval(form.clone(), &scope, 0).unwrap();
                e.fixed_quasiquote = plan;
                assert!(matches!(normal, Value::Nil));
                if !identical(&actual, &normal) || admitted != 0 {
                    mismatches.push((label, reattach));
                }
            }
        }
        assert!(mismatches.is_empty(), "quasiquote skipped peer expansions {mismatches:?}");
    }

    #[test]
    fn fixed_quasiquote_uses_live_capture_and_makes_two_fresh_spines() {
        let (mut evaluator, probe) = restored_probe(Evaluator::for_stdin_document().unwrap());
        assert_eq!(evaluator.fixed_quasiquote.is_some(), native());
        let input = read("(held value)");
        let mut scope = Scope::default();
        scope.insert("item".into(), input.clone());
        hits();
        let first = evaluator.eval(probe.clone(), &scope, 0).unwrap();
        let second = evaluator.eval(probe.clone(), &scope, 0).unwrap();
        assert_eq!(hits(), usize::from(native()) * 2);
        let first_tail = pair_field(&first, false).unwrap();
        let second_tail = pair_field(&second, false).unwrap();
        assert!(!identical(&first, &second));
        assert!(!identical(&first_tail, &second_tail));
        assert!(identical(&pair_field(&first_tail, true).unwrap(), &input));
        assert!(identical(&pair_field(&second_tail, true).unwrap(), &input));
        Primitive::Xar.call(&mut evaluator, &[first_tail, read("'changed")]).unwrap();
        crate::assert_value(&second, "(prefix (held value))");
        scope.insert("item".into(), read("other-capture"));
        crate::assert_value(&evaluator.eval(probe, &scope, 0).unwrap(), "(prefix other-capture)");
        assert_eq!(hits(), usize::from(native()));
    }

    #[test]
    fn fixed_quasiquote_preserves_changed_lexical_quote_and_source() {
        let (mut evaluator, probe) = restored_probe(Evaluator::for_stdin_document().unwrap());
        let mut scope = Scope::default();
        scope.insert("item".into(), read("held"));
        let quote = evaluator.runtime_form(read(
            "(rbel-closure (form) '(cdr (lit . changed)))")).unwrap();
        let mut shadowed = scope.clone();
        shadowed.insert("quote".into(), list([symbol("lit"), symbol("mac"), quote]));
        hits();
        crate::assert_value(&evaluator.eval(probe.clone(), &shadowed, 0).unwrap(), "(changed held . changed)");
        assert_eq!(hits(), 0);
        let template = proper_list(probe.clone()).unwrap()[1].clone();
        Primitive::Xar.call(&mut evaluator, &[template, symbol("new-prefix")]).unwrap();
        crate::assert_value(&evaluator.eval(probe, &scope, 0).unwrap(), "(new-prefix held)");
        assert_eq!(hits(), 0);
    }

    #[test]
    fn fixed_quasiquote_needs_the_original_registry_target_on_restore() {
        let mut seed = Evaluator::for_stdin_document().unwrap();
        let changed = seed.runtime_form(read("(rbel-closure (template) '(quote alternate))")).unwrap();
        let registry = seed.globals["bootstrap-primitives"].clone();
        let amended = Value::pair(entry(symbol("bootstrap-expand-quasiquote"), changed), registry);
        seed.globals.insert("bootstrap-primitives".into(), amended);
        let (mut evaluator, probe) = restored_probe(seed);
        assert!(evaluator.fixed_quasiquote.is_none());
        hits();
        crate::assert_value(&evaluator.runtime_form(probe).unwrap(), "alternate");
        assert_eq!(hits(), 0);
    }
}

#[cfg(all(test, rbel_startup_images))]
mod short_circuit_tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn native() -> bool {
        aot::has_generated_native_entries() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }
    fn executor(enabled: bool) -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert_eq!(e.short_circuit.is_some(), native());
        if !enabled { e.short_circuit = None; }
        e
    }
    fn hits() -> usize { SHORT_CIRCUIT_HITS.with(|n| n.replace(0)) }
    fn custom(e: &mut Evaluator, body: &str) -> Value {
        let transformer = e.runtime_form(read(body)).unwrap();
        list([symbol("lit"), symbol("mac"), transformer])
    }


    #[test]
    fn short_circuit_tracks_peer_if_at_current_revision() {
        if !native() { return; }
        let mut mismatches = Vec::new();
        for transfer in [false, true] {
            let mut e = executor(true);
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let descriptor = e.globals["and"].clone();
            let fields = proper_list(descriptor.clone()).unwrap();
            let Value::Closure(transformer) = &fields[2] else { unreachable!() };
            let mut scope = Scope::default();
            scope.insert("answer".into(), symbol("held"));
            let form = read("(and t answer)");
            hits();
            crate::assert_value(&e.eval(form.clone(), &scope, 0).unwrap(), "held");
            assert_eq!(hits(), 1);
            if transfer {
                peer.globals.insert("and".into(), descriptor);
                peer.activate_bundled_compiler(false);
                assert!(transformer.aot.for_evaluator(&peer).is_some());
                assert!(transformer.aot.for_evaluator(&e).is_none());
            }
            super::fixed_quasiquote_tests::displace(&mut e, peer, "if", transformer.body.clone());
            for reattach in [false, true] {
                if reattach { e.activate_bundled_compiler(false); }
                hits();
                let actual = e.eval(form.clone(), &scope, 0).unwrap();
                let admitted = hits();
                let plan = e.short_circuit.take();
                let direct = e.eval(form.clone(), &scope, 0).unwrap();
                let native = transformer.aot.take();
                let normal = e.eval(form.clone(), &scope, 0).unwrap();
                transformer.aot.set(native);
                e.short_circuit = plan;
                assert!(matches!(normal, Value::Nil));
                if !identical(&actual, &normal) || !identical(&direct, &normal) || admitted != 0 {
                    mismatches.push((transfer, reattach));
                }
            }
        }
        assert!(mismatches.is_empty(), "and skipped peer expansions {mismatches:?}");
    }

    #[test]
    fn short_circuit_arity_truth_identity_and_errors() {
        for enabled in [false, true] {
            let mut e = executor(enabled);
            let mut scope = Scope::default();
            let result = read("(shared)");
            let track = read("(before)");
            scope.insert("answer".into(), result.clone());
            scope.insert("track".into(), track.clone());
            for (text, expected, stages) in [
                ("(and)", symbol("t"), 0), ("(and answer)", result.clone(), 0),
                ("(and t answer)", result.clone(), 1),
                ("(and t t answer)", result.clone(), 2),
                ("(and t nil (xar track 'wrong))", Value::Nil, 2),
                ("(and nil missing)", Value::Nil, 1),
                ("(and nil a b c d e f g h i j k)", Value::Nil, 1),
                ("(and nil a b c d e f g h i j k l)", Value::Nil, 0),
                ("((rbel-branch t and nil) nil missing)", Value::Nil, 0),
            ] {
                hits();
                let actual = e.eval(read(text), &scope, 0).unwrap();
                assert!(identical(&actual, &expected), "{text}");
                assert_eq!(hits(), if enabled && native() { stages } else { 0 }, "{text}");
            }
            hits();
            assert_eq!(e.eval(read("(and missing (xar track 'wrong))"), &scope, 0).err().unwrap(),
                "unbound symbol: missing");
            assert_eq!(hits() > 0, enabled && native());
            assert_eq!(e.eval(read("(and nil . tail)"), &scope, 0).err().unwrap(), "expected a proper list");
            crate::assert_value(&track, "(before)");
        }
    }

    #[test]
    fn compiled_ordinary_or_tracks_peer_if_at_current_revision() {
        if !native() { return; }
        let mut e = executor(true);
        let descriptor = e.globals["or"].clone();
        let fields = proper_list(descriptor.clone()).unwrap();
        let Value::Closure(transformer) = &fields[2] else { unreachable!() };
        let mut scope = Scope::default();
        scope.insert("answer".into(), symbol("held"));
        scope.insert("either".into(), descriptor);
        let form = read("(either nil answer)");
        crate::assert_value(&e.eval(form.clone(), &scope, 0).unwrap(), "held");
        assert!(transformer.aot.for_evaluator(&e).is_some());
        let peer = Evaluator::for_stdin_document().unwrap();
        super::fixed_quasiquote_tests::displace(&mut e, peer, "if", transformer.body.clone());
        for reattach in [false, true] {
            if reattach { e.activate_bundled_compiler(false); }
            let actual = e.eval(form.clone(), &scope, 0).unwrap();
            let plan = transformer.aot.take();
            let normal = e.eval(form.clone(), &scope, 0).unwrap();
            transformer.aot.set(plan);
            assert!(matches!(normal, Value::Nil));
            assert!(identical(&actual, &normal), "reattach={reattach}");
        }
    }

    #[test]
    fn short_circuit_snapshots_slots_but_shares_expression_identity() {
        for enabled in [false, true] {
            let mut e = executor(enabled);
            let mut scope = Scope::default();
            let form = read("(and (xar victim '(quote replaced)) (quote original))");
            let second_slot = pair_field(&pair_field(&form, false).unwrap(), false).unwrap();
            scope.insert("victim".into(), second_slot.clone());
            hits();
            crate::assert_value(&e.eval(form, &scope, 0).unwrap(), "original");
            crate::assert_value(&second_slot, "((quote replaced))");
            assert_eq!(hits() > 0, enabled && native());
            let form = read("(and (xar victim 'cdr) (car data))");
            scope.insert("victim".into(), proper_list(form.clone()).unwrap()[2].clone());
            scope.insert("data".into(), read("(head . changed)"));
            crate::assert_value(&e.eval(form, &scope, 0).unwrap(), "changed");
            assert_eq!(hits() > 0, enabled && native());
        }
    }

    #[test]
    fn short_circuit_live_suffix_after_predicate() {
        for enabled in [false, true] {
            for (text, expected) in [
                ("(and (rbel-bind 'and replacement) missing)", "changed"),
                ("(and (rbel-bind 'and replacement) missing more)", "changed"),
                ("(and (rbel-bind 'and nil) missing)", "nil"),
                // Rebinding if happens after the outer decision. When the suffix
                // transformer next runs, its own private if is the replacement.
                ("(and (rbel-bind 'if replacement) missing)", "changed"),
                ("(and (rbel-bind 'if replacement) missing more)", "changed"),
            ] {
                let mut e = executor(enabled);
                let mut scope = Scope::default();
                let body = if text.contains("'if") {
                    "(rbel-closure args (quote (quote (quote changed))))"
                } else { "(rbel-closure args (quote (quote changed)))" };
                scope.insert("replacement".into(), custom(&mut e, body));
                hits();
                crate::assert_value(&e.eval(read(text), &scope, 0).unwrap(), expected);
                assert_eq!(hits(), usize::from(enabled && native()), "{text}");
            }
            let mut e = executor(enabled);
            let mut scope = Scope::default();
            let log = read("(end)");
            scope.insert("log".into(), log.clone());
            // Re-evaluating the first predicate would append a second mark.
            e.eval(read("(and (xdr log (join 'once (cdr log))) (rbel-bind 'and nil) missing)"), &scope, 0).unwrap();
            crate::assert_value(&log, "(end once)");
        }
    }

    #[test]
    fn short_circuit_entry_guards_and_exposed_expansion() {
        for enabled in [false, true] {
            let mut e = executor(enabled);
            let mut scope = Scope::default();
            let replacement = custom(&mut e, "(rbel-closure args (join 'quote (join (car (cdr args)) nil)))");
            scope.insert("if".into(), replacement);
            let form = read("(and missing (quote tail))");
            hits();
            let first = e.eval(form.clone(), &scope, 0).unwrap();
            let second = e.eval(form.clone(), &scope, 0).unwrap();
            crate::assert_value(&first, "(and (quote tail))");
            assert!(!identical(&first, &second));
            assert!(!identical(&pair_field(&first, false).unwrap(), &pair_field(&second, false).unwrap()));
            let operand = proper_list(form).unwrap()[2].clone();
            assert!(identical(&proper_list(second).unwrap()[1], &operand));
            assert_eq!(hits(), 0);
            for name in ["and", "if"] {
                for lexical in [false, true] {
                    let mut e = executor(enabled);
                    let mut scope = Scope::default();
                    let touched = read("(before)");
                    scope.insert("touched".into(), touched.clone());
                    if lexical { scope.insert(name.into(), Value::Nil); }
                    else { e.globals.insert(name.into(), Value::Nil); }
                    hits();
                    assert_eq!(e.eval(read("(and (xar touched 'ran) missing)"), &scope, 0).err().unwrap(),
                        "expected a callable value");
                    crate::assert_value(&touched, "(before)");
                    assert_eq!(hits(), 0);
                }
            }
            let mut e = executor(enabled);
            let registered = e.resolve_primitive(&symbol("bootstrap-expand-if")).unwrap();
            let Value::Closure(expander) = registered else { panic!() };
            let original = pair_field(&expander.body, true).unwrap();
            Primitive::Xar.call(&mut e, &[expander.body.clone(), original]).unwrap();
            hits();
            crate::assert_value(&e.runtime_form(read("(and nil missing)")).unwrap(), "nil");
            assert_eq!(hits(), 0);
        }
    }

    #[test]
    fn short_circuit_changed_registry_cell_preserves_descriptor_identity() {
        for enabled in [false, true] {
            let mut e = executor(enabled);
            let original_and = e.globals["and"].clone();
            let original_if = e.globals["if"].clone();
            hits();
            crate::assert_value(&e.runtime_form(read("(and nil missing)")).unwrap(), "nil");
            assert_eq!(hits() > 0, enabled && native());
            let key = symbol("bootstrap-expand-if");
            let registry = proper_list(e.globals["bootstrap-primitives"].clone()).unwrap();
            let cell = registry.into_iter().find(|entry|
                pair_field(entry, true).is_ok_and(|name| identical(&name, &key))).unwrap();
            let replacement = e.runtime_form(read("(rbel-closure args (quote (quote (quote registry-result))))")).unwrap();
            Primitive::Xdr.call(&mut e, &[cell, replacement]).unwrap();
            assert!(identical(&original_and, &e.globals["and"]));
            assert!(identical(&original_if, &e.globals["if"]));
            crate::assert_value(&e.runtime_form(read("(and nil missing)")).unwrap(), "registry-result");
            assert_eq!(hits(), 0);
        }
    }

    #[test]
    fn short_circuit_rejects_another_registered_expander_after_restore() {
        // The altered and points at a current native rest closure with exactly
        // the same admitted arity as and. Its three-operand semantics are if.
        let mut seed = executor(false);
        let expander = seed.globals["bootstrap-expand-if"].clone();
        seed.globals.insert("and".into(), list([symbol("lit"), symbol("mac"), expander]));
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut e = Evaluator::restore_library(Document::stdin().unwrap(), &image).unwrap();
        e.seal_trusted_bundled_dependencies();
        if native() {
            let Value::Closure(live) = &e.globals["bootstrap-expand-if"] else { panic!() };
            let plan = live.aot.get().expect("the alternate target has its own native plan");
            assert_eq!(plan.dependencies, e.compiler_dependencies());
            assert_eq!(plan.arity, (0, 12));
            assert!(e.trusted_bundled_dependencies_current());
        }
        assert!(e.short_circuit.is_none());
        hits();
        crate::assert_value(&e.runtime_form(read("(and nil 'wrong 'right)")).unwrap(), "right");
        assert_eq!(hits(), 0);
    }

    #[test]
    fn short_circuit_observes_changed_private_quote_after_restore() {
        let mut seed = executor(false);
        let quote = seed.runtime_form(read("(rbel-closure (x) (cdr (lit . changed)))")).unwrap();
        let changed = seed.runtime_form(read("(rbel-closure args (cdr (lit . alternate)))")).unwrap();
        seed.globals.insert("quote".into(), quote);
        seed.globals.insert("changed".into(), changed);
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let restore = || Evaluator::restore_library(Document::stdin().unwrap(), &image).unwrap();
        let observe = |e: &mut Evaluator| {
            let fields = proper_list(e.globals["and"].clone()).unwrap();
            let empty = e.call(fields[2].clone(), vec![], &Scope::default(), 0).unwrap();
            let multiple = e.runtime_form(read("(and nil nil)")).unwrap();
            list([empty, multiple])
        };
        let mut reference = restore();
        crate::assert_value(&observe(&mut reference), "(changed alternate)");
        let mut tested = restore();
        tested.seal_trusted_bundled_dependencies();
        if native() { assert!(tested.trusted_bundled_dependencies_current()); }
        hits();
        crate::assert_value(&observe(&mut tested), "(changed alternate)");
        assert_eq!(hits(), 0);
        let fields = proper_list(tested.globals["and"].clone()).unwrap();
        let Value::Closure(transformer) = &fields[2] else { panic!("expected the and transformer"); };
        assert!(transformer.aot.get().is_none());
        assert!(tested.short_circuit.is_none());
    }

    #[test]
    fn short_circuit_cannot_admit_a_compiled_or_as_and() {
        let mut seed = executor(false);
        let or = seed.globals["or"].clone();
        seed.globals.insert("and".into(), or);
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut e = Evaluator::restore_library(Document::stdin().unwrap(), &image).unwrap();
        e.seal_trusted_bundled_dependencies();
        if native() {
            let fields = proper_list(e.globals["and"].clone()).unwrap();
            let Value::Closure(transformer) = &fields[2] else { panic!("expected the or transformer"); };
            let plan = transformer.aot.get().expect("the aliased or retains its own native plan");
            assert_eq!(plan.dependencies, e.compiler_dependencies());
            assert_eq!(plan.arity, (0, 12));
            assert!(e.trusted_bundled_dependencies_current());
        }
        assert!(e.short_circuit.is_none());
        hits();
        crate::assert_value(&e.runtime_form(read("(and 'left 'right)")).unwrap(), "left");
        assert_eq!(hits(), 0);
    }

    #[test]
    fn short_circuit_depth_and_effect_order() {
        let mut reference = executor(false);
        let mut candidate = executor(true);
        for depth in [0, 1898, 1899, 1900, 2044, 2046, 2047, 2048] {
            let run = |e: &mut Evaluator| {
                let mut scope = Scope::default();
                let track = read("(before)");
                scope.insert("track".into(), track.clone());
                let result = e.eval(read("(and (xar track 'ran) 'result)"), &scope, depth);
                (result, track)
            };
            let (old, old_track) = run(&mut reference);
            hits();
            let (new, new_track) = run(&mut candidate);
            match (old, new) {
                (Ok(a), Ok(b)) => assert!(identical(&a, &b), "depth {depth}"),
                (Err(a), Err(b)) => assert_eq!(a, b, "depth {depth}"),
                _ => panic!("result kind differs at depth {depth}"),
            }
            assert!(crate::eval::structurally_equal(&old_track, &new_track));
            assert_eq!(hits() > 0, native() && depth < 1899, "depth {depth}");
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod image_let_tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn aot_enabled() -> bool {
        aot::has_generated_native_entries() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }

    fn executor(enabled: bool) -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert_eq!(e.image_let.is_some(), aot_enabled());
        if !enabled { e.image_let = None; }
        e
    }

    // Keep authentic macro certification separate from test syntax. Only the
    // syntax travels out of this generic decode, whose evaluator stays unsealed.
    fn restore_forms(e: &Evaluator, forms: &[&str]) -> Vec<Value> {
        let bytes = e.encode_startup(&list(forms.iter().map(|text| read(text)))).unwrap();
        let (decoded, state) = Evaluator::decode_startup(Document::stdin().unwrap(), &bytes).unwrap();
        assert!(decoded.image_let.is_none());
        proper_list(state).unwrap()
    }

    fn hits() -> usize { IMAGE_LET_HITS.with(|n| n.replace(0)) }

    #[test]
    fn image_let_tracks_peer_quote_at_current_revision() {
        if !aot_enabled() { return; }
        let mut mismatches = Vec::new();
        for transfer in [false, true] {
            let mut e = executor(true);
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let Value::Closure(transformer) = e.globals["bootstrap-expand-let"].clone() else { unreachable!() };
            let form = restore_forms(&e, &["(let key t (quote held))"]).pop().unwrap();
            hits();
            crate::assert_value(&e.runtime_form(form.clone()).unwrap(), "held");
            assert_eq!(hits(), 1);
            if transfer {
                peer.globals.insert("bootstrap-expand-let".into(), Value::Closure(transformer.clone()));
                peer.activate_bundled_compiler(false);
                assert!(transformer.aot.for_evaluator(&peer).is_some());
                assert!(transformer.aot.for_evaluator(&e).is_none());
            }
            let outer = proper_list(transformer.body.clone()).unwrap();
            let inner = proper_list(outer[1].clone()).unwrap();
            let quote = inner[1].clone();
            crate::assert_value(&quote, "(quote fn)");
            super::fixed_quasiquote_tests::displace(&mut e, peer, "quote", quote);
            for reattach in [false, true] {
                if reattach { e.activate_bundled_compiler(false); }
                hits();
                let actual = e.runtime_form(form.clone());
                let admitted = hits();
                let plan = e.image_let.take();
                let direct = e.runtime_form(form.clone());
                let native = transformer.aot.take();
                let normal = e.runtime_form(form.clone());
                transformer.aot.set(native);
                e.image_let = plan;
                assert!(normal.is_err());
                if actual.as_ref().err() != normal.as_ref().err() || direct.err() != normal.err() || admitted != 0 {
                    mismatches.push((transfer, reattach));
                }
            }
        }
        assert!(mismatches.is_empty(), "let skipped peer expansions {mismatches:?}");
    }

    #[test]
    fn image_let_real_get_and_delayed_initializer_lookup() {
        for enabled in [false, true] {
            let mut e = executor(enabled);
            let Value::Closure(get) = e.globals["get"].clone() else { panic!() };
            let mut scope = Scope::default();
            scope.insert(Rc::from("k"), symbol("k"));
            scope.insert(Rc::from("kvs"), read("((k . result))"));
            scope.insert(Rc::from("options"), list([Value::Primitive(Primitive::Id)]));
            scope.insert(Rc::from("="), Value::Nil);
            hits();
            crate::assert_value(&e.eval(get.body.clone(), &scope, 0).unwrap(), "(k . result)");
            assert_eq!(hits() > 0, enabled && aot_enabled());
            scope.insert(Rc::from("options"), Value::Nil);
            assert_eq!(e.eval(get.body.clone(), &scope, 0).err().unwrap(), "expected a callable value");
            assert_eq!(hits() > 0, enabled && aot_enabled());

            // Caller bindings in an initializer must be resolved normally.
            let form = restore_forms(&e, &["(let f (if options (car options) =) (quote ok))"]).pop().unwrap();
            scope.insert(Rc::from("if"), Value::Nil);
            assert_eq!(e.eval(form, &scope, 0).err().unwrap(), "expected a callable value");
            assert_eq!(hits() > 0, enabled && aot_enabled());
        }
    }

    #[test]
    fn image_let_capture_identity_mutation_and_effect_order() {
        for enabled in [false, true] {
            let mut e = executor(enabled);
            let forms = restore_forms(&e, &[
                "(let held (rbel-bind 'side (xar effect 'once)) (rbel-closure nil (join held outer)))",
                "(let x (xar victim 'cdr) (car data))",
                "(let x (xar victim '(quote replaced)) (quote captured))",
                "(let x (rbel-bind 'fn nil) (quote kept))",
            ]);
            let mut scope = Scope::default();
            scope.insert(Rc::from("outer"), symbol("tail"));
            let effect = read("(before)");
            scope.insert(Rc::from("effect"), effect.clone());
            hits();
            let result = e.eval(forms[0].clone(), &scope, 0).unwrap();
            let captured = e.call(result, vec![], &Scope::default(), 0).unwrap();
            crate::assert_value(&captured, "(once . tail)");
            crate::assert_value(&e.globals["side"], "once");
            crate::assert_value(&effect, "(once)");
            assert_eq!(hits() > 0, enabled && aot_enabled());

            // A fresh evaluator has the trusted seal again after the first rebind.
            let mut e = executor(enabled);
            scope.insert(Rc::from("data"), read("(head . tail)"));
            let old_body = proper_list(forms[1].clone()).unwrap()[3].clone();
            scope.insert(Rc::from("victim"), old_body);
            hits();
            crate::assert_value(&e.eval(forms[1].clone(), &scope, 0).unwrap(), "tail");
            assert_eq!(hits() > 0, enabled && aot_enabled());

            let Value::Pair(last) = pair_field(&pair_field(&pair_field(&forms[2], false).unwrap(), false).unwrap(), false).unwrap() else { panic!() };
            scope.insert(Rc::from("victim"), Value::Pair(last));
            crate::assert_value(&e.eval(forms[2].clone(), &scope, 0).unwrap(), "captured");
            assert_eq!(hits() > 0, enabled && aot_enabled());

            crate::assert_value(&e.eval(forms[3].clone(), &scope, 0).unwrap(), "kept");
            crate::assert_value(&e.globals["fn"], "nil");
            assert_eq!(hits() > 0, enabled && aot_enabled());
        }
    }

    #[test]
    fn image_let_missing_rebound_shadowed_and_uncompiled_forms() {
        let clean = executor(true);
        let form = restore_forms(&clean, &["(let x (xar effect 'ran) (quote ordinary))"]).pop().unwrap();
        for (name, remove, lexical, expected) in [
            ("let", true, false, "unbound symbol: let"), ("fn", true, false, "unbound symbol: fn"),
            ("let", false, false, "expected a callable value"), ("fn", false, false, "expected a callable value"),
            ("let", false, true, "expected a callable value"), ("fn", false, true, "expected a callable value"),
        ] {
            let mut e = executor(true);
            let mut scope = Scope::default();
            if lexical { scope.insert(Rc::from(name), Value::Nil); }
            else if remove {
                e.globals.values.remove(name);
                e.globals.revision += 1;
            } else { e.globals.insert(Rc::from(name), Value::Nil); }
            let effect = read("(untouched)");
            scope.insert(Rc::from("effect"), effect.clone());
            hits();
            assert_eq!(e.eval(form.clone(), &scope, 0).err().unwrap(), expected);
            crate::assert_value(&effect, "(untouched)");
            assert_eq!(hits(), 0);
        }
        let mut e = executor(true);
        let mut scope = Scope::default();
        let custom = e.runtime_form(read("(rbel-closure args (quote (quote alternate)))")).unwrap();
        scope.insert(Rc::from("let"), list([symbol("lit"), symbol("mac"), custom]));
        hits();
        crate::assert_value(&e.eval(form, &scope, 0).unwrap(), "alternate");
        assert_eq!(hits(), 0);

        let forms = restore_forms(&e, &["(let x t (rbel-branch x 'yes 'no))",
            "(let x t ((lit prim join) x nil))"]);
        hits();
        crate::assert_value(&e.runtime_form(forms[0].clone()).unwrap(), "yes");
        crate::assert_value(&e.runtime_form(forms[1].clone()).unwrap(), "(t)");
        crate::assert_value(&e.runtime_form(read("(let x t (quote fresh))")).unwrap(), "fresh");
        assert_eq!(hits(), 0);
    }

    #[test]
    fn image_let_preserves_depth_and_error_before_effects() {
        let mut reference = executor(false);
        let mut candidate = executor(true);
        let form = restore_forms(&candidate, &["(let x (xar effect 'ran) (car data))"]).pop().unwrap();
        for depth in [0, 1897, 1898, 1900, 2044, 2046, 2047, 2048] {
            let run = |e: &mut Evaluator| {
                let mut scope = Scope::default();
                let effect = read("(before)");
                scope.insert(Rc::from("effect"), effect.clone());
                scope.insert(Rc::from("data"), read("(result)"));
                let result = e.eval(form.clone(), &scope, depth);
                (result, effect)
            };
            let (old, old_effect) = run(&mut reference);
            hits();
            let (new, new_effect) = run(&mut candidate);
            match (old, new) {
                (Ok(a), Ok(b)) => assert!(identical(&a, &b), "depth {depth}"),
                (Err(a), Err(b)) => assert_eq!(a, b, "depth {depth}"),
                _ => panic!("result kind differs at depth {depth}"),
            }
            assert!(crate::eval::structurally_equal(&old_effect, &new_effect));
            assert_eq!(hits() > 0, aot_enabled() && depth < 1898);
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
mod fixed_branch_operands_tests {
    use super::*;
    use crate::Reader;

    fn read(source: &str) -> Value {
        Reader::new(source).read_one().unwrap()
    }

    #[test]
    fn nested_branch_returns_live_values_and_keeps_effectful_operands() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        let held = read("(held)");
        scope.insert("held".into(), held.clone());
        scope.insert("flag".into(), symbol("yes"));
        let machine = Machine { frames: Vec::new(), operand_buffers: None, scope: Rc::new(scope), depth: 0 };
        let form = read("(rbel-branch flag held absent)");
        let prepared = e.prepare_argument(&machine, form.clone()).unwrap();
        assert!(matches!(prepared, Argument::Ready(value) if identical(&value, &held)));
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xdr", vec![form.clone(), read("(nil absent (xar held 'new))")]).unwrap();
        let prepared = e.prepare_argument(&machine, form.clone()).unwrap();
        assert!(matches!(prepared, Argument::Evaluate(_)));
        crate::assert_value(&held, "(held)");
        let outer = list([symbol("id"), form, read("(car held)")]);
        crate::assert_value(&e.eval(outer, &machine.scope, 0).unwrap(), "t");
        crate::assert_value(&held, "(new)");
        let fail = read("(id (rbel-branch t absent held) (xar held 'unexpected))");
        assert_eq!(e.eval(fail, &machine.scope, 0).err().as_deref(), Some("unbound symbol: absent"));
        crate::assert_value(&held, "(new)");
    }

    #[test]
    fn nested_branch_declines_deep_malformed_and_effectful_tests() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut machine = Machine { frames: Vec::new(), operand_buffers: None, scope: Rc::new(Scope::default()), depth: 0 };
        for source in [
            "(rbel-branch t t)", "(rbel-branch t t nil . y)", "(rbel-branch t t nil nil)",
            "(rbel-branch (xar held t) t nil)", "(rbel-branch (rbel-at-source x t) t nil)",
        ] {
            assert!(matches!(e.prepare_argument(&machine, read(source)).unwrap(), Argument::Evaluate(_)));
        }
        machine.depth = 2048 - 11;
        let form = read("(rbel-branch t t nil)");
        assert!(matches!(e.prepare_argument(&machine, form.clone()).unwrap(), Argument::Evaluate(_)));
        machine.depth = 2047;
        assert_eq!(e.prepare_argument(&machine, form).err().as_deref(), Some("bootstrap evaluation depth exceeded"));
    }

    #[test]
    fn nested_branch_preserves_live_expansions_and_observed_calls() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut scope = Scope::default();
        scope.insert("rbel-branch".into(), e.globals["quote"].clone());
        let machine = Machine { frames: Vec::new(), operand_buffers: None, scope: Rc::new(scope), depth: 0 };
        let syntax = read("(quote original)");
        crate::assert_value(&e.eval(syntax.clone(), &machine.scope, 0).unwrap(), "original");
        let Value::Pair(site) = &syntax else { unreachable!() };
        assert!(site.stable_expansion_shape.get());
        peer.runtime_call("xar", vec![syntax.clone(), symbol("rbel-branch")]).unwrap();
        peer.runtime_call("xdr", vec![syntax.clone(), read("(t wrong absent)")]).unwrap();
        let call = list([symbol("id"), syntax.clone(), read("(quote original)")]);
        crate::assert_value(&e.eval(call, &machine.scope, 0).unwrap(), "t");
        let arg = e.prepare_argument(&machine, syntax).unwrap();
        let Argument::Ready(value) = arg else { panic!("expected the cached immediate call") };
        crate::assert_value(&value, "original");

        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        let branch = read("(rbel-branch t t nil)");
        assert!(matches!(e.prepare_argument(&machine, branch.clone()).unwrap(), Argument::Evaluate(_)));
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        assert!(matches!(e.prepare_argument(&machine, branch).unwrap(), Argument::Ready(_)));
    }

    #[test]
    fn fixed_branch_operands_keep_the_original_arm_until_the_next_evaluation() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let source = read("(rbel-branch (choose) selected missing)");
        let selected = read("(original arm)");
        let replacement = read("(nil missing replacement-result)");
        let after = read("(current arm)");
        let then = e.runtime_form(read("(rbel-closure (effect value) value)")).unwrap();
        let mut scope = Scope::default();
        for (name, value) in [
            ("source", source.clone()),
            ("replacement", replacement.clone()),
            ("selected", selected.clone()),
            ("replacement-result", after.clone()),
            ("then", then),
        ] {
            scope.insert(name.into(), value);
        }
        let choose = e.eval(
            read("(rbel-closure nil (then (xdr source replacement) t))"),
            &scope,
            0,
        ).unwrap();
        scope.insert("choose".into(), choose);

        let first = e.eval(source.clone(), &scope, 0).unwrap();
        assert!(identical(&first, &selected));
        assert!(identical(&pair_field(&source, false).unwrap(), &replacement));
        let second = e.eval(source, &scope, 0).unwrap();
        assert!(identical(&second, &after));
    }

    #[test]
    fn fixed_branch_operands_preserve_nonintrinsic_arity_and_improper_errors() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let ordinary = e.runtime_form(read("(rbel-closure (first second . rest) second)")).unwrap();
        let mut scope = Scope::default();
        scope.insert("rbel-branch".into(), ordinary);
        for syntax in [
            "(rbel-branch t (quote original))",
            "(rbel-branch t (quote original) nil nil)",
        ] {
            crate::assert_value(&e.eval(read(syntax), &scope, 0).unwrap(), "original");
        }
        for syntax in [
            "(rbel-branch . tail)",
            "(rbel-branch t (quote original) nil . tail)",
        ] {
            assert_eq!(e.eval(read(syntax), &scope, 0).err().unwrap(), "expected a proper list");
        }
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn direct_let_reuses_only_unaliased_scope_and_retains_values() {
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let name: Rc<str> = Rc::from("scope-entry-x");
    let original = Value::pair(symbol("old"), Value::Nil);
    let renamed = Value::pair(symbol("new"), Value::Nil);
    let body = Value::pair(symbol("branch-body"), Value::Nil);
    let mut outer = Scope::default();
    outer.insert(name.clone(), original.clone());
    outer.insert(Rc::from("first-other"), symbol("one"));
    outer.insert(Rc::from("map-entry"), symbol("two"));
    let machine = |scope| Machine { frames: Vec::new(), operand_buffers: None, scope, depth: 1 };

    let mut unique = machine(Rc::new(outer.clone()));
    let unique_address = Rc::as_ptr(&unique.scope);
    let selected = Evaluator::enter_let_body(&mut unique, name.clone(), renamed.clone(), body.clone());
    assert!(matches!(selected, Step::Eval(value) if identical(&value, &body)));
    assert_eq!(Rc::as_ptr(&unique.scope), unique_address);
    assert!(identical(unique.scope.get(&name).unwrap(), &renamed));
    crate::assert_value(unique.scope.get("map-entry").unwrap(), "two");

    let mut shared = machine(Rc::new(outer.clone()));
    let capture = Value::Closure(Rc::new(Closure {
        aot: Default::default(),
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        accumulator: None,
        parameters: Value::Nil,
        body: Value::Symbol(name.clone()),
        program: std::cell::OnceCell::new(),
        lexical: shared.scope.clone(),
    }));
    let shared_address = Rc::as_ptr(&shared.scope);
    Evaluator::enter_let_body(&mut shared, name.clone(), renamed.clone(), body.clone());
    assert_ne!(Rc::as_ptr(&shared.scope), shared_address);
    let returned = evaluator.call(capture.clone(), vec![], &Scope::default(), 0).unwrap();
    assert!(identical(&returned, &original));
    assert!(identical(shared.scope.get(&name).unwrap(), &renamed));
    let next_address = Rc::as_ptr(&shared.scope);
    Evaluator::enter_let_body(&mut shared, name.clone(), symbol("nested"), body.clone());
    assert_eq!(Rc::as_ptr(&shared.scope), next_address);
    crate::assert_value(shared.scope.get(&name).unwrap(), "nested");
    let returned = evaluator.call(capture, vec![], &Scope::default(), 0).unwrap();
    assert!(identical(&returned, &original));

    let mut weak_only = machine(Rc::new(outer));
    let old_scope = Rc::downgrade(&weak_only.scope);
    Evaluator::enter_let_body(&mut weak_only, name.clone(), renamed.clone(), body);
    assert!(old_scope.upgrade().is_none());
    assert!(identical(weak_only.scope.get(&name).unwrap(), &renamed));
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn image_let_preserves_live_transformer_on_aliased_image() {
    let read = |s| crate::Reader::new(s).read_one().unwrap();
    for registry_alias in [false, true] {
        let mut seed = Evaluator::for_stdin_document().unwrap();
        if registry_alias {
            let entry = Value::pair(symbol("host-expand-pattern-fn"), seed.globals["host-expand-pattern-fn"].clone());
            let registry = Value::pair(entry, seed.globals["bootstrap-primitives"].clone());
            seed.globals.insert("bootstrap-primitives".into(), registry.clone());
            seed.globals.insert("globe".into(), registry);
        } else {
            let descriptor = read("(lit static-mac (lit prim host-expand-pattern-fn))");
            let transformer_cell = pair_field(&pair_field(&descriptor, false).unwrap(), false).unwrap();
            seed.globals.insert("fn".into(), descriptor);
            seed.globals.insert("globe".into(), transformer_cell);
        }

        seed.globals.insert("review/restored-let".into(), read("(let x 'a 'authored)"));
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut e = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
        e.seal_trusted_bundled_dependencies();
        let mutable = e.globals["globe"].clone();
        let Value::Pair(ref pair) = mutable else { panic!() };
        assert!(!pair.compiled_syntax.get());
        let macro_result = read("(rbel-closure (p b) (quote (rbel-closure args (quote swapped))))");
        let transformer = e.runtime_form(macro_result).unwrap();
        let updated = if registry_alias {
            Value::pair(symbol("host-expand-pattern-fn"), transformer)
        } else { transformer };
        let epoch = e.compiler_dependencies();
        Primitive::Xar.call(&mut e, &[mutable, updated]).unwrap();
        assert_eq!(epoch, e.compiler_dependencies());

        let source = "((fn (x y) (quote authored)) 'a 'b)";
        let shared = read(source);
        let original = e.runtime_form(shared.clone()).unwrap();
        crate::assert_value(&original, "swapped");
        let exclusive = e.runtime_form(read(source)).unwrap();
        crate::assert_value(&exclusive, "swapped");

        // The direct-let rule also bypasses expansion of its generated fn.
        let restored = e.globals["review/restored-let"].clone();
        let actual = e.runtime_form(restored).unwrap();
        crate::assert_value(&actual, "swapped");
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn image_let_tracks_the_compiled_function_expander() {
    let mut seed = Evaluator::for_stdin_document().unwrap();
    let form = crate::Reader::new("(let trial-first 'a (quote authored))").read_one().unwrap();
    seed.globals.insert("review/restored-let".into(), form);
    let image = seed.encode_startup(&Value::Nil).unwrap();
    let mut e = Evaluator::restore_library(crate::source::Document::stdin().unwrap(), &image).unwrap();
    e.seal_trusted_bundled_dependencies();
    let form = e.globals["review/restored-let"].clone();
    let plan = e.image_let.take();
    let ordinary = e.runtime_form(form.clone()).unwrap();
    e.image_let = plan;
    let direct = e.runtime_form(form).unwrap();
    assert!(identical(&direct, &ordinary), "restored let must preserve compiled expansion");
}

#[cfg(all(test, rbel_startup_images))]
mod cursor_peer_order {
    use super::*;

    // A shared VM template reuses its primitive target at the same
    // expansion revision. Warm Id in the peer, then observe which primitive
    // runs in the evaluator whose own registry still has Join.
    fn observe(source: &str, expected: &str, peer_revision: u64) -> (u64, &'static str) {
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let template = e.runtime_form(read("(rbel-closure nil ((lit prim join) t nil))")).unwrap();
        let registry = Value::pair(Value::pair(symbol("join"), Value::Primitive(Primitive::Id)),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        for _ in 1..peer_revision {
            peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        let run = |vm: &mut Evaluator| vm.call(template.clone(), vec![], &Scope::default(), 0).unwrap();
        assert_eq!(e.expansion_revision, 0);
        assert_eq!(peer.expansion_revision, peer_revision);
        assert!(matches!(run(&mut peer), Value::Nil));
        let answer = e.evaluate_bel(read(source)).unwrap();
        crate::assert_value(&answer, expected);
        let revision = e.expansion_revision;
        let result = run(&mut e);
        let observed = if matches!(result, Value::Nil) { "nil" } else {
            crate::assert_value(&result, "(t)");
            "(t)"
        };
        (revision, observed)
    }

    #[test]
    fn order_while_peer() {
        for (items, expected, writes, peer) in [
            ("()", "nil", 0, 2),
            ("(a)", "(a)", 2, 2),
            ("(a b)", "(b a)", 4, 2),
            ("(a b)", "(b a)", 4, 4),
        ] {
            // An equivalent two-operand if keeps the control on the public path.
            let eval = |expr: &str| observe(&format!(
                "(bel/withs (xs '{items} out nil)
                   (while xs
                     (let (x rest) (list (bel/car xs) (bel/cdr xs))
                       (set out {expr})
                       (set xs rest)))
                   out)"
            ), expected, peer);
            let reference = eval("(if t (bel/join x out))");
            assert_eq!(reference.0, writes);
            assert_eq!(eval("(bel/join x out)"), reference, "items={items} peer={peer}");
        }
    }
}

#[cfg(test)]
mod vm_source_alias {
    use super::*;
    use crate::assert_value;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn invoke(e: &mut Evaluator, f: &Value) -> Value {
        e.call(f.clone(), vec![], &Scope::default(), 0).unwrap()
    }

    #[test]
    fn vm_source_alias_control_and_template_operands_follow_edits_and_restores() {
        for local in [false, true] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            for (body, path, edit, before, after) in [
                ("(rbel-host-call car '((old new)))", "d", "cdr", "old", "(new)"),
                ("(rbel-host-call car '((old new)))", "dd", "'((new))", "old", "new"),
                ("(rbel-branch t 'old 'new)", "d", "nil", "old", "new"),
                ("(rbel-branch t 'old 'unused)", "dd", "'new", "old", "new"),
                ("(rbel-branch nil 'unused 'old)", "ddd", "'new", "old", "new"),
                ("((lit prim join) 'old nil)", "d", "'new", "(old)", "(new)"),
                ("((lit prim join) 'old nil)", "dd", "'(new)", "(old)", "(old new)"),
                ("((lit prim join) 'old nil)", "add", "id", "(old)", "nil"),
                ("((lit prim join) ((lit prim join) 'old nil) nil)", "dad", "'new", "((old))", "((new))"),
                ("((lit prim join) ((lit prim join) 'old nil) nil)", "daadd", "id", "((old))", "(nil)"),
            ] {
                let body = read(body);
                let f = e.runtime_form(list([symbol("rbel-closure"), Value::Nil, body.clone()])).unwrap();
                assert!(matches!(&f, Value::Closure(c) if c.program.get().is_some()));
                let slot = path.bytes().fold(body, |p, c| pair_field(&p, c == b'a').unwrap());
                let original = pair_field(&slot, true).unwrap();
                assert_value(&invoke(&mut e, &f), before);
                for _ in 0..2 {
                    for (replacement, expected) in [(read(edit), after), (original.clone(), before)] {
                        let host = if local { &mut e } else { &mut peer };
                        host.runtime_call("xar", vec![slot.clone(), replacement]).unwrap();
                        assert_value(&invoke(&mut e, &f), expected);
                    }
                }
            }
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn vm_source_alias_ordinary_macro_uses_the_live_builder() {
        for interpreted in [false, true] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let Value::Closure(builder) = e.globals["bootstrap-or-form"].clone() else { unreachable!() };
            let source = builder.body.clone();
            let original = pair_field(&source, true).unwrap();
            if interpreted {
                e.short_circuit = None;
                let binding = proper_list(e.globals["or"].clone()).unwrap();
                let Value::Closure(transformer) = &binding[2] else { unreachable!() };
                transformer.aot.set(None);
                e.globals.insert("bootstrap-or-form".into(), Value::Closure(Rc::new(Closure {
                    aot: Default::default(), accumulator: None, program: Default::default(),
                    parameters: builder.parameters.clone(), body: source.clone(), lexical: builder.lexical.clone(),
                })));
            }
            let probe = |e: &mut Evaluator| e.runtime_form(read("(or nil 'fallback)")).unwrap();
            for _ in 0..3 { assert_value(&probe(&mut e), "fallback"); }
            peer.runtime_call("xar", vec![source.clone(), symbol("lit")]).unwrap();
            assert!(identical(&probe(&mut e), &source));
            let direct = e.runtime_call("bootstrap-or-form", vec![Value::Nil, read("(or 'fallback)")]).unwrap();
            assert!(identical(&direct, &source));
            peer.runtime_call("xar", vec![source, original]).unwrap();
            assert_value(&probe(&mut e), "fallback");
        }
    }

    #[test]
    fn vm_source_alias_equal_replacement_spine_can_change_again() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let f = e.runtime_form(read("(rbel-closure nil (rbel-branch t (lit . old) (lit . new)))")).unwrap();
        let Value::Closure(c) = &f else { unreachable!() };
        let tail = pair_field(&c.body, false).unwrap();
        let fresh = Value::pair(symbol("t"), pair_field(&tail, false).unwrap());
        peer.runtime_call("xdr", vec![c.body.clone(), fresh.clone()]).unwrap();
        assert_value(&invoke(&mut e, &f), "(lit . old)");
        peer.runtime_call("xar", vec![fresh, Value::Nil]).unwrap();
        assert_value(&invoke(&mut e, &f), "(lit . new)");
        peer.runtime_call("xdr", vec![c.body.clone(), c.body.clone()]).unwrap();
        let accepts_cycle = c.program.get().unwrap().matches_private_source(&c.body);
        peer.runtime_call("xdr", vec![c.body.clone(), tail]).unwrap();
        assert!(!accepts_cycle);
        assert_value(&invoke(&mut e, &f), "(lit . old)");
    }

    #[cfg(any(rbel_startup_images, rbel_startup_builder))]
    #[test]
    fn vm_source_alias_startup_omits_stale_program_and_rebuilds_current_one() {
        let mut e = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let mut peer = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let make = |e: &mut Evaluator| {
            e.runtime_form(read("(rbel-closure nil (rbel-branch t (lit . old) (lit . new)))")).unwrap()
        };
        let (changed, untouched) = (make(&mut e), make(&mut e));
        let Value::Closure(c) = &changed else { unreachable!() };
        peer.runtime_call("xar", vec![c.body.clone(), symbol("lit")]).unwrap();
        let image = e.encode_startup(&list([changed, untouched])).unwrap();
        let (mut restored, state) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let [changed, untouched] = fields(&state).unwrap();
        let (Value::Closure(c), Value::Closure(u)) = (&changed, &untouched) else { unreachable!() };
        assert!(c.program.get().is_none() && u.program.get().is_some());
        assert!(identical(&invoke(&mut restored, &changed), &c.body));
        assert_value(&invoke(&mut restored, &untouched), "(lit . old)");
        let test = pair_field(&u.body, false).unwrap();
        peer.runtime_call("xar", vec![test, Value::Nil]).unwrap();
        assert_value(&invoke(&mut restored, &untouched), "(lit . new)");
    }
}

#[path = "files.rs"]
mod files;

#[test]
fn scan_equal_borrowed_prefix_keeps_cursor_fuel_order_and_cycle_limits() {
    let seq = |n| list(std::iter::repeat_n(symbol("s"), n));
    for n in [7, 8, 9, 511] {
        let left = seq(n);
        assert_eq!(simple_equal(&left, &seq(n)), Some(true));
        assert_eq!(simple_equal(&left, &seq(n + 1)), Some(false));
    }
    assert_eq!(simple_equal(&seq(512), &seq(512)), None);
    let cycle = seq(1);
    let Value::Pair(cell) = &cycle else { unreachable!() };
    cell.borrow_mut().1 = cycle.clone();
    assert_eq!(simple_equal(&cycle, &cycle), None);
    let left = Value::pair(symbol("a"), cycle.clone());
    let right = Value::pair(symbol("b"), cycle.clone());
    assert_eq!(simple_equal(&left, &right), Some(false));
    cell.borrow_mut().1 = Value::Nil;
}

#[cfg(test)]
mod planner_text_contract {
    use super::*;
    // Force every reachable pair so the second scan takes the ordinary list path.
    fn materialized_scan<const TEXT: bool>(
        graph: &Value,
        limit: Option<usize>,
        seen: &mut ScanMarks,
    ) -> bool {
        let mut pending = vec![graph.clone()];
        let mut visited = ScanMarks::default();
        while let Some(Value::Pair(pair)) = pending.pop() {
            if !visited.visit(&pair) {
                continue;
            }
            let (head, tail) = &*pair.borrow();
            for part in [head, tail] {
                if matches!(part, Value::Pair(_)) {
                    pending.push(part.clone());
                }
            }
        }
        drop(visited);
        compact_scan::<TEXT>(graph, limit, seen)
    }

    fn number() -> Value {
        crate::eval::integer_from_digits("12345")
    }

    fn compare<const TEXT: bool>(graph: &Value, limit: Option<usize>) -> bool {
        let got = compact_scan::<TEXT>(graph, limit, &mut ScanMarks::default());
        let want = materialized_scan::<TEXT>(graph, limit, &mut ScanMarks::default());
        assert_eq!(got, want, "text={TEXT} limit={limit:?}");
        got
    }

    #[test]
    fn unicode_counts_scalars_and_outer_argument_at_budget() {
        for c in ['x', 'é', '日', '🙂', '\u{301}', '\0'] {
            for n in [
                255usize, 256, 257, 510, 511, 512, 513, 1023, 1024, 1025, 4097,
            ] {
                let raw = c.to_string().repeat(n);
                for limit in [0, 1, COMPACT_LIMIT, n - 1, n, n + 1, n + 2, usize::MAX] {
                    let text = text_value(&raw);
                    let args = list([text.clone()]);
                    let expected = n + 1 > limit;
                    assert_eq!(
                        compact_scan::<false>(&args, Some(limit), &mut ScanMarks::default()),
                        expected
                    );
                    assert_eq!(
                        compact_scan::<true>(&args, Some(limit), &mut ScanMarks::default()),
                        expected
                    );
                    assert_eq!(text.unforced_text().is_some(), raw.len() >= 1024);
                    assert_eq!(compare::<true>(&args, Some(limit)), expected);
                    assert_eq!(compare::<false>(&args, Some(limit)), expected);
                }
            }
        }
    }

    #[test]
    fn identities_shared_spines_and_alias_edits() {
        let source = "🙂".repeat(511);
        let x = text_value(&source);
        let alias = x.clone();
        let distinct = text_value(&source);
        assert!(identical(&x, &alias) && !identical(&x, &distinct));
        let shared = Value::pair(x.clone(), alias.clone());
        let separate = Value::pair(x.clone(), distinct.clone());
        assert!(!contains_compact_candidate(&shared));
        assert!(contains_compact_candidate(&separate));
        assert!(x.unforced_text().is_some() && distinct.unforced_text().is_some());
        assert!(!compare::<false>(&shared, Some(512)));
        assert!(compare::<false>(&separate, Some(512)));
        let Value::Pair(root) = &alias else {
            unreachable!()
        };
        let tail = root.borrow().1.clone();
        let Value::Pair(child) = &tail else {
            unreachable!()
        };
        assert!(identical(&tail, &root.borrow().1));
        let two = list([x.clone(), tail.clone()]);
        assert!(!compare::<false>(&two, Some(513)));
        assert!(compare::<false>(&two, Some(512)));
        child.borrow_mut().0 = number();
        assert!(compare::<false>(&two, None));
        assert!(contains_compact_candidate_for_full_traversal(&x));
        child.borrow_mut().0 = Value::Character('Ω');
        assert!(!compare::<false>(&two, None));
        assert_eq!(
            crate::document_repl::bel_text(x.clone()).unwrap(),
            format!("🙂Ω{}", "🙂".repeat(509))
        );
        assert_eq!(crate::document_repl::bel_text(distinct).unwrap(), source);
        assert!(identical(&x, &alias) && x.unforced_text().is_none());
    }

    #[test]
    fn mixed_cyclic_and_unary_inputs() {
        let x = text_value(&"a".repeat(8192));
        for args in [list([number(), x.clone()]), list([x.clone(), number()])] {
            assert!(compare::<false>(&args, None));
        }
        let y = text_value(&"🙂".repeat(256));
        let cycle = Value::pair(y.clone(), Value::Nil);
        let Value::Pair(node) = &cycle else {
            unreachable!()
        };
        node.borrow_mut().1 = cycle.clone();
        assert!(!contains_compact_candidate_for_full_traversal(&cycle));
        assert!(y.unforced_text().is_some());
        assert!(!compare::<false>(&cycle, Some(257)));
        assert!(compare::<false>(&cycle, Some(256)));
        node.borrow_mut().0 = number();
        assert!(compare::<false>(&cycle, None));
        node.borrow_mut().1 = Value::Nil;
        for n in [UNARY_LIMIT, UNARY_LIMIT + 1] {
            let args = Value::list((0..n).map(|_| symbol("t")), text_value(&"日".repeat(400)));
            assert_eq!(compare::<false>(&args, Some(400)), n > UNARY_LIMIT);
        }
    }

    #[test]
    fn non_http_map_and_full_scan_materializations() {
        let rows: Vec<_> = (0..32).map(|_| text_value(&"日🙂a".repeat(1024))).collect();
        let graph = list(rows.clone());
        let arguments = list([symbol("f"), graph.clone()]);
        assert!(!map_inputs_may_contain_compact(&arguments));
        assert!(!contains_compact_candidate_for_full_traversal(&graph));
        let forced = || rows.iter().filter(|x| x.unforced_text().is_none()).count();
        assert_eq!(forced(), 0);
        assert!(!materialized_scan::<false>(
            &graph,
            None,
            &mut ScanMarks::default()
        ));
        assert_eq!(forced(), 32);
        let input = text_value(&"x".repeat(128 * 1024));
        let wrapped = list([input.clone()]);
        assert!(contains_compact_candidate(&wrapped));
        assert!(input.unforced_text().is_some());
        assert!(materialized_scan::<false>(
            &wrapped,
            Some(COMPACT_LIMIT),
            &mut ScanMarks::default()
        ));
        assert!(input.unforced_text().is_none());
    }
}
