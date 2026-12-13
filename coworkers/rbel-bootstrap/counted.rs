//! Skip only interior calls in a checked, non-tail constructor recurrence.
//! One actual caller has already entered every operation we intend to skip.
//! Leave both the terminal call and that first constructor in the VM.
use super::*;
use super::super::{Closure, Continuation, ControlForm, Frame, Machine};

#[cfg(test)]
thread_local! {
    pub(in crate::eval) static RUNS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(in crate::eval) static STEPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn plain<const N: usize>(form: &Value) -> Option<[Value; N]> {
    let Value::Pair(site) = form else { return None };
    if site.host_expansion.borrow().is_some() { return None; }
    fixed_fields(form)
}

// An operator quote calls the current cdr resolution. A literal in operand
// position can additionally leave an immediate target behind. Do not skip
// the first traversal of either path or trust revision equality in isolation.
fn quoted(e: &Evaluator, form: &Value, argument: bool) -> Option<Value> {
    let Value::Pair(site) = form else { return None };
    let [name, original] = fixed_fields(form)?;
    if !named(&name, "quote") || !site.stable_expansion_shape.get() { return None; }
    let cache = site.host_expansion.borrow();
    let expansion = cache.as_ref()?;
    if expansion.revision != e.expansion_revision
        || !identical(&expansion.callable, e.globals.get("quote")?) { return None; }
    let call = expansion.immediate_call.as_ref()?;
    if call.name.as_ref() != "cdr" || (argument && call.target.get() != Some(Primitive::Cdr)) { return None; }
    let Value::Pair(operand) = &call.operand else { return None };
    let operand = operand.borrow();
    (named(&operand.0, "lit") && identical(&operand.1, &original)).then_some(original)
}

fn helper(e: &Evaluator, form: &Value, name: &str, arity: usize) -> Option<()> {
    let target = quoted(e, form, false)?;
    let Value::Closure(f) = &target else { return None };
    if !identical(&target, e.globals.get(name)?) { return None; }
    (f.aot.for_evaluator(e)?.arity == (arity, arity)).then_some(())
}

fn constructor(e: &Evaluator, selected: &Value) -> Option<()> {
    if matches!(selected, Value::Primitive(Primitive::Join)) { return Some(()); }
    // Rest binding of exactly two operands followed by a binary right
    // fold of primitive join, with no other lexical reads or calls.
    let Value::Closure(f) = selected else { return None };
    let Value::Symbol(items) = &f.parameters else { return None };
    let [reduce, combine, rest] = plain(&f.body)?;
    if !named(&reduce, "reduce") || !named(&combine, "join") || !named(&rest,items)
        || matches!(items.as_ref(), "reduce" | "join") || f.lexical.get("reduce").is_some()
        || f.lexical.get("join").is_some() || f.accumulator.is_some() || f.program.get().is_some()
        || f.aot.get().is_some() || !matches!(e.globals.get("join"),Some(Value::Primitive(Primitive::Join)))
    { return None; }
    let Value::Closure(reducer) = e.globals.get("reduce")? else { return None };
    (reducer.aot.for_evaluator(e)?.arity == (2,2)).then_some(())
}

fn parts(e: &Evaluator, body: &Value, count: &Value, data: &Value) -> Option<Value> {
    let [tag, test, _, positive] = plain(body)?;
    if !named(&tag,"rbel-branch") { return None; }
    let [lambda, argument] = plain(&test)?;
    let [closure, params, combine] = plain(&lambda)?;
    let [discard] = fixed_fields(&params)?;
    // Compiling the discard closure marks this branch's syntax. Confirm
    // that one real invocation already installed each of those marks.
    let mut spine = combine.clone();
    for _ in 0..4 {
        let Value::Pair(cell) = spine else { return None };
        if !cell.compiled_syntax.get() { return None; }
        spine = cell.borrow().1.clone();
    }
    let [branch, guard, yes, rest] = plain(&combine)?;
    if !named(&closure,"rbel-closure") || !named(&discard, "rbel-compiled-discard")
        || !named(&branch,"rbel-branch") || !identical(&guard,&discard) || !identical(&yes,&discard)
        || identical(&discard, data) { return None; }
    let [equal, n, comparison] = plain(&argument)?;
    if !identical(&n,count) || whole_length(&quoted(e, &comparison, true)?, 0)? != 0 { return None; }
    helper(e,&equal,"rbel/countdown-equal",2)?;
    let [empty, xs] = plain(&rest)?;
    if !identical(&xs,data) { return None; }
    helper(e,&empty,"no",1)?;
    Some(positive)
}

fn step_size(e: &Evaluator, f: &Closure, operation: &Value) -> Option<usize> {
    let [self_name, count @ Value::Symbol(_), data @ Value::Symbol(_)] = fixed_fields(&f.parameters)? else { return None };
    if !named(&self_name,"rbel-compiled-self") || identical(&count,&data)
        || [&count,&data].iter().any(|name| identical(name,&self_name)
            || matches!(name,Value::Symbol(tag) if matches!(tag.as_ref(),
                "quote"|"rbel-branch"|"rbel-closure"|"lit"|"t"|"nil")))
        || f.lexical.get("quote").is_some() || f.aot.get().is_some() || f.accumulator.is_some()
    { return None; }
    let [tag, check, body, failure] = plain(&f.body)?;
    let program = f.program.get()?;
    let ControlForm::Branch {test,yes,no} = &program.form else { return None };
    if !named(&tag,"rbel-branch") || !identical(&check,&count) || program.revision != e.syntax_revision
        || !identical(test,&count) || !identical(yes,&body) || !identical(no,&failure) { return None; }
    let selected = parts(e,&body,&count,&data)?;
    let [join, head, recurse] = plain(&selected)?;
    if !identical(&quoted(e,&join,false)?,operation) { return None; }
    let [target, owner, next, tail] = plain(&recurse)?;
    let [car, source] = plain(&head)?;
    let [cdr, items] = plain(&tail)?;
    let [step, n, stride] = plain(&next)?;
    if !identical(&target,&self_name) || !identical(&owner,&self_name) || !identical(&n,&count)
        || !identical(&source,&data) || !identical(&items,&data)
        || !matches!(quoted(e,&car,false)?,Value::Primitive(Primitive::Car))
        || !matches!(quoted(e,&cdr,false)?,Value::Primitive(Primitive::Cdr))
    { return None; }
    helper(e,&step,"rbel/countdown-step",2)?;
    let size = whole_length(&quoted(e,&stride,true)?,64)?;
    (size != 0).then_some(size)
}

pub(in crate::eval::base) fn enter(
    e: &Evaluator, f: &Rc<Closure>, args: &mut [Value], machine: &mut Machine,
) -> Option<()> {
    let [Value::Closure(owner), start, data] = args else { return None };
    if !Rc::ptr_eq(f,owner) || !matches!(data,Value::Pair(_)) { return None; }
    let [mut digits @ Value::Pair(_)] = fixed_fields(start)? else { return None };
    let Frame {continuation: Continuation::Arguments {callable,operands,index:1},..}
        = machine.frames.last()? else { return None };
    if operands.len() != 2 || !matches!(&operands[1],Value::Nil)
        || !e.trusted_printer_image || !e.private_controls_current() || !e.trusted_bundled_dependencies_current()
        || !e.library_definitions_current() || super::super::function_observer::active()
        || e.primitive_resolution.0 != e.expansion_revision
        || !matches!(e.primitive_resolution.1.get("cdr"),Some(Value::Primitive(Primitive::Cdr)))
    { return None; }
    constructor(e,callable)?;
    let step = step_size(e,f,callable)?;
    let mut tail = data.clone();
    let mut saved = Vec::new();
    while !matches!(digits,Value::Nil) && !matches!(tail,Value::Nil) {
        if saved.len() == 256 || machine.depth + saved.len() >= 1700 { return None; }
        for _ in 0..step {
            let Value::Pair(cell) = digits else { return None };
            let fields = cell.borrow();
            if !named(&fields.0,"t") { return None; }
            digits = fields.1.clone();
        }
        let Value::Pair(row) = tail else { return None };
        let row = row.borrow();
        saved.push(row.0.clone());
        tail = row.1.clone();
    }
    // Execute the original terminal branch under the original count and
    // input slots. Even a quoted nil can acquire a different live expansion.
    if saved.len() < 2 { return None; }
    #[cfg(test)] {
        RUNS.set(RUNS.get() + 1);
        STEPS.set(STEPS.get() + saved.len());
    }
    *start = list([digits]);
    *data = tail;
    let depth = machine.depth;
    machine.depth += saved.len();
    machine.frames.push(Frame { continuation: Continuation::Construct(callable.clone(), saved),
        scope:machine.scope.clone(), depth });
    Some(())
}

// The terminal can install new bindings or start observing calls. Each
// pending argument already has its actual constructor and its first value.
// Leave these calls to the VM if the original fold proof no longer holds.
pub(in crate::eval::base) fn finish(
    e: &Evaluator, machine: &mut Machine, callable: Value, heads: Vec<Value>, result: Value,
) -> Step {
    if e.private_controls_current() && e.trusted_bundled_dependencies_current()
        && e.library_definitions_current() && !super::super::function_observer::active()
        && constructor(e, &callable).is_some()
    {
        return Step::Done(Value::list(heads.into_iter(), result));
    }
    for head in heads {
        machine.frames.push(Frame {
            continuation: Continuation::Arguments {
                callable: callable.clone(), operands: vec![head, Value::Nil], index: 1,
            },
            scope: machine.scope.clone(), depth: machine.depth,
        });
        machine.depth += 1;
    }
    Step::Done(result)
}

#[cfg(test)]
#[test]
fn counted_constructor_restores_actual_pending_operators_on_rebinding() {
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut e = Evaluator::for_stdin_document().unwrap();
    let constructor = e.globals["cons"].clone();
    let mut machine = Machine { frames: Vec::new(), operand_buffers: None, scope: Rc::default(), depth: 0 };
    let changed = crate::Reader::new("(rbel-closure (f xs) (car xs))").read_one().unwrap();
    let reducer = e.runtime_form(changed).unwrap();
    e.runtime_call("rbel-bind", vec![symbol("reduce"), reducer]).unwrap();
    let action = finish(&e, &mut machine, constructor, vec![symbol("outer"), symbol("inner")], Value::Nil);
    assert_eq!((machine.frames.len(), machine.depth), (2,2));
    let answer = e.run_machine(action, machine).unwrap();
    assert!(named(&answer, "outer"));
}
