use super::{compare_compact_aware, compare_many_compact_aware, contains_compact_candidate, contains_compact_candidate_for_full_traversal, is_valid_compact, map_inputs_may_contain_compact, membership_requires_public, CompactComparison};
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
fn long_callback_inputs_preserve_compact_values_and_effect_order() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let zeros = vec!["0"; 520].join(",");
    let source = format!(r#"
      (let ordinary (cdr (json/decode "[{zeros}]"))
        (let value (rbel/integer/from-text "9007199254740993")
          (let values (append ordinary (list value))
            (and (id (car (rev (map idfn values))) value)
                 (id (onerr 'handled (map (fn (x) (= x 0)) values)) 'handled)
                 (id (find (fn (x) (= x 'hit)) (cons 'hit values)) 'hit)
                 (id (onerr 'handled (find (fn (x) (= x 'hit))
                                          (append ordinary (list value 'hit)))) 'handled)
                 (let events (list 'start)
                   (let result
                     (onerr 'handled
                       (map (fn (x) (do (xdr events (join 'hit (cdr events))) (= x 0))) values))
                     (and (id result 'handled) (= (len (cdr events)) 521))))))))
    "#);
    let form = super::super::super::document_repl::read_one(&mut evaluator, &source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(matches!(result, Value::Symbol(name) if name.as_ref() == "t"));
}

#[test]
fn callback_membership_does_not_bypass_compact_equality() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let zeros = vec!["0"; 520].join(",");
    let source = format!(r#"
      (let ordinary (cdr (json/decode "[{zeros}]"))
        (let value (rbel/integer/from-text "9007199254740993")
          (let values (append ordinary (list value))
            (and (id (onerr 'handled (do (map (fn (x) (in x 'foo)) values) 'wrong)) 'handled)
                 (id (onerr 'handled (do (find (fn (x) (in x 'foo)) values) 'wrong)) 'handled)
                 (id (onerr 'handled (do (keep (fn (x) (in x 'foo)) values) 'wrong)) 'handled)
                 (id (onerr 'handled (do (some (fn (x) (in x 'foo)) values) 'wrong)) 'handled)
                 (id (onerr 'handled (do (all (fn (x) (no (in x 'foo))) values) 'wrong)) 'handled)
                 (id (onerr 'handled (do (reduce (fn (x y) (in y 'foo)) values) 'wrong)) 'handled)))))
    "#);
    let form = super::super::super::document_repl::read_one(&mut evaluator, &source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(matches!(result, Value::Symbol(name) if name.as_ref() == "t"));
}

#[test]
fn captured_compact_membership_uses_public_equality() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for expression in [
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x) (in x v)) (onerr 'handled (if (f 'a) 'yes 'no))))",
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x) (mem x (list v))) (onerr 'handled (if (f 'a) 'yes 'no))))",
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x) (in x v)) (onerr 'handled (do (map f '(a)) 'wrong))))",
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x) (mem x (list v))) (onerr 'handled (do (find f '(a)) 'wrong))))",
        "(let v 'ordinary (let f (fn (x) (in x v)) (do (f 'a) (set v (rbel/integer/from-text \"1000\")) (onerr 'handled (if (f 'a) 'yes 'no)))))",
        "(let v (rbel/integer/from-text \"1000\") (let events (list 'start) (let f (fn (x) (do (xdr events (join 'hit (cdr events))) (in x v))) (let result (onerr 'handled (map f '(a))) (if (and (id result 'handled) (id (cadr events) 'hit) (no (cddr events))) 'handled 'wrong)))))",
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x (o y (in v 'foo))) y) (onerr 'handled (f 'x))))",
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x (o y (in v 'foo))) y) (onerr 'handled (do (map f '(x)) 'wrong))))",
        "(let v (rbel/integer/from-text \"1000\") (let f (fn (x (o y (in v 'foo))) y) (onerr 'handled (do (find f '(x)) 'wrong))))",
        "(let v 'foo (let f (fn (x (o y (in v 'foo))) y) (do (f 'x) (set v (rbel/integer/from-text \"1000\")) (onerr 'handled (f 'x)))))",
        "(let f (fn (x) (in '(lit num foreign integer (foreign-integer \"1000\")) x)) (onerr 'handled (f 'foo)))",
        "(let f (fn (x) (in '(lit num foreign integer (foreign-integer \"1000\")) x)) (onerr 'handled (do (map f '(foo)) 'wrong)))",
        "(let f (fn (x) (in '(lit num foreign integer (foreign-integer \"1000\")) x)) (onerr 'handled (do (find f '(foo)) 'wrong)))",
        "(let f (fn (x (o y (in '(lit num foreign integer (foreign-integer \"1000\")) 'foo))) y) (onerr 'handled (f 'x)))",
        "(do (set rbel-test-global-v (rbel/integer/from-text \"1000\")) (let f (fn (x) (in x rbel-test-global-v)) (onerr 'handled (f 'a))))",
        "(do (set rbel-test-global-v 'a) (let f (fn (x) (in x rbel-test-global-v)) (do (f 'a) (set rbel-test-global-v (rbel/integer/from-text \"1000\")) (onerr 'handled (f 'a)))))",
        "(do (set rbel-test-global-v (rbel/integer/from-text \"1000\")) (let f (fn (x) (mem x (list rbel-test-global-v))) (onerr 'handled (do (map f '(a)) 'wrong))))",
        "(let v (rbel/integer/from-text \"1000\") (let events (list 'start) (let f (fn (x) (in (do (xdr events (join 'hit (cdr events))) x) v)) (let result (onerr 'handled (f 'a)) (if (and (id result 'handled) (id (cadr events) 'hit) (no (cddr events))) 'handled 'wrong)))))",
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, expression).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        super::super::super::assert_value(&result, "handled");
    }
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
