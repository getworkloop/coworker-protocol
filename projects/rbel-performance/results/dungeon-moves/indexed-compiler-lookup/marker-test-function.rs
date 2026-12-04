    fn compiler_cell_index_declines_malformed_cyclic_and_alternate_operands() {
        let mut evaluator = evaluator();
        let valid_globe = evaluator.globals["globe"].clone();
        let first = Value::pair(symbol("target"), symbol("kept"));
        let malformed = list([first.clone(), symbol("malformed-row")]);
        let improper = Value::pair(first.clone(), symbol("dotted-tail"));
        let cycle = Value::pair(first.clone(), Value::Nil);
        let Value::Pair(link) = &cycle else { unreachable!() };
        link.borrow_mut().1 = cycle.clone();
        for (case, entries) in [malformed, improper, cycle.clone(), Value::Stream(0)].into_iter().enumerate() {
            eprintln!("INDEX_MARK case={} before_install_corrupt", case);
            compiler_cell_install_globe(&mut evaluator, &entries);
            eprintln!("INDEX_MARK case={} after_install_before_reject", case);
            assert!(evaluator.public_cell(&symbol("target"), &entries).is_none());
            assert!(evaluator.compiler_public_cell(&symbol("target"), &entries, PUBLIC_LOOKUP_LIMIT).is_none());
            // Preserve positive-before-malformed behavior in the intentionally
            // corrupt current globe, without invoking an unrelated formatter.
            eprintln!("INDEX_MARK case={} before_positive", case);
            compiler_cell_compare_original(&mut evaluator, symbol("target"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            // The original formatter itself loops on a cyclic current globe.
            // Its existing reentrant guard isolates the exact bounded Result.
            eprintln!("INDEX_MARK case={} after_positive_before_guarded", case);
            let formatting = evaluator.formatting;
            evaluator.formatting = true;
            compiler_cell_compare_original(&mut evaluator, symbol("missing"), entries.clone(), PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            evaluator.formatting = formatting;
            eprintln!("INDEX_MARK case={} after_guarded_before_restore", case);
            // Also exercise normal error formatting on the SAME malformed or
            // cyclic operand, with the original valid public environment.
            compiler_cell_install_globe(&mut evaluator, &valid_globe);
            eprintln!("INDEX_MARK case={} before_normal_alternate", case);
            compiler_cell_compare_original(&mut evaluator, symbol("missing"), entries, PUBLIC_LOOKUP_FUEL.with(Clone::clone));
            eprintln!("INDEX_MARK case={} after_normal_alternate", case);
        }
        link.borrow_mut().1 = Value::Nil;
        let (entries, target) = compiler_cell_rows(480, 450);
        compiler_cell_install_globe(&mut evaluator, &entries);
        evaluator.public_cell(&symbol("lookup-target"), &entries).unwrap();
        let alternate = list(std::iter::repeat_n(Value::Nil, PUBLIC_LOOKUP_LIMIT));
        let shorter = list(std::iter::repeat_n(Value::Nil, 32));
        assert!(!PUBLIC_LOOKUP_FUEL.with(|fuel| identical(&alternate, fuel)));
        compiler_cell_compare_original(&mut evaluator, symbol("lookup-target"), entries.clone(), alternate);
        compiler_cell_compare_original(&mut evaluator, symbol("lookup-target"), entries.clone(), shorter);
        let other_entries = list([target]);
        assert!(evaluator.compiler_public_cell(&symbol("lookup-target"), &other_entries, PUBLIC_LOOKUP_LIMIT).is_none());
        compiler_cell_compare_original(&mut evaluator, symbol("lookup-target"), other_entries, PUBLIC_LOOKUP_FUEL.with(Clone::clone));
    }

