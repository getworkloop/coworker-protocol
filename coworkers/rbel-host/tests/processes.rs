#![cfg(feature = "scheduling")]
use rbel_host::{
    processes::{Delivery, Processes},
    Event, RbelHost,
};
use std::{num::NonZeroUsize, time::Instant};
fn runtime() -> Processes {
    Processes::new(
        NonZeroUsize::new(3).unwrap(),
        NonZeroUsize::new(100).unwrap(),
        2,
        6,
    )
}
const RECEIVE: &str = r#"(rbel/capability "process/receive" "next")"#;
#[test]
fn parent_and_child_exchange_data_in_rbel() {
    let mut p = runtime();
    p.register("echo", || {
        Ok((
            RbelHost::new()?,
            r#"(let text (rbel/capability "process/receive" "next")
 (rbel/capability "process/send" (append (rbel/capability "process/parent" "id") " " text)))"#,
        ))
    });
    let parent = p
        .spawn(
            RbelHost::new().unwrap(),
            r#"(let child (rbel/capability "process/spawn" "echo")
 (do (rbel/capability "process/send" (append child " hello"))
     (rbel/capability "process/receive" "next")))"#,
            None,
        )
        .unwrap();
    let mut host = RbelHost::new().unwrap();
    let mut completed = 0;
    for _ in 0..10000 {
        let Some((id, event)) = p.run_one(&mut host) else {
            break;
        };
        match event {
            Event::ExpressionComplete(_, v) => {
                assert_eq!(
                    v.as_text().unwrap(),
                    if id == parent { "hello" } else { "sent" }
                );
                completed += 1;
            }
            Event::Suspended => (),
            Event::Failed(e) => panic!("{e}"),
            _ => panic!("unexpected event"),
        }
    }
    assert_eq!(completed, 2);
    assert_eq!(p.send(parent, "late".into()), Delivery::Closed);
}
#[test]
fn bounded_fifo_and_foreign_pid() {
    let mut p = runtime();
    let mut other = runtime();
    let mut host = RbelHost::new().unwrap();
    let id = p
        .spawn(
            RbelHost::new().unwrap(),
            &format!("(let a {RECEIVE} (append a {RECEIVE}))"),
            None,
        )
        .unwrap();
    let foreign = other
        .spawn(RbelHost::new().unwrap(), RECEIVE, None)
        .unwrap();
    assert!(!p.cancel(foreign));
    assert_eq!(p.send(foreign, "x".into()), Delivery::Closed);
    assert_eq!(p.send(id, "abc".into()), Delivery::Sent);
    assert_eq!(p.send(id, "abcd".into()), Delivery::Full);
    assert_eq!(p.send(id, "xy".into()), Delivery::Sent);
    assert_eq!(p.send(id, "z".into()), Delivery::Full);
    while let Some((_, event)) = p.run_one(&mut host) {
        if let Event::ExpressionComplete(_, v) = event {
            assert_eq!(v.as_text().unwrap(), "abcxy");
            return;
        }
    }
    panic!("no result")
}
#[test]
fn deadline_and_cancellation_release_parked_processes() {
    let mut p = runtime();
    let mut host = RbelHost::new().unwrap();
    let id = p.spawn(RbelHost::new().unwrap(), RECEIVE, None).unwrap();
    while let Some((_, event)) = p.run_one(&mut host) {
        assert!(matches!(event, Event::Suspended));
    }
    assert!(p.cancel(id));
    assert_eq!(p.send(id, "late".into()), Delivery::Closed);
    p.spawn(RbelHost::new().unwrap(), RECEIVE, Some(Instant::now()))
        .unwrap();
    let mut cancelled = 0;
    while let Some((_, event)) = p.run_one(&mut host) {
        if matches!(event, Event::Cancelled) {
            cancelled += 1;
        }
    }
    assert_eq!(cancelled, 2);
    assert!(p.deadline().is_none());
}
