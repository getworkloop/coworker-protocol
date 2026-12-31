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

use rbel_host::processes::Policy;

fn policy(grants: &[&str], children: &[&str]) -> Policy {
    Policy {
        grants: grants.iter().map(|s| s.to_string()).collect(),
        children: children.iter().map(|s| s.to_string()).collect(),
        fuel: 2_000_000,
    }
}

fn single() -> Processes {
    Processes::new(NonZeroUsize::MIN, NonZeroUsize::new(31).unwrap(), 2, 64)
}

const QUERY: &str = r#"(rbel/capability "query" "key")"#;

fn wait(p: &mut Processes) -> rbel_host::ReplyToken {
    loop {
        match p.tick().unwrap().1 {
            Event::Waiting {
                token,
                capability,
                input,
            } => {
                assert_eq!((capability.as_str(), input.as_str()), ("query", "key"));
                return token;
            }
            Event::Suspended => (),
            Event::Failed(e) => panic!("{e}"),
            _ => panic!("expected query"),
        }
    }
}

#[test]
fn revoke_before_commit_then_reuse_the_only_slot() {
    let mut p = single();
    let launch = |p: &mut Processes| p.launch(QUERY, policy(&["query"], &[]), None);
    let first = launch(&mut p).unwrap();
    let stale = wait(&mut p);
    assert!(p.authorized(first, &stale));
    assert!(p.tick().is_none());
    assert!(p.cancel(first));
    assert!(!p.authorized(first, &stale));
    assert!(!stale.is_live());
    assert!(launch(&mut p).is_err());
    assert!(matches!(p.tick(), Some((_, Event::Cancelled))));
    let second = launch(&mut p).unwrap();
    assert_ne!(first, second);
    let current = wait(&mut p);
    assert!(!p.authorized(first, &current));
    assert!(!p.reply(stale, Ok("stale".into())));
    assert!(p.authorized(second, &current));
    assert!(p.reply(current.clone(), Ok("fresh".into())));
    assert!(!current.is_live());
    assert!(!p.reply(current, Ok("duplicate".into())));
    while let Some((_, event)) = p.tick() {
        match event {
            Event::ExpressionComplete(_, v) => assert_eq!(v.as_text().unwrap(), "fresh"),
            Event::Suspended => (),
            _ => panic!("unexpected event"),
        }
    }
    assert_eq!(p.outstanding(), 0);
}

#[test]
fn managed_children_are_attenuated_and_reaped_on_parent_exit() {
    let mut p = runtime();
    let spawn = r#"(rbel/capability "process/spawn" "read")"#;
    p.program("read", QUERY, policy(&["query"], &[]));
    p.launch(spawn, policy(&[], &["read"]), None).unwrap();
    while let Some((_, e)) = p.tick() {
        assert!(matches!(e, Event::Suspended | Event::Failed(_)));
        assert!(p.outstanding() <= 1);
    }
    assert_eq!(p.outstanding(), 0);
    let parent = p
        .launch(spawn, policy(&["query"], &["read"]), None)
        .unwrap();
    let mut reaped = false;
    while let Some((pid, event)) = p.tick() {
        match event {
            Event::Cancelled => {
                assert_ne!(pid, parent);
                reaped = true;
            }
            Event::ExpressionComplete(..) => assert_eq!(pid, parent),
            Event::Suspended | Event::Waiting { .. } => (),
            Event::Failed(e) => panic!("{e}"),
            _ => panic!("unexpected event"),
        }
    }
    assert!(reaped);
    assert_eq!(p.outstanding(), 0);
}

#[test]
fn fuel_exhaustion_and_a_blocked_query_do_not_stall_a_sibling() {
    let mut p = runtime();
    let blocked = p.launch(QUERY, policy(&["query"], &[]), None).unwrap();
    let token = wait(&mut p);
    let mut limited = policy(&[], &[]);
    limited.fuel = 100_000;
    let spin = p.launch("(while t 1)", limited, None).unwrap();
    let echo = p.launch("\"ok\"", policy(&[], &[]), None).unwrap();
    let mut done = false;
    let mut exhausted = false;
    while let Some((id, event)) = p.tick() {
        match event {
            Event::Suspended => (),
            Event::ExpressionComplete(_, v) if id == echo => {
                assert_eq!(v.as_text().unwrap(), "ok");
                done = true;
            }
            Event::Failed(e) if id == spin => {
                assert!(done);
                assert!(e.contains("step limit"), "{e}");
                exhausted = true;
            }
            _ => panic!("unexpected event"),
        }
    }
    assert!(exhausted);
    assert_eq!(p.outstanding(), 1);
    assert!(p.cancel(blocked));
    assert!(!p.reply(token, Ok("late".into())));
    assert!(matches!(p.tick(), Some((_, Event::Cancelled))));
    assert_eq!(p.outstanding(), 0);
}
