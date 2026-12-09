use super::{compare_compact_aware, compare_many_compact_aware, contains_compact_candidate, is_valid_compact, CompactComparison};
use super::super::{list, symbol, text_value, Value};

fn compact(text: &str) -> Value {
    list([
        symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
        list([symbol("foreign-integer"), text_value(text)]),
    ])
}

#[test]
fn compact_scanners_validate_digits_and_find_nested_values() {
    for text in ["0", "42", "9007199254740993", "-9007199254740993"] {
        let value = compact(text);
        assert!(contains_compact_candidate(&value), "{text}");
        assert!(is_valid_compact(&value), "{text}");
        assert!(matches!(compare_compact_aware(&list([symbol("outer"), value.clone()]),
                                               &list([symbol("outer"), value])), CompactComparison::Unsupported));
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
    let value = compact("9007199254740993");
    let tail = list([value.clone()]);
    let left = Value::pair(symbol("a"), tail.clone());
    let right = Value::pair(symbol("b"), tail.clone());
    assert!(matches!(compare_compact_aware(&left, &right), CompactComparison::Different));
    let other = Value::pair(symbol("a"), tail);
    assert!(matches!(compare_compact_aware(&left, &other), CompactComparison::Unsupported));
    // A pairwise reduction would reach the compact tail in the first two
    // inputs before noticing the third input's different head.
    assert!(matches!(compare_many_compact_aware(&[left.clone(), other.clone(), right]), CompactComparison::Different));
    assert!(matches!(compare_many_compact_aware(&[left.clone(), other.clone(), other]), CompactComparison::Unsupported));
    assert!(matches!(compare_many_compact_aware(&[symbol("first"), symbol("different"), value.clone()]), CompactComparison::Different));
    assert!(matches!(compare_many_compact_aware(&[symbol("first"), symbol("first"), value]), CompactComparison::Unsupported));

    let cycle = Value::pair(symbol("a"), Value::Nil);
    if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
    assert!(matches!(compare_compact_aware(&cycle, &cycle), CompactComparison::Replay));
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
fn documented_large_integer_examples_run() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    super::super::super::document::check_examples(
        &mut evaluator,
        include_str!("../../areas/rbel/large-integers.rbel.md"),
    ).unwrap();
}

#[test]
fn fresh_bootstrap_installs_compact_equality() {
    let document = super::super::super::source::Document::stdin().unwrap();
    let mut evaluator = super::super::Evaluator::bootstrap(document).unwrap();
    let form = super::super::super::document_repl::read_one(&mut evaluator,
        "(onerr 'unsupported (= (rbel/integer/from-text \"9007199254740993\") 1))",
    ).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(matches!(result, Value::Symbol(name) if name.as_ref() == "unsupported"));
}

#[test]
fn private_predicate_rebinding_does_not_split_number_recognition() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let form = super::super::super::document_repl::read_one(&mut evaluator,
        "(let value (rbel/integer/from-text \"9007199254740993\")
           (set rbel/integer/compact? (fn (x) nil))
           (list (number value) (onerr 'unsupported (= value value))
                 (+ 1 2) (* 1 2)))",
    ).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    let values = super::super::proper_list(result).unwrap();
    assert_eq!(values.len(), 4);
    assert!(matches!(&values[0], Value::Symbol(name) if name.as_ref() == "t"));
    assert!(matches!(&values[1], Value::Symbol(name) if name.as_ref() == "unsupported"));
    assert_eq!(super::super::integer(&values[2]), Some(3));
    assert_eq!(super::super::integer(&values[3]), Some(2));
}

#[test]
fn compact_membership_does_not_bypass_equality_inside_boolean_forms() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for expression in [
        "(let v (rbel/integer/from-text \"9007199254740993\") (onerr 'handled (if (in v v) 'yes 'no)))",
        "(let v (rbel/integer/from-text \"9007199254740993\") (onerr 'handled (and (in v v) t)))",
        "(let v (rbel/integer/from-text \"9007199254740993\") (onerr 'handled (if (in v 1) 'yes 'no)))",
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, expression).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        super::super::super::assert_value(&result, "handled");
    }
}
