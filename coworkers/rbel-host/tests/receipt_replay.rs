//! Replay the first output following a commit reply, using the public host queue.
#![cfg(feature = "scheduling")]

use rbel_host::{Event, HostScheduler, RbelHost, RbelValue, Request, RequestId, SymbolRead};
use std::{num::NonZeroUsize, path::Path};

const FOLD: &str = r#"```rbel code
(namespace trial)
(set cell (list nil))
(define-function select (xs)
  (if xs
      (if (= (first xs) "skip")
          (select (rest xs))
          (bel/join (first xs) (select (rest xs))))
      nil))
(define-function one (xs)
  (bel/xar cell (select xs))
  (let token (rbel/capability "trial/commit" (first cell))
    (bel/xar cell (bel/join token (first cell)))
    (rbel/capability "trial/out" (first cell))))
(export one)
```
"#;

#[derive(Debug, PartialEq, Eq)]
enum Step {
    Commit,
    Issue,
    Suspended,
    Peer,
    Output,
    Done,
    Cancelled,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct Trace {
    // Each event carries the observed number of occupied slots at that instant.
    events: Vec<(Step, usize)>,
    output: Vec<String>,
    returned: Vec<String>,
    remaining: usize,
}

#[derive(Clone, Copy, PartialEq)]
enum Service {
    Ordinary,
    DoubleReceipt,
    EditAlias,
    CancelParked,
    CancelInterrupted,
}

fn submit(queue: &mut HostScheduler, job: Request) -> RequestId {
    queue.submit(job).unwrap_or_else(|_| panic!("queue full"))
}

fn texts(value: &RbelValue) -> Vec<String> {
    value
        .items()
        .unwrap()
        .iter()
        .map(|v| v.as_text().unwrap())
        .collect()
}

fn replay(budget: usize, service: Service) -> Trace {
    use Step::*;
    let mut host = RbelHost::new().unwrap();
    host.bind_value_request("trial/commit");
    host.bind_value_request("trial/out");
    host.load_document_source(Path::new("receipt-replay.rbel.md"), FOLD)
        .unwrap();
    let expr = host
        .start_evaluation(r#"(trial/one '("alpha" "skip" "beta"))"#)
        .unwrap();
    let mut queue = HostScheduler::new(
        NonZeroUsize::new(2).unwrap(),
        NonZeroUsize::new(budget).unwrap(),
    );
    let worker = submit(&mut queue, Request::Expression(expr));
    let mut reader = RbelHost::new().unwrap();
    let (token, alias) = (0..1024)
        .find_map(|_| {
            let (id, event) = queue
                .run_one(&mut reader)
                .expect("worker should reach commit");
            assert_eq!(id, worker);
            match event {
                Event::Suspended => None,
                Event::ValueWaiting {
                    token,
                    capability,
                    input,
                } => {
                    assert_eq!(capability, "trial/commit");
                    assert_eq!(texts(&input), ["alpha", "beta"]);
                    Some((token, input))
                }
                Event::Failed(err) => panic!("{err}"),
                _ => panic!("unexpected event before commit"),
            }
        })
        .expect("worker failed to reach commit");
    let mut trace = Trace::default();
    trace.events.push((Commit, queue.outstanding()));
    assert!(
        queue.run_one(&mut reader).is_none(),
        "worker should be parked"
    );
    if service == Service::EditAlias {
        // Edit in a second evaluator while the first is parked on its commit.
        reader.bind_value("held", move |_| Ok(alias.clone()));
        reader
            .eval_value(r#"(bel/xar (rbel/capability "held" nil) "edited")"#)
            .unwrap();
    }
    if service == Service::CancelParked {
        assert!(queue.cancel(worker));
    } else {
        let mut issue = || {
            trace.events.push((Issue, queue.outstanding()));
            RbelValue::text("receipt")
        };
        let receipt = issue();
        if service == Service::DoubleReceipt {
            issue();
        }
        assert!(queue.reply_value(token.clone(), Ok(receipt)));
    }
    assert!(!queue.reply_value(token, Ok(RbelValue::symbol("late"))));
    let peer = submit(&mut queue, Request::Symbol(SymbolRead::new("peer")));
    for _ in 0..16 {
        let Some((id, event)) = queue.run_one(&mut reader) else {
            trace.remaining = queue.outstanding();
            return trace;
        };
        let step = match event {
            Event::Suspended if id == worker => {
                if service == Service::CancelInterrupted {
                    assert!(queue.cancel(worker));
                }
                Suspended
            }
            Event::SymbolComplete(value) if id == peer => {
                assert_eq!(value.as_symbol(), Some("peer"));
                Peer
            }
            Event::ValueWaiting {
                token,
                capability,
                input,
            } if id == worker => {
                assert_eq!(capability, "trial/out");
                trace.output = texts(&input);
                // Return the observed list itself, so the final value is independently checked.
                assert!(queue.reply_value(token.clone(), Ok(input)));
                assert!(!queue.reply_value(token, Ok(RbelValue::symbol("late"))));
                Output
            }
            Event::ExpressionComplete(_, value) if id == worker => {
                trace.returned = texts(&value);
                Done
            }
            Event::Cancelled if id == worker => Cancelled,
            Event::Failed(err) => panic!("{err}"),
            _ => panic!("unexpected event after receipt"),
        };
        trace.events.push((step, queue.outstanding()));
    }
    panic!("queue did not finish")
}

fn expected(budget: usize, head: &str) -> Trace {
    use Step::*;
    let mut events = vec![(Commit, 1), (Issue, 1)];
    if budget == 54 {
        events.extend([(Suspended, 2), (Peer, 1), (Output, 1)]);
    } else {
        events.extend([(Output, 2), (Peer, 1)]);
    }
    events.push((Done, 0));
    let output = vec!["receipt".to_owned(), head.to_owned(), "beta".to_owned()];
    Trace {
        events,
        returned: output.clone(),
        output,
        remaining: 0,
    }
}

#[test]
fn receipt_reply_preserves_peer_order_and_the_live_alias() {
    for budget in [54, 55, 56] {
        assert_eq!(replay(budget, Service::Ordinary), expected(budget, "alpha"));
    }
    assert_eq!(replay(54, Service::EditAlias), expected(54, "edited"));
}

#[test]
fn equal_answers_can_hide_early_output_and_duplicate_receipts() {
    let wanted = expected(54, "alpha");
    // Wrong scheduler quantum and a service issuing two receipts for one wait.
    for (actual, first_bad) in [
        (replay(55, Service::Ordinary), Step::Output),
        (replay(54, Service::DoubleReceipt), Step::Issue),
    ] {
        assert_eq!(actual.output, wanted.output);
        assert_eq!(actual.returned, wanted.returned);
        assert_eq!(actual.remaining, 0);
        assert_ne!(actual, wanted);
        let mismatch = actual
            .events
            .iter()
            .zip(&wanted.events)
            .find(|(a, b)| a != b)
            .unwrap();
        assert_eq!(mismatch.0 .0, first_bad);
        assert_eq!(mismatch.1 .0, Step::Suspended);
    }
}

#[test]
fn cancelling_the_wait_or_its_interrupted_continuation_prevents_output() {
    use Step::*;
    for (mode, expected) in [
        (
            Service::CancelParked,
            vec![(Commit, 1), (Cancelled, 1), (Peer, 0)],
        ),
        (
            Service::CancelInterrupted,
            vec![
                (Commit, 1),
                (Issue, 1),
                (Suspended, 2),
                (Peer, 1),
                (Cancelled, 0),
            ],
        ),
    ] {
        assert_eq!(
            replay(54, mode),
            Trace {
                events: expected,
                ..Trace::default()
            }
        );
    }
}
