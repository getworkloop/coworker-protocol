//! Consume a private rest binding in the caller when its complete use is
//! an attached fresh-list constructor or a bounded right fold of join.
//! These are private operators. A public call still enters its usual VM.
use super::{fixed_fields, identical, named, protected_closure_source, Evaluator, Native, Primitive,
            Rc, Result, Scope, Step, Value, NATIVE};
use crate::eval::Closure;
use std::rc::Weak;

#[derive(Clone)]
pub(in crate::eval) struct RestCall {
    root: Weak<Closure>,
    source: Operation,
    consumer: Weak<Closure>,
    code: Native,
}

#[derive(Clone, Copy)]
enum Operation {
    Fresh(Native),
    Fold,
}

impl RestCall {
    // All entries are from the authenticated image. Keep weak identities
    // so stale plans cannot retain a closure or match a recycled address.
    pub(in crate::eval) fn compile(e: &Evaluator) -> Vec<Self> {
        NATIVE.iter().filter_map(|&(name, _, _, _, source, _, _, _)| {
            let Value::Closure(root) = e.globals.get(name)? else { return None };
            let Value::Symbol(rest) = &root.parameters else { return None };
            let [op, first, last] = fixed_fields(&root.body)?;
            if !matches!(last, Value::Nil | Value::Symbol(_)) || !matches!(first, Value::Symbol(_))
                || root.program.get().is_some() || root.accumulator.is_some()
                || root.lexical.local_pair.iter().any(Option::is_some)
                || !root.lexical.other_locals.is_empty()
            { return None; }
            let (source, helper) = if name == "list" && named(&op, "append")
                && rest.as_ref() != "append" && identical(&root.parameters, &first)
                && matches!(last, Value::Nil)
            { (Operation::Fresh(source?), "append") }
            else if source.is_none() && named(&op, "reduce") && named(&first, "join")
                && !matches!(rest.as_ref(), "reduce" | "join") && identical(&root.parameters, &last)
                && matches!(e.globals.get("join"), Some(Value::Primitive(Primitive::Join)))
            { (Operation::Fold, "reduce") }
            else { return None; };
            if !protected_closure_source(root) { return None; }
            let Value::Closure(consumer) = e.globals.get(helper)? else { return None };
            let code = NATIVE.iter().find(|entry| entry.0 == helper)?.4?;
            Some(Self { root: Rc::downgrade(root), source, consumer: Rc::downgrade(consumer), code })
        }).collect()
    }

    #[inline]
    fn admit(e: &Evaluator, f: &Rc<Closure>) -> Option<Operation> {
        let plan = e.library.rest_calls.iter().find(|p| p.root.as_ptr() == Rc::as_ptr(f))?;
        if !e.trusted_bundled_dependencies_current() || !e.library_definitions_current()
            || !e.private_controls_current() || e.compiled_character_check
            || e.trace.is_some() || super::super::function_observer::active()
        { return None; }
        let consumer = plan.consumer.upgrade()?;
        let attached = consumer.aot.for_evaluator(e)?;
        if !std::ptr::fn_addr_eq(attached.code, plan.code)
            || !(attached.arity.0..=attached.arity.1).contains(&2) { return None; }
        if let Operation::Fresh(source) = plan.source {
            let root = f.aot.for_evaluator(e)?;
            if !std::ptr::fn_addr_eq(root.code, source) || root.arity != (0, 12) { return None; }
        } else if f.aot.get().is_some() || f.program.get().is_some() {
            return None;
        }
        Some(plan.source)
    }

    // The generated reduction admits proper lists of length at most
    // four. Its final operand escapes by identity while every prefix cell
    // is fresh. No intermediate rest list is visible to any caller.
    fn folded(args: &mut [Value]) -> Value {
        let Some((tail, prefix)) = args.split_last_mut() else { return Value::Nil };
        let take = |item: &mut Value| std::mem::replace(item, Value::Nil);
        prefix.iter_mut().rev().fold(take(tail), |rest, item| Value::pair(take(item), rest))
    }

    // Use the actual continuation for an effectful or unknown operand.
    // Recheck after the last one, including any definition it changed.
    pub(in crate::eval::base) fn finish(e: &Evaluator, f: &Rc<Closure>, args: &mut [Value]) -> Option<Value> {
        let Operation::Fold = Self::admit(e, f)? else { return None };
        Some(Self::folded(args))
    }

    pub(in crate::eval::base) fn operand(
        e: &mut Evaluator, f: &Rc<Closure>, forms: &Value, scope: &Scope, depth: usize,
    ) -> Result<Option<Value>> {
        // The native tree starts with depth eight. Limit nested fanout
        // independently of the ordinary depth guard.
        if depth < 6 { return Ok(None); }
        let Some(fresh) = Self::admit(e, f) else { return Ok(None) };
        // Decode the full spine before any lookup. A malformed or cyclic
        // call must first reach the ordinary argument-list check.
        let mut slots: [Value; 4] = std::array::from_fn(|_| Value::Nil);
        let mut n = 0;
        let mut remaining = forms.clone();
        while let Value::Pair(cell) = remaining {
            let Some(slot) = slots.get_mut(n) else { return Ok(None) };
            (*slot, remaining) = cell.borrow().clone();
            n += 1;
        }
        if !matches!(remaining, Value::Nil) { return Ok(None); }
        let args = &mut slots[..n];
        for slot in args.iter_mut() {
            let Some(value) = e.try_native_expression(slot, scope, depth - 1, true)?
                else { return Ok(None) };
            *slot = value;
        }
        if let Operation::Fresh(code) = fresh {
            // The existing entry performs the live append proof. No
            // speculative macro call, primitive resolution or observer.
            return Ok(match code(e, args)? {
                Some(Step::Done(value)) => Some(value),
                _ => None,
            });
        }
        Ok(Some(Self::folded(args)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{direct_traversal_controls::replace_conditional, symbol};
    use crate::eval::base::function_observer;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }

    #[test]
    fn nested_rest_keeps_a_real_final_tail_and_fresh_prefixes() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let x = read("(item)");
        let tail = read("(suffix)");
        let mut s = Scope::default();
        s.insert("x".into(), x.clone());
        s.insert("tail".into(), tail.clone());
        s.insert("prefix".into(), e.globals["cons"].clone());
        let tree = read("(list (prefix x x tail) (list x) (cons x))");
        let run = |e: &mut Evaluator| {
            if std::env::var_os("RBEL_AOT_DISABLE").is_some() {
                e.eval(tree.clone(), &s, 0).unwrap()
            } else {
                e.try_native_expression(&tree, &s, 8, true).unwrap().expect("nested constructors")
            }
        };
        let a = run(&mut e);
        let b = run(&mut e);
        let [first, second, last] = fixed_fields(&a).unwrap();
        let [other, _, _] = fixed_fields(&b).unwrap();
        assert!(!identical(&a, &b) && !identical(&first, &other));
        let Value::Pair(head) = &first else { unreachable!() };
        let Value::Pair(next) = head.borrow().1.clone() else { unreachable!() };
        assert!(identical(&head.borrow().0, &x) && identical(&next.borrow().1, &tail));
        let [item] = fixed_fields(&second).unwrap();
        assert!(identical(&item, &x) && identical(&last, &x));
        e.runtime_call("xar", vec![first, symbol("changed")]).unwrap();
        e.runtime_call("xar", vec![tail, symbol("edited")]).unwrap();
        crate::assert_value(&other, "((item) (item) edited)");
        crate::assert_value(&e.eval(read("(cons x x x tail)"), &s, 0).unwrap(), "((item) (item) (item) edited)");
    }

    #[test]
    fn rest_calls_leave_unsupported_inputs_and_observers_to_the_machine() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let s = Scope::default();
        for text in ["(cons missing . malformed)", "(cons nil nil nil nil nil)", "(cons (quote text) nil)"] {
            assert!(e.try_native_expression(&read(text), &s, 8, true).unwrap().is_none(), "{text}");
        }
        let cycle = read("(missing)");
        e.runtime_call("xdr", vec![cycle.clone(), cycle.clone()]).unwrap();
        let root = Value::pair(symbol("cons"), cycle.clone());
        assert!(e.try_native_expression(&root, &s, 8, true).unwrap().is_none());
        e.runtime_call("xdr", vec![cycle, Value::Nil]).unwrap();
        let pair = read("(cons t nil)");
        assert!(e.try_native_expression(&pair, &s, 5, true).unwrap().is_none());
        assert!(e.try_native_expression(&pair, &s, 8, false).unwrap().is_none());
        let _guard = function_observer::EvaluationScope::enter(&e.profile_control);
        function_observer::interactive_start(&e, Value::Nil).unwrap();
        function_observer::refresh(&e);
        assert!(e.try_native_expression(&pair, &s, 8, true).unwrap().is_none());
        let result = e.eval(pair, &s, 0).unwrap();
        function_observer::interactive_stop(&e).unwrap();
        function_observer::refresh(&e);
        crate::assert_value(&result, "(t)");
    }

    #[test]
    fn rest_calls_recheck_the_consumer_after_a_pending_write() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mark = read("((first second third))");
        let mut s = Scope::default();
        s.insert("mark".into(), mark.clone());
        let call = read("(cons (xar mark (cdr (car mark)))
            (rbel-bind 'reduce (rbel-closure (f xs) (cdr (lit . changed)))))");
        let out = e.eval(call, &s, 0).unwrap();
        crate::assert_value(&out, "changed");
        crate::assert_value(&mark, "((second third))");
        assert!(e.try_native_expression(&read("(cons t nil)"), &s, 8, true).unwrap().is_none());
    }

    #[test]
    fn rest_calls_use_current_plans_and_publications() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        for (name, helper, form) in [("list", "append", "(list t)"), ("cons", "reduce", "(cons t nil)")] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let check = |e: &mut Evaluator| e.try_native_expression(&read(form), &Scope::default(), 8, true).unwrap();
            assert!(check(&mut e).is_some());
            peer.runtime_call("rbel-bind", vec![symbol(helper), e.globals[helper].clone()]).unwrap();
            peer.activate_bundled_compiler(false);
            assert!(check(&mut e).is_none());
            drop(peer);
            assert!(check(&mut e).is_none());
            e.activate_bundled_compiler(false);
            assert!(check(&mut e).is_some());
            let Value::Closure(root) = e.globals[name].clone() else { unreachable!() };
            let mut peer = Evaluator::for_stdin_document().unwrap();
            peer.runtime_call("xar", vec![root.body.clone(), symbol("missing-operator")]).unwrap();
            assert!(check(&mut e).is_none());
            assert!(e.runtime_form(read(form)).err().unwrap().contains("missing-operator"));
            for offset in [0, 1] {
                let mut e = Evaluator::for_stdin_document().unwrap();
                for _ in 0..5 { e.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap(); }
                replace_conditional(&e, helper, offset);
                if offset == 1 { e.runtime_call("xar", vec![read("(data)"), symbol("write")]).unwrap(); }
                assert!(check(&mut e).is_none());
                assert!(matches!(e.runtime_form(read(form)), Ok(Value::Nil)), "{helper} {offset}");
            }
        }
    }
}
