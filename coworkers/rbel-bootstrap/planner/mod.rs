//! Choose strategies using execution observations. The evaluator owns
//! values, validity checks, execution and fallback.
mod adaptive_index;
pub(super) use adaptive_index::AdaptiveIndex;

pub(super) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| enabled_for(std::env::var_os("RBEL_BUILD_MODE").as_deref()))
}

// Walking a long list of records tail first defers every row.
pub(super) fn visit_head_first(pending: usize) -> bool {
    pending >= 512 && enabled()
}

// After an expensive failed inspection, spend less on the next few
// speculative calls. Short walks never consume a retry.
#[derive(Default)]
pub(super) struct LookupRetry(std::cell::Cell<u8>);

impl LookupRetry {
    pub(super) fn budget(&self, full: usize) -> usize {
        if self.0.get() > 0 { full / 16 } else { full }
    }

    pub(super) fn exhausted(&self) {
        match self.0.get() {
            0 if enabled() => self.0.set(7),
            0 => (),
            n => self.0.set(n - 1),
        }
    }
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
pub(super) use repeated_search::ScanBound;

#[cfg(rbel_startup_images)]
mod pair;
#[cfg(rbel_startup_images)]
pub(super) use pair::{binary, Binary, PairOrder};

mod counter;
pub(super) use counter::{CounterPlan, CounterStep};

#[cfg(rbel_startup_images)]
mod arithmetic;
#[cfg(rbel_startup_images)]
pub(super) use arithmetic::{arithmetic_comparison, Arithmetic, Comparison};

/// Try binary whole order before the shared compact-value scan. Strict
/// ascending order already does this in baseline builds.
pub(super) fn early_whole_order(name: &str) -> bool {
    name == "<" || (cfg!(rbel_startup_images) && matches!(name, ">" | ">=" | "<=") && enabled())
}

/// Both cursor executors already handle (if test yes no). For a chain
/// with a default, group the remaining clauses into its false arm.
/// Only the private operand vector changes. The source stays live.
pub(super) fn plan_conditional(name: &str, args: &mut Vec<super::Value>) {
    if name != "if" || args.len() < 5 || args.len() % 2 == 0 || !enabled() { return; }
    let otherwise = super::list(std::iter::once(super::symbol("if")).chain(args.drain(2..)));
    args.push(otherwise);
}

/// The nonnegative whole-number bridge declines negative integers even
/// for predicates that accept either sign.
#[cfg(rbel_startup_images)]
pub(super) fn signed_predicate(name: &str) -> bool {
    matches!(name, "int" | "number" | "real") && enabled()
}
