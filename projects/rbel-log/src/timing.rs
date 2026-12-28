//! Opt-in, bounded diagnostics for managed hosts.
use rbel_host::timing::{self, Stage};
use ring::rand::{SecureRandom, SystemRandom};
use std::{
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
    sync::{mpsc, OnceLock},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

struct Sample(Stage, Duration, SystemTime);
static SINK: OnceLock<mpsc::SyncSender<Sample>> = OnceLock::new();

pub fn install() {
    let Some(path) = std::env::var_os("RBEL_TIMING_LOG").map(PathBuf::from) else {
        return;
    };
    if !path.is_absolute() || !path.is_file() {
        return;
    }
    let Ok(mut file) = OpenOptions::new().append(true).open(path) else {
        return;
    };
    let mut bytes = [0; 16];
    if SystemRandom::new().fill(&mut bytes).is_err() {
        return;
    }
    let run = u128::from_le_bytes(bytes);
    let (tx, rx) = mpsc::sync_channel::<Sample>(64);
    let writer = std::thread::Builder::new()
        .name("rbel-timings".into())
        .spawn(move || {
            write_samples(&mut file, run, rx);
        });
    if writer.is_ok() && SINK.set(tx).is_ok() {
        timing::set_observer(Some(record));
    }
}

fn write_samples(file: &mut impl Write, run: u128, rx: mpsc::Receiver<Sample>) {
    for (seq, Sample(stage, duration, end)) in rx.into_iter().enumerate() {
        let Ok(ts) = end.duration_since(UNIX_EPOCH) else {
            continue;
        };
        let stage = match stage {
            Stage::Evaluate => "evaluate",
            Stage::Format => "format",
            Stage::OrderDispatch => "order_dispatch",
            Stage::HistoryRead => "history_read",
        };
        let line = format!(
            concat!(
                r#"{{"schema":"workloop.rbel.stage.v1","event":"finished","#,
                r#""run":"{:032x}","seq":{},"stage":"{}","#,
                r#""timestamp_unix_ms":{},"duration_ms":{:.6}}}"#,
                "\n"
            ),
            run,
            seq,
            stage,
            ts.as_millis(),
            duration.as_secs_f64() * 1000.0
        );
        if file.write_all(line.as_bytes()).is_err() {
            break;
        }
    }
}

#[derive(Default)]
struct Limit {
    last: [Option<Instant>; 4],
    slow: [Option<Instant>; 4],
}

impl Limit {
    fn admit(&mut self, stage: Stage, duration: Duration, now: Instant) -> bool {
        let (slot, seconds) = if duration >= Duration::from_millis(10) {
            (&mut self.slow[stage as usize], 5)
        } else {
            (&mut self.last[stage as usize], 60)
        };
        if slot.is_some_and(|t| now.duration_since(t).as_secs() < seconds) {
            return false;
        }
        *slot = Some(now);
        true
    }
}

fn record(stage: Stage, duration: Duration) {
    thread_local! {static LIMIT: std::cell::RefCell<Limit> = Default::default();}
    if LIMIT.with(|l| l.borrow_mut().admit(stage, duration, Instant::now())) {
        if let Some(tx) = SINK.get() {
            let _ = tx.try_send(Sample(stage, duration, SystemTime::now()));
        }
    }
}

#[test]
fn independent_budgets() {
    let mut limit = Limit::default();
    let now = Instant::now();
    let slow = Duration::from_millis(10);
    assert!(limit.admit(Stage::Evaluate, Duration::ZERO, now));
    assert!(!limit.admit(Stage::Evaluate, Duration::ZERO, now));
    assert!(limit.admit(Stage::Format, Duration::ZERO, now));
    assert!(limit.admit(Stage::Evaluate, slow, now));
    assert!(!limit.admit(Stage::Evaluate, slow, now));
    assert!(limit.admit(Stage::Evaluate, slow, now + Duration::from_secs(5)));
    assert!(limit.admit(
        Stage::Evaluate,
        Duration::ZERO,
        now + Duration::from_secs(60)
    ));
}

#[test]
fn same_millisecond_samples_have_distinct_sequences() {
    let (tx, rx) = mpsc::sync_channel(2);
    for _ in 0..2 {
        tx.send(Sample(
            Stage::HistoryRead,
            Duration::from_micros(125),
            UNIX_EPOCH,
        ))
        .unwrap();
    }
    drop(tx);
    let mut bytes = Vec::new();
    write_samples(&mut bytes, 1, rx);
    let text = String::from_utf8(bytes).unwrap();
    assert_eq!(text.lines().count(), 2);
    for (seq, line) in text.lines().enumerate() {
        assert_eq!(
            line,
            format!(
                r#"{{"schema":"workloop.rbel.stage.v1","event":"finished","run":"00000000000000000000000000000001","seq":{seq},"stage":"history_read","timestamp_unix_ms":0,"duration_ms":0.125000}}"#
            )
        );
    }
}
