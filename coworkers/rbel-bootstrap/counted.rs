//! Advance checked calls of verified generated recurrences.
//! Retain the terminal activation, and any pending constructors, in the VM.
use super::*;
use super::super::{Closure, Continuation, ControlForm, Frame, Machine};

#[cfg(test)]
thread_local! {
    pub(in crate::eval) static INITIAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static BYPASS_INITIAL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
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

// A tail call under a selector guard can re-read the same input. Accept
// only a literal whose normal registry lookup already found the requested
// primitive. Cold and displaced entries still run through resolve_primitive.
fn selected_field(e: &Evaluator, expression: &Value, parameter: &Value) -> Option<Primitive> {
    let [call, input] = plain(expression)?;
    if !identical(&input, parameter) { return None; }
    let [tag, kind, Value::Symbol(name)] = plain(&call)? else { return None };
    if !named(&tag, "lit") || !named(&kind, "prim") { return None; }
    match (name.as_ref(), e.primitive_resolution.1.get(&name)?) {
        ("car", Value::Primitive(Primitive::Car)) => Some(Primitive::Car),
        ("cdr", Value::Primitive(Primitive::Cdr)) => Some(Primitive::Cdr),
        _ => None,
    }
}

// The public compiler passes the generated target as its own first
// argument. Both the guard and the tail update have to read exactly the
// same field. No binding, callback or event can occur between the two.
#[inline(never)]
pub(in crate::eval::base) fn advance_selected_tail(
    e: &Evaluator, f: &Rc<Closure>, args: &mut [Value], depth: usize,
) -> Option<usize> {
    let [Value::Closure(owner), data] = args else { return None };
    let Value::Pair(root) = data else { return None };
    if depth >= 1700 || !Rc::ptr_eq(f, owner) || !e.compiled_character_check
        || f.accumulator.is_some() || f.aot.get().is_some()
        || !e.stable_embedded_printer_spelling() || !e.library_definitions_current()
        || !e.private_controls_current() || e.primitive_resolution.0 != e.expansion_revision
        || e.trace.is_some() || super::super::function_observer::active()
    { return None; }

    let [target, parameter @ Value::Symbol(_)] = fixed_fields(&f.parameters)? else { return None };
    if !named(&target, "rbel-compiled-self") || identical(&target, &parameter) { return None; }
    let program = f.program.get()?;
    let ControlForm::Branch { test, yes, no } = &program.form else { return None };
    let [branch, guard, repeat, terminal] = plain(&f.body)?;
    if program.revision != e.syntax_revision || !named(&branch, "rbel-branch")
        || !identical(test, &guard) || !identical(yes, &repeat) || !identical(no, &terminal)
    { return None; }
    let [operator, receiver, next] = plain(&repeat)?;
    if !identical(&operator, &target) || !identical(&receiver, &target) { return None; }
    let selector = selected_field(e, &guard, &parameter)?;
    if selector != selected_field(e, &next, &parameter)? { return None; }

    // Commit only after a complete bounded walk to the terminal input.
    // The original activation still evaluates its test and the entire
    // uninspected exit arm, using the live pair and real continuation.
    let mut cursor = root.clone();
    for steps in 0..=512 {
        let field = {
            let pair = cursor.borrow();
            if selector == Primitive::Car { pair.0.clone() } else { pair.1.clone() }
        };
        match field {
            Value::Pair(next) => cursor = next,
            Value::Nil if steps >= 2 => {
                *data = Value::Pair(cursor);
                #[cfg(test)]
                SELECTED_TAIL.set(SELECTED_TAIL.get() + steps);
                return Some(steps);
            }
            _ => return None,
        }
    }
    None
}

#[cfg(test)]
thread_local! {
    static SELECTED_TAIL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn helper(e: &Evaluator, target: Value, name: &str, arity: usize) -> Option<()> {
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

fn parts(
    e: &Evaluator, body: &Value, count: &Value, data: &Value,
    read: &mut impl FnMut(&Value, bool) -> Option<Value>,
) -> Option<Value> {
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
    helper(e, read(&equal, false)?, "rbel/countdown-equal", 2)?;
    if !identical(&n,count) || whole_length(&read(&comparison, true)?, 0)? != 0 { return None; }
    let [empty, xs] = plain(&rest)?;
    if !identical(&xs,data) { return None; }
    helper(e, read(&empty, false)?, "no", 1)?;
    Some(positive)
}

fn operation(
    e: &Evaluator, f: &Closure, mut read: impl FnMut(&Value, bool) -> Option<Value>,
) -> Option<(usize, Value)> {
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
    let selected = parts(e,&body,&count,&data,&mut read)?;
    let [join, head, recurse] = plain(&selected)?;
    let callable = read(&join, false)?;
    let [target, owner, next, tail] = plain(&recurse)?;
    let [car, source] = plain(&head)?;
    let [cdr, items] = plain(&tail)?;
    let [step, n, stride] = plain(&next)?;
    if !identical(&target,&self_name) || !identical(&owner,&self_name) || !identical(&n,&count)
        || !identical(&source,&data) || !identical(&items,&data)
        || !matches!(read(&car, false)?,Value::Primitive(Primitive::Car))
    { return None; }
    helper(e, read(&step, false)?, "rbel/countdown-step", 2)?;
    let size = whole_length(&read(&stride, true)?,64)?;
    if !matches!(read(&cdr, false)?,Value::Primitive(Primitive::Cdr)) { return None; }
    (size != 0).then_some((size, callable))
}


// In a speculative region the real leading call has already evaluated its
// initial counter. On entry to its generated loop we can also link the first
// two iterations if every selected quote is a distinct cold site. Mixed or
// displaced states wait for the usual warm interior proof.
struct Initial {
    constructor: Rc<ConstructorSites>,
    descriptor: Value,
    sites: Vec<(Rc<crate::Pair>,Value,bool)>,
}

impl Initial {
    fn prepare(e: &Evaluator, machine: &Machine) -> Option<Self> {
        #[cfg(test)] if BYPASS_INITIAL.get() { return None; }
        if !machine.frames.is_empty() || e.library.expansion_history.is_none()
            || !e.stable_embedded_printer_spelling() || e.trace.is_some()
        { return None; }
        let descriptor = e.globals.get("quote")?.clone();
        let constructor = literal_constructor(e, &descriptor, machine.depth)?;
        let (_, expected) = constructor.targets.iter()
            .find(|(key, _)| named(key, "bootstrap-expand-quote"))?;
        if !identical(expected, e.primitive_resolution.1.get("bootstrap-expand-quote")?) {
            return None;
        }
        Some(Self { constructor, descriptor, sites: Vec::with_capacity(8) })
    }

    fn read(&mut self, e: &Evaluator, form: &Value, argument: bool) -> Option<Value> {
        let Value::Pair(site) = form else { return None };
        let [name, literal] = fixed_fields(form)?;
        if !named(&name, "quote") || self.sites.iter().any(|(s,_,_)| Rc::ptr_eq(s,site))
            || site.host_expansion.borrow().as_ref().is_some_and(|x| x.revision == e.expansion_revision)
        { return None; }
        self.sites.push((site.clone(), literal.clone(), argument));
        Some(literal)
    }

    fn publish(self, e: &mut Evaluator, scope: &Scope, machine: &mut Machine) -> Result<()> {
        // Use the two primitive keys already resolved by the
        // leading call. Neither changes during this non-reentrant sequence.
        for (site, raw, _) in &self.sites {
            let frame = Continuation::Expansion {
                syntax: site.clone(), callable: self.descriptor.clone(),
                starting_revision: e.expansion_revision,
            };
            let form = self.constructor.site_literal(e, site, &self.descriptor, raw);
            let _ = e.resume(machine, frame, form)?;
        }
        // Only the second evaluation in argument position resolves an
        // immediate target. Keep both fills in the original undo journal.
        for (site, _, argument) in self.sites {
            if argument {
                e.try_immediate_expansion(&Value::Pair(site), scope, &mut None)?
                    .ok_or("rbel-region-declined")?;
            }
        }
        #[cfg(test)] INITIAL.set(INITIAL.get() + 1);
        Ok(())
    }
}

struct Advance {
    digits: Value,
    tail: Value,
    saved: Vec<Value>,
    callable: Value,
    first: Option<Initial>,
}

fn prepare(
    e: &Evaluator, f: &Rc<Closure>, args: &[Value], machine: &Machine,
) -> Option<Advance> {
    let [Value::Closure(owner), start, data] = args else { return None };
    if !Rc::ptr_eq(f,owner) || !matches!(data,Value::Pair(_)) { return None; }
    let [mut digits @ Value::Pair(_)] = fixed_fields(start)? else { return None };
    if !e.trusted_printer_image || !e.private_controls_current() || !e.trusted_bundled_dependencies_current()
        || !e.library_definitions_current() || super::super::function_observer::active()
        || e.primitive_resolution.0 != e.expansion_revision
        || !matches!(e.primitive_resolution.1.get("cdr"),Some(Value::Primitive(Primitive::Cdr)))
    { return None; }
    let (step, callable, first) = if let Some(frame) = machine.frames.last() {
        let Continuation::Arguments { callable, operands, index:1 } = &frame.continuation else { return None };
        if operands.len() != 2 || !matches!(&operands[1],Value::Nil) { return None; }
        constructor(e,callable)?;
        let (step, actual) = operation(e, f, |form,arg| quoted(e,form,arg))?;
        if !identical(callable,&actual) { return None; }
        (step, actual, None)
    } else {
        let mut plan = Initial::prepare(e, machine)?;
        let (step, actual) = operation(e, f, |form,arg| plan.read(e,form,arg))?;
        constructor(e,&actual)?;
        (step, actual, Some(plan))
    };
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
    Some(Advance{digits, tail, saved, callable, first})
}

pub(in crate::eval::base) fn enter(
    e: &mut Evaluator, f: &Rc<Closure>, args: &mut [Value], machine: &mut Machine,
) -> Result<()> {
    let Some(Advance {digits, tail, saved, callable, first}) = prepare(e, f, args, machine)
        else { return Ok(()) };
    if let Some(initial) = first { initial.publish(e, &f.lexical, machine)?; }
    #[cfg(test)] {
        RUNS.set(RUNS.get() + 1);
        STEPS.set(STEPS.get() + saved.len());
    }
    args[1] = list([digits]);
    args[2] = tail;
    let depth = machine.depth;
    machine.depth += saved.len();
    machine.frames.push(Frame { continuation: Continuation::Construct(callable, saved),
        scope:machine.scope.clone(), depth });
    Ok(())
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

#[cfg(test)]
mod selected_tail_tests {
    use super::*;

    fn read(source: &str) -> Value { crate::Reader::new(source).read_one().unwrap() }

    fn ready() -> Option<Evaluator> {
        if PUBLIC_PLAN.is_none() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return None; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.protect_bundled_compiler();
        Some(e)
    }

    #[test]
    fn selected_tail_keeps_the_true_terminal_pair_and_observes_rebinding() {
        for selector in ["cdr", "car"] {
            let Some(mut e) = ready() else { return };
            let definition = format!("(def descend (tree) (if ({selector} tree)
                                    (descend ({selector} tree)) tree))");
            e.evaluate_bel(read(&definition)).unwrap();
            let terminal = if selector == "cdr" { read("(end)") } else { read("(nil end)") };
            let mut path = terminal.clone();
            for _ in 0..5 {
                path = if selector == "cdr" { Value::pair(symbol("node"), path) }
                    else { Value::pair(path, Value::Nil) };
            }
            let call = list([symbol("descend"), list([symbol("quote"), path.clone()])]);
            assert!(identical(&e.evaluate_bel(call.clone()).unwrap(), &terminal));
            SELECTED_TAIL.set(0);
            assert!(identical(&e.evaluate_bel(call.clone()).unwrap(), &terminal));
            assert_eq!(SELECTED_TAIL.get(), 5, "{selector}");
            let new = if selector == "cdr" { read("(new)") } else { read("(nil new)") };
            let edit = if selector == "cdr" { "xdr" } else { "xar" };
            e.runtime_call(edit, vec![path, new.clone()]).unwrap();
            assert!(identical(&e.evaluate_bel(call.clone()).unwrap(), &new));
            e.evaluate_bel(read("(def descend (tree) 'changed)")).unwrap();
            crate::assert_value(&e.evaluate_bel(call).unwrap(), "changed");
        }
    }

    fn owner(e: &mut Evaluator, terminal: &str) -> Rc<Closure> {
        let source = format!("(rbel-closure (rbel-compiled-self ys)
            (rbel-branch ((lit prim cdr) ys)
             (rbel-compiled-self rbel-compiled-self ((lit prim cdr) ys)) {terminal}))");
        let Value::Closure(f) = e.runtime_form(read(&source)).unwrap() else { unreachable!() };
        f
    }

    #[test]
    fn selected_tail_preserves_a_cold_first_visit_and_actual_exit() {
        let Some(mut e) = ready() else { return };
        let f = owner(&mut e, "(xar ys (lit . changed))");
        let path = read("(a b c d e)");
        let mut end = path.clone();
        for _ in 0..4 { end = cdr(&end).unwrap(); }
        e.primitive_resolution.1.remove("cdr");
        e.compiled_character_check = true;
        let before = e.expansion_revision;
        SELECTED_TAIL.set(0);
        let value = e.call(Value::Closure(f.clone()), vec![Value::Closure(f), path.clone()],
            &Scope::default(), 0).unwrap();
        assert_eq!(SELECTED_TAIL.get(), 3);
        assert_eq!(e.expansion_revision, before + 1);
        assert!(identical(&value, &car(&end).unwrap()));
        crate::assert_value(&path, "(a b c d (lit . changed))");
    }

    #[test]
    fn selected_tail_declines_displaced_owners_targets_and_live_source_edits() {
        let Some(mut e) = ready() else { return };
        let f = owner(&mut e, "ys");
        let other = owner(&mut e, "ys");
        let path = read("(a b c d)");
        let attempt = |e: &Evaluator, receiver: &Rc<Closure>, input: Value, depth: usize| {
            let mut args = [Value::Closure(receiver.clone()), input.clone()];
            let count = advance_selected_tail(e, &f, &mut args, depth);
            if count.is_none() { assert!(identical(&input, &args[1])); }
            count
        };
        e.compiled_character_check = true;
        e.primitive_resolution.0 = e.expansion_revision;
        e.primitive_resolution.1.remove("cdr");
        assert_eq!(attempt(&e, &f, path.clone(), 0), None);
        e.primitive_resolution.1.insert("cdr".into(), Value::Primitive(Primitive::Car));
        assert_eq!(attempt(&e, &f, path.clone(), 0), None);
        e.primitive_resolution.1.insert("cdr".into(), Value::Primitive(Primitive::Cdr));
        assert_eq!(attempt(&e, &f, path.clone(), 0), Some(3));
        assert_eq!(attempt(&e, &other, path.clone(), 0), None);
        assert_eq!(attempt(&e, &f, path.clone(), 1700), None);
        assert_eq!(attempt(&e, &f, read("(a b c . bad)"), 0), None);
        let cycle = read("(x)");
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        assert_eq!(attempt(&e, &f, cycle.clone(), 0), None);
        cell.borrow_mut().1 = Value::Nil;
        e.primitive_resolution.0 = e.expansion_revision + 1;
        assert_eq!(attempt(&e, &f, path.clone(), 0), None);
        e.primitive_resolution.0 = e.expansion_revision;
        let [_, _, repeat, _] = fixed_fields(&f.body).unwrap();
        let [_, _, next] = fixed_fields(&repeat).unwrap();
        let [operator, _] = fixed_fields(&next).unwrap();
        let field = cdr(&cdr(&operator).unwrap()).unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![field, symbol("car")]).unwrap();
        assert_eq!(attempt(&e, &f, path, 0), None);
    }
}
