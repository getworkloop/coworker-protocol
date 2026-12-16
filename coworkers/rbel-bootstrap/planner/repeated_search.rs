//! Wait for repeated linear work on the same source before building.
//! After a decline, keep scanning until the source changes.
#[derive(Default)]
pub(crate) struct RepeatedSearch {
    scans: usize,
    visits: usize,
    attempted: bool,
}

impl RepeatedSearch {
    pub(crate) fn record_scan(&mut self, cells: usize) {
        self.scans = self.scans.saturating_add(1);
        self.visits = self.visits.saturating_add(cells);
    }

    pub(crate) fn should_build(&mut self) -> bool {
        if self.attempted || self.scans < 2 || self.visits < 128 {
            return false;
        }
        self.attempted = true;
        true
    }
}
