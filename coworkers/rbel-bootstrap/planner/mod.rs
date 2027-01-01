//! Choose strategies using execution observations. The evaluator owns
//! values, validity checks, execution and fallback.
mod adaptive_index;
pub(super) use adaptive_index::AdaptiveIndex;

pub(super) fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| enabled_for(std::env::var_os("RBEL_BUILD_MODE").as_deref()))
}

// Both library modes recurse once per retained row in the host copy
// of keep. Reserve half the evaluator depth for callback and binding
// work. Each actual call still enforces the ordinary depth limit.
#[cfg(rbel_startup_images)]
pub(super) const KEEP_BATCH: usize = 1024;

#[cfg(rbel_startup_images)]
pub(super) fn long_keep(items: &super::Value) -> bool {
    let mut cursor = items.clone();
    for _ in 0..KEEP_BATCH {
        let super::Value::Pair(cell) = cursor else { return false };
        cursor = cell.borrow().1.clone();
    }
    matches!(cursor, super::Value::Pair(_))
}

// A speculative keep can repeatedly walk an entire captured graph before
// discovering that its predicate cannot be compiled. Limit the capture
// inspection, never the input list. On exhaustion, prove the callback
// before paying for a complete compact scan of the original arguments.
pub(super) fn defer_keep_scan(args: &super::Value) -> bool {
    use super::{base, identical, symbol, Value};
    if !enabled() { return false; }
    let Some([callback, _]) = base::fields(args) else { return false };
    let Some([tag, kind, env @ Value::Pair(_), _, _]) = base::fields(&callback) else { return false };
    identical(&tag, &symbol("lit")) && identical(&kind, &symbol("clo"))
        && base::contains_compact_candidate(&env)
}

#[cfg(test)]
#[test]
fn keep_capture_budget_tracks_aliases_and_ignores_input_length() {
    use super::{list, symbol, Value};
    let rows = list(std::iter::repeat_n(symbol("row"), 600));
    let binding = Value::pair(symbol("data"), rows.clone());
    let callback = list([symbol("lit"), symbol("clo"), list([binding.clone()]),
                         list([symbol("row")]), symbol("row")]);
    let args = list([callback, rows.clone()]);
    assert_eq!(defer_keep_scan(&args), enabled());
    let Value::Pair(pair) = &binding else { unreachable!() };
    pair.borrow_mut().1 = Value::Nil;
    assert!(!defer_keep_scan(&args));
    pair.borrow_mut().1 = binding.clone();
    assert!(!defer_keep_scan(&args));
    pair.borrow_mut().1 = rows;
    assert_eq!(defer_keep_scan(&args), enabled());
    assert!(!defer_keep_scan(&Value::Nil));
}

// Walking a long list of records tail first defers every row.
pub(super) fn visit_head_first(pending: usize) -> bool {
    pending >= 512 && enabled()
}

// A lookahead can duplicate an entire successful walk. Try it once
// on the next substantial text walk after exhausting the visit limit.
// The observation never supplies a lookup result or retains a value.
#[derive(Default)]
pub(super) struct TextBudget(std::cell::Cell<bool>);

impl TextBudget {
    pub(super) fn exhausted(&self, characters: usize) {
        if characters >= 512 { self.0.set(true); }
    }

    pub(super) fn should_probe(&self, characters: usize) -> bool {
        characters == 512 && enabled() && self.0.replace(false)
    }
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
pub(super) mod bounded_find;

#[cfg(rbel_startup_images)]
mod pair;
#[cfg(rbel_startup_images)]
pub(super) use pair::{binary, unary_projection, Binary, PairOrder};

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

/// Both ordinary and foreign numbers start with the symbol lit. A
/// different symbol rules out a number without inspecting the payload.
/// Leave composite heads (which can invoke equality) to public Bel.
#[cfg(rbel_startup_images)]
pub(super) fn non_numeric_tag(value: &super::Value) -> bool {
    use super::Value;
    let Value::Pair(pair) = value else { return false };
    matches!(&pair.borrow().0, Value::Symbol(tag) if tag.as_ref() != "lit")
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

// A captured callback may recur over many rows with the same expensive
// lookup proof. A miss can only send a later call back to ordinary Bel.
// Never remember a successful proof or keep the closure alive.
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
#[derive(Default)]
pub(super) struct CallbackRetry(std::cell::RefCell<[(std::rc::Weak<crate::Pair>, u8); 4]>);

#[cfg(any(rbel_startup_images, rbel_compile_builder))]
impl CallbackRetry {
    pub(super) fn check(&self, source: &super::Value, inspect: impl FnOnce() -> bool) -> bool {
        use super::{base::fields, Value};
        use std::rc::Rc;
        let Value::Pair(root) = source else { return inspect() };
        if !enabled() { return inspect(); }
        {
            let mut recent = self.0.borrow_mut();
            if let Some((_, left)) = recent.iter_mut().find(|(weak, n)|
                *n > 0 && weak.as_ptr() == Rc::as_ptr(root))
            {
                *left -= 1;
                #[cfg(rbel_startup_images)]
                if let Some(mut stats) = super::planner_stats::collect() { stats.callback_retries += 1; }
                return false;
            }
        }
        if inspect() { return true; }
        if let Some([Value::Symbol(tag), Value::Symbol(kind), Value::Pair(_), _, _]) = fields(source) {
            if tag.as_ref() == "lit" && kind.as_ref() == "clo" {
                // Keep the last four distinct failures so interleaved callbacks
                // can each fall back. A retry always inspects the live values.
                let mut recent = self.0.borrow_mut();
                let index = recent.iter().position(|(weak, _)| weak.as_ptr() == Rc::as_ptr(root))
                    .unwrap_or(recent.len() - 1);
                recent[..=index].rotate_right(1);
                recent[0] = (Rc::downgrade(root), 7);
            }
        }
        false
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn callback_retry_rechecks_without_retaining_or_approving_a_closure() {
    use super::{list, symbol, Value};
    if !enabled() { return; }
    let policy = CallbackRetry::default();
    let callback = || list([symbol("lit"), symbol("clo"), list([symbol("scope")]), Value::Nil, symbol("x")]);
    let source = callback();
    let Value::Pair(pair) = &source else { unreachable!() };
    let weak = std::rc::Rc::downgrade(pair);
    assert!(!policy.check(&source, || false));
    assert!(policy.check(&callback(), || true));
    for _ in 0..7 { assert!(!policy.check(&source, || panic!("unexpected probe"))); }
    assert!(policy.check(&source, || true));
    assert!(!policy.check(&source, || false));
    drop(source);
    assert!(weak.upgrade().is_none());

    let calls = [callback(), callback(), callback(), callback(), callback()];
    for call in &calls { assert!(!policy.check(call, || false)); }
    assert!(policy.check(&calls[0], || true)); // oldest was evicted
    for _ in 0..7 {
        for call in &calls[1..] {
            assert!(!policy.check(call, || panic!("unexpected interleaved probe")));
        }
    }
    for call in &calls[1..] { assert!(policy.check(call, || true)); }
    // A success is never reused as a proof.
    assert!(!policy.check(&calls[2], || false));
    assert!(policy.check(&calls[3], || true));
}
