from pathlib import Path
p=Path('/tmp/private-handler-bench/coworkers/rbel-bootstrap/closure_regions.rs');s=p.read_text();i=s.rfind('\n}');s=s[:i]+r'''

    #[test]
    fn diagnostic_call_frame_prefixes() {
        use std::hint::black_box;
        use std::time::Instant;
        fn rewrite(value: &Value, replacements: &[(&str, &str)], fuel: &mut usize) -> (Value, usize) {
            *fuel = fuel.checked_sub(1).expect("bounded diagnostic source");
            let Value::Pair(pair) = value else { return (value.clone(), 0) };
            let (head, tail) = pair.borrow().clone();
            if let Value::Symbol(name) = &head {
                if matches!(name.as_ref(), "quote" | "lit" | "fu") { return (value.clone(), 0); }
                if let Some((_, replacement)) = replacements.iter().find(|(old, _)| *old == name.as_ref()) {
                    return (super::entry(symbol(replacement), tail), 1);
                }
            }
            let (left, l) = rewrite(&head, replacements, fuel);
            let (right, r) = rewrite(&tail, replacements, fuel);
            if l + r == 0 { (value.clone(), 0) } else { (super::entry(left, right), l + r) }
        }
        fn copy_handler(e: &Evaluator, name: &str, replacements: &[(&str, &str)]) -> Value {
            let Value::Closure(original) = &e.globals[name] else { panic!("host handler") };
            let (body, changes) = rewrite(&original.body, replacements, &mut 4096);
            assert!(changes > 0, "no diagnostic transfer in {name}");
            Value::Closure(Rc::new(Closure {
                #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                aot: std::cell::Cell::new(None),
                parameters: original.parameters.clone(),
                body,
                program: std::cell::OnceCell::new(),
                lexical: original.lexical.clone(),
            }))
        }
        fn diagnostic_mev(e: &mut Evaluator, results: Value, machine: Value) -> Value {
            let form = crate::Reader::new("((rbel-closure (expected-results expected-machine) (rbel-closure (stack results machine) (if (and (id results expected-results) (id machine expected-machine)) stack (err 'diagnostic-transfer-identity)))) 'placeholder 'placeholder)").read_one().unwrap();
            let mut fields = proper_list(form).unwrap();
            fields[1] = quote(results);
            fields[2] = quote(machine);
            e.runtime_form(list(fields)).unwrap()
        }
        fn validate_stack(stack: &Value, expressions: &[Value], environment: &Value, tail: &Value, marker: &Value) {
            let mut remaining = stack.clone();
            for expression in expressions {
                let Value::Pair(link) = remaining else { panic!("missing expression frame") };
                let (frame, rest) = link.borrow().clone();
                let parts = bounded_list(frame, 3).unwrap();
                assert_eq!(parts.len(), 2);
                assert!(identical(&parts[0], expression), "expression identity");
                assert!(identical(&parts[1], environment), "environment identity");
                remaining = rest;
            }
            let Value::Pair(link) = remaining else { panic!("missing future frame") };
            let (frame, rest) = link.borrow().clone();
            let parts = bounded_list(frame, 3).unwrap();
            assert_eq!(parts.len(), 2);
            assert!(matches!(parts[1], Value::Nil));
            let future = bounded_list(parts[0].clone(), 4).unwrap();
            assert_eq!(future.len(), 3);
            assert!(identical(&future[0], marker));
            assert!(identical(&future[1], &symbol("fut")));
            assert!(matches!(future[2], Value::Closure(_)));
            assert!(identical(&rest, tail), "original stack tail identity");
        }
        let mut e = evaluator();
        let original_mev = e.globals["mev"].clone();
        let original_evcall = e.globals["evcall"].clone();
        let original_evcall2 = e.globals["evcall2"].clone();
        let names = ["diagnostic/evcall-pg", "diagnostic/evcall2-pg", "diagnostic/evcall-modern", "diagnostic/evcall2-modern"];
        let clones = [
            copy_handler(&e, "rbel/source-evcall", &[("mev", "diagnostic/mev")]),
            copy_handler(&e, "rbel/reference-evcall2", &[("mev", "diagnostic/mev")]),
            copy_handler(&e, "evcall", &[("rbel/source-evcall", "diagnostic/evcall-pg")]),
            copy_handler(&e, "evcall2", &[("rbel/reference-evcall2", "diagnostic/evcall2-pg")]),
        ];
        for (name, value) in names.iter().zip(clones) { e.globals.insert(Rc::from(*name), value); }
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let destination = list([symbol("unset")]);
        let operands = [quote(destination.clone()), quote(symbol("gm"))];
        let expression = list([symbol("xar"), operands[0].clone(), operands[1].clone()]);
        let operator = list([symbol("lit"), symbol("prim"), symbol("xar")]);
        let environment = list([super::entry(symbol("ambient"), symbol("captured"))]);
        let tail = list([list([quote(symbol("caller")), environment.clone()])]);
        let results = list([symbol("caller-result")]);
        let diagnostic = diagnostic_mev(&mut e, results.clone(), machine.clone());
        e.globals.insert(Rc::from("diagnostic/mev"), diagnostic);
        e.activate_bundled_compiler(false);
        assert!(e.has_bundled_compiler());
        let before = e.expansion_revision;
        for name in names {
            let input_results = if name.contains("evcall2") { super::entry(operator.clone(), results.clone()) } else { results.clone() };
            let arguments = vec![expression.clone(), environment.clone(), tail.clone(), input_results, machine.clone()];
            let first = e.runtime_call(name, arguments.clone()).unwrap();
            let second = e.runtime_call(name, arguments).unwrap();
            let expressions = if name.contains("evcall2") { operands.to_vec() } else { vec![symbol("xar")] };
            validate_stack(&first, &expressions, &environment, &tail, &e.globals["smark"]);
            assert!(!identical(&first, &second), "fresh prefix spine");
            let Value::Pair(first) = first else { unreachable!() };
            let Value::Pair(second) = second else { unreachable!() };
            assert!(!identical(&first.borrow().0, &second.borrow().0), "fresh expression frame");
        }
        assert_eq!(e.expansion_revision, before, "assembly must not execute operands");
        let diagnostic = diagnostic_mev(&mut e, Value::Nil, machine.clone());
        e.globals.insert(Rc::from("diagnostic/mev"), diagnostic);
        e.activate_bundled_compiler(false);
        assert!(e.has_bundled_compiler());
        let mut cases = vec![("diagnostic/mev", vec![tail, Value::Nil, machine.clone()])];
        for name in names {
            let results = if name.contains("evcall2") { list([operator.clone()]) } else { Value::Nil };
            cases.push((name, vec![expression.clone(), Value::Nil, Value::Nil, results, machine.clone()]));
        }
        for (name, args) in &cases { black_box(e.runtime_call(name, args.clone()).unwrap()); }
        let calls = 200u64;
        for sample in 1..=5 {
            for (name, args) in &cases {
                let before = e.expansion_revision;
                let began = Instant::now();
                for _ in 0..calls { black_box(e.runtime_call(name, args.clone()).unwrap()); }
                let elapsed = began.elapsed().as_nanos();
                assert_eq!(e.expansion_revision, before, "prefix changed public state");
                println!("PREFIX\t{sample}\t{name}\t{calls}\t{elapsed}\t0");
            }
        }
        let Value::Pair(destination) = destination else { unreachable!() };
        assert!(identical(&destination.borrow().0, &symbol("unset")));
        assert!(identical(&e.globals["mev"], &original_mev));
        assert!(identical(&e.globals["evcall"], &original_evcall));
        assert!(identical(&e.globals["evcall2"], &original_evcall2));
    }
''' +s[i:];p.write_text(s)
