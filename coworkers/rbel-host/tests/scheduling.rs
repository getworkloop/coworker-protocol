//! Compile this as an external consumer of the Rust host library.
use rbel_host::{RbelHost, Turn};
use std::num::NonZeroUsize;

fn steps(n: usize) -> NonZeroUsize {
    NonZeroUsize::new(n).unwrap()
}

#[test]
fn independent_host_runs_before_resume() {
    let expression = "(if 't (if 't 'alice 'wrong) 'wrong)";
    let expected = RbelHost::new().unwrap().eval_value(expression).unwrap();
    let mut read = RbelHost::new()
        .unwrap()
        .start_evaluation(expression)
        .unwrap();
    let mut pauses = 0;
    loop {
        match read.resume(steps(1)).unwrap() {
            Turn::Suspended(next) => {
                if pauses == 0 {
                    let value = RbelHost::new().unwrap().eval_value("'bob").unwrap();
                    assert_eq!(value.as_symbol(), Some("bob"));
                }
                pauses += 1;
                assert!(pauses < 100_000);
                read = next;
            }
            Turn::Complete(mut host, result) => {
                assert!(pauses > 1);
                assert_eq!(result.as_symbol(), Some("alice"));
                assert_eq!(result.as_symbol(), expected.as_symbol());
                assert_eq!(
                    host.eval_value("'again").unwrap().as_symbol(),
                    Some("again")
                );
                break;
            }
        }
    }
}

#[test]
fn cancellation_releases_the_host() {
    let mut host = RbelHost::new().unwrap();
    let held = std::rc::Rc::new(());
    let probe = std::rc::Rc::downgrade(&held);
    host.bind("probe", move |_| {
        let _ = &held;
        Ok("null".into())
    });
    let read = host.start_evaluation("'alice").unwrap();
    let Turn::Suspended(next) = read.resume(steps(1)).unwrap() else {
        panic!()
    };
    assert!(probe.upgrade().is_some());
    drop(next);
    assert!(probe.upgrade().is_none());
}

#[test]
fn a_capability_runs_once_across_turns() {
    let mut host = RbelHost::new().unwrap();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let count = calls.clone();
    host.bind("probe", move |_| {
        count.set(count.get() + 1);
        Ok("true".into())
    });
    let mut read = host
        .start_evaluation(r#"(rbel/capability "probe" 'null)"#)
        .unwrap();
    for _ in 0..100_000 {
        match read.resume(steps(7)).unwrap() {
            Turn::Suspended(next) => read = next,
            Turn::Complete(_, _) => {
                assert_eq!(calls.get(), 1);
                return;
            }
        }
    }
    panic!("no progress")
}

#[test]
fn reader_and_evaluator_errors_are_distinct_from_suspension() {
    assert!(RbelHost::new().unwrap().start_evaluation("(").is_err());
    let expr = "(bel/err 'oops)";
    let expected = RbelHost::new().unwrap().eval_value(expr).err().unwrap();
    let mut read = RbelHost::new().unwrap().start_evaluation(expr).unwrap();
    for _ in 0..100_000 {
        match read.resume(steps(19)) {
            Ok(Turn::Suspended(next)) => read = next,
            Ok(Turn::Complete(..)) => panic!(),
            Err(e) => {
                assert_eq!(e, expected);
                return;
            }
        }
    }
    panic!("no progress")
}

use rbel_host::{SymbolRead, SymbolTurn};

#[test]
fn symbol_scan_counts_characters_and_reuses_host() {
    let mut host = RbelHost::new().unwrap();
    for n in [0usize, 1, 255, 256, 257, 4096, 65536] {
        let text: String = "aé水🧭".chars().cycle().take(n).collect();
        let mut read = SymbolRead::new(&text);
        let scans = n.div_ceil(256).max(1);
        for i in 0..scans {
            let SymbolTurn::Suspended(next) = host.resume_symbol(read, steps(1)).unwrap() else {
                panic!("early result")
            };
            read = next;
            if i == 0 && n == 65536 {
                assert_eq!(host.eval_value("'bob").unwrap().as_symbol(), Some("bob"));
            }
        }
        let SymbolTurn::Complete(value) = host.resume_symbol(read, steps(1)).unwrap() else {
            panic!()
        };
        assert_eq!(value.as_symbol(), Some(text.as_str()));
    }
    let SymbolTurn::Complete(value) = host
        .resume_symbol(SymbolRead::new("nil"), steps(2))
        .unwrap()
    else {
        panic!()
    };
    assert!(value.items().unwrap().is_empty());
}

#[test]
fn cleanup_can_be_interleaved_before_and_after_the_first_scan() {
    let mut host = RbelHost::new().unwrap();
    for scans in [0, 1, 255, 256] {
        let mut read = SymbolRead::new(&"x".repeat(65536));
        if scans > 0 {
            let SymbolTurn::Suspended(next) = host.resume_symbol(read, steps(scans)).unwrap()
            else {
                panic!()
            };
            read = next;
        }
        let mut cleanup = read.cancel();
        for i in 1..=(256 - scans).max(1) {
            assert_eq!(cleanup.drain_batch(), i == (256 - scans).max(1));
            if i == 1 {
                assert_eq!(host.eval_value("'bob").unwrap().as_symbol(), Some("bob"));
            }
        }
        assert!(cleanup.drain_batch());
    }
}

#[test]
fn primitive_result_keeps_bel_errors_and_values() {
    let mut host = RbelHost::new().unwrap();
    let text = "z".repeat(513);
    for (expr, expected) in [
        (format!("(bel/sym \"{text}\")"), text.as_str()),
        (
            "(try item (bel/sym '(x)) item 'unexpected)".into(),
            "expected REPL text",
        ),
        (
            "(try item (bel/sym '(x . y)) item 'unexpected)".into(),
            "expected a proper list",
        ),
    ] {
        let mut read = host.start_evaluation(&expr).unwrap();
        host = loop {
            match read.resume(steps(13)).unwrap() {
                Turn::Suspended(next) => read = next,
                Turn::Complete(owner, value) => {
                    assert_eq!(value.as_symbol(), Some(expected));
                    break *owner;
                }
            }
        };
    }
}
