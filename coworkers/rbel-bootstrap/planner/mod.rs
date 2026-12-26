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

#[cfg(rbel_startup_images)]
pub(super) const TREE_INTEGER_LIMIT: usize = 512;

/// Render a standalone list-backed count directly when it would exceed
/// the bounded scan used by the recursive integer text operation.
#[cfg(rbel_startup_images)]
pub(super) fn long_count_text(input: &super::Value) -> Option<usize> {
    if !enabled() { return None; }
    super::base::aot::whole_length(input, usize::MAX).filter(|&length| length > TREE_INTEGER_LIMIT)
}

#[cfg(all(feature = "scheduling", rbel_startup_images))]
#[derive(Clone, Copy)]
pub(super) enum Addend {
    Known(usize),
    Same,
}

#[cfg(all(feature = "scheduling", rbel_startup_images))]
#[derive(Clone, Copy)]
pub(super) enum CountOrder {
    Less,
    LessEqual,
}

#[cfg(all(feature = "scheduling", rbel_startup_images))]
pub(super) enum BinaryWalk<'a> {
    AddOffset(&'a super::Value, Addend),
    AddBoth(&'a super::Value, &'a super::Value),
    CompareLimit { input: &'a super::Value, limit: usize, limit_first: bool, order: CountOrder },
    Compare(&'a super::Value, &'a super::Value, CountOrder),
}

/// After a substantial final scan, leave a full batch of deallocation
/// and allocation to the next turn. A short tail can finish in this turn.
#[cfg(all(feature = "scheduling", rbel_startup_images))]
pub(super) fn defer_sum_build(scanned: usize, fresh: usize, batch: usize) -> bool {
    fresh >= batch && scanned != 0 && (scanned - 1) % batch + 1 >= batch / 2
}

/// A failed short scan can also mean malformed digits. The VM must
/// validate every unmeasured operand before committing the result.
#[cfg(all(feature = "scheduling", rbel_startup_images))]
pub(super) fn binary_walk<'a>(
    op: &str, left: &'a super::Value, right: &'a super::Value,
) -> Option<BinaryWalk<'a>> {
    use super::base::aot::whole_length;
    if !enabled() { return None; }
    // Normalize only the plan. The VM checks the original binding and
    // retains the evaluated operands in source order for fallback.
    let (left, right, order) = match op {
        "<" => (left, right, Some(CountOrder::Less)),
        ">" => (right, left, Some(CountOrder::Less)),
        "<=" => (left, right, Some(CountOrder::LessEqual)),
        ">=" => (right, left, Some(CountOrder::LessEqual)),
        "+" => (left, right, None),
        _ => return None,
    };
    let first = whole_length(left, TREE_INTEGER_LIMIT);
    // Both arguments have been evaluated. Only share validation within
    // this call and only for the very same object.
    if matches!(left, super::Value::Pair(_)) && super::identical(left, right) {
        if first.is_some() { return None; }
        return Some(match order {
            // For nonnegative wholes, x < x is false like x < 0, and
            // x <= x is true like 0 <= x. Still validate every digit.
            Some(order) => BinaryWalk::CompareLimit {
                input: left, limit: 0, limit_first: matches!(order, CountOrder::LessEqual), order,
            },
            None => BinaryWalk::AddOffset(left, Addend::Same),
        });
    }
    if let Some(order) = order {
        // A validated short count can serve as the limit for the other
        // operand. Leave two short counts on the ordinary path.
        match (first, whole_length(right, TREE_INTEGER_LIMIT)) {
            (Some(_), Some(_)) => return None,
            (Some(limit), None) => return Some(BinaryWalk::CompareLimit {
                input: right, limit, limit_first: true, order,
            }),
            (None, Some(limit)) => return Some(BinaryWalk::CompareLimit {
                input: left, limit, limit_first: false, order,
            }),
            (None, None) => {}
        }
        // A compact threshold fits in at most one machine word. Leave
        // oversized or noncanonical descriptors to the ordinary path.
        let threshold = |value| {
            super::base::bounded_compact_integer_text(value, usize::MAX.ilog10() as usize + 1)?
                .parse::<usize>().ok()
        };
        if let Some(limit) = threshold(right) {
            return Some(BinaryWalk::CompareLimit { input: left, limit, limit_first: false, order });
        }
        if let Some(limit) = threshold(left) {
            return Some(BinaryWalk::CompareLimit { input: right, limit, limit_first: true, order });
        }
        return Some(BinaryWalk::Compare(left, right, order));
    }
    match (first, whole_length(right, TREE_INTEGER_LIMIT)) {
        (Some(n @ 1..), None) => Some(BinaryWalk::AddOffset(right, Addend::Known(n))),
        (None, Some(n @ 1..)) => Some(BinaryWalk::AddOffset(left, Addend::Known(n))),
        (None, None) => Some(BinaryWalk::AddBoth(left, right)),
        _ => None,
    }
}
