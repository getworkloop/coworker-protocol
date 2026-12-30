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

use rbel_host::{Event, HostScheduler, Request, RequestId};

fn submit(queue: &mut HostScheduler, request: Request) -> RequestId {
    queue
        .submit(request)
        .unwrap_or_else(|_| panic!("unexpected saturation"))
}

#[test]
fn sustained_arrivals_cannot_starve_cleanup_or_an_older_read() {
    let mut queue = HostScheduler::new(steps(3), steps(2));
    let mut host = RbelHost::new().unwrap();
    let large = || Request::Symbol(SymbolRead::new(&"x".repeat(65536)));
    let small = || Request::Symbol(SymbolRead::new("bob"));
    let alice = submit(&mut queue, large());
    let abandoned = submit(&mut queue, large());
    let mut bob = submit(&mut queue, small());
    assert!(queue.cancel(abandoned));
    assert!(!queue.cancel(abandoned));
    let rejected = queue
        .submit(small())
        .err()
        .expect("cleanup must count against capacity");
    let mut completed = 0;
    let mut batches = 0;
    let mut alice_turns = 0;
    let mut alice_done = false;
    for _ in 0..768 {
        let (id, event) = queue.run_one(&mut host).unwrap();
        if id == abandoned {
            batches += 1;
            if matches!(event, Event::Cancelled) {
                assert_eq!(batches, 256);
                break;
            }
            assert!(matches!(event, Event::Cleaning));
        } else if id == alice {
            alice_turns += 1;
            assert!(!alice_done);
            match event {
                Event::Suspended => {}
                Event::SymbolComplete(value) => {
                    assert_eq!(value.as_symbol().unwrap().len(), 65536);
                    assert_eq!(alice_turns, 129);
                    assert!(completed >= 128);
                    alice_done = true;
                }
                _ => panic!("unexpected Alice event"),
            }
        } else {
            assert_eq!(id, bob);
            let Event::SymbolComplete(value) = event else {
                panic!()
            };
            assert_eq!(value.as_symbol(), Some("bob"));
            completed += 1;
            assert!(!queue.cancel(id));
            bob = submit(&mut queue, small());
        }
        assert!(queue.outstanding() <= 3);
    }
    assert!(alice_done);
    assert_eq!(batches, 256);
    assert_eq!(completed, 255);
    assert_eq!(queue.outstanding(), 1);
    let retry = submit(&mut queue, rejected);
    for wanted in [bob, retry] {
        let (id, Event::SymbolComplete(_)) = queue.run_one(&mut host).unwrap() else {
            panic!()
        };
        assert_eq!(id, wanted);
    }
    assert!(queue.run_one(&mut host).is_none());
}

#[test]
fn cancelling_an_expression_does_not_run_its_callback() {
    let mut host = RbelHost::new().unwrap();
    let mut queue = HostScheduler::new(steps(1), steps(1));
    let mut private = RbelHost::new().unwrap();
    private.bind("stop", |_| panic!("cancelled request resumed"));
    let id = submit(
        &mut queue,
        Request::Expression(
            private
                .start_evaluation(r#"(rbel/capability "stop" 'null)"#)
                .unwrap(),
        ),
    );
    assert!(matches!(
        queue.run_one(&mut host),
        Some((_, Event::Suspended))
    ));
    assert!(queue.cancel(id));
    assert!(matches!(queue.run_one(&mut host),Some((x,Event::Cancelled)) if x==id));
    assert_eq!(queue.outstanding(), 0);
    assert!(!queue.cancel(id));
}

#[test]
fn one_failure_does_not_discard_another_host() {
    let mut host = RbelHost::new().unwrap();
    let mut queue = HostScheduler::new(steps(2), steps(17));
    let expression =
        |text| Request::Expression(RbelHost::new().unwrap().start_evaluation(text).unwrap());
    let bad = submit(&mut queue, expression("(bel/err 'oops)"));
    let good = submit(&mut queue, expression("'ok"));
    let (mut errors, mut results) = (0, 0);
    for _ in 0..100_000 {
        let Some((id, event)) = queue.run_one(&mut host) else {
            break;
        };
        match event {
            Event::Suspended => {}
            Event::Failed(error) => {
                assert_eq!(id, bad);
                assert!(error.contains("oops"));
                errors += 1;
            }
            Event::ExpressionComplete(mut owner, value) => {
                assert_eq!(id, good);
                assert_eq!(value.as_symbol(), Some("ok"));
                assert_eq!(owner.eval_value("'next").unwrap().as_symbol(), Some("next"));
                results += 1;
            }
            _ => panic!("unexpected event"),
        }
    }
    assert_eq!((errors, results, queue.outstanding()), (1, 1, 0));
}

fn finish(mut evaluation: rbel_host::Evaluation) -> (Box<RbelHost>, rbel_host::RbelValue) {
    for _ in 0..100_000 {
        match evaluation.resume(steps(1)).unwrap() {
            Turn::Suspended(next) => evaluation = next,
            Turn::Complete(host, value) => return (host, value),
        }
    }
    panic!("no progress")
}

#[test]
fn one_trace_covers_the_entire_plan() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(std/trace/start)").unwrap();
    let (host, value) = finish(host.start_evaluation("(first '(alice bob))").unwrap());
    assert_eq!(value.as_symbol(), Some("alice"));
    let (_, trace) = finish(host.start_evaluation("(std/trace/stop)").unwrap());
    let trace = trace.as_text().unwrap();
    assert_eq!(trace.matches("\tbegin\t1\t0\tfirst\t").count(), 1);
    assert_eq!(trace.matches("\tend\t1\t0\tfirst\tok\t").count(), 1);
    assert!(!trace.contains("std/trace/stop"));
    assert_eq!(
        trace.matches("rbel/compiled-entry\tok").count(),
        1,
        "{trace}"
    );
    assert!(!trace.contains("rbel/reference-entry"));
}

#[test]
fn declined_plan_and_reference_share_one_budget() {
    // Character table lookups need the Bel stack. This plan declines at the
    // actual call, after dispatches have already been spent.
    let start = || {
        let mut host = RbelHost::new().unwrap();
        host.eval_value("(std/trace/start)").unwrap();
        host.start_evaluation(r"(bel/pair (get \a bel/chars))")
            .unwrap()
    };
    let mut read = start();
    for n in 1..100_000 {
        match read.resume(steps(1)).unwrap() {
            Turn::Suspended(next) => read = next,
            Turn::Complete(mut host, value) => {
                assert_eq!(value.as_symbol(), Some("t"));
                let trace = host
                    .eval_value("(std/trace/stop)")
                    .unwrap()
                    .as_text()
                    .unwrap();
                assert_eq!(
                    trace.matches("rbel/compiled-entry\tfallback").count(),
                    1,
                    "{trace}"
                );
                assert_eq!(
                    trace.matches("rbel/reference-entry\tok").count(),
                    1,
                    "{trace}"
                );
                // A fresh budget at fallback would finish one turn too early.
                let Turn::Suspended(last) = start().resume(steps(n - 1)).unwrap() else {
                    panic!()
                };
                let Turn::Complete(_, result) = last.resume(steps(1)).unwrap() else {
                    panic!()
                };
                assert_eq!(result.as_symbol(), Some("t"));
                return;
            }
        }
    }
    panic!("no progress")
}

#[test]
fn interactive_profile_preserves_frames_across_turns() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(def turn-test/hot () 'done)").unwrap();
    host.eval_value("(std/profile/start)").unwrap();
    let (mut host, value) = finish(host.start_evaluation("(turn-test/hot)").unwrap());
    assert_eq!(value.as_symbol(), Some("done"));
    let profile = host
        .eval_value("(std/profile/stop)")
        .unwrap()
        .as_text()
        .unwrap();
    assert!(profile.contains("pending=0\tcrossings=0"), "{profile}");
    assert!(
        profile.contains("function\tturn-test/hot\t1\t1\t"),
        "{profile}"
    );
}

#[test]
fn environment_profiles_follow_their_host() {
    // Isolate the process-wide configuration from other tests.
    if std::env::var_os("RBEL_TURN_PROFILE_CHILD").is_none() {
        let path = std::env::temp_dir().join(format!("rbel-turn-{}.tsv", std::process::id()));
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "environment_profiles_follow_their_host"])
            .env("RBEL_TURN_PROFILE_CHILD", "1")
            .env("RBEL_FUNCTION_PROFILE", &path)
            .env("RBEL_PROFILE_NAMES", "turn-test/hot")
            .status()
            .unwrap();
        assert!(status.success());
        let profile = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        for id in 1..=3 {
            assert_eq!(
                profile
                    .matches(&format!("evaluation\t{id}\tbegin\t"))
                    .count(),
                1,
                "{profile}"
            );
            assert_eq!(
                profile.matches(&format!("evaluation\t{id}\tend\t")).count(),
                1,
                "{profile}"
            );
        }
        assert!(
            profile.contains("function\t1\tturn-test/hot\t1\t1\t"),
            "{profile}"
        );
        assert!(
            profile.contains("function\t2\tturn-test/hot\t2\t2\t"),
            "{profile}"
        );
        assert_eq!(profile.matches("truncated=true").count(), 1, "{profile}");
        return;
    }
    let new_host = || {
        let mut h = RbelHost::new().unwrap();
        h.eval_value("(def turn-test/hot () 'done)").unwrap();
        h
    };
    let pause = |h: RbelHost| {
        let Turn::Suspended(next) = h
            .start_evaluation("(turn-test/hot)")
            .unwrap()
            .resume(steps(1))
            .unwrap()
        else {
            panic!()
        };
        next
    };
    let first = pause(new_host());
    new_host()
        .eval_value("(do (turn-test/hot) (turn-test/hot))")
        .unwrap();
    drop(pause(new_host()));
    finish(first);
}

#[test]
fn symbol_to_text_counts_scalars_and_preserves_order() {
    let mut single = None;
    for n in [1usize, 255, 256, 257, 512, 513, 4096] {
        let name: String = "aé水🧭z".chars().cycle().take(n).collect();
        let form = format!("(symbol-to-text '{name})");
        // Keep the surrounding evaluator's cache state the same for each length.
        let mut job = RbelHost::new().unwrap().start_evaluation(&form).unwrap();
        let mut turns = 1;
        loop {
            match job.resume(steps(1)).unwrap() {
                Turn::Suspended(next) => {
                    job = next;
                    turns += 1;
                    assert!(turns < 100_000);
                }
                Turn::Complete(_, value) => {
                    assert_eq!(value.as_text().unwrap(), name);
                    break;
                }
            }
        }
        assert_eq!(turns, *single.get_or_insert(turns) + n.div_ceil(256) - 1);
    }
}

#[test]
fn symbol_to_text_keeps_nil_and_type_errors() {
    let host = RbelHost::new().unwrap();
    let (host, value) = finish(host.start_evaluation("(bel/nom nil)").unwrap());
    assert_eq!(value.as_text().unwrap(), "nil");
    let (_, err) = finish(
        host.start_evaluation("(try e (bel/nom '(a)) e 'unexpected)")
            .unwrap(),
    );
    assert_eq!(err.as_symbol(), Some("nom expects a symbol"));
}

#[test]
fn short_request_finishes_during_symbol_to_text() {
    let mut reader = RbelHost::new().unwrap();
    let name = "abcde".repeat(8192);
    let large = RbelHost::new()
        .unwrap()
        .start_evaluation(&format!("(bel/nom '{name})"))
        .unwrap();
    // Half the conversion alone needs 80 dispatches.
    let Turn::Suspended(partial) = large.resume(steps(80)).unwrap() else {
        panic!()
    };
    let mut queue = HostScheduler::new(steps(2), steps(2));
    let alice = submit(&mut queue, Request::Expression(partial));
    let bob = submit(&mut queue, Request::Symbol(SymbolRead::new("bob")));
    assert!(matches!(queue.run_one(&mut reader), Some((id, Event::Suspended)) if id == alice));
    assert!(
        matches!(queue.run_one(&mut reader), Some((id, Event::SymbolComplete(v))) if id == bob && v.as_symbol() == Some("bob"))
    );
    for _ in 0..100_000 {
        match queue.run_one(&mut reader) {
            Some((id, Event::Suspended)) if id == alice => {}
            Some((id, Event::ExpressionComplete(_, value))) if id == alice => {
                assert_eq!(value.as_text().unwrap(), name);
                return;
            }
            _ => panic!("unexpected queue event"),
        }
    }
    panic!("no progress")
}

// remove prepares its comparison closure before the scan. Advance
// past that setup so interleaving and cancellation exercise the cursor.
fn inside_walk(op: &str) -> NonZeroUsize {
    steps(match op {
        "remove" => 1060,
        "bel/append" => 9,
        "bel/snoc" => 24,
        "take" | "map" | "length-explicit" => 30,
        "=" => 40,
        _ => 64,
    })
}

fn list_job(op: &str, n: usize) -> rbel_host::Evaluation {
    let input = if op == "length-explicit" {
        // Explicit quote takes the plain reader path on a fresh host.
        format!("(length (quote ({})))", "x ".repeat(n))
    } else if op == "bel/append" {
        format!("(bel/append '({}) '(end))", "x ".repeat(n))
    } else if op == "=" {
        let xs = "x ".repeat(n);
        format!("(= '({xs}) '({xs}))")
    } else if op == "map" {
        format!("(map '({}) symbol?)", "x ".repeat(n))
    } else if op == "take" {
        format!("(take '({}) {})", "x ".repeat(n), n.min(2048))
    } else if op == "bel/snoc" {
        format!("(bel/snoc '({}) 'end)", "x ".repeat(n))
    } else if op == "remove" {
        format!("(remove '({}) 'z)", "x ".repeat(n))
    } else if matches!(op, "all?" | "filter") {
        format!("({op} '({}) pair?)", "(x) ".repeat(n))
    } else if matches!(op, "find" | "any?") {
        format!("({op} '({}) pair?)", "x ".repeat(n))
    } else if op == "string?" {
        format!(r#"(string? "{}")"#, "a".repeat(n))
    } else {
        format!("({op} '(head {} tail))", "x ".repeat(n - 2))
    };
    RbelHost::new().unwrap().start_evaluation(&input).unwrap()
}

fn check_list_result(op: &str, n: usize, value: rbel_host::RbelValue) {
    match op {
        "find" | "any?" => assert!(value.items().unwrap().is_empty()),
        "filter" | "remove" => assert_eq!(value.items().unwrap().len(), n),
        "map" => {
            let items = value.items().unwrap();
            assert_eq!(items.len(), n);
            assert!(items.iter().all(|item| item.as_symbol() == Some("t")));
        }
        "take" => {
            let items = value.items().unwrap();
            assert_eq!(items.len(), n.min(2048));
            assert!(items.iter().all(|item| item.as_symbol() == Some("x")));
        }
        "bel/append" | "bel/snoc" => {
            let items = value.items().unwrap();
            assert_eq!(items.len(), n + 1);
            assert!(items[..n].iter().all(|item| item.as_symbol() == Some("x")));
            assert_eq!(items[n].as_symbol(), Some("end"));
        }
        "length" | "length-explicit" => assert_eq!(value.integer_text(), Some(n.to_string())),
        "list?" | "string?" | "all?" | "=" => assert_eq!(value.as_symbol(), Some("t")),
        "reverse" => {
            let output = value.items().unwrap();
            assert_eq!(output.len(), n);
            assert_eq!(output[0].as_symbol(), Some("tail"));
            assert_eq!(output[n - 1].as_symbol(), Some("head"));
            assert!(output[1..n - 1].iter().all(|v| v.as_symbol() == Some("x")));
        }
        _ => unreachable!(),
    }
}

#[test]
fn list_walks_charge_one_dispatch_per_256_cells() {
    for op in [
        "length",
        "length-explicit",
        "list?",
        "reverse",
        "string?",
        "find",
        "any?",
        "all?",
        "filter",
        "remove",
        "bel/append",
        "bel/snoc",
        "take",
        "=",
        "map",
    ] {
        let mut first = None;
        for n in [255usize, 256, 257, 512, 513] {
            let mut job = list_job(op, n);
            let mut turns = 1;
            loop {
                match job.resume(steps(1)).unwrap() {
                    Turn::Suspended(next) => {
                        turns += 1;
                        assert!(turns < 100_000);
                        job = next;
                    }
                    Turn::Complete(_, value) => {
                        check_list_result(op, n, value);
                        break;
                    }
                }
            }
            assert_eq!(
                turns,
                *first.get_or_insert(turns) + n.div_ceil(256) - 1,
                "{op} {n}"
            );
        }
    }
}

#[test]
fn short_request_finishes_inside_each_list_walk() {
    let mut reader = RbelHost::new().unwrap();
    for op in [
        "length",
        "length-explicit",
        "list?",
        "reverse",
        "string?",
        "find",
        "any?",
        "all?",
        "filter",
        "remove",
        "bel/append",
        "bel/snoc",
        "take",
        "=",
        "map",
    ] {
        let n = match op {
            "bel/append" => 2048,
            "length-explicit" => 4096, // Stay below the plain reader's byte limit.
            _ => 32768,
        };
        let Turn::Suspended(partial) = list_job(op, n).resume(inside_walk(op)).unwrap() else {
            panic!("{op} did not yield")
        };
        let mut queue = HostScheduler::new(steps(2), steps(2));
        let alice = submit(&mut queue, Request::Expression(partial));
        let bob = submit(&mut queue, Request::Symbol(SymbolRead::new("bob")));
        assert!(matches!(queue.run_one(&mut reader),Some((id,Event::Suspended)) if id==alice));
        assert!(
            matches!(queue.run_one(&mut reader),Some((id,Event::SymbolComplete(v))) if id==bob && v.as_symbol()==Some("bob"))
        );
        let mut turns = 0;
        loop {
            turns += 1;
            assert!(turns < 1000);
            match queue.run_one(&mut reader) {
                Some((id, Event::Suspended)) if id == alice => {}
                Some((id, Event::ExpressionComplete(_, value))) if id == alice => {
                    check_list_result(op, n, value);
                    break;
                }
                _ => panic!("unexpected {op} event"),
            }
        }
    }
}

#[test]
fn map_symbol_preserves_order_nil_and_callback_identity() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set saved symbol?)").unwrap();
    let form = format!("(map '({} nil (nested) 1 x) saved)", "x ".repeat(255));
    let (mut host, result) = finish(host.start_evaluation(&form).unwrap());
    let items = result.items().unwrap();
    assert_eq!(items.len(), 259);
    assert!(items[..256].iter().all(|v| v.as_symbol() == Some("t")));
    assert!(items[256].items().unwrap().is_empty());
    assert!(items[257].items().unwrap().is_empty());
    assert_eq!(items[258].as_symbol(), Some("t"));

    host.eval_value("(def symbol? (x) 'changed)").unwrap();
    let (_, result) = finish(host.start_evaluation("(map '(a b) symbol?)").unwrap());
    let items = result.items().unwrap();
    assert_eq!(items.len(), 2);
    assert!(items.iter().all(|v| v.as_symbol() == Some("changed")));
}

#[test]
fn list_walks_preserve_dotted_tails_aliases_and_redefinitions() {
    let dotted = format!("'({} . end)", "x ".repeat(257));
    let (_, value) = finish(
        RbelHost::new()
            .unwrap()
            .start_evaluation(&format!("(list? {dotted})"))
            .unwrap(),
    );
    assert!(value.items().unwrap().is_empty());
    for op in ["length", "reverse"] {
        let form = format!("({op} '(a . end))");
        let expected = RbelHost::new().unwrap().eval_value(&form).err().unwrap();
        let mut job = RbelHost::new().unwrap().start_evaluation(&form).unwrap();
        for i in 1.. {
            assert!(i < 100_000);
            match job.resume(steps(31)) {
                Ok(Turn::Suspended(next)) => job = next,
                Ok(Turn::Complete(..)) => panic!("unexpected success"),
                Err(err) => {
                    assert_eq!(err, expected);
                    break;
                }
            }
        }
    }
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set saved-reverse reverse)").unwrap();
    host.eval_value("(def reverse (xs) 'replacement)").unwrap();
    let (host, value) = finish(host.start_evaluation("(reverse '(x))").unwrap());
    assert_eq!(value.as_symbol(), Some("replacement"));
    let (_, value) = finish(
        host.start_evaluation(
            "(let x '(nested) (identical? x (first (saved-reverse (list 'a x)))))",
        )
        .unwrap(),
    );
    assert_eq!(value.as_symbol(), Some("t"));
}

#[test]
fn string_walk_matches_synchronous_validation() {
    let chars = r"\a ".repeat(257);
    for (input, valid) in [
        ("nil".to_string(), true),
        ("'atom".to_string(), false),
        (format!(r#""{}""#, "éλ".repeat(257)), true),
        (format!("'({chars}. end)"), false),
        (format!("'(bad {chars})"), false),
        (format!("'({chars}bad)"), false),
    ] {
        let form = format!("(string? {input})");
        let mut host = RbelHost::new().unwrap();
        let sync = host.eval_value(&form).unwrap();
        let (_, scheduled) = finish(host.start_evaluation(&form).unwrap());
        for value in [sync, scheduled] {
            if valid {
                assert_eq!(value.as_symbol(), Some("t"));
            } else {
                assert!(value.items().unwrap().is_empty());
            }
        }
    }
}

#[test]
fn string_walk_respects_redefined_character_predicate() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(def bel/char (x) nil)").unwrap();
    let (_, value) = finish(host.start_evaluation(r#"(string? "abc")"#).unwrap());
    assert!(value.items().unwrap().is_empty());
}

#[test]
fn cancel_suspended_list_walk() {
    for op in [
        "string?",
        "find",
        "any?",
        "all?",
        "filter",
        "remove",
        "bel/append",
        "bel/snoc",
        "take",
        "=",
        "map",
    ] {
        let mut host = RbelHost::new().unwrap();
        let mut queue = HostScheduler::new(steps(1), inside_walk(op));
        let id = submit(&mut queue, Request::Expression(list_job(op, 32768)));
        assert!(matches!(
            queue.run_one(&mut host),
            Some((_, Event::Suspended))
        ));
        assert!(queue.cancel(id));
        assert!(matches!(queue.run_one(&mut host), Some((x, Event::Cancelled)) if x == id));
        assert_eq!(queue.outstanding(), 0);
    }
}

#[test]
fn find_walk_stops_at_the_first_pair_and_keeps_its_identity() {
    let xs = "a ".repeat(1024);
    let form = format!("(find '((hit) {xs}. end) pair?)");
    let Turn::Complete(_, found) = RbelHost::new()
        .unwrap()
        .start_evaluation(&form)
        .unwrap()
        .resume(steps(32))
        .unwrap()
    else {
        panic!("searched past the first match")
    };
    assert_eq!(found.items().unwrap()[0].as_symbol(), Some("hit"));

    let mut host = RbelHost::new().unwrap();
    host.eval_value(&format!("(set haystack '({xs}(hit) (later)))"))
        .unwrap();
    let found = host
        .eval_value("(set expected (find haystack pair?))")
        .unwrap();
    assert_eq!(found.items().unwrap()[0].as_symbol(), Some("hit"));
    let (_, result) = finish(
        host.start_evaluation("(identical? expected (find haystack pair?))")
            .unwrap(),
    );
    assert_eq!(result.as_symbol(), Some("t"));
}

#[test]
fn find_walk_respects_redefined_pair_predicate() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(def pair? (x) t)").unwrap();
    let (_, result) = finish(host.start_evaluation("(find '(a (b)) pair?)").unwrap());
    assert_eq!(result.as_symbol(), Some("a"));
}

#[test]
fn list_searches_defer_unmatched_dotted_tails_to_bel() {
    for op in ["find", "any?", "all?", "filter", "remove", "bel/append"] {
        check_dotted_search(op);
    }
}

fn check_dotted_search(op: &str) {
    let item = if matches!(op, "all?" | "filter") {
        "(x) "
    } else {
        "x "
    };
    let arg = match op {
        "remove" => "'x",
        "bel/append" => "'(tail)",
        _ => "pair?",
    };
    let form = format!("({op} '({}. end) {arg})", item.repeat(257));
    let mut host = RbelHost::new().unwrap();
    let expected = host.eval_value(&form).err().unwrap();
    let mut job = host.start_evaluation(&form).unwrap();
    for _ in 0..100_000 {
        match job.resume(steps(1)) {
            Err(error) => {
                assert_eq!(error, expected);
                return;
            }
            Ok(Turn::Suspended(next)) => job = next,
            Ok(Turn::Complete(..)) => panic!("ignored improper tail"),
        }
    }
    panic!("no progress")
}

#[test]
fn any_walk_preserves_the_matching_suffix_and_returns_a_boolean() {
    let mut host = RbelHost::new().unwrap();
    let xs = "a ".repeat(1024);
    host.eval_value(&format!("(set haystack '({xs}(hit) (later)))"))
        .unwrap();
    let expected = host
        .eval_value("(set expected (bel/some pair? haystack))")
        .unwrap();
    assert_eq!(expected.items().unwrap().len(), 2);
    let (host, same) = finish(
        host.start_evaluation("(identical? expected (bel/some pair? haystack))")
            .unwrap(),
    );
    assert_eq!(same.as_symbol(), Some("t"));
    let (_, result) = finish(host.start_evaluation("(any? haystack pair?)").unwrap());
    assert_eq!(result.as_symbol(), Some("t"));
}

#[test]
fn any_walk_stops_at_the_first_pair_and_respects_redefinition() {
    let form = format!("(any? '((hit) {}. end) pair?)", "x ".repeat(1024));
    let Turn::Complete(mut host, found) = RbelHost::new()
        .unwrap()
        .start_evaluation(&form)
        .unwrap()
        .resume(steps(32))
        .unwrap()
    else {
        panic!("searched past the first match")
    };
    assert_eq!(found.as_symbol(), Some("t"));
    host.eval_value("(def pair? (x) nil)").unwrap();
    let (_, found) = finish(host.start_evaluation("(any? '((hit)) pair?)").unwrap());
    assert!(found.items().unwrap().is_empty());
}

#[test]
fn all_walk_handles_empty_input_and_stops_at_the_first_failure() {
    let host = RbelHost::new().unwrap();
    let (host, empty) = finish(host.start_evaluation("(all? nil pair?)").unwrap());
    assert_eq!(empty.as_symbol(), Some("t"));
    let pairs = "(hit) ".repeat(1024);
    let early = format!("(all? '(bad {pairs}. end) pair?)");
    let Turn::Complete(host, result) = host
        .start_evaluation(&early)
        .unwrap()
        .resume(steps(32))
        .unwrap()
    else {
        panic!("searched past the first failure")
    };
    assert!(result.items().unwrap().is_empty());
    let late = format!("(all? '({pairs}bad) pair?)");
    let (_, result) = finish(host.start_evaluation(&late).unwrap());
    assert!(result.items().unwrap().is_empty());
}

#[test]
fn all_walk_respects_redefined_pair_predicate() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(def pair? (x) nil)").unwrap();
    let (_, result) = finish(host.start_evaluation("(all? '((hit)) pair?)").unwrap());
    assert!(result.items().unwrap().is_empty());
}

#[test]
fn filter_walk_preserves_order_and_shares_only_the_elements() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value(&format!(
        "(set haystack '((first) {}(last)))",
        "x ".repeat(512)
    ))
    .unwrap();
    let (mut host, _) = finish(
        host.start_evaluation("(set retained (filter haystack pair?))")
            .unwrap(),
    );
    let output = host.eval_value("retained").unwrap().items().unwrap();
    assert_eq!(output.len(), 2);
    for (item, name) in output.iter().zip(["first", "last"]) {
        assert_eq!(item.items().unwrap()[0].as_symbol(), Some(name));
    }
    assert_eq!(
        host.eval_value("(identical? (first haystack) (first retained))")
            .unwrap()
            .as_symbol(),
        Some("t")
    );
    let (_, shared) = finish(
        host.start_evaluation("(identical? retained (filter retained pair?))")
            .unwrap(),
    );
    assert!(shared.items().unwrap().is_empty());
}

#[test]
fn filter_walk_handles_no_matches_and_redefined_pair_predicate() {
    let form = format!("(filter '({}) pair?)", "x ".repeat(1024));
    let (mut host, empty) = finish(RbelHost::new().unwrap().start_evaluation(&form).unwrap());
    assert!(empty.items().unwrap().is_empty());
    host.eval_value("(def pair? (x) t)").unwrap();
    let (_, result) = finish(host.start_evaluation("(filter '(x) pair?)").unwrap());
    assert_eq!(result.items().unwrap()[0].as_symbol(), Some("x"));
}

#[test]
fn remove_walk_keeps_order_and_defers_mixed_values() {
    let xs = "x ".repeat(257);
    for tail in ["last", "(last)"] {
        let form = format!("(remove '(first {xs}{tail} x) 'x)");
        let mut host = RbelHost::new().unwrap();
        let sync = host.eval_value(&form).unwrap();
        let (_, scheduled) = finish(host.start_evaluation(&form).unwrap());
        for value in [sync, scheduled] {
            let items = value.items().unwrap();
            assert_eq!(items.len(), 2);
            assert_eq!(items[0].as_symbol(), Some("first"));
            if tail == "last" {
                assert_eq!(items[1].as_symbol(), Some("last"));
            } else {
                assert_eq!(items[1].items().unwrap()[0].as_symbol(), Some("last"));
            }
        }
    }
}

#[test]
fn remove_walk_respects_custom_comparisons() {
    let host = RbelHost::new().unwrap();
    let form = "(bel/rem 'x '(x y) (fn (a b) nil))";
    let (_, result) = finish(host.start_evaluation(form).unwrap());
    assert_eq!(result.items().unwrap().len(), 2);
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(def = (a b) nil)").unwrap();
    let (_, result) = finish(host.start_evaluation("(remove '(x y) 'x)").unwrap());
    assert_eq!(result.items().unwrap().len(), 2);
}

#[test]
fn append_walk_preserves_the_native_limit_and_shared_tail() {
    for n in [2048, 2049] {
        let (_, result) = finish(list_job("bel/append", n));
        check_list_result("bel/append", n, result);
    }
    let mut host = RbelHost::new().unwrap();
    host.eval_value(&format!(
        "(set prefix '((head) {}) suffix '(end . dotted))",
        "x ".repeat(256)
    ))
    .unwrap();
    let (mut host, _) = finish(
        host.start_evaluation("(set joined (bel/append prefix suffix))")
            .unwrap(),
    );
    assert!(host
        .eval_value("(identical? joined prefix)")
        .unwrap()
        .items()
        .unwrap()
        .is_empty());
    for form in [
        "(identical? (first joined) (first prefix))",
        "(identical? (drop joined 257) suffix)",
    ] {
        assert_eq!(
            host.eval_value(form).unwrap().as_symbol(),
            Some("t"),
            "{form}"
        );
    }
    host.eval_value("(def bel/append (xs ys) 'changed)")
        .unwrap();
    let (_, result) = finish(host.start_evaluation("(bel/append prefix suffix)").unwrap());
    assert_eq!(result.as_symbol(), Some("changed"));
}

#[test]
fn append_retries_reuse_the_prefix_across_single_dispatch_turns() {
    // The native limit remains 2,048. Copying the same window on each
    // of the 64 retries used to take over 2,800 dispatches.
    let n = 2112;
    let prefix = (0..n).map(|i| format!("v{i}")).collect::<Vec<_>>();
    let form = format!("(bel/append '({}) '(end))", prefix.join(" "));
    let mut job = RbelHost::new().unwrap().start_evaluation(&form).unwrap();
    for _ in 0..2600 {
        match job.resume(steps(1)).unwrap() {
            Turn::Suspended(next) => job = next,
            Turn::Complete(_, result) => {
                let items = result.items().unwrap();
                assert_eq!(items.len(), n + 1);
                for (item, expected) in items.iter().zip(&prefix) {
                    assert_eq!(item.as_symbol(), Some(expected.as_str()));
                }
                assert_eq!(items[n].as_symbol(), Some("end"));
                return;
            }
        }
    }
    panic!("append kept recopying its prefix")
}

#[test]
fn snoc_copies_the_prefix_and_keeps_a_pair_as_one_item() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value(&format!(
        "(set prefix '((head) {}) item '(a b))",
        "x ".repeat(2048)
    ))
    .unwrap();
    let (mut host, joined) = finish(
        host.start_evaluation("(set joined (bel/snoc prefix item))")
            .unwrap(),
    );
    assert_eq!(joined.items().unwrap().len(), 2050);
    for form in [
        "(not (identical? joined prefix))",
        "(identical? (first joined) (first prefix))",
        "(identical? (first (drop joined 2049)) item)",
    ] {
        assert_eq!(
            host.eval_value(form).unwrap().as_symbol(),
            Some("t"),
            "{form}"
        );
    }
    host.eval_value("(def bel/snoc (xs x) 'changed)").unwrap();
    let (_, result) = finish(host.start_evaluation("(bel/snoc prefix item)").unwrap());
    assert_eq!(result.as_symbol(), Some("changed"));
}

#[test]
fn writing_the_same_unit_through_a_length_keeps_reads_bounded() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set size (length \"xx\"))").unwrap();
    host.eval_value("(set xs (second (bel/numr size)))").unwrap();
    host.eval_value("(bel/xar (drop xs 1) 't)").unwrap();
    let Turn::Complete(mut host, first) = host
        .start_evaluation("(first xs)")
        .unwrap()
        .resume(steps(32))
        .unwrap()
    else {
        panic!("reading the fresh digit fell back after an unchanged unit write")
    };
    assert_eq!(first.as_symbol(), Some("t"));
    let problem = host
        .eval_value("(bel/eif msg (bel/car 'bad) msg nil)")
        .unwrap();
    assert_eq!(problem.as_symbol(), Some("expected a pair"));
}

#[test]
fn take_checks_the_count_even_when_the_input_ends_early() {
    // Use a fresh host for each case. Build the count before starting
    // the job so the reader and length traversal are outside the budget.
    for n in [0, 1, 4096] {
        let mut host = RbelHost::new().unwrap();
        host.eval_value(&format!("(set size (length '({})))", "x ".repeat(4096)))
            .unwrap();
        let form = format!("(take '({}) size)", "x ".repeat(n));
        let Turn::Suspended(last) = host
            .start_evaluation(&form)
            .unwrap()
            .resume(steps(44))
            .unwrap()
        else {
            panic!("skipped count digits for {n} items")
        };
        let Turn::Complete(_, result) = last.resume(steps(1)).unwrap() else {
            panic!("extra work for {n} items")
        };
        assert_eq!(result.items().unwrap().len(), n);
    }
}

#[test]
fn take_stops_before_an_improper_tail_and_observes_rebinding() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set xs '((head) last . dot))").unwrap();
    let (host, empty) = finish(host.start_evaluation("(take xs 0)").unwrap());
    assert!(empty.items().unwrap().is_empty());
    let (mut host, result) = finish(host.start_evaluation("(set ys (take xs 2))").unwrap());
    let items = result.items().unwrap();
    assert_eq!(items.len(), 2);
    assert_eq!(items[1].as_symbol(), Some("last"));
    assert_eq!(
        host.eval_value("(identical? (first xs) (first ys))")
            .unwrap()
            .as_symbol(),
        Some("t")
    );
    assert!(host
        .eval_value("(identical? xs ys)")
        .unwrap()
        .items()
        .unwrap()
        .is_empty());
    host.eval_value("(def bel/first (n xs) 'changed)").unwrap();
    let (_, result) = finish(host.start_evaluation("(take xs 1)").unwrap());
    assert_eq!(result.as_symbol(), Some("changed"));
}

#[test]
fn count_text_yields_during_conversion_and_reads_edited_digits() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value(&format!("(set size (length \"{}\"))", "x".repeat(4096)))
        .unwrap();
    let form = "(rbel/integer/to-text size)";
    // Prepare the length outside the turn budget. The uninterrupted
    // planner shortcut finished in 24 dispatches, before this pause.
    let Turn::Suspended(rest) = host.start_evaluation(form).unwrap().resume(steps(25)).unwrap()
    else {
        panic!("count conversion finished without yielding during the walk")
    };
    let (mut host, result) = finish(rest);
    assert_eq!(result.as_text().unwrap(), "4096");
    host.eval_value("(bel/xdr (second (bel/numr size)) nil)").unwrap();
    let (_, edited) = finish(host.start_evaluation(form).unwrap());
    assert_eq!(edited.as_text().unwrap(), "1");
}

#[test]
fn count_text_late_fallback_does_not_repeat_argument_effects() {
    let mut host = RbelHost::new().unwrap();
    // The first batch ends immediately before the shared cell. Editing
    // that digit forces the resumed walk to return to the Bel formatter.
    host.eval_value("(set tail-cell (list 't) visits nil)").unwrap();
    host.eval_value(&format!(
        "(set size (list 'lit 'num (list '+ (bel/append '({}) tail-cell) '(t)) '(+ nil (t))))",
        "t ".repeat(1024)
    ))
    .unwrap();
    host.eval_value("(bel/xar tail-cell 'other)").unwrap();
    let form = "(rbel/integer/to-text (do (set visits (bel/cons 'seen visits)) size))";
    let (mut host, result) = finish(host.start_evaluation(form).unwrap());
    assert_eq!(result.as_text().unwrap(), "1025");
    let visits = host.eval_value("visits").unwrap().items().unwrap();
    assert_eq!(visits.len(), 1);
    assert_eq!(visits[0].as_symbol(), Some("seen"));
}

#[test]
fn equality_stops_at_the_first_mismatch_and_resumes_shared_tails() {
    let xs = "x ".repeat(512);
    for (left, right, expected, extra) in [
        ("early", "xs", false, 0),
        ("late", "xs", false, 2),
        ("short", "xs", false, 1),
        ("left", "right", true, 2),
        ("xs", "xs", true, 2),
    ] {
        let mut host = RbelHost::new().unwrap();
        host.eval_value(&format!(
            "(set xs '({xs} x) early '(y {xs}) late '({xs} y) short '({xs})
                left (bel/join 'a xs) right (bel/join 'a xs))"
        ))
        .unwrap();
        let mut job = host
            .start_evaluation(&format!("(= {left} {right})"))
            .unwrap();
        let mut turns = 1;
        loop {
            match job.resume(steps(1)).unwrap() {
                Turn::Suspended(next) => {
                    turns += 1;
                    assert!(turns <= 44);
                    job = next;
                }
                Turn::Complete(_, result) => {
                    assert_eq!(turns, 42 + extra, "{left} {right}");
                    if expected {
                        assert_eq!(result.as_symbol(), Some("t"));
                    } else {
                        assert!(result.items().unwrap().is_empty());
                    }
                    break;
                }
            }
        }
    }
}

#[test]
fn equality_fallback_after_a_batch_does_not_repeat_operand_effects() {
    let xs = "x ".repeat(256);
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set calls nil)").unwrap();
    let form = format!("(= (do (set calls (bel/join 'once calls)) '({xs} (a b))) '({xs} (a b)))");
    let (mut host, result) = finish(host.start_evaluation(&form).unwrap());
    assert_eq!(result.as_symbol(), Some("t"));
    assert_eq!(host.eval_value("calls").unwrap().items().unwrap().len(), 1);
}

fn captured_map(size: usize) -> rbel_host::Evaluation {
    let mut host = RbelHost::new().unwrap();
    host.eval_text_value("(fn (x) (set saved x))", &"x".repeat(size))
        .unwrap();
    host.start_evaluation("(let state saved (map '(a b c d) (fn (x) x)))")
        .unwrap()
}

#[test]
fn map_inspection_keeps_its_place_while_a_peer_runs() {
    let mut reader = RbelHost::new().unwrap();
    let mut queue = HostScheduler::new(steps(2), steps(1));
    let long = submit(&mut queue, Request::Expression(captured_map(65_536)));
    // The small equivalent finishes in about 55 dispatches. Enter well
    // inside the scan, then let another evaluator write its own bindings.
    for _ in 0..100 {
        assert!(matches!(queue.run_one(&mut reader), Some((id, Event::Suspended)) if id == long));
    }
    reader.eval_value("(set other 'ok)").unwrap();
    let peer = RbelHost::new().unwrap().start_evaluation("'ok").unwrap();
    let short = submit(&mut queue, Request::Expression(peer));
    let mut answered = false;
    for _ in 0..500 {
        match queue.run_one(&mut reader).unwrap() {
            (_, Event::Suspended) => (),
            (id, Event::ExpressionComplete(_, v)) if id == short => {
                assert_eq!(v.as_symbol(), Some("ok"));
                answered = true;
            }
            (id, Event::ExpressionComplete(_, v)) if id == long => {
                assert!(answered);
                let rows = v.items().unwrap();
                assert_eq!(rows.len(), 4);
                for (row, key) in rows.iter().zip(["a", "b", "c", "d"]) {
                    assert_eq!(row.as_symbol(), Some(key));
                }
                return;
            }
            _ => panic!("unexpected queue event"),
        }
    }
    panic!("map inspection did not finish");
}

#[test]
fn warm_map_yields_before_the_callback_on_tail_reuse() {
    let mut host = RbelHost::new().unwrap();
    host.eval_text_value("(fn (x) (set saved x))", &"x".repeat(8192))
        .unwrap();
    let calls = std::rc::Rc::new(std::cell::Cell::new(0));
    let observed = calls.clone();
    host.bind("touch", move |_| {
        observed.set(observed.get() + 1);
        Ok("null".into())
    });
    let expr = r#"(let state saved (map '(a) (fn (x) (do (rbel/capability "touch" 'null) x))))"#;
    let budget = steps(100_000);
    let cold = host.start_evaluation(expr).unwrap();
    let Turn::Complete(host, _) = cold.resume(budget).unwrap() else {
        panic!("cold walk should fit in the budget");
    };
    assert_eq!(calls.get(), 1);
    let reuse = std::env::var_os("RBEL_BUILD_MODE")
        .is_none_or(|m| matches!(m.to_str(), Some("" | "combined" | "planner")));
    let mut host = host;
    for completed in [1, 2] {
        if completed == 2 {
            host.eval_value("(set saved (bel/join (bel/car saved) saved))")
                .unwrap();
        }
        let turn = host.start_evaluation(expr).unwrap().resume(budget).unwrap();
        let done = if reuse {
            let Turn::Suspended(next) = turn else {
                panic!("expected a yield after {completed} completed calls");
            };
            assert_eq!(calls.get(), completed);
            next.resume(budget).unwrap()
        } else {
            turn
        };
        let Turn::Complete(next, rows) = done else {
            panic!("expected only one yield");
        };
        assert_eq!(rows.items().unwrap()[0].as_symbol(), Some("a"));
        assert_eq!(calls.get(), completed + 1);
        host = next;
    }
}

#[test]
fn cancel_map_inspection_before_any_callback() {
    let mut host = RbelHost::new().unwrap();
    let mut reader = RbelHost::new().unwrap();
    host.eval_text_value("(fn (x) (set saved x))", &"x".repeat(65_536))
        .unwrap();
    host.bind("touch", |_| panic!("callback ran before cancellation"));
    let job = host
        .start_evaluation(
            r#"(let state saved (map '(a) (fn (x) (rbel/capability "touch" 'null))))"#,
        )
        .unwrap();
    let mut queue = HostScheduler::new(steps(1), steps(1));
    let id = submit(&mut queue, Request::Expression(job));
    for _ in 0..100 {
        assert!(matches!(
            queue.run_one(&mut reader),
            Some((_, Event::Suspended))
        ));
    }
    assert!(queue.cancel(id));
    assert!(matches!(
        queue.run_one(&mut reader),
        Some((_, Event::Cancelled))
    ));
    assert_eq!(queue.outstanding(), 0);
}

#[test]
fn resumed_map_stops_effects_at_the_first_error() {
    let mut host = RbelHost::new().unwrap();
    host.eval_text_value("(fn (x) (set saved x))", &"x".repeat(8192))
        .unwrap();
    host.eval_value("(set visited nil)").unwrap();
    let job = host
        .start_evaluation(
            "(let state saved
           (bel/eif msg
             (map '(a b c d) (fn (x)
               (do (set visited (bel/cons x visited))
                   (if (identical? x 'b) (error 'stop) x))))
             msg nil))",
        )
        .unwrap();
    let (mut host, value) = finish(job);
    assert_eq!(value.as_symbol(), Some("stop"));
    assert_eq!(host.eval_printed("visited").unwrap(), "(b a)");
}

#[test]
fn compact_take_preserves_prefix_bounds_and_live_definitions() {
    let mut host = RbelHost::new().unwrap();
    host.eval_value("(set xs '(x))").unwrap();
    host.eval_value("(bel/xdr xs xs)").unwrap();
    let Turn::Suspended(next) = host
        .start_evaluation("(take xs 1000)")
        .unwrap()
        .resume(steps(30))
        .unwrap()
    else {
        panic!("expected a yield");
    };
    let Turn::Complete(mut host, result) = next.resume(steps(32)).unwrap() else {
        panic!("compact count fell back");
    };
    assert_eq!(result.items().unwrap().len(), 1000);
    host.eval_value("(bel/xdr xs nil)").unwrap();
    let (mut host, short) = finish(host.start_evaluation("(take xs 4096)").unwrap());
    assert_eq!(short.items().unwrap().len(), 1);
    host.eval_value("(def bel/first (n xs) 'changed)").unwrap();
    let (_, result) = finish(host.start_evaluation("(take xs 1000)").unwrap());
    assert_eq!(result.as_symbol(), Some("changed"));
}
