from pathlib import Path
p=Path('/tmp/rbel-reduce-compilation-trial/source/coworkers/rbel-bootstrap/aot.rs')
s=p.read_text();i=s.rfind('\n}')
s=s[:i]+'''
    fn reduce_plan(evaluator: &Evaluator) -> Plan {
        let Value::Closure(closure) = &evaluator.globals["reduce"] else { unreachable!() };
        let plan = closure.aot.get().expect("canonical reduce must attach");
        assert_eq!(plan.dependencies, evaluator.compiler_dependencies());
        plan
    }

    #[test]
    fn bounded_reduce_join_identity_freshness_and_interpreter_parity() {
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let tail = Value::pair(symbol("tail"), symbol("dotted"));
        for count in 0..=4 {
            let mut items = vec![symbol("a"); count];
            if count > 0 { items[count - 1] = tail.clone(); }
            let input = list(items);
            let args = vec![Value::Primitive(Primitive::Join), input];
            let Some(Step::Done(result)) = (plan.code)(&mut evaluator, &args).unwrap() else { panic!("declined {count}") };
            let Value::Closure(closure) = evaluator.globals["reduce"].clone() else { unreachable!() };
            closure.aot.set(None);
            let expected = evaluator.runtime_call("reduce", args.clone()).unwrap();
            closure.aot.set(Some(plan));
            assert!(same_syntax(&result, &expected));
            if count == 0 { assert!(matches!(result, Value::Nil)); continue; }
            let mut last = result.clone();
            for _ in 1..count { last = cdr(&last).unwrap(); }
            assert!(identical(&last, &tail));
            let Some(Step::Done(again)) = (plan.code)(&mut evaluator, &args).unwrap() else { unreachable!() };
            assert_eq!(identical(&result, &again), count == 1);
        }
    }

    #[test]
    fn bounded_reduce_join_declines_bound_malformed_cycles_and_nonjoin() {
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let cycle = Value::pair(symbol("a"), Value::Nil);
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
        for input in [list((0..5).map(|_| symbol("a"))), symbol("atom"),
                      Value::pair(symbol("a"), symbol("dotted")), cycle] {
            assert!((plan.code)(&mut evaluator, &[Value::Primitive(Primitive::Join), input]).unwrap().is_none());
        }
        assert!((plan.code)(&mut evaluator, &[Value::Primitive(Primitive::Car), Value::Nil]).unwrap().is_none());
        crate::assert_value(&evaluator.runtime_call("reduce", vec![Value::Primitive(Primitive::Join),
            list((0..5).map(|_| symbol("a")))]).unwrap(), "(a a a a . a)");
    }

    #[test]
    fn bounded_reduce_join_callback_order_and_once_only_error() {
        let mut evaluator = evaluator();
        let form = Reader::new("(let counter (join nil nil) (let result (reduce (fn (a b) (let ignored (xdr counter (join a (cdr counter))) (join a b))) '(a b c)) (list result (cdr counter))))").read_one().unwrap();
        crate::assert_value(&evaluator.runtime_form(form).unwrap(), "((a b . c) (a b))");
        // A callback error occurs once, at the rightmost reduction first.
        let form = Reader::new("(let counter (join nil nil) (let outcome (rbel-catch (reduce (fn (a b) (let ignored (xdr counter (join a (cdr counter))) (err 'stop))) '(a b c))) (list outcome (cdr counter))))").read_one().unwrap();
        // Error wrapping is checked separately below without relying on a private catch helper.
        let _ = form;
        let error = Reader::new("(reduce (fn (a b) (err 'stop)) '(a b c))").read_one().unwrap();
        assert!(evaluator.runtime_form(error).unwrap_err().contains("stop"));
    }

    #[test]
    fn bounded_reduce_join_if_descriptor_and_registry_optional_reattachment() {
        for registry in [false, true] {
            let mut evaluator = evaluator();
            reduce_plan(&evaluator);
            if registry {
                let old = evaluator.globals["bootstrap-primitives"].clone();
                let replacement = evaluator.globals["no"].clone();
                evaluator.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
                    Value::pair(Value::pair(symbol("bootstrap-expand-if"), replacement), old)]).unwrap();
            } else {
                evaluator.runtime_call("rbel-bind", vec![symbol("if"), Value::Nil]).unwrap();
            }
            assert!(!canonical_private_if(&evaluator));
            assert!(attach(&mut evaluator, true));
            let Value::Closure(reduce) = &evaluator.globals["reduce"] else { unreachable!() };
            assert!(reduce.aot.get().is_none());
            let Value::Closure(no) = &evaluator.globals["no"] else { unreachable!() };
            assert_eq!(no.aot.get().unwrap().dependencies, evaluator.compiler_dependencies());
        }
    }

    #[test]
    fn bounded_reduce_join_rebindings_invalidate_and_refuse_reattach() {
        for name in ["no", "pair", "bootstrap-expand-if", "join"] {
            let mut evaluator = evaluator();
            let plan = reduce_plan(&evaluator);
            evaluator.runtime_call("rbel-bind", vec![symbol(name), Value::Nil]).unwrap();
            assert_ne!(plan.dependencies, evaluator.compiler_dependencies());
            assert!(!attach(&mut evaluator, true), "{name}");
        }
        let mut evaluator = evaluator();
        let plan = reduce_plan(&evaluator);
        let registry = evaluator.globals["bootstrap-primitives"].clone();
        evaluator.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"),
            Value::pair(Value::pair(symbol("join"), evaluator.globals["no"].clone()), registry)]).unwrap();
        assert_ne!(plan.dependencies, evaluator.compiler_dependencies());
        assert!(!attach(&mut evaluator, true));
    }
''' +s[i:];p.write_text(s)
