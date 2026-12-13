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

struct Predicate {
    key: Value,
    selector: Selector,
    identity: bool,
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
        // Resolve both captures again on every call. The comparison is
        // either primitive identity or an exact compiled two-atom test.
        let key = f.lexical.get(&right)?.clone();
        let identity = match f.lexical.get(&op)? {
            Value::Primitive(Primitive::Id) => true,
            Value::Closure(compare) => {
                let plan = compare.aot.for_evaluator(e)?;
                if compare.accumulator.is_some() || plan.arity != (2, 2)
                    || !std::ptr::fn_addr_eq(plan.code, equality) || !atom(&key)
                { return None; }
                false
            }
            _ => return None,
        };
        Some(Self { key, identity, selector })
    }

    fn test(&self, item: &Value) -> Option<bool> {
        let head;
        let value = match self.selector {
            Selector::Item => item,
            Selector::Head => { head = car(item).ok()?; &head }
        };
        if !self.identity && !atom(value) { return None; }
        Some(identical(value, &self.key))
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
        let matched = predicate.test(&fields.0)?;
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

// The compiler checked the source and empty captures of all wrappers.
// Weak references select the two private call roots without invoking
// another lookup on every VM fallback. They prevent address reuse.
pub(in crate::eval) struct Queries {
    controls: Option<Rc<binding_controls::SearchControls>>,
    forward: std::rc::Weak<super::super::Closure>,
    lookup: std::rc::Weak<super::super::Closure>,
}

#[cfg(test)]
thread_local! {
    static QUERIES: std::cell::Cell<[usize; 2]> = const { std::cell::Cell::new([0; 2]) };
}

fn helper<'a>(e: &'a Evaluator, name: &str) -> Option<&'a Rc<super::super::Closure>> {
    let Value::Closure(c) = e.globals.get(name)? else { return None };
    Some(c)
}

// Ordinary image lets neither install a program nor visit their
// transformers. Preserve the VM and those effects for every other let.
fn direct_binding(c: &super::super::Closure) -> Option<()> {
    let Value::Pair(root) = &c.body else { return None };
    let Value::Pair(body) = literal_at(c.body.clone(), "ddda")? else { return None };
    (root.restored && body.restored && !super::super::Program::may_compile(&body)).then_some(())
}

pub(in crate::eval) struct QueryAnswer {
    #[cfg(test)] lookup: bool,
    value: Value,
    controls: Option<Rc<binding_controls::SearchControls>>,
}

#[cfg(test)]
thread_local! {
    static COLD_SEARCHES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

impl QueryAnswer {
    pub(in crate::eval) fn commit(self, e: &mut Evaluator) -> Option<Value> {
        if let Some(controls) = self.controls {
            controls.publish(e)?;
            #[cfg(test)]
            COLD_SEARCHES.set(COLD_SEARCHES.get() + 1);
        }
        #[cfg(test)] {
            let mut counters = QUERIES.get();
            counters[self.lookup as usize] += 1;
            QUERIES.set(counters);
        }
        Some(self.value)
    }
}

impl Queries {
    pub(in crate::eval) fn compile(e: &Evaluator) -> Option<Self> {
        if !QUERY_LINKS || e.image_let.is_none() { return None; }
        for name in ["in", "mem", "get", "find", "some", "=", "no"] {
            if !protected_closure_source(helper(e, name)?) { return None; }
        }
        for name in ["get", "mem", "find"] {
            direct_binding(helper(e, name)?)?;
        }
        Some(Self {
            controls: binding_controls::SearchControls::compile(e),
            forward: Rc::downgrade(helper(e, "in")?),
            lookup: Rc::downgrade(helper(e, "get")?),
        })
    }

    #[inline]
    pub(in crate::eval) fn ready_call(
        &self, e: &Evaluator, target: &Rc<super::super::Closure>, args: &[Value], depth: usize,
    ) -> Option<QueryAnswer> {
        let lookup = self.lookup.as_ptr() == Rc::as_ptr(target);
        if lookup && !matches!(args, [Value::Pair(_), Value::Nil]) { return None; }
        if !lookup && self.forward.as_ptr() != Rc::as_ptr(target) { return None; }
        self.execute(e, target, args, depth, lookup)
    }
    #[inline(never)]
    fn execute(
        &self, e: &Evaluator, target: &Rc<super::super::Closure>, args: &[Value], depth: usize, lookup: bool,
    ) -> Option<QueryAnswer> {
        let [key, rest @ ..] = args else { return None };
        if rest.is_empty() || rest.len() > 128 || depth >= 1600 || e.trace.is_some()
            || e.compiled_character_check || super::super::function_observer::active()
            || !e.trusted_bundled_dependencies_current() || !e.library_definitions_current()
            || !e.private_controls_current()
        { return None; }
        let macros = e.image_let.as_ref()?;
        if !identical(e.globals.get("let")?, &macros.binding)
            || !identical(e.globals.get("fn")?, &macros.function) { return None; }

        let (scan, equality) = PRIVATE_PREDICATE?;
        let search = helper(e, "some")?;
        let compare = helper(e, "=")?;
        if search.accumulator.is_some() || compare.accumulator.is_some()
            || !std::ptr::fn_addr_eq(search.aot.for_evaluator(e)?.code, scan)
            || !std::ptr::fn_addr_eq(compare.aot.for_evaluator(e)?.code, equality)
        { return None; }
        let plain = |c: &super::super::Closure| {
            c.accumulator.is_none() && c.program.get().is_none() && c.aot.get().is_none()
        };
        let delegate = if lookup {
            if target.accumulator.is_some() || target.program.get().is_some()
                || !Rc::ptr_eq(target, helper(e, "get")?)
                || target.aot.for_evaluator(e).is_none_or(|plan| !(plan.arity.0..=plan.arity.1).contains(&args.len()))
            { return None; }
            let find = helper(e, "find")?;
            if !plain(find) { return None; }
            ordinary(&find.body)?;
            ordinary(&Value::Pair(e.library.projection_paths.get(&find.body, "dda")?))?;
            warm_private_site(e, find, "ddda")?;
            target
        } else {
            let mem = helper(e, "mem")?;
            if !plain(mem) || !plain(target) || !Rc::ptr_eq(target, helper(e, "in")?) {
                return None;
            }
            ordinary(&target.body)?;
            mem
        };
        ordinary(&delegate.body)?;
        ordinary(&Value::Pair(e.library.projection_paths.get(&delegate.body, "ddda")?))?;
        ordinary(&Value::Pair(e.library.projection_paths.get(&delegate.body, "dddadadda")?))?;
        let controls = if warm_private_site(e, delegate, "dda").is_some()
            && warm_private_site(e, delegate, "dddada").is_some()
            && warm_private_site(e, search, "").is_some()
        {
            None
        } else {
            if lookup { return None; }
            let empty = helper(e, "no")?;
            if empty.accumulator.is_some() || empty.aot.for_evaluator(e).is_none() { return None; }
            Some(self.controls.clone()?)
        };

        let answer = if lookup {
            // The empty traversal still performs every lookup and creates
            // the callback, though it never calls the private comparison.
            // Keep the original VM for explicit tests and nonempty tables.
            let [Value::Nil] = rest else { return None };
            let empty = helper(e, "no")?;
            if empty.accumulator.is_some() || empty.aot.for_evaluator(e).is_none() { return None; }
            Value::Nil
        } else {
            if !atom(key) { return None; }
            // Use the actual predicate. A matching suffix of this fresh
            // rest can share values but no list links with another call.
            let predicate = Predicate { key: key.clone(), selector: Selector::Item, identity: false };
            let mut result = Value::Nil;
            for (index, item) in rest.iter().enumerate() {
                if predicate.test(item)? {
                    result = list(rest[index..].iter().cloned());
                    break;
                }
            }
            #[cfg(test)] {
                let n = rest.iter().position(|item| identical(item, key)).map_or(rest.len(), |i| i + 1);
                if TRACKED.get() == usize::MAX && named(&rest[0], "probe-alpha") {
                    VISITS.set((VISITS.get() << 8) | n as u64);
                }
                LOOPS.set(LOOPS.get() + 1);
                TESTED.set(TESTED.get() + n);
            }
            result
        };
        Some(QueryAnswer { value: answer, controls, #[cfg(test)] lookup })
    }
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

    fn queried() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        assert!(e.private_queries.is_some());
        for _ in 0..5 {
            e.runtime_call("xar", vec![read("(unrelated)"), symbol("changed")]).unwrap();
        }
        QUERIES.set([0; 2]);
        e
    }

    fn contains_args() -> Vec<Value> {
        vec![symbol("pick"), symbol("skip"), symbol("pick"), symbol("end")]
    }

    #[test]
    fn query_links_return_fresh_suffixes_and_warm_the_empty_search() {
        if !enabled() { return; }
        let mut e = queried();
        let held = read("(alias)");
        let args = || vec![symbol("match"), symbol("wrong"), symbol("match"), held.clone()];
        let empty = || vec![read("(compound)"), Value::Nil];
        for _ in 0..2 {
            let _ = e.runtime_call("in", args()).unwrap();
            assert!(matches!(e.runtime_call("get", empty()).unwrap(), Value::Nil));
            let _ = QUERIES.replace([0; 2]);
            let first = e.runtime_call("in", args()).unwrap();
            let second = e.runtime_call("in", args()).unwrap();
            assert!(!identical(&first, &second));
            assert!(!identical(&cdr(&first).unwrap(), &cdr(&second).unwrap()));
            assert!(identical(&car(&cdr(&first).unwrap()).unwrap(), &held));
            assert!(matches!(e.runtime_call("get", empty()).unwrap(), Value::Nil));
            assert_eq!(QUERIES.replace([0; 2]), [2, 1]);
            e.runtime_call("xar", vec![read("(distinct)"), symbol("edited")]).unwrap();
        }
    }

    #[test]
    fn query_links_keep_real_operators_after_a_peer_edit_or_argument_write() {
        if !enabled() { return; }
        let mut e = queried();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut ordinary = queried();
        ordinary.private_queries = None;
        for owner in [&mut e, &mut ordinary] {
            for _ in 0..2 {
                crate::assert_value(&owner.runtime_call("in", contains_args()).unwrap(), "(pick end)");
            }
            let default = literal_at(helper(owner, "mem").unwrap().body.clone(), "ddaddd").unwrap();
            assert!(named(&car(&default).unwrap(), "="));
            peer.runtime_call("xar", vec![default, symbol("join")]).unwrap();
        }
        QUERIES.set([0; 2]);
        let expected = ordinary.runtime_call("in", contains_args()).unwrap();
        assert!(crate::eval::structurally_equal(&expected, &e.runtime_call("in", contains_args()).unwrap()));
        assert_eq!(QUERIES.get(), [0, 0]);

        let mut e = queried();
        let args = contains_args();
        let _ = e.runtime_call("in", args).unwrap();
        QUERIES.set([0; 2]);
        let replacement = e.runtime_form(read("(rbel-closure (k rows) (car rows))")).unwrap();
        let cell = read("(old)");
        let mut scope = Scope::default();
        scope.insert("cell".into(), cell.clone());
        scope.insert("edited".into(), symbol("edited"));
        scope.insert("slot".into(), symbol("mem"));
        scope.insert("replacement".into(), replacement);
        let revision = e.expansion_revision;
        let form = read("(in nil (xar cell edited) (rbel-bind slot replacement))");
        crate::assert_value(&e.eval(form, &scope, 0).unwrap(), "edited");
        crate::assert_value(&cell, "(edited)");
        assert_eq!(e.expansion_revision, revision + 2);
        assert_eq!(QUERIES.get(), [0, 0]);
    }

    #[test]
    fn query_links_publish_the_real_private_controls_inside_pending_writes() {
        if !enabled() { return; }
        let mut e = queried();
        let sites = [("mem", "dda"), ("mem", "dddada"), ("some", "")].map(|(name, path)| {
            let source = helper(&e, name).unwrap().body.clone();
            let Value::Pair(site) = literal_at(source, path).unwrap() else { unreachable!() };
            site
        });
        let before = sites.each_ref().map(|site| {
            site.host_expansion.borrow().as_ref().map(|cached| (cached.revision, cached.form.clone()))
        });
        let resolution = e.primitive_resolution.clone();
        let revision = e.expansion_revision;
        COLD_SEARCHES.set(0);
        let result = e.with_expansion_history(|e| {
            e.at_pending_writes(1, |e| {
                let suffix = e.runtime_call("in", contains_args()).unwrap();
                crate::assert_value(&suffix, "(pick end)");
                assert_eq!(COLD_SEARCHES.get(), 1);
                assert_eq!(e.primitive_resolution.0, revision + 1);
                for name in ["bootstrap-expand-if", "host-expand-pattern-fn"] {
                    assert!(identical(&e.primitive_resolution.1[name], &e.globals[name]));
                }
                for (site, operator) in sites.iter().zip(["if", "fn", "if"]) {
                    let cache = site.host_expansion.borrow();
                    let entry = cache.as_ref().unwrap();
                    assert_eq!(entry.revision, revision + 1);
                    projection_expansion(site, operator, &entry.form).unwrap();
                }
                Some(())
            })?;
            None::<()>
        });
        assert!(result.is_none());
        assert_eq!(e.expansion_revision, revision);
        assert_eq!(e.primitive_resolution.0, resolution.0);
        assert_eq!(e.primitive_resolution.1.len(), resolution.1.len());
        for (name, value) in resolution.1 {
            assert!(identical(&value, &e.primitive_resolution.1[&name]));
        }
        for (site, previous) in sites.iter().zip(before) {
            match (site.host_expansion.borrow().as_ref(), previous) {
                (None, None) => {}
                (Some(actual), Some((revision, form))) => {
                    assert_eq!(actual.revision, revision);
                    assert!(identical(&actual.form, &form));
                }
                _ => panic!("did not restore a displaced search expansion"),
            }
        }
        for _ in 0..2 { let _ = e.runtime_call("in", contains_args()).unwrap(); }
        assert_eq!(COLD_SEARCHES.get(), 2);
    }

    #[test]
    fn query_links_leave_no_partial_fill_at_a_late_resolution_decline() {
        if !enabled() { return; }
        for offset in [0, 1] {
            let run = |linked: bool| {
                let mut e = queried();
                COLD_SEARCHES.set(0);
                if !linked { e.private_queries = None; }
                let mut actual = None;
                let rejected = e.with_expansion_history(|e| {
                    e.at_pending_writes(offset, |e| {
                        // The first (if) site needs a fill. Only a later
                        // site (fn) sees an already displaced resolution.
                        e.primitive_resolution.0 = e.expansion_revision;
                        e.primitive_resolution.1.clear();
                        e.primitive_resolution.1.insert("host-expand-pattern-fn".into(),
                            Value::Primitive(Primitive::Type));
                        if let Some(queries) = &e.private_queries {
                            let before = crate::SYNTAX_WRITES.get();
                            let plan = queries.ready_call(e, helper(e, "in").unwrap(),
                                &contains_args(), 0).expect("projected search");
                            assert!(plan.controls.is_some());
                            assert!(plan.commit(e).is_none());
                            assert_eq!(e.primitive_resolution.1.len(), 1);
                            assert_eq!(crate::SYNTAX_WRITES.get(), before);
                        }
                        let answer = e.runtime_call("in", contains_args()).err().expect("wrong fn transformer");
                        let selected = e.primitive_resolution.1.contains_key("bootstrap-expand-if");
                        let sites = [("mem", "dda"), ("mem", "dddada"), ("some", "")].map(|(name, path)| {
                            let body = helper(e, name).unwrap().body.clone();
                            let Value::Pair(cell) = literal_at(body, path).unwrap() else { unreachable!() };
                            let cached = cell.host_expansion.borrow();
                            cached.as_ref().is_some_and(|site| site.revision == e.expansion_revision)
                        });
                        actual = Some((answer, selected, sites));
                        Some(())
                    })?;
                    None::<()>
                });
                assert!(rejected.is_none());
                assert_eq!(COLD_SEARCHES.get(), 0);
                assert_eq!(QUERIES.get(), [0, 0]);
                actual.unwrap()
            };
            let ordinary = run(false);
            assert_eq!(ordinary.2, [true, false, false]);
            assert_eq!(run(true), ordinary);
        }
    }

    #[test]
    fn query_links_recheck_cold_transformers_and_observers_before_any_publication() {
        if !enabled() { return; }
        for name in ["bootstrap-expand-if", "host-expand-pattern-fn"] {
            let mut e = queried();
            COLD_SEARCHES.set(0);
            let transformer = helper(&e, name).unwrap().clone();
            let old = transformer.aot.take();
            let actual = e.runtime_call("in", contains_args());
            transformer.aot.set(old);
            crate::assert_value(&actual.unwrap(), "(pick end)");
            assert_eq!(QUERIES.get(), [0; 2]);
            assert_eq!(COLD_SEARCHES.get(), 0);
        }
        let mut e = queried();
        COLD_SEARCHES.set(0);
        let _scope = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        for _ in 0..2 {
            let answer = e.runtime_call("in", contains_args()).unwrap();
            crate::assert_value(&answer, "(pick end)");
            assert!(matches!(e.runtime_call("get", vec![read("(key)"), Value::Nil]).unwrap(), Value::Nil));
        }
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        assert_eq!(QUERIES.get(), [0; 2]);
        assert_eq!(COLD_SEARCHES.get(), 0);
    }

    #[test]
    fn query_links_keep_displaced_branches_and_original_depth() {
        if !enabled() { return; }
        for name in ["mem", "some", "get", "find"] {
            for offset in [0, 1] {
                let mut e = queried();
                let (callee, args) = if matches!(name, "mem" | "some") {
                    ("in", contains_args())
                } else {
                    ("get", vec![read("(key)"), Value::Nil])
                };
                let _ = e.runtime_call(callee, args.clone()).unwrap();
                let _ = e.runtime_call(callee, args.clone()).unwrap();
                let hits = QUERIES.replace([0; 2]);
                assert!(hits.iter().sum::<usize>() > 0, "{name}");
                let _ = e.call(e.globals[callee].clone(), args.clone(), &Scope::default(), 1700).unwrap();
                assert_eq!(QUERIES.get(), [0; 2]);
                super::super::direct_traversal_controls::replace_conditional(&e, name, offset);
                for _ in 0..offset {
                    e.runtime_call("xar", vec![read("(fresh)"), symbol("edit")]).unwrap();
                }
                let actual = e.runtime_call(callee, args.clone());
                assert_eq!(QUERIES.get(), [0; 2]);
                e.private_queries = None;
                match (actual, e.runtime_call(callee, args)) {
                    (Ok(a), Ok(b)) => assert!(crate::eval::structurally_equal(&a, &b)),
                    (Err(a), Err(b)) => assert_eq!(a, b),
                    _ => panic!("different result for {name} displacement +{offset}"),
                }
            }
        }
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
