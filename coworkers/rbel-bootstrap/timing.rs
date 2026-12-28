//! Optional wall-clock probes on the calling host thread. No evaluator data crosses this boundary.
use std::cell::Cell;
use std::time::{Duration, Instant};

#[derive(Clone, Copy)]
pub enum Stage {
    Evaluate,
    Format,
    OrderDispatch,
    HistoryRead,
}

type Observer = fn(Stage, Duration);
thread_local! {
    static OBSERVER: Cell<Option<Observer>> = const { Cell::new(None) };
}

pub fn set_observer(observer: Option<Observer>) {
    OBSERVER.set(observer);
}

pub struct Timer(Stage, Instant, Observer);

pub fn start(stage: Stage) -> Option<Timer> {
    OBSERVER.get().map(|observe| Timer(stage, Instant::now(), observe))
}

impl Drop for Timer {
    fn drop(&mut self) {
        (self.2)(self.0, self.1.elapsed());
    }
}
