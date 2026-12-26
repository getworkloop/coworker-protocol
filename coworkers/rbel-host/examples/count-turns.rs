//! Count scheduler dispatches or measure individual resumes with --timings.
use rbel_host::{RbelHost, RbelValue, Turn};
use std::num::NonZeroUsize;
use std::time::{Duration, Instant};

#[derive(Default)]
struct Stats {
    turns: usize,
    peak: Duration,
    total: Duration,
}

fn evaluate(
    host: RbelHost,
    expression: &str,
    timings: bool,
    budget: NonZeroUsize,
) -> (RbelHost, RbelValue, Stats) {
    let mut job = host.start_evaluation(expression).unwrap();
    let mut stats = Stats::default();
    for _ in 0..500_000 {
        let start = timings.then(Instant::now);
        let turn = job.resume(budget).unwrap();
        if let Some(start) = start {
            let elapsed = start.elapsed();
            stats.peak = stats.peak.max(elapsed);
            stats.total += elapsed;
        }
        stats.turns += 1;
        match turn {
            Turn::Suspended(next) => job = next,
            Turn::Complete(host, value) => return (*host, value, stats),
        }
    }
    panic!("exceeded 500,000 resumes for {expression}")
}

fn main() {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (timings, budget) = match args.as_slice() {
        [] => (false, NonZeroUsize::MIN),
        [flag] if flag == "--timings" => (true, NonZeroUsize::MIN),
        [flag, option, value] if flag == "--timings" && option == "--budget" => (
            true,
            value.parse().expect("budget must be a positive integer"),
        ),
        _ => panic!("usage: count-turns [--timings [--budget N]]"),
    };
    if timings {
        let unit = if budget.get() == 1 {
            "dispatches"
        } else {
            "resumes"
        };
        println!("length\toperation\t{unit}\tpass\tpeak_ns\ttotal_ns");
    } else {
        println!("length\toperation\tdispatches");
    }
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

        let run = |mut host: RbelHost, name: &str, expression: &str, check: &dyn Fn(&RbelValue)| {
            for pass in 0..if timings { 7 } else { 1 } {
                let (next, value, stats) = evaluate(host, expression, timings, budget);
                host = next;
                check(&value);
                let turns = stats.turns;
                if timings {
                    println!(
                        "{n}\t{name}\t{turns}\t{pass}\t{}\t{}",
                        stats.peak.as_nanos(),
                        stats.total.as_nanos()
                    );
                } else {
                    println!("{n}\t{name}\t{turns}");
                }
            }
            host
        };
        let length = |v: &RbelValue| assert_eq!(v.integer_text().unwrap(), n.to_string());
        let next = |v: &RbelValue| assert_eq!(v.integer_text().unwrap(), (n + 1).to_string());
        let text = |v: &RbelValue| assert_eq!(v.as_text().unwrap(), n.to_string());
        let yes = |v: &RbelValue| assert_eq!(v.as_symbol(), Some("t"));
        let no = |v: &RbelValue| assert!(v.items().unwrap().is_empty());
        host = run(host, "length", "(length payload)", &length);
        host = run(host, "text", "(rbel/integer/to-text size)", &text);
        host = run(host, "add", "(+ step size)", &next);
        host = run(host, "right", "(+ size step)", &next);
        host = run(host, "limit", "(<= size limit)", &yes);
        host = run(host, "count-limit", "(<= (length payload) limit)", &yes);
        host = run(
            host,
            "count-print",
            "(rbel/integer/to-text (length payload))",
            &text,
        );
        host = run(
            host,
            "count-next",
            "(rbel/integer/to-text (+ step (length payload)))",
            &|v| {
                assert_eq!(v.as_text().unwrap(), (n + 1).to_string());
            },
        );
        if timings {
            host.eval_value("(set other (length payload) same-size size)")
                .unwrap();
            host = run(host, "distinct", "(>= size other)", &yes);
            host = run(host, "shared", "(>= size same-size)", &yes);
            host = run(host, "strict-equal", "(< size other)", &no);
            host = run(host, "strict-limit", "(< (length payload) limit)", &yes);
            host = run(host, "reverse-limit", "(>= limit (length payload))", &yes);
            run(host, "strict-reverse", "(> step size)", &no);
        }
    }
}
