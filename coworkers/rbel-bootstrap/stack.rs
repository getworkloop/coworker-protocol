//! Check the live public stack once across adjacent lookups and guards.
//! The cache describes frames only. Each caller still checks its own
//! location, source, observer, scheduling and dependency conditions.
use super::{identical, Scope, Value};
use crate::Pair;
use std::cell::RefCell;
use std::rc::{Rc, Weak};

struct Index {
    root: Weak<Pair>,
    marker: Weak<Pair>,
    length: usize,
    symbol_lengths: u64,
    cells: Vec<Weak<Pair>>,
}

thread_local! {
    // Rc pairs are thread-local and can be shared by evaluators. Weak
    // identities prevent address reuse without keeping any stack alive.
    static LAST: RefCell<Index> = const { RefCell::new(Index {
        root: Weak::new(), marker: Weak::new(), length: 0,
        symbol_lengths: 0, cells: Vec::new(),
    }) };
}

pub(crate) fn invalidate() {
    LAST.with_borrow_mut(|index| index.root = Weak::new());
}

#[derive(Clone, Copy)]
pub(super) enum StackWalk<'a> { Lookup(&'a Value), Guard }

impl StackWalk<'_> {
    // The visitor may only inspect bindings. Never execute Bel or edit a
    // pair while walking the stack or consulting its index.
    pub(super) fn scan(
        self, stack: Value, marker: &Value, limit: usize,
        mut visit: impl FnMut(&Rc<Pair>, &Value) -> bool,
    ) -> bool {
        let Value::Pair(root) = stack else { return matches!(stack, Value::Nil) };
        LAST.with_borrow_mut(|index| {
            if let Value::Pair(mark) = marker {
                if index.root.as_ptr() == Rc::as_ptr(&root) && index.marker.as_ptr() == Rc::as_ptr(mark) {
                    if index.length > limit { return false; }
                    if let Self::Lookup(Value::Symbol(name)) = self {
                        if index.symbol_lengths & u64::from(Scope::name_length_bit(name)) == 0 { return true; }
                    }
                    return index.cells.iter().all(|entry| {
                        let Some(cell) = entry.upgrade() else { return false };
                        let fields = cell.borrow();
                        visit(&cell, &fields.0)
                    });
                }
            }

            index.root = Weak::new();
            index.cells.clear();
            index.symbol_lengths = 0;
            let mut share = true;
            let mut link = root.clone();
            let mut checkpoint = Rc::as_ptr(&link);
            for i in 0..limit {
                let current = link;
                let fields = current.borrow();
                if !self.frame(&fields.0, marker, &mut share, |cell, key| {
                    // Ordinary guards have no length limit. Keep the index
                    // bounded to the lookup and region limit even there.
                    if i < 512 {
                        index.cells.push(Rc::downgrade(cell));
                        if let Value::Symbol(name) = key {
                            index.symbol_lengths |= u64::from(Scope::name_length_bit(name));
                        }
                    }
                    visit(cell, key)
                }) { return false; }
                let Value::Pair(next) = &fields.1 else {
                    if !matches!(fields.1, Value::Nil) { return false; }
                    // Publish only after checking the entire spine, including
                    // frames following the innermost matching binding.
                    if share && i < 512 {
                        if let Value::Pair(mark) = marker {
                            index.length = i + 1;
                            index.marker = Rc::downgrade(mark);
                            index.root = Rc::downgrade(&root);
                        }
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
mod tests {
    use super::*;
    use crate::eval::{list, symbol};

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
