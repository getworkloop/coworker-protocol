use super::{compare_compact_aware, compare_many_compact_aware, contains_compact_candidate, contains_compact_candidate_for_full_traversal, is_valid_compact, map_inputs_may_contain_compact, membership_requires_public, CompactComparison};
use super::super::{list, symbol, text_value, Value};

fn compact(text: &str) -> Value {
    list([
        symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
        list([symbol("foreign-integer"), text_value(text)]),
    ])
}

#[test]
fn exact_number_bridge_reads_existing_numeric_representations() {
    use super::exact_arithmetic::Rational;
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for (source, expected) in [
        ("(/ 1 2)", Rational::from_parts(false, "1", "2").unwrap()),
        ("(rbel/decimal/from-text \"0.5\")", Rational::from_parts(false, "1", "2").unwrap()),
        ("(rbel/integer/from-text \"9007199254740993\")", Rational::from_parts(false, "9007199254740993", "1").unwrap()),
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let value = evaluator.evaluate_bel(form).unwrap();
        let exact = super::exact_number(&value, 100).expect(source);
        assert_eq!(exact.real, expected, "{source}");
        assert_eq!(exact.imaginary, Rational::from_parts(false, "0", "1").unwrap());
        assert_eq!(super::exact_number(&super::exact_value(&exact), 100), Some(exact));
    }
    let cycle = Value::pair(symbol("t"), Value::Nil);
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
    let malformed = list([symbol("lit"), symbol("num"),
        list([symbol("+"), cycle.clone(), list([symbol("t")])]),
        list([symbol("+"), Value::Nil, list([symbol("t")])])]);
    assert!(super::exact_number(&malformed, 100).is_none());
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
}

#[test]
fn exact_number_rejects_cyclic_and_malformed_component_text() {
    use super::exact_arithmetic::{Complex, Rational};
    let value = super::exact_value(&Complex {
        real: Rational::from_parts(false, "1", "2").unwrap(),
        imaginary: Rational::from_parts(false, "0", "1").unwrap(),
    });
    let [_, _, _, _, descriptor] = super::fields(&value).unwrap();
    let [_, real, _] = super::fields(&descriptor).unwrap();
    let [_, numerator, denominator] = super::fields(&real).unwrap();
    for text in [numerator, denominator] {
        let Value::Pair(cell) = text else { panic!("expected text") };
        let original = cell.borrow().1.clone();
        cell.borrow_mut().1 = Value::Pair(cell.clone());
        assert!(super::exact_number(&value, 100).is_none());
        assert!(!super::is_valid_exact(&value));
        cell.borrow_mut().1 = symbol("improper");
        assert!(super::exact_number(&value, 100).is_none());
        cell.borrow_mut().1 = original;
    }
    assert!(super::exact_number(&value, 100).is_some());
}

#[test]
fn larger_decimal_exponents_and_live_components_work() {
    use super::exact_arithmetic::Rational;
    let fraction = Rational::from_decimal("1e-10001", 100_000).unwrap();
    let (_, numerator, denominator) = fraction.parts();
    assert_eq!(numerator, "1");
    assert_eq!(denominator.len(), 10002);

    let value = Rational::from_parts(false, "5000", "1").unwrap();
    let component = super::exact_bel_component(&value).unwrap();
    let [_sign, numerator, _denominator] = super::fields(&component).unwrap();
    assert_eq!(super::super::proper_list(numerator).unwrap().len(), 5000);
}

#[test]
fn exact_arithmetic_dispatch_combines_compact_and_ordinary_numbers() {
    use super::exact_arithmetic::Rational;
    let decimal = list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("decimal"),
        list([symbol("foreign-decimal"), text_value("0.5")])]);
    let integer = compact("1000");
    let arguments = list([decimal, integer]);
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let sum = super::exact_arithmetic_call(&mut evaluator, &symbol("+"), &arguments).unwrap();
    assert!(super::is_valid_exact(&sum));
    let exact = super::exact_number(&sum, 100).unwrap();
    assert_eq!(exact.real, Rational::from_parts(false, "2001", "2").unwrap());
    let zero = list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
        list([symbol("foreign-integer"), text_value("0")])]);
    assert!(super::exact_arithmetic_call(&mut evaluator, &symbol("/"), &list([sum, zero])).is_err());
}

#[test]
fn json_encodes_exact_and_compact_integers_in_both_numeric_schemas() {
    use std::path::Path;
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let schema = include_str!("../../areas/rbel/stdlib/json/schema.rbel.md");
    let json = include_str!("../../areas/rbel/stdlib/json/json.rbel.md")
        .replace("(require \"schema.rbel.md\")", "");
    super::super::super::document::run_source(&mut evaluator, Path::new("schema.rbel.md"), schema, |_, _| Ok(())).unwrap();
    super::super::super::document::run_source(&mut evaluator, Path::new("json.rbel.md"), &json, |_, _| Ok(())).unwrap();
    crate::document::check_named_example(
        &mut evaluator, include_str!("../../areas/rbel/test-number-json.rbel.md"),
        "json_encodes_exact_and_compact_integers_in_both_numeric_schemas",
    ).unwrap();
}

#[test]
fn compact_scanners_validate_digits_and_find_nested_values() {
    for text in ["0", "42", "9007199254740993", "-9007199254740993"] {
        let value = compact(text);
        assert!(contains_compact_candidate(&value), "{text}");
        assert!(is_valid_compact(&value), "{text}");
        assert!(matches!(compare_compact_aware(&list([symbol("outer"), value.clone()]),
                                               &list([symbol("outer"), value])), CompactComparison::NumericEqual));
    }
    for text in ["", "-", "-0", "01", "-01", "1.5", "1e5", "x"] {
        let value = compact(text);
        assert!(contains_compact_candidate(&value), "{text}");
        assert!(!is_valid_compact(&value), "{text}");
    }
    assert!(!contains_compact_candidate(&list([symbol("ordinary"), text_value("42")])));
    assert!(!is_valid_compact(&list([symbol("ordinary"), text_value("42")])));
}

#[test]
fn compact_scanners_terminate_on_cyclic_and_mutated_values() {
    let cycle = Value::pair(symbol("ordinary"), Value::Nil);
    if let Value::Pair(pair) = &cycle {
        pair.borrow_mut().1 = cycle.clone();
    }
    assert!(!contains_compact_candidate(&cycle));
    assert!(!is_valid_compact(&cycle));

    let text = Value::pair(Value::Character('1'), Value::Nil);
    if let Value::Pair(pair) = &text {
        pair.borrow_mut().1 = text.clone();
    }
    let malformed = list([
        symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
        list([symbol("foreign-integer"), text]),
    ]);
    assert!(contains_compact_candidate(&malformed));
    assert!(!is_valid_compact(&malformed));
}

#[test]
fn compact_equality_scan_preserves_short_circuit_and_cycles() {
    // The JSON integer constructor shares one denominator across components.
    let integer = super::super::integer_value;
    assert!(matches!(compare_compact_aware(&integer(32768), &integer(32768)), CompactComparison::Equal));
    let shared = list([symbol("leaf")]);
    let repeated = list([shared.clone(), shared.clone()]);
    let other_leaf = list([symbol("leaf")]);
    let other_tree = list([other_leaf.clone(), other_leaf.clone()]);
    assert!(matches!(compare_compact_aware(&repeated, &other_tree), CompactComparison::Equal));
    let Value::Pair(cell) = &other_leaf else { unreachable!() };
    cell.borrow_mut().0 = symbol("changed");
    assert!(matches!(compare_compact_aware(&repeated, &other_tree), CompactComparison::Different));
    cell.borrow_mut().0 = other_leaf.clone();
    assert!(matches!(compare_compact_aware(&other_tree, &other_tree), CompactComparison::Replay));
    cell.borrow_mut().0 = Value::Nil;

    let value = compact("9007199254740993");
    let tail = list([value.clone()]);
    let left = Value::pair(symbol("a"), tail.clone());
    let right = Value::pair(symbol("b"), tail.clone());
    assert!(matches!(compare_compact_aware(&left, &right), CompactComparison::Different));
    let other = Value::pair(symbol("a"), tail);
    assert!(matches!(compare_compact_aware(&left, &other), CompactComparison::NumericEqual));
    // A pairwise reduction would reach the compact tail in the first two
    // inputs before noticing the third input's different head.
    assert!(matches!(compare_many_compact_aware(&[left.clone(), other.clone(), right]), CompactComparison::Different));
    assert!(matches!(compare_many_compact_aware(&[left.clone(), other.clone(), other]), CompactComparison::NumericEqual));
    assert!(matches!(compare_many_compact_aware(&[symbol("first"), symbol("different"), value.clone()]), CompactComparison::Different));
    assert!(matches!(compare_many_compact_aware(&[symbol("first"), symbol("first"), value]), CompactComparison::NumericDifferent));

    let cycle = Value::pair(symbol("a"), Value::Nil);
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
    assert!(matches!(compare_compact_aware(&cycle, &cycle), CompactComparison::Replay));
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
}

#[test]
fn membership_guard_follows_comparison_order_and_declines_uncertainty() {
    let v = compact("1000");
    let ordinary = list([symbol("value"), symbol("value")]);
    assert!(!membership_requires_public(&symbol("in"), &list([ordinary, symbol("foo")])));
    assert!(membership_requires_public(&symbol("in"), &list([v.clone(), symbol("foo")])));
    assert!(!membership_requires_public(&symbol("in"), &list([symbol("a"), symbol("a"), v.clone()])));
    assert!(membership_requires_public(&symbol("in"), &list([symbol("a"), symbol("b"), v.clone()])));
    assert!(membership_requires_public(&symbol("mem"), &list([symbol("a"), list([v.clone()])])));
    assert!(membership_requires_public(&symbol("mem"), &list([symbol("a"), symbol("improper")])));
    assert!(membership_requires_public(&symbol("mem"), &list([symbol("a"), Value::Nil, symbol("id")])));
    let cycle = Value::pair(symbol("b"), Value::Nil);
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
    assert!(membership_requires_public(&symbol("mem"), &list([symbol("a"), cycle.clone()])));
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
}

#[test]
fn optimization_scan_declines_on_budget_exhaustion() {
    let long = list((0..600).map(|_| symbol("ordinary")));
    assert!(contains_compact_candidate(&long));
    assert!(!is_valid_compact(&long));
    let unary = list((0..999).map(|_| symbol("t")));
    assert!(!contains_compact_candidate(&unary));
    let cyclic = Value::pair(symbol("t"), Value::Nil);
    if let Value::Pair(pair) = &cyclic { pair.borrow_mut().1 = cyclic.clone(); }
    assert!(!contains_compact_candidate(&cyclic));
    if let Value::Pair(pair) = &cyclic { pair.borrow_mut().1 = Value::Nil; }
}

#[test]
fn full_scan_handles_long_shared_cyclic_and_improper_spines() {
    let mut long = symbol("tail");
    for _ in 0..5000 { long = Value::pair(symbol("t"), long); }
    let shared = list([long.clone(), long.clone()]);
    assert!(contains_compact_candidate(&shared)); // bounded scan declines
    assert!(!contains_compact_candidate_for_full_traversal(&shared));
    let dotted = Value::pair(symbol("t"), compact("9007199254740993"));
    assert!(contains_compact_candidate_for_full_traversal(&dotted));
    let cycle = Value::pair(symbol("t"), Value::Nil);
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
    assert!(!contains_compact_candidate_for_full_traversal(&cycle));
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
    // Drop the long spine iteratively to avoid recursive Rc destruction.
    drop(shared);
    while let Value::Pair(pair) = long {
        long = std::mem::replace(&mut pair.borrow_mut().1, Value::Nil);
    }
}

#[test]
fn map_scan_single_input_keeps_spine_and_elements_distinct() {
    let mut check = super::MapCompact::default();
    let mut inspect = |row| check.check(&list([symbol("callback"), row]));
    assert!(!inspect(list([symbol("lit"), symbol("num"), symbol("foreign")])));
    let rows = list([symbol("ordinary"), compact("9007199254740993")]);
    let Value::Pair(root) = &rows else { unreachable!() };
    assert!(inspect(rows.clone()));
    root.borrow_mut().1 = symbol("dotted");
    assert!(inspect(rows.clone()));
    root.borrow_mut().1 = rows.clone();
    assert!(inspect(rows.clone()));
    root.borrow_mut().1 = Value::Nil;
    root.borrow_mut().0 = rows.clone();
    assert!(!inspect(rows.clone()));
    root.borrow_mut().0 = symbol("ordinary");
    assert!(!inspect(rows));
}

#[test]
fn map_scan_single_input_rechecks_reachable_aliases_and_empty_lists() {
    let mut check = super::MapCompact::default();
    // A one-row map need not walk an unrelated private binding. Holding
    // the far cell borrowed makes any traversal beyond the budget fail.
    let far = list([symbol("unused")]);
    let Value::Pair(end) = &far else { unreachable!() };
    let mut capture = far.clone();
    for _ in 0..=super::MAP_CALLBACK_LIMIT {
        capture = Value::pair(symbol("row"), capture);
    }
    let binding = Value::pair(symbol("private"), capture);
    let callback = list([symbol("lit"), symbol("clo"), list([binding.clone()]),
                         list([symbol("x")]), symbol("x")]);
    let input = list([symbol("item")]);
    let args = list([callback.clone(), input.clone()]);
    {
        let _guard = end.borrow_mut();
        assert!(check.check(&args));
        assert!(check.check(&list([callback.clone(), input.clone(), input])));
        assert!(!check.check(&list([callback, Value::Nil])));
    }
    let Value::Pair(cell) = binding else { unreachable!() };
    cell.borrow_mut().1 = Value::Nil;
    assert!(!check.check(&args));

    let tag = list([symbol("foreign")]);
    let callback = list([symbol("lit"), symbol("num"), symbol("foreign")]);
    let payload = list([Value::pair(symbol("lit"), Value::pair(symbol("num"), tag.clone()))]);
    let row = list([symbol("row")]);
    let args = list([payload.clone(), row.clone()]);
    assert!(check.check(&args));
    assert!(check.check(&args));
    assert!(!check.check(&list([payload.clone(), Value::Nil])));
    assert!(!check.check(&list([payload.clone(), row.clone(), Value::Nil])));
    let mut peer = super::super::Evaluator::for_stdin_document().unwrap();
    peer.runtime_call("xar", vec![tag.clone(), symbol("ordinary")]).unwrap();
    assert!(!check.check(&args));
    assert!(check.check(&list([callback, row])));
    assert!(!check.check(&args));
    peer.runtime_call("xar", vec![tag, symbol("foreign")]).unwrap();
    assert!(check.check(&args));
}

#[test]
fn map_scan_single_input_matches_the_graph_walk_across_joins_and_cycles() {
    let mut plan = super::MapCompact::default();
    let tag = compact("9007199254740993");
    let long = text_value(&"x".repeat(600));
    assert!(contains_compact_candidate(&long));
    assert!(!contains_compact_candidate_for_full_traversal(&long));
    let ordinary = list([long.clone()]);
    let present = list([tag.clone()]);
    for first in 0..5 {
        for next in 0..5 {
            let a = list([symbol("a")]);
            let b = list([symbol("b")]);
            let c = list([symbol("c")]);
            let [Value::Pair(root), Value::Pair(second), Value::Pair(last)] = [&a, &b, &c] else { unreachable!() };
            let edges = [Value::Nil, a.clone(), b.clone(), c.clone(), symbol("dotted")];
            root.borrow_mut().1 = b.clone();
            second.borrow_mut().1 = c.clone();
            last.borrow_mut().1 = edges[next].clone();
            root.borrow_mut().0 = edges[first].clone();
            for call in [ordinary.clone(), present.clone(), list([a.clone()]), a.clone()] {
                for head in [long.clone(), c.clone(), a.clone(), tag.clone()] {
                    second.borrow_mut().0 = head;
                    for row in [a.clone(), b.clone(), c.clone(), Value::Nil, symbol("bad")] {
                        let args = list([call.clone(), row]);
                        let expected = map_inputs_may_contain_compact(&args);
                        for _ in 0..2 {
                            assert_eq!(plan.check(&args), expected, "head {first} tail {next}");
                        }
                    }
                }
            }
            // Break the test's possible self and mutual cycles.
            root.borrow_mut().0 = Value::Nil;
            second.borrow_mut().0 = Value::Nil;
            last.borrow_mut().1 = Value::Nil;
        }
    }
    assert!(!plan.check(&list([ordinary, list([long])])));
}

#[cfg(rbel_startup_images)]
#[test]
fn map_scan_single_input_forgets_detached_tags_on_peer_writes_and_drops() {
    let mut plan = super::MapCompact::default();
    let owner = super::super::Evaluator::for_stdin_document().unwrap();
    let mut peer = super::super::Evaluator::for_stdin_document().unwrap();
    let current = owner.expansion_revision;
    let tag = compact("9007199254740993");
    let binding = Value::pair(symbol("capture"), tag.clone());
    let other = list([symbol("other")]);
    let args = list([list([binding.clone()]), list([symbol("row")])]);
    assert!(plan.check(&args));
    let (observed, initial) = plan.tag.as_ref().unwrap().clone();
    assert_eq!(initial, crate::SYNTAX_WRITES.get());
    assert_eq!(observed.strong_count(), 1);
    // A same-value edit must still invalidate the witness.
    peer.runtime_call("xdr", vec![binding.clone(), tag.clone()]).unwrap();
    assert_ne!(initial, crate::SYNTAX_WRITES.get());
    assert!(plan.check(&args));
    assert_eq!(plan.tag.as_ref().unwrap().1, crate::SYNTAX_WRITES.get());
    peer.runtime_call("xdr", vec![binding.clone(), other.clone()]).unwrap();
    assert_eq!(owner.expansion_revision, current);
    assert!(contains_compact_candidate_for_full_traversal(&tag));
    assert!(!plan.check(&args));
    assert!(!plan.check(&list([other, list([symbol("row")])])));
    peer.runtime_call("xdr", vec![binding, tag]).unwrap();
    assert!(plan.check(&args));
    drop(args);
    assert!(observed.upgrade().is_none());
}

#[cfg(rbel_startup_images)]
#[test]
fn map_scan_single_input_disables_reuse_when_the_write_counter_saturates() {
    // Saturation must be confined to this disposable thread.
    std::thread::spawn(|| {
        let mut plan = super::MapCompact::default();
        let tag = list([symbol("foreign")]);
        let capture = Value::pair(symbol("lit"), Value::pair(symbol("num"), tag.clone()));
        let args = list([capture, list([symbol("one")])]);
        let Value::Pair(third) = tag else { unreachable!() };
        crate::SYNTAX_WRITES.set(u64::MAX - 1);
        assert!(plan.check(&args));
        third.borrow_mut().0 = symbol("ordinary");
        assert!(!plan.check(&args));
        third.borrow_mut().0 = symbol("foreign");
        assert!(plan.check(&args));
        third.borrow_mut().0 = symbol("ordinary");
        assert_eq!(crate::SYNTAX_WRITES.get(), u64::MAX);
        assert!(!plan.check(&args));
    }).join().unwrap();
}

#[test]
fn map_scan_stops_at_the_shortest_input() {
    let value = compact("9007199254740993");
    let longer = list([symbol("first"), value.clone()]);
    let shorter = list([symbol("first")]);
    assert!(!map_inputs_may_contain_compact(&list([symbol("callback"), longer.clone(), Value::Nil])));
    assert!(!map_inputs_may_contain_compact(&list([symbol("callback"), longer.clone(), shorter])));
    assert!(map_inputs_may_contain_compact(&list([symbol("callback"), longer.clone(), longer])));
    let captured = list([symbol("callback"), value]);
    assert!(!map_inputs_may_contain_compact(&list([captured.clone(), Value::Nil])));
    assert!(map_inputs_may_contain_compact(&list([captured, list([symbol("item")])])));
}

#[test]
fn documented_compact_comparisons_run() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    super::super::super::document::check_examples(
        &mut evaluator,
        include_str!("../../areas/rbel/compact-integer-comparison.rbel.md"),
    ).unwrap();
}

#[test]
fn documented_large_integer_examples_run() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    super::super::super::document::check_examples(
        &mut evaluator,
        include_str!("../../areas/rbel/large-integers.rbel.md"),
    ).unwrap();
}

#[test]
fn documented_exact_arithmetic_examples_run() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    assert!(evaluator.reference_equality.is_some());
    assert!(evaluator.reference_example_result.is_some());
    super::super::super::document::check_examples(
        &mut evaluator,
        include_str!("../../areas/rbel/exact-arithmetic.rbel.md"),
    ).unwrap();
}

#[test]
fn fresh_bootstrap_installs_compact_equality() {
    let document = super::super::super::source::Document::stdin().unwrap();
    let mut evaluator = super::super::Evaluator::bootstrap(document).unwrap();
    let form = super::super::super::document_repl::read_one(&mut evaluator,
        "(= (rbel/integer/from-text \"9007199254740993\") 1)",
    ).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(matches!(result, Value::Nil));
}

#[test]
fn private_predicate_rebinding_does_not_split_number_recognition() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let form = super::super::super::document_repl::read_one(&mut evaluator,
        "(let value (rbel/integer/from-text \"9007199254740993\")
           (set rbel/integer/compact? (fn (x) nil))
           (list (bel/number value) (bel/onerr 'unsupported (= value value))
                 (+ 1 2) (* 1 2)))",
    ).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    let values = super::super::proper_list(result).unwrap();
    assert_eq!(values.len(), 4);
    assert!(matches!(&values[0], Value::Symbol(name) if name.as_ref() == "t"));
    assert!(matches!(&values[1], Value::Symbol(name) if name.as_ref() == "t"));
    assert_eq!(super::super::integer(&values[2]), Some(3));
    assert_eq!(super::super::integer(&values[3]), Some(2));
}

#[test]
fn simple_equality_checks_live_data_in_comparison_order() {
    use super::simple_equal;
    let row = |n: usize| list([symbol("x"), list((0..n).map(|_| symbol("t")))]);
    let left = row(256);
    let right = row(256);
    assert_eq!(simple_equal(&left, &right), Some(true));
    assert_eq!(simple_equal(&left, &row(255)), Some(false));
    let Value::Pair(root) = &right else { unreachable!() };
    root.borrow_mut().0 = symbol("edited");
    assert_eq!(simple_equal(&left, &right), Some(false));
    let descriptor = compact("42");
    let tail = list([descriptor]);
    assert_eq!(simple_equal(&tail, &tail), None);
    let a = Value::pair(symbol("a"), tail.clone());
    let b = Value::pair(symbol("b"), tail.clone());
    assert_eq!(simple_equal(&a, &b), Some(false));
    let opaque = Value::Primitive(super::Primitive::Id);
    assert_eq!(simple_equal(&opaque, &opaque), None);
    assert_eq!(simple_equal(&opaque, &symbol("a")), Some(false));
}

#[test]
fn simple_equality_declines_cycles_and_bounds_both_axes() {
    use super::simple_equal;
    let cycle = Value::pair(symbol("a"), Value::Nil);
    let Value::Pair(root) = &cycle else { unreachable!() };
    root.borrow_mut().1 = cycle.clone();
    assert_eq!(simple_equal(&cycle, &cycle), None);
    assert_eq!(simple_equal(&cycle, &list([symbol("b")])), Some(false));
    root.borrow_mut().1 = Value::Nil;
    root.borrow_mut().0 = cycle.clone();
    assert_eq!(simple_equal(&cycle, &cycle), None);
    root.borrow_mut().0 = Value::Nil;
    let long = list((0..512).map(|_| Value::Nil));
    assert_eq!(simple_equal(&long, &long), None);
}

#[test]
fn cached_unary_lengths_follow_shared_head_and_tail_edits() {
    let mut cache = super::UnaryLengths::default();
    let tail = list([symbol("t")]);
    let left = Value::pair(symbol("t"), tail.clone());
    let right = list([symbol("t"), symbol("t")]);
    assert_eq!(super::scan_equal(&left, &right, &mut cache), Some(true));
    let Value::Pair(cell) = &tail else { unreachable!() };
    cell.borrow_mut().1 = list([symbol("t")]);
    assert_eq!(super::scan_equal(&left, &right, &mut cache), Some(false));
    cell.borrow_mut().1 = Value::Nil;
    assert_eq!(super::scan_equal(&left, &right, &mut cache), Some(true));
    cell.borrow_mut().0 = symbol("changed");
    assert_eq!(super::scan_equal(&left, &right, &mut cache), None);
}

#[test]
fn unary_comparison_covers_the_scan_budget_and_declines_longer_lists() {
    let unary = |n| list((0..n).map(|_| symbol("t")));
    let mut lengths = super::UnaryLengths::default();
    let limit = unary(super::UNARY_LIMIT);
    assert_eq!(super::scan_equal(&limit, &unary(super::UNARY_LIMIT), &mut lengths), Some(true));
    assert_eq!(super::scan_equal(&limit, &unary(512), &mut lengths), Some(false));
    let longer = Value::pair(symbol("t"), limit.clone());
    assert_eq!(super::scan_equal(&limit, &longer, &mut lengths), None);
}

#[test]
fn compact_marks_release_shared_cells_on_success_decline_and_budget_exhaustion() {
    let shared = list([symbol("plain")]);
    let Value::Pair(cell) = &shared else { unreachable!() };
    let graph = list([shared.clone(), shared.clone()]);
    let count = std::rc::Rc::strong_count(cell);
    assert!(!contains_compact_candidate(&graph));
    assert!(!cell.compact_seen.get());
    cell.borrow_mut().0 = compact("42");
    for _ in 0..2 {
        assert!(contains_compact_candidate(&graph));
        assert!(!cell.compact_seen.get());
    }
    cell.borrow_mut().0 = symbol("plain");
    cell.borrow_mut().1 = shared.clone();
    assert!(!contains_compact_candidate_for_full_traversal(&graph));
    assert!(!cell.compact_seen.get());
    cell.borrow_mut().1 = Value::Nil;
    assert!(super::scan_compact_candidate(&shared, Some(0)));
    assert!(!cell.compact_seen.get());
    assert_eq!(std::rc::Rc::strong_count(cell), count);
    assert!(!contains_compact_candidate(&graph));
}

#[cfg(rbel_startup_images)]
#[test]
fn mixed_version_keys_reuse_numerators_and_follow_alias_edits() {
    use super::{fields, version_key_equal, UnaryLengths};
    let mut cache = UnaryLengths::default();
    let id = crate::eval::integer_value(4097);
    let [_, _, real, _] = fields(&id).unwrap();
    let [_, Value::Pair(root), _] = fields(&real).unwrap() else { unreachable!() };
    let key = |n| list([symbol("message"), n]);
    let query = key(id);
    for n in 4080..=4097 {
        let row = key(compact(&n.to_string()));
        assert_eq!(version_key_equal(&query, &row, &mut cache), Some(n == 4097));
    }
    assert_eq!(cache.entries[&std::rc::Rc::as_ptr(&root)].1, 4097);
    assert_eq!(cache.length(&root), None);
    let alias = root.borrow().1.clone();
    let Value::Pair(second) = &alias else { unreachable!() };
    let tail = second.borrow().1.clone();
    second.borrow_mut().1 = Value::Nil;
    assert_eq!(version_key_equal(&key(compact("2")), &query, &mut cache), Some(true));
    second.borrow_mut().0 = symbol("bad");
    assert_eq!(version_key_equal(&query, &key(compact("2")), &mut cache), None);
    *second.borrow_mut() = (symbol("t"), alias.clone());
    let cyclic = version_key_equal(&query, &key(compact("2")), &mut cache);
    second.borrow_mut().1 = tail;
    assert_eq!(cyclic, None);
    assert_eq!(version_key_equal(&query, &key(compact("4097")), &mut cache), Some(true));
}
