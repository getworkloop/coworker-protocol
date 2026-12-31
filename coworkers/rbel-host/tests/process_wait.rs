#![cfg(feature = "scheduling")]

use rbel_host::{Event, HostScheduler, RbelHost, ReplyToken, Request, RequestId};
use std::num::NonZeroUsize;

fn queue(n: usize) -> HostScheduler {
    HostScheduler::new(
        NonZeroUsize::new(n).unwrap(),
        NonZeroUsize::new(127).unwrap(),
    )
}

fn request(expr: &str) -> Request {
    let mut host = RbelHost::new().unwrap();
    host.bind_request("store/read");
    Request::Expression(host.start_evaluation(expr).unwrap())
}

fn waiting(q: &mut HostScheduler, reader: &mut RbelHost, who: RequestId, key: &str) -> ReplyToken {
    for _ in 0..10000 {
        let (id, event) = q.run_one(reader).unwrap();
        assert_eq!(id, who);
        match event {
            Event::Suspended => {}
            Event::Waiting {
                token,
                capability,
                input,
            } => {
                assert_eq!(capability, "store/read");
                assert_eq!(input, key);
                return token;
            }
            Event::Failed(e) => panic!("{e}"),
            _ => panic!("expected a pending capability"),
        }
    }
    panic!("no wait")
}

const READ: &str = r#"(rbel/capability "store/read" "first")"#;

#[test]
fn waiting_is_idle_but_counts_toward_capacity_and_can_be_cancelled() {
    let mut q = queue(1);
    let mut reader = RbelHost::new().unwrap();
    let id = q.submit(request(READ)).ok().unwrap();
    let token = waiting(&mut q, &mut reader, id, "first");
    assert!(q.run_one(&mut reader).is_none());
    assert_eq!(q.outstanding(), 1);
    let rejected = q.submit(request(READ)).err().unwrap();
    assert!(q.cancel(id));
    assert!(!q.cancel(id));
    assert!(!q.reply(token, Ok("late".into())));
    assert_eq!(q.outstanding(), 1);
    assert!(matches!(q.run_one(&mut reader),Some((x,Event::Cancelled)) if x==id));
    assert_eq!(q.outstanding(), 0);
    assert!(q.submit(rejected).is_ok());
}

#[test]
fn stale_completion_cannot_wake_the_next_call_or_another_scheduler() {
    let mut reader = RbelHost::new().unwrap();
    let mut q = queue(1);
    let mut other = queue(1);
    let expr = r#"(rbel/capability "store/read" (rbel/capability "store/read" "first"))"#;
    let id = q.submit(request(expr)).ok().unwrap();
    let second = other.submit(request(READ)).ok().unwrap();
    assert_ne!(id, second);
    assert!(!q.cancel(second));
    let foreign = waiting(&mut other, &mut reader, second, "first");
    let token = waiting(&mut q, &mut reader, id, "first");
    assert!(!q.reply(foreign.clone(), Ok("wrong".into())));
    assert!(q.reply(token.clone(), Ok("second".into())));
    let next = waiting(&mut q, &mut reader, id, "second");
    assert!(!q.reply(token, Ok("stale".into())));
    assert!(q.reply(next, Err("closed".into())));
    loop {
        match q.run_one(&mut reader).unwrap() {
            (x, Event::Suspended) if x == id => continue,
            (x, Event::Failed(e)) if x == id && e.contains("closed") => break,
            _ => panic!("missing driver failure"),
        }
    }
    assert!(other.reply(foreign, Ok("data".into())));
    assert_eq!(q.outstanding(), 0);
}

#[test]
fn replies_are_data_and_do_not_rerun_preceding_effects() {
    let mut host = RbelHost::new().unwrap();
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let calls = count.clone();
    host.bind_value("count", move |value| {
        calls.set(calls.get() + 1);
        Ok(value)
    });
    host.bind_request("store/read");
    let expr = r#"(let before (rbel/capability "count" "first")
                      (rbel/capability "store/read" before))"#;
    let mut q = queue(1);
    let mut reader = RbelHost::new().unwrap();
    let id = q
        .submit(Request::Expression(host.start_evaluation(expr).unwrap()))
        .ok()
        .unwrap();
    let token = waiting(&mut q, &mut reader, id, "first");
    assert_eq!(count.get(), 1);
    let payload = "(rbel/capability \"count\" \"second\")";
    assert!(q.reply(token, Ok(payload.into())));
    for _ in 0..10000 {
        match q.run_one(&mut reader).unwrap().1 {
            Event::Suspended => continue,
            Event::ExpressionComplete(_, value) => {
                assert_eq!(count.get(), 1);
                assert_eq!(value.as_text().unwrap(), payload);
                return;
            }
            _ => panic!("reply was not delivered as text"),
        }
    }
    panic!("process failed to finish")
}
