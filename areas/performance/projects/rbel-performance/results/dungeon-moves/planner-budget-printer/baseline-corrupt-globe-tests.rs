    fn corrupt_globe_original_probe(kind: &str) {
        let mut evaluator = evaluator();
        let row = Value::pair(symbol("target"), symbol("kept"));
        let cycle = Value::pair(row, Value::Nil);
        let Value::Pair(link) = &cycle else { unreachable!() };
        link.borrow_mut().1 = cycle.clone();
        evaluator.runtime_call("rbel-bind", vec![symbol("globe"), cycle.clone()]).unwrap();
        evaluator.public_cells = None;
        eprintln!("BASELINE_CORRUPT_GLOBE before kind={} spine_cells=1 cyclic=true fuel=512 key=missing", kind);
        if kind == "formatter_only" {
            let text = evaluator.error_text(symbol("public-plan-lookup-budget"));
            eprintln!("BASELINE_CORRUPT_GLOBE formatter_returned {:?}", text);
        } else {
            if kind == "guarded_lookup" { evaluator.formatting = true; }
            let result = public_plan_cell(&mut evaluator, &[symbol("missing"), cycle.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone)]);
            evaluator.formatting = false;
            match result {
                Err(error) => { eprintln!("BASELINE_CORRUPT_GLOBE lookup_returned_error {:?}", error); assert_eq!(error, "public-plan-lookup-budget"); }
                Ok(_) => panic!("original missing cyclic lookup must exhaust fuel"),
            }
        }
        link.borrow_mut().1 = Value::Nil;
    }
    #[test]
    fn compiler_cell_baseline_corrupt_globe_normal_lookup() { corrupt_globe_original_probe("normal_lookup"); }
    #[test]
    fn compiler_cell_baseline_corrupt_globe_guarded_lookup() { corrupt_globe_original_probe("guarded_lookup"); }
    #[test]
    fn compiler_cell_baseline_corrupt_globe_formatter_only() { corrupt_globe_original_probe("formatter_only"); }
