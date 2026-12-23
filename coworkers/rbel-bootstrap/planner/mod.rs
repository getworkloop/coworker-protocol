//! Choose strategies using execution observations. The evaluator owns
//! values, validity checks, execution and fallback.
mod adaptive_index;
pub(super) use adaptive_index::AdaptiveIndex;

pub(super) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| enabled_for(std::env::var_os("RBEL_BUILD_MODE").as_deref()))
}

fn enabled_for(mode: Option<&std::ffi::OsStr>) -> bool {
    mode.is_none_or(|value| matches!(value.to_str(), Some("" | "combined" | "planner")))
}

#[test]
fn direct_host_planner_default_and_opt_out() {
    assert!(enabled_for(None));
    for mode in ["", "combined", "planner"] {
        assert!(enabled_for(Some(mode.as_ref())));
    }
    for mode in ["baseline", "pgo", "no-pgo", "invalid"] {
        assert!(!enabled_for(Some(mode.as_ref())));
    }
}

mod repeated_search;
pub(super) use repeated_search::RepeatedSearch;

#[cfg(rbel_startup_images)]
mod pair;
#[cfg(rbel_startup_images)]
pub(super) use pair::{binary, Binary, PairOrder};

// Private deliveries often carry large message IDs that nobody inspects.
#[cfg(rbel_startup_images)]
pub(super) fn defer_units(magnitude: u16) -> bool {
    magnitude >= 1000 && enabled()
}

mod counter;
pub(super) use counter::{CounterPlan, CounterStep};
