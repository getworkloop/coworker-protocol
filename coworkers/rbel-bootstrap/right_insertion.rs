//! Fold a unary reverse-by-insertion recurrence into a single fresh spine.
//! Match the two private definitions in the sealed image. A public call
//! must still pass the normal live binding, scope and argument guards.

use super::{fixed_fields, identical, named, protected_closure_source, Evaluator, Rc, Value};
use crate::eval::Closure;

#[derive(Clone)]
pub(in crate::eval) struct RightInsertion {
    root: Rc<Closure>,
    push: Rc<Closure>,
    empty_code: super::Native,
    append_code: super::Native,
}

fn plain(c: &Closure) -> bool {
    c.lexical.local_pair.iter().all(Option::is_none) && c.lexical.other_locals.is_empty()
        && c.program.get().is_none() && c.accumulator.is_none() && c.aot.get().is_none()
}

fn unary(call: &Value, operation: &str, input: &Value) -> bool {
    matches!(fixed_fields(call), Some([op, arg]) if named(&op, operation) && identical(&arg, input))
}

impl RightInsertion {
    pub(in crate::eval) fn compile(e: &Evaluator) -> Vec<Self> {
        if !e.library.canonical_host_if(&e.globals) || !super::canonical_private_if(e) {
            return vec![];
        }
        e.globals.iter().filter_map(|(name, value)| {
            let Value::Closure(root) = value else { return None };
            Self::recognize(e, name, root)
        }).collect()
    }

    fn recognize(e: &Evaluator, name: &str, root: &Rc<Closure>) -> Option<Self> {
        // (f (xs) (if (no xs) nil (push (f (cdr xs)) (car xs))))
        let [param @ Value::Symbol(_)] = fixed_fields(&root.parameters)? else { return None };
        let [branch, test, Value::Nil, recursive] = fixed_fields(&root.body)? else { return None };
        if !named(&branch, "if") || !unary(&test, "no", &param) { return None; }
        let [Value::Symbol(insert), next, head] = fixed_fields(&recursive)? else { return None };
        let [recur, tail] = fixed_fields(&next)?;
        if !named(&recur, name) || !unary(&tail, "cdr", &param) || !unary(&head, "car", &param)
            || ["if", "no", "car", "cdr", name, &insert].iter().any(|key| named(&param, key))
            || !plain(root) || !protected_closure_source(root)
        { return None; }

        // (push args (append (car args) (cdr args))). The first operand
        // is copied, and the final tail comes from this call's fresh rest.
        let Value::Closure(push) = e.globals.get(&insert)? else { return None };
        let rest @ Value::Symbol(_) = &push.parameters else { return None };
        let [append, prefix, suffix] = fixed_fields(&push.body)?;
        if !named(&append, "append") || !unary(&prefix, "car", rest) || !unary(&suffix, "cdr", rest)
            || ["append", "car", "cdr"].iter().any(|key| named(rest, key))
            || !plain(push) || !protected_closure_source(push)
        { return None; }
        let Value::Closure(empty) = e.globals.get("no")? else { return None };
        let [x @ Value::Symbol(_)] = fixed_fields(&empty.parameters)? else { return None };
        let [id, arg, Value::Nil] = fixed_fields(&empty.body)? else { return None };
        if !named(&id, "id") || named(&x, "id") || !identical(&x, &arg) { return None; }
        let Value::Closure(copy) = e.globals.get("append")? else { return None };
        let empty_code = empty.aot.for_evaluator(e)?.code;
        let append_code = copy.aot.for_evaluator(e)?.code;
        Some(Self { root: root.clone(), push: push.clone(), empty_code, append_code })
    }

    #[inline]
    pub(in crate::eval) fn execute(
        e: &Evaluator, target: &Rc<Closure>, items: &Value, depth: usize,
    ) -> Option<Value> {
        let plan = e.library.insertions.iter().find(|p| Rc::ptr_eq(&p.root, target))?;
        plan.run(e, items, depth)
    }

    #[inline(never)]
    fn run(&self, e: &Evaluator, items: &Value, depth: usize) -> Option<Value> {
        // Leave room for each suspended insertion, the primitive operands,
        // and the ordinary compiled dispatch of every copied prefix.
        const LIMIT: usize = 256;
        if !e.private_controls_current() || depth > 1024
            || !e.stable_embedded_printer_spelling() || !e.library_definitions_current()
            || super::super::function_observer::active() || !plain(&self.root) || !plain(&self.push)
        { return None; }
        for (key, arity, code) in [("no", 1, self.empty_code), ("append", 2, self.append_code)] {
            let Value::Closure(c) = e.globals.get(key)? else { return None };
            let plan = c.aot.for_evaluator(e)?;
            if !std::ptr::fn_addr_eq(plan.code, code)
                || !(plan.arity.0..=plan.arity.1).contains(&arity) { return None; }
        }

        // Keep the first real expansion. A displaced or edited branch
        // cannot be skipped just because the outer source is unchanged.
        let Value::Pair(site) = &self.root.body else { return None };
        let cached = site.host_expansion.borrow();
        let expansion = cached.as_ref()?;
        if !site.stable_expansion_shape.get() || expansion.revision != e.expansion_revision
            || !identical(&expansion.callable, e.globals.get("if")?) || expansion.immediate_call.is_some()
        { return None; }
        let [_, test, Value::Nil, yes] = fixed_fields(&self.root.body)? else { return None };
        let [branch, condition, Value::Nil, otherwise] = fixed_fields(&expansion.form)? else { return None };
        if !named(&branch, "rbel-branch") || !identical(&test, &condition)
            || !identical(&yes, &otherwise) { return None; }

        // No continuation can see an intermediate prefix. Read the
        // spine only. Never inspect or copy an element's contents.
        let mut current = items.clone();
        let mut result = Value::Nil;
        let mut remaining = LIMIT;
        while let Value::Pair(cell) = current {
            remaining = remaining.checked_sub(1)?;
            let pair = cell.borrow();
            result = Value::pair(pair.0.clone(), result);
            current = pair.1.clone();
        }
        if !matches!(current, Value::Nil) { return None; }
        #[cfg(test)]
        { HITS.set(HITS.get() + 1); CELLS.set(CELLS.get() + LIMIT - remaining); }
        Some(result)
    }
}

#[cfg(test)]
thread_local! {
    static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static CELLS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::function_observer;
    use crate::eval::{list, symbol, Scope};

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn private(e: &Evaluator, name: &str) -> Rc<Closure> {
        let Value::Closure(c) = &e.globals[name] else { panic!() };
        c.clone()
    }
    fn reverse(e: &mut Evaluator, items: Value) -> Value {
        e.runtime_call("rev", vec![items]).unwrap()
    }
    fn counts() -> (usize, usize) { (HITS.replace(0), CELLS.replace(0)) }

    #[test]
    fn right_insertion_keeps_the_real_first_branch_and_fresh_output() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let root = private(&e, "rev");
        let Value::Pair(site) = &root.body else { panic!() };
        e.runtime_call("xar", vec![read("(old)"), symbol("new")]).unwrap();
        let revision = e.expansion_revision;
        let shared = read("(payload)");
        let items = list([shared.clone(), symbol("middle"), shared.clone(), symbol("end")]);
        counts();
        assert!(RightInsertion::execute(&e, &root, &items, 0).is_none());
        let first = reverse(&mut e, items.clone());
        assert_eq!(counts(), (1, 3));
        assert_eq!(e.expansion_revision, revision);
        assert_eq!(site.host_expansion.borrow().as_ref().unwrap().revision, revision);
        let second = reverse(&mut e, items.clone());
        assert_eq!(counts(), (1, 4));
        let [_, left, _, right] = fixed_fields(&second).unwrap();
        assert!(identical(&left, &shared) && identical(&right, &shared));
        let (mut x, mut y, mut original) = (first.clone(), second.clone(), items.clone());
        for _ in 0..4 {
            assert!(!identical(&x, &y) && !identical(&x, &original));
            x = super::super::cdr(&x).unwrap();
            y = super::super::cdr(&y).unwrap();
            original = super::super::cdr(&original).unwrap();
        }
        e.runtime_call("xar", vec![first, symbol("changed")]).unwrap();
        e.runtime_call("xar", vec![shared, symbol("seen")]).unwrap();
        crate::assert_value(&items, "((seen) middle (seen) end)");
        crate::assert_value(&second, "(end (seen) middle (seen))");
    }

    #[test]
    fn right_insertion_accepts_opaque_heads_and_declines_unsafe_spines() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let root = private(&e, "rev");
        reverse(&mut e, read("(warm)"));
        let direct = |items: &Value, depth| RightInsertion::execute(&e, &root, items, depth);
        let cycle = read("(loop)");
        let Value::Pair(cell) = &cycle else { panic!() };
        cell.borrow_mut().1 = cycle.clone();
        let outer = list([cycle.clone()]);
        let [opaque] = fixed_fields(&direct(&outer, 0).unwrap()).unwrap();
        assert!(identical(&opaque, &cycle));
        assert!(direct(&cycle, 0).is_none());
        cell.borrow_mut().1 = Value::Nil;
        assert!(direct(&read("(left . right)"), 0).is_none());
        assert!(direct(&read("(x)"), 1025).is_none());
        let boundary = list(std::iter::repeat_n(Value::Nil, 256));
        assert!(direct(&boundary, 1024).is_some());
        assert!(direct(&Value::pair(Value::Nil, boundary), 0).is_none());
        assert_eq!(e.runtime_call("rev", vec![read("(left . right)")]).err().as_deref(),
                   Some("expected a pair"));
    }

    #[test]
    fn right_insertion_observes_private_rebinding_and_peer_source_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        reverse(&mut e, read("(a b c)"));
        let root = private(&e, "rev");
        let helper = private(&e, "snoc");
        let original = Value::Closure(root.clone());
        peer.call(original.clone(), vec![read("(x)")], &Scope::default(), 0).unwrap();
        assert!(RightInsertion::execute(&e, &root, &read("(one)"), 0).is_none());
        crate::assert_value(&reverse(&mut e, read("(x y)")), "(y x)");
        counts();
        peer.runtime_call("xar", vec![helper.body.clone(), symbol("join")]).unwrap();
        crate::assert_value(&reverse(&mut e, read("(a b)")), "((nil b) a)");
        assert_eq!(counts(), (0, 0));
        e.activate_bundled_compiler(false);
        assert!(RightInsertion::execute(&e, &root, &read("(one)"), 0).is_none());
        let mut fresh = Evaluator::for_stdin_document().unwrap();
        let alias = fresh.globals["rev"].clone();
        fresh.globals.insert("snoc".into(), Value::Primitive(crate::eval::Primitive::Join));
        let actual = fresh.call(alias, vec![read("(a)")], &Scope::default(), 0).unwrap();
        crate::assert_value(&actual, "(nil . a)");
        assert_eq!(counts(), (0, 0));
    }

    #[test]
    fn right_insertion_preserves_pending_reads_observation_and_dynamic_calls() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        reverse(&mut e, read("(a b)"));
        let root = private(&e, "rev");
        let input = read("(a b c)");
        counts();
        for name in ["no", "append"] {
            let helper = private(&e, name);
            let saved = helper.aot.take();
            assert!(RightInsertion::execute(&e, &root, &input, 0).is_none());
            helper.aot.set(saved);
        }
        {
            let _guard = function_observer::EvaluationScope::enter(&e.profile_control);
            function_observer::interactive_start(&e, Value::Nil).unwrap();
            function_observer::refresh(&e);
            assert!(function_observer::active());
            crate::assert_value(&reverse(&mut e, input), "(c b a)");
            function_observer::interactive_stop(&e).unwrap();
            assert_eq!(counts(), (0, 0));
        }
        let value = e.runtime_call("bootstrap-evaluator", vec![read(
            "(dyn snoc (fn (xs x) (list x x)) (rev '(a b c)))")]).unwrap();
        crate::assert_value(&value, "(a a)");
    }

    #[test]
    fn right_insertion_matches_renamed_definitions_and_rejects_local_operators() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (param, push, allowed) in [
            ("source", "(rbel-closure rest (append (car rest) (cdr rest)))", true),
            ("place", "(rbel-closure rest (append (car rest) (cdr rest)))", false),
            ("source", "(rbel-closure append (append (car append) (cdr append)))", false),
            ("source", "(rbel-closure rest (join (car rest) (cdr rest)))", false),
        ] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let source = format!("(rbel-closure ({param}) (if (no {param}) nil
                                  (place (walk (cdr {param})) (car {param}))))");
            let root = e.runtime_form(read(&source)).unwrap();
            let insert = e.runtime_form(read(push)).unwrap();
            e.globals.insert("walk".into(), root);
            e.globals.insert("place".into(), insert);
            e.activate_bundled_compiler(false);
            let walk = private(&e, "walk");
            assert_eq!(RightInsertion::recognize(&e, "walk", &walk).is_some(), allowed);
        }
    }

    #[test]
    fn right_insertion_saved_recursion_and_admitted_branch_owner() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        reverse(&mut e, read("(warm)"));
        let root = private(&e, "rev");
        let Value::Pair(site) = &root.body else {panic!()};
        let input = read("(a b c)");
        let test = |e:&Evaluator| RightInsertion::execute(e, &root, &input, 0).is_some();
        assert!(test(&e));
        let saved = site.host_expansion.take().unwrap();
        assert!(!test(&e));
        site.host_expansion.replace(Some(saved));
        let old = std::mem::replace(&mut site.host_expansion.borrow_mut().as_mut().unwrap().callable,
            e.globals["quote"].clone());
        assert!(!test(&e));
        site.host_expansion.borrow_mut().as_mut().unwrap().callable = old;
        let old = std::mem::replace(&mut site.host_expansion.borrow_mut().as_mut().unwrap().form,
            read("(rbel-branch (no xs) nil (snoc (rev (cdr xs)) (car xs)))"));
        assert!(!test(&e));
        site.host_expansion.borrow_mut().as_mut().unwrap().form = old;
        assert!(test(&e));
        let alt = e.runtime_form(read("(rbel-closure (xs) '(replacement))")).unwrap();
        e.globals.insert("rev".into(), alt);
        assert!(!test(&e));
        counts();
        let answer = e.call(Value::Closure(root), vec![input], &Scope::default(), 0).unwrap();
        crate::assert_value(&answer, "(replacement a)");
        assert_eq!(counts(), (0,0));
    }

    #[test]
    fn right_insertion_private_operand_peer_and_public_order() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        reverse(&mut e, read("(warm)"));
        let root = private(&e, "rev");
        let helper = private(&e, "snoc");
        let [_, first, _] = fixed_fields(&helper.body).unwrap();
        peer.runtime_call("xar", vec![first, symbol("cdr")]).unwrap();
        counts();
        assert!(RightInsertion::execute(&e, &root, &read("(a b)"), 0).is_none());
        crate::assert_value(&reverse(&mut e, read("(a b)")), "(a a)");
        assert_eq!(counts(), (0,0));
        let mut clean = Evaluator::for_stdin_document().unwrap();
        let value = clean.runtime_call("bootstrap-evaluator", vec![read(
            "(let calls nil (list (dyn snoc (fn (xs x) (do (set calls (join x calls)) (join x xs))) (rev '(a b c))) calls))")]).unwrap();
        crate::assert_value(&value, "((a b c) (a b c))");
    }
}
