use super::{compare_compact_aware, compare_many_compact_aware, contains_compact_candidate, contains_compact_candidate_for_full_traversal, is_valid_compact, map_inputs_may_contain_compact, membership_requires_public, CompactComparison};
use super::super::{list, symbol, text_value, Value};

fn compact(text: &str) -> Value {
    list([
        symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
        list([symbol("foreign-integer"), text_value(text)]),
    ])
}

#[test]
fn experimental_decimal_public_equality() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let cases = [
        r#"(number (rbel/decimal/from-text "0.5"))"#,
        r#"(= (rbel/decimal/to-text (rbel/decimal/from-text "1e-8")) "1e-8")"#,
        r#"(id (onerr 'unsupported (+ (rbel/decimal/from-text "0.5") 1)) 'unsupported)"#,
        r#"(let f (fn (x) (+ x 1)) (id (onerr 'unsupported (f (rbel/decimal/from-text "0.5"))) 'unsupported))"#,
        r#"(let text (list \1) (xdr text text) (no (number (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal text)))))"#,
        r#"(id (onerr 'unsupported (prs (rbel/decimal/from-text "0.5"))) 'unsupported)"#,
        r#"(id (onerr 'unsupported (prs (list 'outer (rbel/decimal/from-text "0.5")))) 'unsupported)"#,
        r#"(id (onerr 'invalid (rbel/decimal/from-text "1e+")) 'invalid)"#,
        r#"(= (list (rbel/decimal/from-text "0.5")) (list (/ 1 2)))"#,
        r#"(= (rbel/decimal/from-text "0.5") (/ 1 2) (rbel/decimal/from-text "5e-1"))"#,
        r#"(= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (/ 1 2))"#,
        r#"(= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "1e-8")) (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.00000001")))"#,
        r#"(= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "10e999999999999999999999")) (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "1e1000000000000000000000")))"#,
        r#"(= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "-0e99999999999999999999")) 0)"#,
        r#"(= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "1000.0")) (rbel/integer/from-text "1000"))"#,
        r#"(mem (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (list (/ 1 2)))"#,
        r#"(id (cadr (get (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (list (list (/ 1 2) 'found)))) 'found)"#,
        r#"(no (= (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal "0.5")) (/ 1 3)))"#,
    ];
    for expression in cases {
        let form = super::super::super::document_repl::read_one(&mut evaluator, expression).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{expression}");
    }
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
fn compact_equality_is_used_in_callbacks_and_collections() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for expression in [
        r#"(let v (rbel/integer/from-text "128512") (let w (rbel/integer/from-text "128512") (if (and (= v w) (in v w) (mem v (list w)) (id (cadr (get v (list (list w 'found)))) 'found)) 'ok 'bad)))"#,
        r#"(let v (rbel/integer/from-text "128512") (let events (list 'start) (let answer (map (fn (x) (do (xdr events (join 'hit (cdr events))) (= x v))) (list v 'other v)) (if (and (= answer '(t nil t)) (= (cdr events) '(hit hit hit))) 'ok 'bad))))"#,
        r#"(let v (rbel/integer/from-text "128512") (let f (fn (x) (in x v)) (if (and (f v) (no (f 'other))) 'ok 'bad)))"#,
        r#"(let v (rbel/integer/from-text "128512") (if (and (in v v) (no (in v 'other)) (and (in v v) t)) 'ok 'bad))"#,
        r#"(let v (rbel/integer/from-text "128512") (let w (rbel/integer/from-text "128512") (let xs (list 'other w) (if (and (id (find (fn (x) (= x v)) xs) w) (= (keep (fn (x) (= x v)) xs) (list v)) (some (fn (x) (= x v)) xs) (all (fn (x) (in x 'other v)) xs)) 'ok 'bad))))"#,
        r#"(let v 'other (let f (fn (x) (in x v)) (do (set v (rbel/integer/from-text "128512")) (if (and (f v) (no (f 'other))) 'ok 'bad))))"#,
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, expression).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        super::super::super::assert_value(&result, "ok");
    }
}

#[test]
fn compact_equality_survives_long_callback_sequences() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let zeros = vec!["0"; 520].join(",");
    let source = format!(r#"
      (let ordinary (cdr (json/decode "[{zeros}]"))
        (let value (rbel/integer/from-text "9007199254740993")
          (let values (append ordinary (list value))
            (let events (list 'start)
              (let results (map (fn (x) (do (xdr events (join 'hit (cdr events))) (= x value))) values)
                (if (and (id (car (rev results)) t)
                         (= (len (cdr events)) 521)
                         (id (find (fn (x) (= x value)) values) value)) 'ok 'bad))))))
    "#);
    let form = super::super::super::document_repl::read_one(&mut evaluator, &source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    super::super::super::assert_value(&result, "ok");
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
           (list (number value) (onerr 'unsupported (= value value))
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
