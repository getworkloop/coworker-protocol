//! Count scheduler dispatches without timing parsing, setup or output checks.
use rbel_host::{RbelHost, RbelValue, Turn};
use std::num::NonZeroUsize;

fn evaluate(host: RbelHost, expression: &str) -> (RbelHost, RbelValue, usize) {
    let mut job = host.start_evaluation(expression).unwrap();
    for turns in 1..=500_000 {
        match job.resume(NonZeroUsize::MIN).unwrap() {
            Turn::Suspended(next) => job = next,
            Turn::Complete(host, value) => return (*host, value, turns),
        }
    }
    panic!("exceeded 500,000 dispatches for {expression}")
}

fn main() {
    println!("length\toperation\tdispatches");
    for n in [512, 513, 1024, 1025, 4096, 65536] {
        let mut host = RbelHost::new().unwrap();
        host.eval_value(&format!("(set payload \"{}\")", "x".repeat(n)))
            .unwrap();
        host.eval_value(&format!(
            "(set size (length payload) step (rbel/integer/from-text \"1\") \
             limit (rbel/integer/from-text \"{}\"))",
            n + 1
        ))
        .unwrap();

        for (name, expression) in [
            ("length", "(length payload)"),
            ("text", "(rbel/integer/to-text size)"),
            ("add", "(+ step size)"),
            ("right", "(+ size step)"),
            ("limit", "(<= size limit)"),
            ("count-limit", "(<= (length payload) limit)"),
            ("count-print", "(rbel/integer/to-text (length payload))"),
            (
                "count-next",
                "(rbel/integer/to-text (+ step (length payload)))",
            ),
        ] {
            let (next, value, turns) = evaluate(host, expression);
            host = next;
            match name {
                "limit" | "count-limit" => assert_eq!(value.as_symbol(), Some("t")),
                "length" => assert_eq!(value.integer_text().unwrap(), n.to_string()),
                "add" | "right" => assert_eq!(value.integer_text().unwrap(), (n + 1).to_string()),
                "text" | "count-print" => assert_eq!(value.as_text().unwrap(), n.to_string()),
                "count-next" => assert_eq!(value.as_text().unwrap(), (n + 1).to_string()),
                _ => unreachable!(),
            }
            println!("{n}\t{name}\t{turns}");
        }
    }
}
