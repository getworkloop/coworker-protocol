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

// A fresh read of a small call that just declined can go directly to
// ordinary evaluation. Bound both cyclic syntax and long symbol names.
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
pub(super) fn repeated_decline(previous: &super::Value, current: &super::Value) -> bool {
    use super::Value;
    fn same(a: &Value, b: &Value, left: &mut usize) -> bool {
        match (a, b) {
            (Value::Nil, Value::Nil) => true,
            (Value::Symbol(a), Value::Symbol(b)) => a.len() <= 64 && a == b,
            (Value::Pair(a), Value::Pair(b)) if *left > 0 => {
                *left -= 1;
                let a = a.borrow();
                let b = b.borrow();
                same(&a.0, &b.0, left) && same(&a.1, &b.1, left)
            }
            _ => false,
        }
    }
    enabled() && same(previous, current, &mut 16)
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn repeated_decline_only_skips_bounded_unchanged_calls() {
    use super::{identical, list, symbol, Evaluator, Value};
    if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let call = || list([symbol("unknown-function"), list([symbol("other")])]);
    let mut e = Evaluator::for_stdin_document().unwrap();
    let first = call();
    let next = call();
    assert!(e.public_plan(&first).is_none());
    assert!(e.public_plan(&next).is_none());
    let source = &e.public_plan.as_ref().unwrap().0;
    assert_eq!(identical(source, &first), enabled());
    assert!(!repeated_decline(&next, &list([symbol("changed")])));
    let long = list(std::iter::repeat_n(symbol("x"), 17));
    assert!(!repeated_decline(&long, &long));
    let cycle = list([symbol("loop")]);
    let Value::Pair(pair) = &cycle else { unreachable!() };
    pair.borrow_mut().1 = cycle.clone();
    assert!(!repeated_decline(&cycle, &cycle));
    pair.borrow_mut().1 = Value::Nil;

    e.runtime_call("xar", vec![first.clone(), symbol("unknown-function")]).unwrap();
    let fresh = call();
    assert!(e.public_plan(&fresh).is_none());
    assert!(identical(&e.public_plan.as_ref().unwrap().0, &fresh));
    for _ in 0..2 {
        let payload = list([symbol("data")]);
        let quote = list([symbol("quote"), payload.clone()]);
        let result = e.evaluate_bel(quote).unwrap();
        assert!(identical(&result, &payload));
    }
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
