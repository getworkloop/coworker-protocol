//! Opt-in timing probe. Run via profile_echo.py with an isolated working directory.
use super::*;
use std::{cell::RefCell, rc::Rc, time::Instant};

fn measure(host: &mut RbelHost, form: &str, expected: &str) -> f64 {
    let start = Instant::now();
    let result = host.eval_printed(form).unwrap();
    let elapsed = start.elapsed().as_secs_f64() * 1000.;
    assert_eq!(result, expected);
    elapsed
}

#[test]
#[ignore = "requires a disposable Echo project"]
fn echo_timings() {
    env::set_current_dir(env::var_os("ECHO_PROFILE_DIR").unwrap()).unwrap();
    let mode = env::var("ECHO_PROFILE_MODE").unwrap();
    assert!(matches!(mode.as_str(), "ram" | "disk" | "timed"));
    let count: usize = env::var("ECHO_PROFILE_COUNT").unwrap().parse().unwrap();
    let db = Connection::open("profile.sqlite").unwrap();
    db.execute_batch("CREATE TABLE log(position INTEGER PRIMARY KEY, entry TEXT NOT NULL) STRICT;").unwrap();
    let mut host = RbelHost::new().unwrap();
    let events = Rc::new(RefCell::new(Vec::new()));
    let times = events.clone();
    host.bind_value("mark", move |_| {
        times.borrow_mut().push(Instant::now());
        Ok(Value::small_integer(0).unwrap())
    });
    let scans = Rc::new(RefCell::new(Vec::new()));
    let times = scans.clone();
    host.bind_value("scan", move |_| {
        times.borrow_mut().push(Instant::now());
        Ok(Value::small_integer(0).unwrap())
    });
    let times = events.clone();
    host.bind_value("log", move |input| {
        let args = storage_args(input).map_err(|e| e.to_string())?;
        let start = Instant::now();
        let value = request(&db, &args).map_err(|e| e.to_string())?;
        if args.first().is_some_and(|op| op == "append") {
            times.borrow_mut().extend([start, Instant::now()]);
        }
        Ok(value)
    });
    // Measure one host encoding call. The historical pack column stays empty.
    let mut codec = include_str!("../log.rbel.md").to_owned();
    if mode == "timed" {
        let original = "(encode--entry value)";
        assert_eq!(codec.matches(original).count(), 1);
        codec = codec.replace(original, r#"(do (rbel/capability "mark" 0)
            (let encoded (encode--entry value)
              (rbel/capability "mark" 0)
              encoded))"#)
            .replace("(define-function append (cap expected value)", "(define-function append (cap expected value) (rbel/capability \"mark\" 0)")
            .replace("(if (= result", "(rbel/capability \"mark\" 0) (if (= result");
    }
    host.load_document_source(Path::new("log.rbel.md"), &codec).unwrap();
    host.load_document_source(Path::new("graph-log.rbel.md"),
        include_str!("../../../areas/cwr/adapters/graph-log.rbel.md")).unwrap();
    let mut runner = include_str!("../runner.rbel.md").to_owned();
    if mode == "timed" {
        runner = runner.replace("(cwr/next--response session grants)", r#"(do
              (rbel/capability "scan" 0)
              (let next-item (cwr/next--response session grants)
                (rbel/capability "scan" 0)
                next-item))"#);
    }
    host.load_document_source(Path::new("runner.rbel.md"), &runner).unwrap();
    host.load_document(Path::new("cwr.rbel.md")).unwrap();
    host.eval_printed("(project/open)").unwrap();
    if mode == "ram" {
        host.eval_printed("(do (set runner/sync (function () nil) runner/edit (function (edit) (let (value entry) (graph-log/stage runner/draft (cwr/get--graph-state runner/graph) edit) (bel/xar (second runner/graph) (cwr/get--graph-state runner/draft)) value))) nil)").unwrap();
    }
    host.eval_printed("(do (set bench-echo (second (first runner/workers)) bench-mirror (second (second runner/workers))) nil)").unwrap();
    for n in 1..=count {
        events.borrow_mut().clear();
        scans.borrow_mut().clear();
        let ask = measure(&mut host, r#"(ask 'echo "hello")"#, "\"HELLO\"");
        let mut parts = [0.; 5];
        let mut lookup = 0.;
        if mode == "timed" {
            let scan_times = scans.borrow();
            assert_eq!(scan_times.len(), 6);
            for pair in scan_times.chunks_exact(2) {
                lookup += pair[1].duration_since(pair[0]).as_secs_f64() * 1000.;
            }
            let stamps = events.borrow();
            assert_eq!(stamps.len(), 2 * 6);
            for write in stamps.chunks_exact(6) {
                for (i, pair) in write.windows(2).enumerate() {
                    parts[i] += pair[1].duration_since(pair[0]).as_secs_f64() * 1000.;
                }
            }
        }
        let echo = measure(&mut host, r#"(echo-transform "hello")"#, "\"HELLO\"");
        let auth = measure(&mut host, "(do (cwr/authorize--operation bench-echo 'read-resource '(echo)) nil)", "nil");
        let read = measure(&mut host, "(do (cwr/read--resource bench-echo runner/thread '(echo)) nil)", "nil");
        let scan = measure(&mut host, "(cwr/next--response bench-echo '(echo))", "nil");
        let other = measure(&mut host, "(cwr/next--response bench-mirror '(mirror))", "nil");
        println!("ROW {mode},{n},{ask},{echo},{auth},{read},{scan},{other},{lookup},{},,{},{},{},{}",
                 parts[0], parts[1], parts[2], parts[3], parts[4]);
    }
}
