//! Process totals for the guarded symbol conjunction path. Only diagnostic
//! runs take the lock, read clocks or count counterfactual list visits.
use std::sync::{Mutex, MutexGuard, OnceLock};

#[derive(Default)]
pub(super) struct Stats {
    pub attempts: usize,
    pub candidates: usize,
    pub no_capture: usize,
    pub disabled: usize,
    pub short: usize,
    pub fallback: usize,
    pub declines: usize,
    pub builds: usize,
    pub indexed_probes: usize,
    pub skipped_cells: usize,
    pub selection_ns: u128,
    pub build_ns: u128,
}

pub(super) fn collect() -> Option<MutexGuard<'static, Stats>> {
    static TOTAL: OnceLock<Option<Mutex<Stats>>> = OnceLock::new();
    TOTAL.get_or_init(|| {
        (std::env::var("RBEL_PLANNER_STATS").as_deref() == Ok("1"))
            .then(|| Mutex::new(Stats::default()))
    }).as_ref().map(|s| s.lock().unwrap())
}

pub(crate) struct Report;
impl Drop for Report {
    fn drop(&mut self) {
        if let Some(s) = collect() {
            eprintln!("rbel-planner attempts={} candidates={} no_capture={} disabled={} short={} fallback={} builds={} declines={} indexed_probes={} skipped_cells={} selection_ns={} build_ns={}",
                s.attempts, s.candidates, s.no_capture, s.disabled, s.short, s.fallback,
                s.builds, s.declines, s.indexed_probes, s.skipped_cells, s.selection_ns, s.build_ns);
        }
    }
}
