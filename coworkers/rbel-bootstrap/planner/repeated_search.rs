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
        if cells == 0 {
            return;
        }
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

/// One read-only scan shares a checked bound across matching keys.
#[cfg(rbel_startup_images)]
#[derive(Default)]
pub(crate) struct ScanBound(Option<usize>);

#[cfg(rbel_startup_images)]
impl ScanBound {
    pub(crate) fn get(&mut self, check: impl FnOnce() -> Option<usize>) -> Option<usize> {
        if !super::enabled() {
            return check();
        }
        if self.0.is_none() {
            self.0 = check();
        }
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::RepeatedSearch;

    #[test]
    fn empty_lookup_does_not_count_as_reuse() {
        let mut policy = RepeatedSearch::default();
        policy.record_scan(128);
        policy.record_scan(0);
        assert!(!policy.should_build());
        policy.record_scan(1);
        assert!(policy.should_build());
        assert!(!policy.should_build());
    }
}
