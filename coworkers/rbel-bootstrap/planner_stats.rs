//! Process totals for the guarded search paths. Only diagnostic
//! runs take the lock, read clocks or count counterfactual list visits.
use std::sync::{Mutex, MutexGuard, OnceLock};

#[derive(Default)]
pub(super) struct Stats {
    pub keep_batched: usize,
    pub keep_rows: usize,
    pub keep_failed: usize,
    pub keep_deferred: usize,
    pub keep_skipped: usize,
    pub callback_retries: usize,
    pub projections: usize,
    pub conditional_counts: usize,
    pub guarded_finds: usize,
    pub row_scan_cells: usize,
    pub row_probe_cells: usize,
    pub row_longest: usize,
    pub row_builds: usize,
    pub row_probes: usize,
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
            eprintln!("rbel-planner attempts={} candidates={} no_capture={} disabled={} short={} fallback={} builds={} declines={} indexed_probes={} skipped_cells={} selection_ns={} build_ns={} row_builds={} row_probes={} conditional_counts={} row_scan_cells={} row_probe_cells={} longest_row_walk={} keep_skipped={} projections={} callback_retries={} keep_deferred={} keep_batched={} keep_rows={} keep_failed={} guarded_finds={}",
                s.attempts, s.candidates, s.no_capture, s.disabled, s.short, s.fallback,
                s.builds, s.declines, s.indexed_probes, s.skipped_cells, s.selection_ns, s.build_ns, s.row_builds, s.row_probes, s.conditional_counts,
                s.row_scan_cells, s.row_probe_cells, s.row_longest, s.keep_skipped, s.projections, s.callback_retries, s.keep_deferred,
                s.keep_batched, s.keep_rows, s.keep_failed, s.guarded_finds);
        }
    }
}
