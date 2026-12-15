//! The source compiler recognized a conditional returning its current
//! suffix, otherwise tail-recurring on its cdr. Compile the actual callback
//! into a predicate over one live head. A decline leaves every frame intact.
use super::*;

#[cfg(test)]
thread_local! {
    pub(super) static TRACKED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static VISITS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static TESTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LOOPS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

fn ordinary(form: &Value) -> Option<()> {
    let Value::Pair(pair) = form else { return None };
    pair.host_expansion.borrow().is_none().then_some(())
}

#[derive(Clone, Copy)]
enum Selector { Item, Head }

enum Comparison { Identity, Atoms, Structural }

struct Predicate {
    key: Value,
    selector: Selector,
    comparison: Comparison,
}

impl Predicate {
    fn compile(e: &Evaluator, f: &super::super::Closure, equality: Native) -> Option<Self> {
        if f.program.get().is_some() || f.aot.get().is_some() || f.accumulator.is_some() {
            return None;
        }
        let [Value::Symbol(item)] = fixed_fields(&f.parameters)? else { return None };
        ordinary(&f.body)?;
        let [Value::Symbol(op), left, Value::Symbol(right)] = fixed_fields(&f.body)? else { return None };
        // Names that could be control forms are not ordinary applications.
        if op == item || right == item || op.as_ref() == "lit" || op.starts_with("rbel-") {
            return None;
        }
        let selector = if named(&left, &item) {
            Selector::Item
        } else {
            ordinary(&left)?;
            let [Value::Symbol(name), arg] = fixed_fields(&left)? else { return None };
            if name.as_ref() != "car" || name == item || !named(&arg, &item)
                || !matches!(f.lexical.get(&name).or_else(|| e.globals.get(&name)),
                    Some(Value::Primitive(Primitive::Car)))
            { return None; }
            Selector::Head
        };
        // Resolve both captures again on every call.
        let key = f.lexical.get(&right)?.clone();
        let comparison = match f.lexical.get(&op)? {
            Value::Primitive(Primitive::CompactEqual) => Comparison::Structural,
            Value::Primitive(Primitive::Id) => Comparison::Identity,
            Value::Closure(compare) => {
                let plan = compare.aot.for_evaluator(e)?;
                if compare.accumulator.is_some() || plan.arity != (2, 2)
                    || !std::ptr::fn_addr_eq(plan.code, equality) || !atom(&key)
                { return None; }
                Comparison::Atoms
            }
            _ => return None,
        };
        Some(Self { key, comparison, selector })
    }

    fn test(&self, e: &Evaluator, item: &Value) -> Option<bool> {
        let head;
        let value = match self.selector {
            Selector::Item => item,
            Selector::Head => match item {
                Value::Nil => item,
                Value::Pair(pair) => { head = pair.borrow(); &head.0 }
                _ => return None,
            },
        };
        match self.comparison {
            Comparison::Structural => super::super::scan_equal(value, &self.key, &mut e.library.unary_lengths.borrow_mut()),
            Comparison::Atoms if !atom(value) => None,
            _ => Some(identical(value, &self.key)),
        }
    }
}

fn atom(value: &Value) -> bool {
    matches!(value, Value::Nil | Value::Symbol(_) | Value::Character(_))
}

// This lowering reads both its comparator and the comparison key from
// the actual callback's captures. Leave a closed callback to the original
// native entry without walking the scan's caller and control guards.
#[inline]
pub(super) fn has_captures(args: &[Value]) -> bool {
    let [Value::Closure(callback), Value::Pair(_)] = args else { return false };
    let scope = &callback.lexical;
    scope.local_pair.iter().any(Option::is_some) || !scope.other_locals.is_empty()
}

#[inline(never)]
pub(super) fn run(
    e: &Evaluator, target: &Rc<super::super::Closure>, args: &[Value], equality: Native,
) -> Option<Value> {
    let [Value::Closure(callback), items @ Value::Pair(_)] = args else { return None };
    if !e.trusted_bundled_dependencies_current() || !e.library_definitions_current()
        || !e.private_controls_current() || e.trace.is_some() || e.compiled_character_check
        || super::super::function_observer::active()
        || !matches!(e.globals.get("some"), Some(Value::Closure(c)) if Rc::ptr_eq(c, target))
    { return None; }
    let predicate = Predicate::compile(e, callback, equality)?;
    // A cold branch may fill shared syntax. Let it run normally and
    // reconsider the suffix at the next real tail call.
    let Value::Pair(site) = &target.body else { return None };
    let cache = site.host_expansion.borrow();
    let entry = cache.as_ref()?;
    if !site.stable_expansion_shape.get() || entry.revision != e.expansion_revision
        || !identical(&entry.callable, e.globals.get("if")?) || entry.immediate_call.is_some()
    { return None; }
    projection_expansion(site, "if", &entry.form)?;
    let mut cursor = items.clone();
    for _count in 1..=512 {
        let Value::Pair(ref cell) = cursor else { return None };
        let fields = cell.borrow();
        let matched = predicate.test(e, &fields.0)?;
        if matched || matches!(fields.1, Value::Nil) {
            let answer = if matched { cursor.clone() } else { Value::Nil };
            #[cfg(test)] {
                if let Value::Pair(root) = items {
                    if Rc::as_ptr(root) as usize == TRACKED.get()
                        || (TRACKED.get() == usize::MAX && named(&root.borrow().0, "probe-alpha"))
                    {
                        VISITS.set((VISITS.get() << 8) | _count as u64);
                    }
                }
                LOOPS.set(LOOPS.get() + 1);
                TESTED.set(TESTED.get() + _count);
            }
            return Some(answer);
        }
        let next = fields.1.clone();
        drop(fields);
        cursor = next;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::base::function_observer;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    fn enabled() -> bool {
        PRIVATE_PREDICATE.is_some() && std::env::var_os("RBEL_AOT_DISABLE").is_none()
    }

    fn make(e: &mut Evaluator, op: Value, key: Value, subject: &str) -> Value {
        let mut bindings = Scope::default();
        bindings.insert("same".into(), op);
        bindings.insert("wanted".into(), key);
        e.eval(read(&format!("(rbel-closure (item) (same {subject} wanted))")), &bindings, 0).unwrap()
    }

    fn scan(e: &mut Evaluator, callback: &Value, items: &Value) -> Value {
        TESTED.set(0);
        LOOPS.set(0);
        e.runtime_call("some", vec![callback.clone(), items.clone()]).unwrap()
    }

    #[test]
    fn predicate_admission_checks_real_captures_before_entering_the_loop() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let no = e.globals["no"].clone();
        let hit = read("(nil)");
        let miss = read("((a))");
        assert!(!has_captures(&[no.clone(), hit.clone()]));
        assert!(identical(&scan(&mut e, &no, &hit), &hit));
        assert!(matches!(scan(&mut e, &no, &miss), Value::Nil));
        let callback = make(&mut e, Value::Primitive(Primitive::Id), symbol("key"), "item");
        let pair = read("(key)");
        assert!(has_captures(&[callback.clone(), pair.clone()]));
        assert!(identical(&scan(&mut e, &callback, &pair), &pair));
        assert!(identical(&scan(&mut e, &callback, &pair), &pair));
        assert_eq!(LOOPS.get(), 1);
    }

    #[test]
    fn predicate_loop_returns_the_original_suffix_through_real_callers() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let row = read("(z . unread)");
        let rows = Value::pair(symbol("x"), Value::pair(symbol("y"), row.clone()));
        for _ in 0..2 {
            TESTED.set(0);
            let result = e.runtime_call("mem", vec![symbol("z"), rows.clone()]).unwrap();
            assert!(identical(&result, &row));
        }
        assert_eq!(TESTED.get(), 3);
        let all = [symbol("z"), symbol("x"), symbol("y"), symbol("z"), symbol("w")];
        let first = e.runtime_call("in", all.to_vec()).unwrap();
        let again = e.runtime_call("in", all.to_vec()).unwrap();
        crate::assert_value(&first, "(z w)");
        crate::assert_value(&again, "(z w)");
        assert!(!identical(&first, &again));
        assert!(!identical(&cdr(&first).unwrap(), &cdr(&again).unwrap()));
        let needle = read("(z)");
        let callback = make(&mut e, Value::Primitive(Primitive::Id), needle.clone(), "(car item)");
        let stop = Value::pair(list([needle]), symbol("unread"));
        let records = Value::pair(read("((z))"), stop.clone());
        assert!(identical(&scan(&mut e, &callback, &records), &stop));
        assert_eq!((LOOPS.get(), TESTED.get()), (1, 2));
    }

    #[test]
    fn predicate_loop_keeps_cold_branch_and_rechecks_the_live_callback() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let eq = e.globals["="].clone();
        let callback = make(&mut e, eq, symbol("keep"), "item");
        let rows = read("(keep rest)");
        let _ = scan(&mut e, &callback, &rows);
        e.runtime_call("xar", vec![read("(before)"), symbol("after")]).unwrap();
        assert!(identical(&scan(&mut e, &callback, &rows), &rows));
        assert_eq!(TESTED.get(), 0);
        assert!(identical(&scan(&mut e, &callback, &rows), &rows));
        assert_eq!(TESTED.get(), 1);

        let Value::Closure(c) = &callback else { unreachable!() };
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![c.body.clone(), symbol("lit")]).unwrap();
        let miss = read("(different)");
        assert!(identical(&scan(&mut e, &callback, &miss), &miss));
        assert_eq!(TESTED.get(), 0);
    }

    #[test]
    fn predicate_loop_respects_observation_depth_and_foreign_owners() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let eq = e.globals["="].clone();
        let callback = make(&mut e, eq, symbol("keep"), "item");
        let rows = read("(skip keep rest)");
        let expected = cdr(&rows).unwrap();
        let _ = scan(&mut e, &callback, &rows);
        assert!(identical(&scan(&mut e, &callback, &rows), &expected));
        assert_eq!(TESTED.replace(0), 2);
        let target = e.globals["some"].clone();
        let deep = e.call(target, vec![callback.clone(), rows.clone()], &Scope::default(), 1700).unwrap();
        assert!(identical(&deep, &expected));
        assert_eq!(TESTED.get(), 0);
        {
            let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
            function_observer::interactive_start(&e, Value::Nil).unwrap();
            function_observer::refresh(&e);
            assert!(identical(&scan(&mut e, &callback, &rows), &expected));
            assert_eq!(TESTED.get(), 0);
            function_observer::interactive_stop(&e).unwrap();
            function_observer::refresh(&e);
        }
        let foreign = Evaluator::for_stdin_document().unwrap().globals["="].clone();
        let callback = make(&mut e, foreign, symbol("keep"), "item");
        assert!(identical(&scan(&mut e, &callback, &rows), &expected));
        assert_eq!(TESTED.get(), 0);
    }

    #[test]
    fn predicate_loop_stops_before_effects_errors_and_unbounded_walks() {
        if !enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let eq = e.globals["="].clone();
        let callback = make(&mut e, eq, symbol("keep"), "item");
        let rows = read("(skip keep rest)");
        let _ = scan(&mut e, &callback, &rows);
        let Value::Closure(c) = &e.globals["some"] else { unreachable!() };
        let (_, equality) = PRIVATE_PREDICATE.unwrap();
        let attempt = |list: Value| run(&e, c, &[callback.clone(), list], equality);
        let cycle = read("(skip)");
        let Value::Pair(pair) = &cycle else { unreachable!() };
        pair.borrow_mut().1 = cycle.clone();
        assert!(attempt(cycle.clone()).is_none());
        pair.borrow_mut().1 = Value::Nil;
        assert!(attempt(read("(skip . bad)")).is_none());
        let log = read("(head)");
        let op = e.runtime_form(read("(rbel-closure (x log) (xdr log (join x (cdr log))))")).unwrap();
        let effect = make(&mut e, op, log.clone(), "item");
        assert!(identical(&scan(&mut e, &effect, &rows), &rows));
        assert_eq!(TESTED.get(), 0);
        crate::assert_value(&log, "(head skip)");
        let bad = make(&mut e, Value::Primitive(Primitive::Id), symbol("keep"), "(car item)");
        assert!(e.runtime_call("some", vec![bad, rows]).is_err());
    }
}
