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
fn public_number_rejects_cyclic_exact_component_text() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (+ (rbel/decimal/from-text "0.5") 0)
      (let digits (cadr (cadr (car (cdr (cdr (cdr (cdr x)))))))
        (xdr digits digits)
        (let result (number x)
          (xdr digits nil)
          (no result))))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    assert!(!matches!(evaluator.evaluate_bel(form).unwrap(), Value::Nil));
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
fn public_exact_arithmetic_combines_representations() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for source in [
        r#"(= (+ (rbel/integer/from-text "1000") 1) (rbel/integer/from-text "1001"))"#,
        r#"(= (- (rbel/integer/from-text "1000") 1001) -1)"#,
        r#"(= (* (rbel/decimal/from-text "0.5") 3) (rbel/decimal/from-text "1.5"))"#,
        r#"(= (/ (rbel/decimal/from-text "1") 3) (/ 1 3))"#,
        r#"(= (* (/ (rbel/decimal/from-text "1") 3) 3) 1)"#,
        r#"(= (+ (rbel/decimal/from-text "0.5") (/ 1 3)) (/ 5 6))"#,
        r#"(= (- (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "-0.5"))"#,
        r#"(< (rbel/decimal/from-text "0.5") 1)"#,
        r#"(> (rbel/integer/from-text "1000") 999)"#,
        r#"(real (/ (rbel/decimal/from-text "1") 3))"#,
        r#"(= (rpart (rbel/decimal/from-text "0.5")) (/ 1 2))"#,
        r#"(= (ipart (rbel/integer/from-text "1000")) 0)"#,
        r#"(= (prs (/ (rbel/decimal/from-text "1") 3)) "1/3")"#,
        r#"(int (+ (rbel/integer/from-text "1000") 1))"#,
        r#"(whole (rbel/integer/from-text "1000"))"#,
        r#"(no (pint (- (rbel/integer/from-text "1000"))))"#,
        r#"(= (numr (rbel/decimal/from-text "0.5")) (list '+ i1 i2))"#,
        r#"(= (rbel/integer/to-text (+ (rbel/integer/from-text "1000") 1)) "1001")"#,
        r#"(= (rbel/integer/to-text (rbel/decimal/from-text "1.0")) "1")"#,
        r#"(= (* (rbel/decimal/from-text "0.5") (litnum srone srone)) (litnum (list '+ i1 i2) (list '+ i1 i2)))"#,
        r#"(let z (* (rbel/decimal/from-text "0.5") (litnum srone srone)) (id (onerr 'not-real (floor z)) 'not-real))"#,
        r#"(= (abs (rbel/decimal/from-text "-0.5")) (/ 1 2))"#,
        r#"(= (inv (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "-0.5"))"#,
        r#"(= (recip (rbel/decimal/from-text "0.5")) 2)"#,
        r#"(= (floor (rbel/decimal/from-text "-0.5")) -1)"#,
        r#"(= (ceil (rbel/decimal/from-text "-0.5")) 0)"#,
        r#"(= (mod (rbel/integer/from-text "1000") 3) 1)"#,
        r#"(= (round (rbel/decimal/from-text "2.5")) 2)"#,
        r#"(= (+ (rbel/decimal/from-text "1e20") 1) (rbel/integer/from-text "100000000000000000001"))"#,
        r#"(= (bel/map (fn (x) (+ x 1)) (list (rbel/decimal/from-text "0.5") (rbel/decimal/from-text "1.5"))) (list (rbel/decimal/from-text "1.5") (rbel/decimal/from-text "2.5")))"#,
        r#"(let x (+ (rbel/decimal/from-text "0.5") 1) (and (mem x (list (rbel/decimal/from-text "1.5"))) (id (cadr (get x (list (list (rbel/decimal/from-text "1.5") 'found)))) 'found)))"#,
        r#"(id (onerr 'zero (/ (rbel/decimal/from-text "0.5") 0)) 'zero)"#,
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{source}");
    }
}

#[test]
fn public_exact_arithmetic_observes_rebound_addition() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(do (set + (fn args 'custom)) (id (+ (rbel/decimal/from-text "0.5") 1) 'custom))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn exact_floor_observes_rebound_integer_division() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(do (set i/ (fn (a b) (list (list 't 't 't) i0)))
                         (= (floor (rbel/decimal/from-text "0.5")) 3))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn exact_ordering_observes_rebound_integer_comparison() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (rbel/decimal/from-text "0.5")
                       (set i< (fn (a b) nil))
                       (no (< x 1)))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn exact_subtraction_observes_rebound_addition() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(do (set + (fn args 0))
                         (= (- (rbel/decimal/from-text "0.5") 1) 0))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn compact_whole_observes_rebound_integer_predicate() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (rbel/integer/from-text "1000")
                       (set int (fn (n) nil))
                       (no (whole x)))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn compact_sign_predicates_observe_public_comparison() {
    for source in [
        r#"(let x (rbel/decimal/from-text "2")
             (set > (fn args nil))
             (and (no (pint 2)) (no (pint x))))"#,
        r#"(let x (rbel/decimal/from-text "2")
             (set < (fn args t))
             (and (no (whole 2)) (no (whole x))))"#,
        r#"(let x (rbel/decimal/from-text "2")
             (com (fn (v) (number v)) (fn (a b) nil))
             (and (no (pint 2)) (no (pint x))))"#,
    ] {
        let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{source}");
    }
}

#[test]
fn json_encodes_exact_and_compact_integers_in_both_numeric_schemas() {
    use std::path::Path;
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let schema = include_str!("../../areas/rbel/stdlib/json/schema.rbel.md");
    let json = include_str!("../../areas/rbel/stdlib/json/json.rbel.md")
        .replace("(load \"schema.rbel.md\")", "");
    super::super::super::document::run_source(&mut evaluator, Path::new("schema.rbel.md"), schema, |_, _| Ok(())).unwrap();
    super::super::super::document::run_source(&mut evaluator, Path::new("json.rbel.md"), &json, |_, _| Ok(())).unwrap();
    let source = r#"(withs (integer-schema (list (std/json/schema/types/integer))
                           number-schema (list (std/json/schema/types/number))
                           exact (+ (rbel/decimal/from-text "1.0") 1)
                           decimal (rbel/decimal/from-text "-2.0"))
       (and (= (std/json/encode exact integer-schema) "2")
            (= (std/json/encode exact number-schema) "2")
            (= (std/json/encode decimal integer-schema) "-2")
            (= (std/json/encode decimal number-schema) "-2")
            (= (std/json/encode 1/2 number-schema) "0.5")
            (id (onerr 'rejected (std/json/encode (rbel/decimal/from-text "0.5") integer-schema)) 'rejected)))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    assert!(!matches!(evaluator.evaluate_bel(form).unwrap(), Value::Nil));
}

#[test]
fn exact_addition_observes_rebound_complex_addition() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(do (set c+ (fn (a b) (list srzero srzero)))
                         (= (+ (rbel/decimal/from-text "0.5") 1) 0))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn rebound_complex_addition_receives_ordinary_components() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(do (set c+ (fn (a b) (if (= a (cddr (/ 1 2)))
                                               (list srone srzero) (list srzero srzero))))
                         (= (+ (rbel/decimal/from-text "0.5") 1) 1))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn exact_comparison_observes_new_comparison_handlers() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (rbel/decimal/from-text "0.5")
      (if (< x 1) (do (com (fn (v) (number v)) (fn (a b) nil)) (no (< x 1))) nil))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn compact_number_parts_remain_live_and_preserve_decimal_spelling() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (rbel/decimal/from-text "0.50")
      (let real (numr x)
        (if (and (id real (numr x)) (= (rbel/decimal/to-text x) "0.50"))
            (do (xar real '-)
                (and (= x (rbel/decimal/from-text "-0.5"))
                     (= (rbel/decimal/to-text x) "-0.5")))
            nil)))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn compact_integer_parts_are_live() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (rbel/integer/from-text "1000")
      (let real (numr x)
        (if (id real (numr x))
            (do (xar real '-)
                (and (= x (rbel/integer/from-text "-1000"))
                     (= (rbel/integer/to-text x) "-1000")))
            nil)))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn compact_imaginary_part_is_live() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let source = r#"(let x (rbel/decimal/from-text "0.5")
      (let imaginary (numi x)
        (xar (cdr imaginary) i1)
        (and (= (ipart x) 1) (= (rpart x) (/ 1 2))
             (id (onerr 'not-decimal (rbel/decimal/to-text x)) 'not-decimal))))"#;
    let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
    let result = evaluator.evaluate_bel(form).unwrap();
    assert!(!matches!(result, Value::Nil), "{source}");
}

#[test]
fn real_and_imaginary_parts_share_the_original_components() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for source in [
        r#"(let x (rbel/decimal/from-text "0.5") (let y (rpart x) (xar (numr y) '-) (= x (rbel/decimal/from-text "-0.5"))))"#,
        r#"(let x (* (rbel/decimal/from-text "0.5") (litnum srone srone)) (let y (ipart x) (xar (numr y) '-) (= (ipart x) (rbel/decimal/from-text "-0.5"))))"#,
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{source}");
    }
}

#[test]
fn absolute_value_preserves_component_sharing() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for source in [
        r#"(let x (/ -1 2) (let y (abs x) (xar (cddr (numr y)) i1) (= x -1)))"#,
        r#"(let x (rbel/decimal/from-text "-0.5") (let y (abs x) (xar (cddr (numr y)) i1) (= x -1)))"#,
        r#"(let x (rbel/decimal/from-text "-0.50") (let y (abs x) (numr y) (= (rbel/decimal/to-text x) "-0.50")))"#,
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{source}");
    }
}

#[test]
fn inverse_and_chained_absolute_values_preserve_shared_parts() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for source in [
        r#"(let x (rbel/decimal/from-text "-0.5") (let y (inv x) (let n (cadr (numr y)) (xdr n (list 't)) (and (id n (cadr (numr x))) (= (len (cadr (numr x))) 2)))))"#,
        r#"(let x (rbel/decimal/from-text "-0.5") (let y (- x) (let n (cadr (numr y)) (xdr n (list 't)) (id n (cadr (numr x))))))"#,
        r#"(let x (rbel/decimal/from-text "-0.5") (let y (abs x) (let z (abs y) (xar (cddr (numr x)) i1) (and (= y 1) (= z 1)))))"#,
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{source}");
    }
}

#[test]
fn arithmetic_identity_results_preserve_shared_numerators() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for source in [
        r#"(let x (rbel/decimal/from-text "0.5") (let y (+ x 0) (id (cadr (numr x)) (cadr (numr y)))))"#,
        r#"(let x (rbel/decimal/from-text "0.5") (let y (* x 1) (id (cadr (numr x)) (cadr (numr y)))))"#,
        r#"(let x (rbel/decimal/from-text "0.5") (let y (- x 0) (id (cadr (numr x)) (cadr (numr y)))))"#,
        r#"(let x (rbel/decimal/from-text "0.5") (let y (/ x 1) (id (cadr (numr x)) (cadr (numr y)))))"#,
        r#"(let x (/ 1 2) (let y (+ x (rbel/decimal/from-text "0.0")) (id (cadr (numr x)) (cadr (numr y)))))"#,
        r#"(let x (litnum (list '+ i2 (list 't 't 't 't))) (= (+ x (rbel/decimal/from-text "0.0")) (rbel/decimal/from-text "0.5")))"#,
    ] {
        let form = super::super::super::document_repl::read_one(&mut evaluator, source).unwrap();
        let result = evaluator.evaluate_bel(form).unwrap();
        assert!(!matches!(result, Value::Nil), "{source}");
    }
}

#[test]
fn experimental_decimal_public_equality() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    let cases = [
        r#"(number (rbel/decimal/from-text "0.5"))"#,
        r#"(= (rbel/decimal/to-text (rbel/decimal/from-text "1e-8")) "1e-8")"#,
        r#"(= (+ (rbel/decimal/from-text "0.5") 1) (rbel/decimal/from-text "1.5"))"#,
        r#"(let f (fn (x) (+ x 1)) (= (f (rbel/decimal/from-text "0.5")) (rbel/decimal/from-text "1.5")))"#,
        r#"(let text (list \1) (xdr text text) (no (number (list 'lit 'num 'foreign 'decimal (list 'foreign-decimal text)))))"#,
        r#"(= (prs (rbel/decimal/from-text "0.5")) "1/2")"#,
        r#"(= (prs (list 'outer (rbel/decimal/from-text "0.5"))) "(outer 1/2)")"#,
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
fn compact_equality_is_used_in_callbacks_and_collections() {
    let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
    for expression in [
        r#"(let v (rbel/integer/from-text "128512") (let w (rbel/integer/from-text "128512") (if (and (= v w) (in v w) (mem v (list w)) (id (cadr (get v (list (list w 'found)))) 'found)) 'ok 'bad)))"#,
        r#"(let v (rbel/integer/from-text "128512") (let events (list 'start) (let answer (bel/map (fn (x) (do (xdr events (join 'hit (cdr events))) (= x v))) (list v 'other v)) (if (and (= answer '(t nil t)) (= (cdr events) '(hit hit hit))) 'ok 'bad))))"#,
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
      (let ordinary (cdr (deprecated/json/decode "[{zeros}]"))
        (let value (rbel/integer/from-text "9007199254740993")
          (let values (append ordinary (list value))
            (let events (list 'start)
              (let results (bel/map (fn (x) (do (xdr events (join 'hit (cdr events))) (= x value))) values)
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
