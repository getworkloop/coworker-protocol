//! An opt-in live trace. Each record is written before execution continues.
use std::{
    cell::RefCell,
    fs::{File, OpenOptions},
    io::{self, Write},
    path::Path,
    rc::Rc,
    time::Instant,
};

const MAX_SPANS: u32 = 1_024;
const HEADER: &str = "time_us\tevent\tid\tparent\tname\tstatus\tduration_us\n";

#[derive(Clone)]
pub(super) struct Trace(Rc<RefCell<State>>);

struct State {
    file: File,
    started: Instant,
    current: u32,
    spans: u32,
    truncated: bool,
    failed: bool,
}

pub(super) struct Span {
    trace: Trace,
    id: u32,
    parent: u32,
    name: String,
    began: u128,
    finished: bool,
}

impl Trace {
    pub(super) fn start(path: &Path) -> Result<Self, String> {
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(path).map_err(trace_error)?;
        file.write_all(HEADER.as_bytes()).map_err(trace_error)?;
        let state = State {
            file,
            started: Instant::now(),
            current: 0,
            spans: 0,
            truncated: false,
            failed: false,
        };
        Ok(Self(Rc::new(RefCell::new(state))))
    }

    pub(super) fn failed(&self) -> bool {
        self.0.borrow().failed
    }

    pub(super) fn begin(&self, name: &str) -> Option<Span> {
        let mut state = self.0.borrow_mut();
        if state.failed { return None; }
        let began = state.now();
        if state.spans == MAX_SPANS {
            if !state.truncated {
                state.truncated = true;
                state.record(format_args!("{began}\ttruncated\t0\t0\t-\tlimit\t0\n"));
            }
            return None;
        }
        state.spans += 1;
        let id = state.spans;
        let parent = state.current;
        let name: String = name.chars().take(96).flat_map(char::escape_default).collect();
        state.record(format_args!("{began}\tbegin\t{id}\t{parent}\t{name}\t-\t0\n"));
        if state.failed { return None; }
        state.current = id;
        Some(Span { trace: self.clone(), id, parent, name, began, finished: false })
    }
}

impl State {
    fn now(&self) -> u128 {
        self.started.elapsed().as_micros()
    }

    fn record(&mut self, row: std::fmt::Arguments<'_>) {
        // Submit each complete row in one write, so an external reader can
        // observe an entered call even if the evaluator never returns.
        if !self.failed && self.file.write_all(row.to_string().as_bytes()).is_err() {
            self.failed = true;
        }
    }
}

impl Drop for State {
    fn drop(&mut self) {
        let now = self.now();
        self.record(format_args!("{now}\tstop\t0\t0\t-\t-\t0\n"));
    }
}

impl Span {
    fn end(&mut self, status: &str) {
        let mut state = self.trace.0.borrow_mut();
        let now = state.now();
        let duration = now - self.began;
        let Self { id, parent, name, .. } = self;
        state.record(format_args!("{now}\tend\t{id}\t{parent}\t{name}\t{status}\t{duration}\n"));
        state.current = self.parent;
        self.finished = true;
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        if !self.finished { self.end("aborted"); }
    }
}

pub(super) fn finish(span: Option<Span>, status: &str) {
    if let Some(mut span) = span { span.end(status); }
}

pub(super) fn observe<T, E>(
    trace: Option<&Trace>, label: &str, call: impl FnOnce() -> Result<T, E>,
) -> Result<T, E> {
    let span = trace.and_then(|trace| trace.begin(label));
    let result = call();
    finish(span, if result.is_ok() { "ok" } else { "error" });
    result
}

fn trace_error(error: io::Error) -> String {
    format!("trace output: {error}")
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn live_rows_keep_parent_ids_errors_and_the_span_limit() {
        let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let path = std::env::temp_dir().join(format!("rbel-trace-{}-{nonce}.tsv", std::process::id()));
        let trace = Trace::start(&path).unwrap();
        assert!(Trace::start(&path).is_err());
        let outer = trace.begin("outer");
        let inner = trace.begin("inner\nvalue");
        let live = std::fs::read_to_string(&path).unwrap();
        assert!(live.contains("\tbegin\t1\t0\touter\t-\t0\n"));
        assert!(live.contains("\tbegin\t2\t1\tinner\\nvalue\t-\t0\n"));
        assert!(!live.contains("\tend\t"));
        finish(inner, "error");
        finish(outer, "ok");
        for _ in 2..MAX_SPANS {
            finish(trace.begin("next"), "ok");
        }
        assert!(trace.begin("dropped").is_none());
        assert!(trace.begin("dropped").is_none());
        drop(trace);
        let completed = std::fs::read_to_string(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert!(completed.contains("\tend\t2\t1\tinner\\nvalue\terror\t"));
        assert_eq!(completed.matches("\tbegin\t").count(), MAX_SPANS as usize);
        assert_eq!(completed.matches("\tend\t").count(), MAX_SPANS as usize);
        assert_eq!(completed.matches("\ttruncated\t").count(), 1);
        assert!(completed.contains("\tstop\t"));
    }
}
