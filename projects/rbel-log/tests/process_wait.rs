//! The lock, not a timing race, proves that the writer is still pending.
use rbel_host::{Event, HostScheduler, RbelHost, Request, RequestId};
use rusqlite::Connection;
use std::{
    fs,
    num::NonZeroUsize,
    path::PathBuf,
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

struct Fixture(PathBuf);
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn process(capability: &str, expression: &str) -> Request {
    let mut host = RbelHost::new().unwrap();
    host.bind_request(capability);
    Request::Expression(host.start_evaluation(expression).unwrap())
}

fn next(q: &mut HostScheduler, reader: &mut RbelHost, expected: RequestId) -> Event {
    for _ in 0..10000 {
        let (id, ev) = q.run_one(reader).expect("expected runnable process");
        assert_eq!(id, expected);
        match ev {
            Event::Suspended => continue,
            Event::Failed(e) => panic!("{e}"),
            _ => return ev,
        }
    }
    panic!("process failed to make progress")
}

fn exercise(hold: Duration) {
    let dir = std::env::temp_dir().join(format!(
        "rbel-wait-{}-{}",
        std::process::id(),
        hold.as_secs()
    ));
    fs::create_dir(&dir).unwrap();
    let fixture = Fixture(dir);
    let path = fixture.0.join("store.sqlite");
    let db = Connection::open(&path).unwrap();
    db.execute_batch(
        "CREATE TABLE state(value INTEGER); INSERT INTO state VALUES(0); BEGIN IMMEDIATE;",
    )
    .unwrap();
    let mut writer = Connection::open(&path).unwrap();
    let reader = Connection::open(&path).unwrap();
    let mut q = HostScheduler::new(
        NonZeroUsize::new(2).unwrap(),
        NonZeroUsize::new(256).unwrap(),
    );
    let mut host = RbelHost::new().unwrap();
    let slow = process(
        "store/write",
        r#"(let x (rbel/capability "store/write" "increment") (list 'committed x))"#,
    );
    let fast = process(
        "store/read",
        r#"(let x (rbel/capability "store/read" "value") (list 'read x))"#,
    );
    let slow_id = q.submit(slow).ok().unwrap();
    let Event::Waiting {
        token,
        capability,
        input,
    } = next(&mut q, &mut host, slow_id)
    else {
        panic!("writer did not park")
    };
    assert_eq!(
        (capability.as_str(), input.as_str()),
        ("store/write", "increment")
    );
    let (blocked, locked) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    writer
        .busy_handler(Some(move |attempt| {
            if attempt != 0 {
                return false;
            }
            blocked.send(()).unwrap();
            gate.recv_timeout(Duration::from_secs(45)).is_ok()
        }))
        .unwrap();
    let (done, completed) = mpsc::channel();
    let reply = done.clone();
    let write = thread::spawn(move || {
        let n = writer
            .execute("UPDATE state SET value=value+1", [])
            .unwrap();
        reply.send((token, n.to_string())).unwrap();
    });
    locked.recv_timeout(Duration::from_secs(5)).unwrap();
    let start = Instant::now();
    assert!(q.run_one(&mut host).is_none());
    let fast_id = q.submit(fast).ok().unwrap();
    let Event::Waiting {
        token,
        capability,
        input,
    } = next(&mut q, &mut host, fast_id)
    else {
        panic!("reader did not park")
    };
    assert_eq!(
        (capability.as_str(), input.as_str()),
        ("store/read", "value")
    );
    let read = thread::spawn(move || {
        thread::sleep(Duration::from_millis(10));
        let value: i64 = reader
            .query_row("SELECT value FROM state", [], |row| row.get(0))
            .unwrap();
        done.send((token, value.to_string())).unwrap();
    });
    let (key, data) = completed.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(q.reply(key, Ok(data)));
    let Event::ExpressionComplete(_, result) = next(&mut q, &mut host, fast_id) else {
        panic!("reader did not finish")
    };
    let values = result.items().unwrap();
    assert_eq!(values[0].as_symbol(), Some("read"));
    assert_eq!(values[1].as_text().unwrap(), "0");
    let latency = start.elapsed();
    assert!(latency < Duration::from_secs(5));
    assert_eq!(q.outstanding(), 1);
    assert!(q.run_one(&mut host).is_none());
    thread::sleep(hold.saturating_sub(start.elapsed()));
    assert!(completed.try_recv().is_err());
    eprintln!(
        "read completed in {latency:?} while writer held for {:?}",
        start.elapsed()
    );
    db.execute_batch("COMMIT").unwrap();
    release.send(()).unwrap();
    let (key, data) = completed.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(q.reply(key.clone(), Ok(data)));
    assert!(!q.reply(key, Ok("duplicate".into())));
    let Event::ExpressionComplete(_, result) = next(&mut q, &mut host, slow_id) else {
        panic!("writer did not finish")
    };
    let values = result.items().unwrap();
    assert_eq!(values[0].as_symbol(), Some("committed"));
    assert_eq!(values[1].as_text().unwrap(), "1");
    assert_eq!(q.outstanding(), 0);
    assert_eq!(
        db.query_row("SELECT value FROM state", [], |r| r.get::<_, i64>(0))
            .unwrap(),
        1
    );
    read.join().unwrap();
    write.join().unwrap();
}

#[test]
fn read_finishes_while_store_write_is_blocked() {
    exercise(Duration::ZERO)
}

#[test]
#[ignore = "wall-clock acceptance run"]
fn read_during_thirty_second_store_wait() {
    exercise(Duration::from_secs(30))
}
