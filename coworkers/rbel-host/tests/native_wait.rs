#![cfg(feature = "scheduling")]
use rbel_host::{Event, HostScheduler, RbelHost, RbelValue, Request};
use std::num::NonZeroUsize;
fn queue() -> HostScheduler {
    HostScheduler::new(NonZeroUsize::MIN, NonZeroUsize::new(127).unwrap())
}
fn next(q: &mut HostScheduler, reader: &mut RbelHost) -> Event {
    for _ in 0..10_000 {
        match q.run_one(reader).unwrap().1 {
            Event::Suspended => continue,
            e => return e,
        }
    }
    panic!("no event")
}
fn task(source: &str) -> Request {
    let mut h = RbelHost::new().unwrap();
    h.bind_request("old");
    h.bind_value_request("data");
    Request::Expression(h.start_evaluation(source).unwrap())
}
#[test]
fn native_reply_has_same_identity_and_mixes_with_text_wait() {
    let mut q = queue();
    let mut reader = RbelHost::new().unwrap();
    q.submit(task(r#"(let v (list 'ok "🌍") (if (identical? v (rbel/capability "data" v)) (rbel/capability "old" "yes") 'bad))"#)).ok().unwrap();
    let Event::ValueWaiting {
        token,
        capability,
        input,
    } = next(&mut q, &mut reader)
    else {
        panic!()
    };
    assert_eq!(capability, "data");
    let items = input.items().unwrap();
    assert_eq!(items[0].as_symbol(), Some("ok"));
    assert_eq!(items[1].as_text().unwrap(), "🌍");
    assert!(q.run_one(&mut reader).is_none());
    assert_eq!(q.outstanding(), 1);
    assert!(!queue().reply_value(token.clone(), Ok(input.clone())));
    assert!(!q.reply(token.clone(), Ok("wrong".into())));
    assert!(q.reply_value(token.clone(), Ok(input)));
    assert!(!q.reply_value(token, Err("late".into())));
    let Event::Waiting {
        token,
        capability,
        input,
    } = next(&mut q, &mut reader)
    else {
        panic!()
    };
    assert_eq!(capability, "old");
    assert_eq!(input, "yes");
    assert!(!q.reply_value(token.clone(), Ok(RbelValue::symbol("wrong"))));
    assert!(q.reply(token, Ok("ok".to_owned())));
    let Event::ExpressionComplete(_, result) = next(&mut q, &mut reader) else {
        panic!()
    };
    assert_eq!(result.as_text().unwrap(), "ok");
}
#[test]
fn native_cancellation_and_errors() {
    let mut q = queue();
    let mut reader = RbelHost::new().unwrap();
    let req = r#"(rbel/capability "data" 'value)"#;
    let id = q.submit(task(req)).ok().unwrap();
    let Event::ValueWaiting { token, .. } = next(&mut q, &mut reader) else {
        panic!()
    };
    assert!(q.cancel(id));
    assert!(!q.reply_value(token, Ok(RbelValue::symbol("late"))));
    assert!(matches!(next(&mut q, &mut reader), Event::Cancelled));
    q.submit(task(req)).ok().unwrap();
    let Event::ValueWaiting { token, .. } = next(&mut q, &mut reader) else {
        panic!()
    };
    assert!(q.reply_value(token, Err("closed".into())));
    assert!(matches!(next(&mut q,&mut reader),Event::Failed(s) if s.contains("closed")));
    assert_eq!(q.outstanding(), 0);
}

#[test]
fn native_reply_goes_behind_runnable_work_and_preserves_aliases() {
    let mut q = HostScheduler::new(
        NonZeroUsize::new(2).unwrap(),
        NonZeroUsize::new(127).unwrap(),
    );
    let mut reader = RbelHost::new().unwrap();
    let id = q
        .submit(task(
            r#"(let pair (list 'old)
        (let alias (rbel/capability "data" pair)
            (bel/xar alias 'new)
            (first pair)))"#,
        ))
        .ok()
        .unwrap();
    let Event::ValueWaiting { token, input, .. } = next(&mut q, &mut reader) else {
        panic!()
    };
    let other = q.submit(task("'short")).ok().unwrap();
    assert!(q.reply_value(token, Ok(input.clone())));
    assert_eq!(q.run_one(&mut reader).unwrap().0, other);
    loop {
        let (who, event) = q.run_one(&mut reader).unwrap();
        if who != id {
            continue;
        }
        match event {
            Event::Suspended => continue,
            Event::ExpressionComplete(_, value) => assert_eq!(value.as_symbol(), Some("new")),
            Event::Failed(s) => panic!("{s}"),
            _ => panic!("unexpected event"),
        }
        break;
    }
    assert_eq!(input.items().unwrap()[0].as_symbol(), Some("new"));
}
