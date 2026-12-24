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

/// A read-only scan has one captured bound. Defer reading it until a key
/// matches and discard the count when the scan ends.
#[cfg(rbel_startup_images)]
pub(crate) fn scan_bound(read: impl Fn() -> Option<usize>) -> impl Fn() -> Option<usize> {
    let saved = std::cell::OnceCell::new();
    let reuse = super::enabled();
    move || if reuse { *saved.get_or_init(&read) } else { read() }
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
