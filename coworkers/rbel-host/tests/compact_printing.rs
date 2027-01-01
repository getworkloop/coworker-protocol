//! Check bytes and live evaluator state at the same synchronous boundary as a text caller.
use rbel_host::RbelHost;

fn printed(host: &mut RbelHost, expression: &str, expected: &str) {
    assert_eq!(
        host.eval_printed(expression).unwrap().as_bytes(),
        expected.as_bytes(),
        "{expression}"
    );
}

#[test]
fn winning_integer_changes_and_then_recovers_on_one_host() {
    let mut host = RbelHost::new().unwrap();
    for winning in [999, 1000, 7] {
        let rows = format!("((4 {winning}) (3 4) (2 5) (1 1) (0 0))");
        printed(&mut host, &format!("'{rows}"), &rows);
    }
    for (source, expected) in [
        ("(+ 999 1)", "1000"),
        ("-1000", "-1000"),
        (r#"(rbel/integer/from-text "-0001000")"#, "-1000"),
        ("7", "7"),
    ] {
        printed(&mut host, source, expected);
    }
}

#[test]
fn printing_preserves_descriptor_aliases_and_returns_owned_text() {
    for expression in ["n", "(list n)"] {
        let mut host = RbelHost::new().unwrap();
        host.eval_value(
            r#"(set n (rbel/integer/from-text "1000") alias n digits (second (first (drop n 4))))"#,
        )
        .unwrap();
        let shape = "(list (identical? alias n) (length n) (rbel/integer/compact? n))";
        printed(&mut host, shape, "(t 5 t)");
        printed(
            &mut host,
            expression,
            if expression == "n" { "1000" } else { "(1000)" },
        );
        printed(&mut host, shape, "(t 5 t)");
        host.eval_value("(set spelling (bel/prs n))").unwrap();
        host.eval_value(r"(bel/xar spelling \9)").unwrap();
        printed(&mut host, "spelling", r#""9000""#);
        printed(&mut host, "(list n digits)", r#"(1000 "1000")"#);
        host.eval_value(r"(bel/xar digits \2)").unwrap();
        printed(&mut host, "alias", "2000");
        printed(&mut host, "spelling", r#""9000""#);
    }
}

#[test]
fn shared_numbers_shared_lists_and_cycles_keep_their_distinct_spelling() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set n 1000 row (list n))").unwrap();
    printed(&mut host, "(list n n)", "(1000 1000)");
    printed(&mut host, "(list row row)", "(#1=(1000) #1)");
    host.eval_value("(bel/xdr row row)").unwrap();
    printed(&mut host, "row", "#1=(1000 . #1)");
    host.eval_value("(bel/xdr row nil)").unwrap();
    printed(&mut host, "row", "(1000)");
}

#[test]
fn long_signed_spellings_and_other_numeric_forms_survive_fallback() {
    let mut host = RbelHost::new().unwrap();
    for width in [63, 64, 65] {
        for sign in ["", "-"] {
            let text = format!("{sign}{}", "1".repeat(width - sign.len()));
            printed(
                &mut host,
                &format!(r#"(rbel/integer/from-text "{text}")"#),
                &text,
            );
        }
    }
    for (source, expected) in [
        (
            r#"'(lit num foreign integer (foreign-integer "01"))"#,
            r#"(lit num foreign integer (foreign-integer "01"))"#,
        ),
        (
            r#"'(lit num foreign integer (foreign-integer "-0"))"#,
            r#"(lit num foreign integer (foreign-integer "-0"))"#,
        ),
        (r#"(rbel/decimal/from-text "0.50")"#, "1/2"),
        ("(+ 1/2 1)", "3/2"),
        ("7", "7"),
    ] {
        printed(&mut host, source, expected);
    }
}

#[test]
fn a_scoped_printer_error_keeps_its_effect_and_restores_ordinary_printing() {
    let mut host = RbelHost::new().unwrap();
    for value in ["1000", "(list 1000)"] {
        host.eval_value("(set calls nil)").unwrap();
        let form = format!(
            "(dyn bel/prsimple (fn (number stream) (set calls (bel/join 'seen calls)) \
             (error 'printing-interrupted)) (bel/prs {value}))"
        );
        assert_eq!(
            host.eval_printed(&form).unwrap_err(),
            "Bel evaluator: printing-interrupted"
        );
        printed(&mut host, "calls", "(seen)");
        printed(&mut host, "1000", "1000");
        printed(&mut host, "7", "7");
    }
}
