//! Check the live public stack once across adjacent lookups and guards.
//! The cache describes frames only. Each caller still checks its own
//! location, source, observer, scheduling and dependency conditions.
use super::{identical, Scope, Value};
use crate::Pair;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

// For adjacent calls which push or pop a few frames, try to join the
// checked spine near its last root. Both searches have a fixed bound.
const NEAR_ROOT: usize = 8;
const INDEX_LIMIT: usize = 512;

// Only these specific visitors can use a common pair key as evidence.
// A general visitor still sees each binding, even repeated identical keys.
#[derive(Clone, Copy)]
enum Replay<'a> {
    All,
    First(&'a Value),
    Symbols,
    Except(Option<&'a Value>),
}

struct Suffix {
    link: Weak<Pair>,
    bindings: usize,
    symbols: u32,
    // Present only when this suffix has at least one binding and every
    // binding key is the same pair. A live link retains that key.
    common: Option<Weak<Pair>>,
}

struct PrefixFrame {
    link: Weak<Pair>,
    binding: Option<(Weak<Pair>, u32, Option<Weak<Pair>>)>,
}

struct Index {
    root: Weak<Pair>,
    marker: Weak<Pair>,
    // Store both links and binding cells from the bottom up. Each link
    // names a complete suffix and the span of cells belonging to it.
    path: Vec<Suffix>,
    cells: Vec<Weak<Pair>>,
    prefix: Vec<PrefixFrame>,
}

impl Index {
    fn suffix(&self, link: &Rc<Pair>) -> Option<usize> {
        let popped = self.path.iter().rev().take(NEAR_ROOT)
            .position(|entry| entry.link.as_ptr() == Rc::as_ptr(link))?;
        Some(self.path.len() - popped)
    }

    fn replay(
        &self, keep: usize, mode: Replay<'_>,
        mut visit: impl FnMut(&Rc<Pair>, &Value) -> bool,
    ) -> bool {
        let suffix = &self.path[keep - 1];
        let mut cells = &self.cells[..suffix.bindings];
        if let Some(common) = &suffix.common {
            let same = |key: &Value| matches!(key, Value::Pair(pair)
                if Rc::as_ptr(pair) == common.as_ptr());
            match mode {
                Replay::First(key) => {
                    if !same(key) {
                        #[cfg(test)] typed_replay(1, cells.len());
                        return true;
                    }
                    #[cfg(test)] typed_replay(0, cells.len() - 1);
                    // The last cell is the innermost in this suffix. The
                    // visitor still honors a closer match from the prefix.
                    cells = &cells[cells.len() - 1..];
                }
                Replay::Symbols => {
                    #[cfg(test)] typed_replay(2, cells.len());
                    return true;
                }
                Replay::Except(Some(key)) if same(key) => {
                    #[cfg(test)] typed_replay(3, cells.len());
                    return true;
                }
                _ => {}
            }
        }
        cells.iter().rev().all(|entry| {
            let Some(cell) = entry.upgrade() else { return false };
            let fields = cell.borrow();
            visit(&cell, &fields.0)
        })
    }

    fn publish(&mut self, root: &Rc<Pair>, mark: &Rc<Pair>, keep: usize) {
        self.path.truncate(keep);
        let (bindings, mut symbols) = self.path.last().map_or((0, 0), |end| (end.bindings, end.symbols));
        self.cells.truncate(bindings);
        for frame in self.prefix.drain(..).rev() {
            let mut common = self.path.last().and_then(|suffix| suffix.common.clone());
            if let Some((cell, bit, key)) = frame.binding {
                common = if self.cells.is_empty() {
                    key
                } else {
                    common.filter(|previous| key.as_ref().is_some_and(|new| previous.ptr_eq(new)))
                };
                self.cells.push(cell);
                symbols |= bit;
            }
            self.path.push(Suffix { link: frame.link, bindings: self.cells.len(), symbols, common });
        }
        self.marker = Rc::downgrade(mark);
        self.root = Rc::downgrade(root);
    }
}

thread_local! {
    // Rc pairs are thread-local and can be shared by evaluators. Weak
    // identities prevent address reuse without keeping any stack alive.
    static LAST: RefCell<Index> = const { RefCell::new(Index {
        root: Weak::new(), marker: Weak::new(),
        path: Vec::new(), cells: Vec::new(), prefix: Vec::new(),
    }) };
}

pub(crate) fn invalidate() {
    LAST.with_borrow_mut(|index| {
        index.root = Weak::new();
        index.marker = Weak::new();
    });
}

#[derive(Clone, Copy)]
pub(super) enum StackWalk<'a> { Lookup(&'a Value), Guard }

impl StackWalk<'_> {
    // The visitor may only inspect bindings. Never execute Bel or edit a
    // pair while walking the stack or consulting its index.
    // Search past the first match so a malformed tail still fails.
    pub(super) fn first_cell(
        key: &Value, stack: Value, marker: &Value, limit: usize,
    ) -> Option<Value> {
        if matches!(key, Value::Nil) { return None; }
        let mut found = Value::Nil;
        let valid = StackWalk::Lookup(key).walk(stack, marker, limit, Replay::First(key), |cell, name| {
            if matches!(found, Value::Nil) && identical(name, key) {
                found = Value::Pair(cell.clone());
            }
            true
        });
        valid.then_some(found)
    }

    pub(super) fn guard_symbols(
        stack: Value, marker: &Value, limit: usize, mut accept: impl FnMut(&Rc<str>) -> bool,
    ) -> bool {
        StackWalk::Guard.walk(stack, marker, limit, Replay::Symbols, |_, key| {
            match key {
                Value::Symbol(name) => accept(name),
                _ => true,
            }
        })
    }

    pub(super) fn guard_except(
        stack: Value, marker: &Value, limit: usize, exempt: Option<&Value>,
        mut accept: impl FnMut(&Value) -> bool,
    ) -> bool {
        StackWalk::Guard.walk(stack, marker, limit, Replay::Except(exempt), |_, key| {
            exempt.is_some_and(|source| identical(key, source)) || accept(key)
        })
    }

    pub(super) fn scan(
        self, stack: Value, marker: &Value, limit: usize,
        visit: impl FnMut(&Rc<Pair>, &Value) -> bool,
    ) -> bool {
        self.walk(stack, marker, limit, Replay::All, visit)
    }

    fn walk(
        self, stack: Value, marker: &Value, limit: usize, mode: Replay<'_>,
        mut visit: impl FnMut(&Rc<Pair>, &Value) -> bool,
    ) -> bool {
        let Value::Pair(root) = stack else { return matches!(stack, Value::Nil) };
        LAST.with_borrow_mut(|index| {
            let mark = if let Value::Pair(mark) = marker { Some(mark) } else { None };
            let reuse = mark.is_some_and(|mark| index.marker.as_ptr() == Rc::as_ptr(mark));
            if reuse && index.root.as_ptr() == Rc::as_ptr(&root) {
                if index.path.len() > limit { return false; }
                if let Self::Lookup(Value::Symbol(name)) = self {
                    if index.path.last().unwrap().symbols & Scope::name_length_bit(name) == 0 {
                        return true;
                    }
                }
                return index.replay(index.path.len(), mode, &mut visit);
            }

            // A failed walk cannot publish any part of its prefix. Clearing
            // the marker revokes access to the old suffix even if a link
            // remains live after the previous root has been popped.
            index.root = Weak::new();
            index.marker = Weak::new();
            index.prefix.clear();
            let mut share = true;
            let mut link = root.clone();
            let mut checkpoint = Rc::as_ptr(&link);
            for i in 0..limit {
                let current = link;
                if reuse && share && i < NEAR_ROOT {
                    if let (Some(mark), Some(keep)) = (mark, index.suffix(&current)) {
                        // A shared immutable suffix already ends at nil. If it
                        // exceeds the current limit, walk normally so visitors
                        // still see every binding before the limit.
                        if keep <= limit - i && i + keep <= INDEX_LIMIT {
                            if !index.replay(keep, mode, &mut visit) { return false; }
                            index.publish(&root, mark, keep);
                            #[cfg(test)]
                            REUSED.set(REUSED.get() + 1);
                            return true;
                        }
                    }
                }
                let fields = current.borrow();
                let mut binding = None;
                if !self.frame(&fields.0, marker, &mut share, |cell, key| {
                    if i < INDEX_LIMIT {
                        let (bit, pair) = match key {
                            Value::Symbol(name) => (Scope::name_length_bit(name), None),
                            Value::Pair(key) => (0, Some(Rc::downgrade(key))),
                            _ => (0, None),
                        };
                        binding = Some((Rc::downgrade(cell), bit, pair));
                    }
                    visit(cell, key)
                }) { return false; }
                if share && i < INDEX_LIMIT {
                    index.prefix.push(PrefixFrame { link: Rc::downgrade(&current), binding });
                }
                let Value::Pair(next) = &fields.1 else {
                    if !matches!(fields.1, Value::Nil) { return false; }
                    // Publish only after checking the entire spine, including
                    // frames following the innermost matching binding.
                    if share && i < INDEX_LIMIT {
                        if let Some(mark) = mark { index.publish(&root, mark, 0); }
                    }
                    return true;
                };
                // Brent's check also covers the unbounded ordinary guard.
                if Rc::as_ptr(next) == checkpoint { return false; }
                if (i + 1).is_power_of_two() { checkpoint = Rc::as_ptr(next); }
                link = next.clone();
            }
            false
        })
    }

    // Lookup follows Bel's car-of-nil and begins rules. Guards require
    // real frames and cells but ignore opaque non-pair expressions. Don't
    // share a successful check when only one of those rules permits it.
    #[inline]
    fn frame(
        self, frame: &Value, marker: &Value, share: &mut bool,
        visit: impl FnOnce(&Rc<Pair>, &Value) -> bool,
    ) -> bool {
        let lookup = matches!(self, Self::Lookup(_));
        let Value::Pair(frame) = frame else {
            *share = false;
            return lookup && matches!(frame, Value::Nil);
        };
        let frame = frame.borrow();
        let Value::Pair(expr) = &frame.0 else {
            if matches!(frame.0, Value::Closure(_) | Value::Primitive(_)) {
                *share = false;
                return !lookup;
            }
            return true;
        };
        let expr = expr.borrow();
        if !identical(&expr.0, marker) { return true; }
        let Value::Pair(kind) = &expr.1 else {
            *share = false;
            return lookup && !matches!(expr.1, Value::Closure(_) | Value::Primitive(_));
        };
        let kind = kind.borrow();
        // A macro-valued future can evaluate its expansion in the
        // previous private callee's scope. Compiled procedures may
        // eliminate that frame. Leave this return to the evaluator.
        // Lookup still accepts the stack, without publishing a proof
        // which the stricter guard could reuse.
        if matches!(&kind.0, Value::Symbol(name) if name.as_ref() == "fut")
            && matches!(&kind.1, Value::Pair(items) if matches!(items.borrow().0, Value::Pair(_)))
        {
            *share = false;
            return lookup;
        }
        if !matches!(&kind.0, Value::Symbol(name) if name.as_ref() == "bind") { return true; }
        let Value::Pair(rest) = &kind.1 else {
            *share = false;
            return lookup && matches!(kind.1, Value::Nil);
        };
        let rest = rest.borrow();
        let Value::Pair(cell) = &rest.0 else {
            *share = false;
            return lookup && matches!(rest.0, Value::Nil);
        };
        let fields = cell.borrow();
        visit(cell, &fields.0)
    }
}

#[cfg(test)]
fn typed_replay(kind: usize, skipped: usize) {
    let mut counts = TYPED.get();
    counts[kind * 2] += 1;
    counts[kind * 2 + 1] += skipped;
    TYPED.set(counts);
}

#[cfg(test)]
thread_local! {
    pub(crate) static TYPED: std::cell::Cell<[usize; 8]> = const { std::cell::Cell::new([0; 8]) };
    static REUSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::{list, symbol};

    fn binding(marker: &Value, cell: &Value) -> Value {
        list([list([marker.clone(), symbol("bind"), cell.clone()]), Value::Nil])
    }

    #[test]
    fn stack_suffix_typed_replay_prefers_the_nearest_live_cell_and_releases_the_key() {
        let marker = list([Value::Nil]);
        let source = list([Value::Nil]);
        let lookalike = list([Value::Nil]);
        let outer = Value::pair(source.clone(), symbol("outer"));
        let inner = Value::pair(source.clone(), symbol("inner"));
        let first = Value::pair(source.clone(), symbol("first"));
        let tail = list([binding(&marker, &inner), binding(&marker, &outer)]);
        let pushed = Value::pair(binding(&marker, &first), tail.clone());
        let find = |key: &Value, stack: &Value| StackWalk::first_cell(key, stack.clone(), &marker, 512).unwrap();
        assert!(StackWalk::Guard.scan(tail.clone(), &marker, 512, |_, _| true));
        TYPED.set([0; 8]);
        assert!(identical(&find(&source, &pushed), &first));
        assert!(identical(&find(&source, &tail), &inner));
        assert!(matches!(find(&lookalike, &tail), Value::Nil));
        assert!(matches!(find(&Value::Character('x'), &tail), Value::Nil));
        assert!(StackWalk::guard_symbols(tail.clone(), &marker, 512, |_| false));
        assert!(StackWalk::guard_except(tail.clone(), &marker, 512, Some(&source), |_| false));
        assert!(!StackWalk::guard_except(tail.clone(), &marker, 512, Some(&lookalike), |_| false));
        assert!(!StackWalk::guard_except(tail.clone(), &marker, 512, None, |_| false));
        assert_eq!(TYPED.get(), [2, 2, 2, 4, 1, 2, 1, 2]);
        let mut visits = 0;
        assert!(StackWalk::Guard.scan(tail.clone(), &marker, 512, |_, _| { visits += 1; true }));
        assert_eq!(visits, 2);
        let Value::Pair(alias) = &inner else { unreachable!() };
        alias.borrow_mut().0 = lookalike.clone();
        assert!(identical(&find(&source, &tail), &outer));
        assert!(identical(&find(&lookalike, &tail), &inner));
        assert!(!StackWalk::guard_except(tail.clone(), &marker, 512, Some(&source), |_| false));
        alias.borrow_mut().0 = source.clone();
        assert!(identical(&find(&source, &tail), &inner));
        drop((source, first, inner, outer, pushed, tail));
        LAST.with_borrow(|index| {
            let common = index.path.last().unwrap().common.as_ref().unwrap();
            assert!(common.upgrade().is_none());
        });
    }

    #[test]
    fn stack_suffix_typed_queries_match_ordered_visitors_on_mixed_and_homogeneous_keys() {
        let marker = list([Value::Nil]);
        let source = list([Value::Nil]);
        let other = list([Value::Nil]);
        let keys = [source.clone(), other.clone(), symbol("err"), symbol("lock"),
            Value::Character('x'), Value::Nil, Value::Primitive(super::super::Primitive::Id)];
        let frame = |key: &Value| binding(&marker, &Value::pair(key.clone(), Value::Nil));
        let same = |left: &[Value], right: &[Value]| {
            left.len() == right.len() && left.iter().zip(right).all(|(a, b)| identical(a, b))
        };
        for bottom in &keys {
            let tail = list([frame(&source), frame(bottom), frame(bottom)]);
            for prefix in &keys {
                let stack = Value::pair(frame(prefix), tail.clone());
                let warm = || {
                    invalidate();
                    assert!(StackWalk::Guard.scan(tail.clone(), &marker, 512, |_, _| true));
                };
                for key in &keys {
                    for limit in [3, 4] {
                        invalidate();
                        let mut expected = Value::Nil;
                        let valid = StackWalk::Lookup(key).scan(stack.clone(), &marker, limit, |cell, k| {
                            if matches!(expected, Value::Nil) && identical(k, key) {
                                expected = Value::Pair(cell.clone());
                            }
                            true
                        });
                        warm();
                        let actual = StackWalk::first_cell(key, stack.clone(), &marker, limit);
                        if !valid || matches!(key, Value::Nil) {
                            assert!(actual.is_none());
                        } else {
                            assert!(identical(&actual.unwrap(), &expected));
                        }
                    }
                }
                for stop in [1, 3, usize::MAX] {
                    for skip in [Some(&source), Some(&other), Some(&keys[2]), None] {
                        invalidate();
                        let mut before = Vec::new();
                        let expected = StackWalk::Guard.scan(stack.clone(), &marker, 512, |_, k| {
                            if skip.is_some_and(|key| identical(k, key)) { return true; }
                            before.push(k.clone());
                            before.len() != stop
                        });
                        warm();
                        let mut after = Vec::new();
                        let actual = StackWalk::guard_except(stack.clone(), &marker, 512, skip, |k| {
                            after.push(k.clone());
                            after.len() != stop
                        });
                        assert!(expected == actual && same(&before, &after));
                    }
                    invalidate();
                    let mut before = Vec::new();
                    let expected = StackWalk::Guard.scan(stack.clone(), &marker, 512, |_, k| {
                        let Value::Symbol(name) = k else { return true };
                        before.push(name.clone());
                        before.len() != stop
                    });
                    warm();
                    let mut after = Vec::new();
                    let actual = StackWalk::guard_symbols(stack.clone(), &marker, 512, |name| {
                        after.push(name.clone());
                        after.len() != stop
                    });
                    assert!(expected == actual && before == after);
                }
            }
        }
    }

    #[test]
    fn stack_suffix_push_pop_and_replacement_keep_binding_order_and_identity() {
        let marker = list([Value::Nil]);
        let name = symbol("both");
        let outer = list([name.clone(), symbol("outer")]);
        let inner = list([name.clone(), symbol("inner")]);
        let added = list([symbol("new")]);
        let tail = list([binding(&marker, &inner), binding(&marker, &outer)]);
        let prior = Value::pair(list([symbol("pending")]), tail.clone());
        let newer = Value::pair(binding(&marker, &added), tail.clone());
        let check = |mode: StackWalk<'_>, stack: &Value, expected: &[&Value]| {
            let mut n = 0;
            assert!(mode.scan(stack.clone(), &marker, 512, |cell, _| {
                assert!(identical(&Value::Pair(cell.clone()), expected[n]));
                n += 1;
                true
            }));
            assert_eq!(n, expected.len());
        };
        let count = REUSED.get();
        check(StackWalk::Guard, &prior, &[&inner, &outer]);
        drop(prior);
        LAST.with_borrow(|index| assert!(index.root.upgrade().is_none()));
        check(StackWalk::Lookup(&name), &newer, &[&added, &inner, &outer]);
        check(StackWalk::Guard, &tail, &[&inner, &outer]);
        check(StackWalk::Lookup(&symbol("new")), &tail, &[]);
        check(StackWalk::Guard, &newer, &[&added, &inner, &outer]);
        check(StackWalk::Lookup(&symbol("new")), &newer, &[&added, &inner, &outer]);
        assert_eq!(REUSED.get(), count + 3);
        drop((newer, tail, inner, outer, added));
        LAST.with_borrow(|index| {
            assert!(index.path.iter().all(|entry| entry.link.upgrade().is_none()));
            assert!(index.cells.iter().all(|entry| entry.upgrade().is_none()));
        });
    }

    #[test]
    fn stack_suffix_respects_limits_and_stops_on_the_first_rejected_binding() {
        let marker = list([Value::Nil]);
        let frame = binding(&marker, &list([symbol("k")]));
        let tail = list([frame.clone(), frame.clone()]);
        let pushed = Value::pair(frame.clone(), tail.clone());
        let count = REUSED.get();
        for (limit, reject) in [(2, false), (512, true)] {
            assert!(StackWalk::Guard.scan(tail.clone(), &marker, 512, |_, _| true));
            let mut n = 0;
            assert!(!StackWalk::Guard.scan(pushed.clone(), &marker, limit, |_, _| {
                n += 1;
                !(reject && n == 2)
            }));
            assert_eq!(n, 2);
            LAST.with_borrow(|index| assert!(index.root.upgrade().is_none()));
        }
        let deep = list((0..512).map(|_| frame.clone()));
        let deeper = Value::pair(frame, deep.clone());
        assert!(StackWalk::Guard.scan(deep, &marker, 512, |_, _| true));
        assert!(!StackWalk::Guard.scan(deeper.clone(), &marker, 512, |_, _| true));
        assert!(StackWalk::Guard.scan(deeper, &marker, usize::MAX, |_, _| true));
        LAST.with_borrow(|index| assert!(index.root.upgrade().is_none()));
        assert_eq!(REUSED.get(), count);
    }

    #[test]
    fn stack_suffix_rechecks_marker_cell_and_spine_aliases() {
        let marker = list([Value::Nil]);
        let other = list([Value::Nil]);
        let key = symbol("changed");
        let cell = list([symbol("k")]);
        let tail = list([binding(&marker, &cell)]);
        let pushed = Value::pair(list([symbol("pending")]), tail.clone());
        let guard = |s: &Value, mark: &Value| StackWalk::Guard.scan(s.clone(), mark, 512, |_, _| true);
        assert!(guard(&tail, &other));
        assert!(!StackWalk::Guard.scan(pushed.clone(), &marker, 512, |_, _| false));
        assert!(guard(&tail, &marker));
        let Value::Pair(alias) = &cell else { unreachable!() };
        alias.borrow_mut().0 = key.clone();
        let mut found = false;
        assert!(StackWalk::Lookup(&key).scan(pushed.clone(), &marker, 512, |seen, name| {
            found = Rc::ptr_eq(seen, alias) && identical(name, &key);
            true
        }));
        assert!(found);
        let Value::Pair(end) = &tail else { unreachable!() };
        end.borrow_mut().1 = symbol("broken");
        assert!(!guard(&tail, &marker));
        end.borrow_mut().1 = Value::Nil;
        assert!(guard(&tail, &marker));
        end.borrow_mut().1 = pushed.clone();
        assert!(!guard(&pushed, &marker));
        end.borrow_mut().1 = Value::Nil;
        assert!(guard(&pushed, &marker));
    }

    #[test]
    fn stack_suffix_does_not_publish_a_lookup_only_prefix() {
        let marker = list([Value::Nil]);
        let raw = list([symbol("lit"), symbol("mac"), Value::Nil]);
        let future = list([marker.clone(), symbol("fut"), raw]);
        let tail = list([list([symbol("pending")])]);
        let pushed = Value::pair(list([future, Value::Nil]), tail.clone());
        assert!(StackWalk::Guard.scan(tail, &marker, 512, |_, _| true));
        assert!(StackWalk::Lookup(&symbol("k")).scan(pushed.clone(), &marker, 512, |_, _| true));
        LAST.with_borrow(|index| assert!(index.root.upgrade().is_none()));
        assert!(!StackWalk::Guard.scan(pushed, &marker, 512, |_, _| true));
    }

    #[test]
    fn stack_suffix_matches_a_cold_walk_at_both_search_limits() {
        let marker = list([Value::Nil]);
        let name = symbol("key");
        let key = list([name.clone(), symbol("first")]);
        let other = list([symbol("key"), symbol("second")]);
        let frame = |cell: &Value| list([list([marker.clone(), symbol("bind"), cell.clone()])]);
        let ordinary = list([symbol("pending")]);
        let raw = list([symbol("lit"), symbol("mac"), Value::Nil]);
        let opaque = Value::Primitive(super::super::Primitive::Id);
        let cases = [
            frame(&key), ordinary.clone(), Value::Nil, list([opaque.clone()]),
            list([Value::pair(marker.clone(), opaque)]),
            list([list([marker.clone()])]),
            list([list([marker.clone(), symbol("bind")])]),
            list([list([marker.clone(), symbol("bind"), Value::Nil])]),
            list([list([marker.clone(), symbol("fut"), raw])]),
        ];
        let tail = list([frame(&other), ordinary.clone(), frame(&key)]);
        let pushed = |n: usize, head: &Value, rest: &Value|
            (0..n).fold(rest.clone(), |s, _| Value::pair(head.clone(), s));
        for popped in [0, 7, 8] {
            let previous = pushed(popped, &ordinary, &tail);
            for extra in [0, 6, 7] {
                for first in &cases {
                    let stack = Value::pair(first.clone(), pushed(extra, &ordinary, &tail));
                    for mode in [StackWalk::Lookup(&name), StackWalk::Guard] {
                        for limit in [0, 1, extra + 3, extra + 4, 512] {
                            for stop in [1, 2, usize::MAX] {
                                let read = || {
                                    let mut seen = Vec::new();
                                    let valid = mode.scan(stack.clone(), &marker, limit, |cell, _| {
                                        seen.push(Rc::as_ptr(cell));
                                        seen.len() != stop
                                    });
                                    (valid, seen)
                                };
                                invalidate();
                                assert!(StackWalk::Guard.scan(previous.clone(), &marker, 512, |_, _| true));
                                let warm = read();
                                invalidate();
                                assert_eq!(warm, read(), "popped={popped}, extra={extra}, limit={limit}, stop={stop}");
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn return_guard_tracks_raw_macro_futures_across_lookup_and_edits() {
        let marker = list([Value::Nil]);
        let raw = list([symbol("lit"), symbol("mac"), Value::Nil]);
        let target = list([raw.clone()]);
        let future = Value::pair(marker.clone(), Value::pair(symbol("fut"), target.clone()));
        let stack = list([list([symbol("pending")]), list([future, Value::Nil])]);
        let key = symbol("local");
        let lookup = StackWalk::Lookup(&key);
        let accepts = |mode: StackWalk<'_>| mode.scan(stack.clone(), &marker, 512, |_, _| true);
        assert!(accepts(lookup) && !accepts(StackWalk::Guard));
        let Value::Pair(cell) = target else { unreachable!() };
        cell.borrow_mut().0 = Value::Nil;
        assert!(accepts(lookup) && accepts(StackWalk::Guard));
        cell.borrow_mut().0 = raw;
        assert!(!accepts(StackWalk::Guard));
        assert!(accepts(lookup) && !accepts(StackWalk::Guard));
    }

    #[test]
    fn borrowed_stack_shares_only_compatible_shapes_and_releases_inputs() {
        let marker = list([Value::Nil]);
        let other = list([Value::Nil]);
        let key = symbol("lookup");
        let cell = Value::pair(key.clone(), Value::Nil);
        let stack = list([list([list([marker.clone(), symbol("bind"), cell.clone()])])]);
        let lookup = StackWalk::Lookup(&key);
        assert!(lookup.scan(stack.clone(), &marker, 512, |_, _| true));
        LAST.with_borrow(|index| assert!(index.root.upgrade().is_some()));
        assert!(!StackWalk::Guard.scan(stack.clone(), &marker, 0, |_, _| true));
        assert!(!StackWalk::Guard.scan(stack.clone(), &marker, 512, |_, _| false));
        assert!(lookup.scan(stack.clone(), &other, 512, |_, _| false));
        assert!(StackWalk::Guard.scan(stack.clone(), &marker, 512, |_, _| true));
        drop(stack);
        drop(cell);
        LAST.with_borrow(|index| {
            assert!(index.root.upgrade().is_none());
            assert!(index.cells[0].upgrade().is_none());
        });

        let nil = list([Value::Nil]);
        assert!(lookup.scan(nil.clone(), &marker, 512, |_, _| true));
        assert!(!StackWalk::Guard.scan(nil, &marker, 512, |_, _| true));
        let opaque = list([list([Value::Primitive(super::super::Primitive::Id)])]);
        assert!(StackWalk::Guard.scan(opaque.clone(), &marker, 512, |_, _| true));
        assert!(!lookup.scan(opaque, &marker, 512, |_, _| true));
    }
}
