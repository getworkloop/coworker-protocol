//! Choose strategies using execution observations. The evaluator owns
//! values, validity checks, execution and fallback.
mod adaptive_index;
pub(super) use adaptive_index::AdaptiveIndex;

pub(super) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| enabled_for(std::env::var_os("RBEL_BUILD_MODE").as_deref()))
}

// A lookahead can duplicate an entire successful walk. Try it once
// on the next substantial list walk after exhausting the visit limit.
// The observation never supplies a lookup result or retains a value.
#[derive(Default)]
pub(super) struct ListBudget {
    ready: std::cell::Cell<bool>,
    delay: std::cell::Cell<u8>,
}

impl ListBudget {
    pub(super) fn exhausted(&self, eligible: usize) {
        if eligible < 512 { return; }
        let delay = self.delay.get().saturating_sub(1);
        self.delay.set(delay);
        self.ready.set(delay == 0);
    }

    // Rows can exhaust the walk through nested fields even if their
    // spine is too short. Avoid repeatedly scanning that spine twice.
    pub(super) fn missed_pair_probe(&self) {
        self.delay.set(8);
    }

    pub(super) fn should_probe(&self, eligible: usize) -> bool {
        eligible == 512 && enabled() && self.ready.replace(false)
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

/// Decimal reading appends ten copies of the same digit list. If the
/// combined scan declined, each copy can still fit the binary append plan.
#[cfg(rbel_startup_images)]
pub(super) fn repeated_prefix(prefixes: &[super::Value]) -> bool {
    let [first @ super::Value::Pair(_), second, rest @ ..] = prefixes else { return false };
    enabled() && super::identical(first, second) && rest.iter().all(|p| super::identical(first, p))
}

/// A signed decimal numerator and a positive decimal denominator can use
/// the same normalization as a decimal point. Bound the scan even on cycles.
#[cfg(rbel_startup_images)]
pub(super) fn fraction_word(text: &super::Value) -> Option<(bool, usize, usize)> {
    use super::Value;
    if !enabled() { return None; }
    let mut rest = text.clone();
    let mut word = [0u8; 10]; // -dddd/dddd
    let mut len = 0;
    while let Value::Pair(pair) = rest {
        let fields = pair.borrow();
        let Value::Character(c) = fields.0 else { return None };
        *word.get_mut(len)? = u8::try_from(c).ok()?;
        len += 1;
        rest = fields.1.clone();
    }
    if !matches!(rest, Value::Nil) { return None; }
    let word = std::str::from_utf8(&word[..len]).ok()?;
    let (n, d) = word.strip_prefix(['+', '-']).unwrap_or(word).split_once('/')?;
    let count = |s: &str| {
        if s.len() > 4 || !s.bytes().all(|b| b.is_ascii_digit()) { return None; }
        s.parse::<usize>().ok().filter(|&v| v <= super::base::UNARY_LIMIT)
    };
    let (n, d) = (count(n)?, count(d)?);
    (d != 0).then_some((word.starts_with('-') && n != 0, n, d))
}
