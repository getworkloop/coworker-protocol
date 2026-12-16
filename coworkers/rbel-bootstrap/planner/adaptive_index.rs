//! One decision per guarded traversal. A search can stop on any row,
//! so estimate repeated work from cells actually visited.
pub(crate) struct AdaptiveIndex {
    slot: Option<usize>,
    visits: usize,
    enabled: bool,
    attempted: bool,
}

impl AdaptiveIndex {
    pub(crate) fn select(
        enabled: bool,
        diagnostics: bool,
        mut eligible: impl Iterator<Item = usize>,
    ) -> Self {
        let slot = if enabled || diagnostics {
            eligible.next()
        } else {
            None
        };
        Self {
            slot,
            visits: 0,
            enabled,
            attempted: false,
        }
    }

    pub(crate) fn has_candidate(&self) -> bool {
        self.slot.is_some()
    }

    pub(crate) fn tracks(&self, slot: usize) -> bool {
        self.enabled && self.slot == Some(slot)
    }

    pub(crate) fn record_scan(&mut self, cells: usize) {
        self.visits += cells;
    }

    pub(crate) fn should_build(&self) -> bool {
        !self.attempted && self.visits >= 128
    }

    pub(crate) fn record_build(&mut self, built: bool) {
        self.attempted = true;
        // A rejected index still permits bounded scans on this traversal.
        if !built {
            self.enabled = false;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn promote_once_on_next_probe() {
        for built in [true, false] {
            let mut rule = AdaptiveIndex::select(true, false, [2, 4].into_iter());
            assert!(rule.tracks(2));
            assert!(!rule.tracks(4));
            for cells in [64, 63, 1] {
                assert!(!rule.should_build());
                rule.record_scan(cells);
            }
            assert!(rule.should_build());
            rule.record_build(built);
            assert!(!rule.should_build());
            assert_eq!(rule.tracks(2), built);
        }
    }

    #[test]
    fn diagnostics_can_observe_disabled_candidates() {
        let rule = AdaptiveIndex::select(false, true, std::iter::once(2));
        assert!(rule.has_candidate());
        assert!(!rule.tracks(2));
        let rule = AdaptiveIndex::select(false, false, std::iter::from_fn(|| panic!()));
        assert!(!rule.has_candidate());
    }
}
