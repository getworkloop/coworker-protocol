//! Private traversal state for one scheduled single-list map. No pair
//! borrow or shared scan mark survives a return to the host.
use super::*;
use std::collections::HashSet;

pub(super) enum Inspection {
    Start,
    Pending(Box<Scan>),
    Done(Decision),
}

pub(super) struct Decision {
    decline: bool,
    writes: u64,
    tail: Option<std::rc::Weak<Pair>>,
}

fn watch(pair: &Pair) {
    pair.character_watch
        .set(pair.character_watch.get() | crate::MAP_WATCH);
}

impl MapCompact {
    // The dispatch slot exists only during a compiled applylit call.
    // A suspended scan travels with the Step, never with the shared graph.
    pub(super) fn scheduled_check(&mut self, arguments: &Value, callback: &Value) -> Option<bool> {
        let (expected, state) = self.dispatch.as_mut()?;
        if !identical(expected, arguments) {
            return None;
        }
        let (Value::Pair(cell), Value::Pair(root)) = (arguments, callback) else {
            return None;
        };
        if matches!(state, Inspection::Start) {
            watch(cell);
            *state = Scan::start(root);
            // A prior complete walk proved this suffix free of compact tags.
            // Deferred heads from the new prefix still require inspection.
            if let Inspection::Pending(scan) = state {
                if super::super::planner::enabled() {
                    scan.tail = scan.next.as_ref().map(Rc::downgrade);
                    if let (Some(tail), Some((known, writes))) = (&scan.tail, &self.clean_tail) {
                        if *writes == scan.writes && known.ptr_eq(tail) {
                            scan.next = None;
                            scan.reused_tail = true;
                        }
                    }
                }
            }
        }
        match state {
            // Decline the speculative library call. The dispatcher takes
            // the saved scan before executing the ordinary map body.
            Inspection::Pending(_) => Some(true),
            Inspection::Done(answer) => {
                // Invalidation also declines, but only a witnessed tag
                // can be reused for later suffixes of the same map.
                if answer.writes == u64::MAX || answer.writes != crate::MAP_WRITES.get() {
                    return Some(true);
                }
                if answer.decline {
                    self.tag = Some((Rc::downgrade(root), crate::SYNTAX_WRITES.get()));
                } else if let Some(tail) = answer.tail.take() {
                    self.clean_tail = Some((tail, answer.writes));
                }
                Some(answer.decline)
            }
            Inspection::Start => unreachable!(),
        }
    }
}

pub(super) struct Scan {
    pub(super) reused_tail: bool,
    next: Option<Rc<Pair>>,
    pending: Vec<Rc<Pair>>,
    seen: HashSet<*const Pair>,
    writes: u64,
    tail: Option<std::rc::Weak<Pair>>,
}

impl Scan {
    fn start(root: &Rc<Pair>) -> Inspection {
        let mut scan = Box::new(Self {
            reused_tail: false,
            next: Some(root.clone()),
            pending: Vec::new(),
            seen: HashSet::new(),
            writes: crate::MAP_WRITES.get(),
            tail: None,
        });
        match scan.advance() {
            Some(found) => Inspection::Done(found),
            None => Inspection::Pending(scan),
        }
    }

    pub(super) fn advance(&mut self) -> Option<Decision> {
        self.batch().map(|decline| Decision {
            decline,
            writes: self.writes,
            tail: self.tail.take(),
        })
    }

    fn batch(&mut self) -> Option<bool> {
        // A write through any alias invalidates both the frontier and
        // visited identities. Decline once rather than restart forever.
        if self.writes == u64::MAX || self.writes != crate::MAP_WRITES.get() {
            return Some(true);
        }
        for _ in 0..256 {
            let Some(pair) = self.next.take().or_else(|| self.pending.pop()) else {
                return Some(false);
            };
            // The original operands remain live. Only joins and cycle
            // entries have owners beyond the incoming edge and cursor.
            if Rc::strong_count(&pair) > 2 && !self.seen.insert(Rc::as_ptr(&pair)) {
                continue;
            }
            watch(&pair);
            let (head, tail) = &*pair.borrow();
            if matches!(head, Value::Symbol(s) if s.as_ref() == "lit") && compact_tag(tail, watch) {
                return Some(true);
            }
            if let Value::Pair(child) = head {
                self.pending.push(child.clone());
            }
            if let Value::Pair(child) = tail {
                self.next = Some(child.clone());
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_scan_rechecks_the_prefix_and_invalidates_shared_tails() {
        fn inspect(plan: &mut MapCompact, callback: Value) -> (bool, usize) {
            let args = list([callback, list([symbol("row")])]);
            plan.dispatch = Some((args.clone(), Inspection::Start));
            assert!(plan.check(&args));
            let Some((_, Inspection::Pending(mut scan))) = plan.dispatch.take() else {
                panic!("expected a suspended inspection");
            };
            let mut batches = 0;
            loop {
                batches += 1;
                if let Some(answer) = scan.advance() {
                    plan.dispatch = Some((args.clone(), Inspection::Done(answer)));
                    let decline = plan.check(&args);
                    plan.dispatch = None;
                    return (decline, batches);
                }
            }
        }

        let end = list([symbol("old")]);
        let tail = Value::list(std::iter::repeat_n(symbol("x"), 768), end.clone());
        let prefix = |head| {
            Value::pair(
                head,
                Value::list(std::iter::repeat_n(symbol("y"), 255), tail.clone()),
            )
        };
        let tag = list([symbol("lit"), symbol("num"), symbol("foreign")]);
        let mut plan = MapCompact::default();
        assert_eq!(inspect(&mut plan, prefix(Value::Nil)), (false, 4));
        let warm = if super::super::super::planner::enabled() {
            1
        } else {
            4
        };
        assert_eq!(inspect(&mut plan, prefix(Value::Nil)), (false, warm));
        assert!(inspect(&mut plan, prefix(tag.clone())).0);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        // A peer can edit the skipped suffix after the hit and before
        // the next turn. Do not let that suspended check publish a result.
        {
            let args = list([prefix(Value::Nil), list([symbol("row")])]);
            plan.dispatch = Some((args.clone(), Inspection::Start));
            assert!(plan.check(&args));
            let Some((_, Inspection::Pending(mut scan))) = plan.dispatch.take() else {
                panic!("expected a suspended inspection");
            };
            assert_eq!(scan.reused_tail, super::super::super::planner::enabled());
            assert_eq!(scan.next.is_none(), scan.reused_tail);
            peer.runtime_call("xar", vec![end.clone(), tag]).unwrap();
            let invalidated = scan.advance().unwrap();
            assert!(invalidated.decline);
            plan.dispatch = Some((args.clone(), Inspection::Done(invalidated)));
            assert!(plan.check(&args));
            plan.dispatch = None;
        }
        assert!(inspect(&mut plan, prefix(Value::Nil)).0);
        peer.runtime_call("xar", vec![end, symbol("clean")])
            .unwrap();
        assert_eq!(inspect(&mut plan, prefix(Value::Nil)), (false, 4));
        drop(tail);
        if let Some((weak, _)) = &plan.clean_tail {
            assert!(weak.upgrade().is_none());
        }
    }

    #[test]
    fn map_scan_reuses_only_a_live_scheduled_tag() {
        let tag = list([symbol("foreign")]);
        let callback = Value::list(
            std::iter::repeat_n(symbol("x"), 300),
            Value::pair(symbol("lit"), Value::pair(symbol("num"), tag.clone())),
        );
        let args = list([callback, list([symbol("row")])]);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let mut plan = MapCompact::default();
        let start = || Some((args.clone(), Inspection::Start));
        plan.dispatch = start();
        assert!(plan.check(&args));
        let Some((_, Inspection::Pending(mut scan))) = plan.dispatch.take() else {
            panic!()
        };
        plan.dispatch = Some((args.clone(), Inspection::Done(scan.advance().unwrap())));
        assert!(plan.check(&args));
        plan.dispatch = start();
        assert!(plan.check(&args));
        assert!(matches!(plan.dispatch, Some((_, Inspection::Start))));

        peer.runtime_call("xar", vec![tag.clone(), symbol("ordinary")])
            .unwrap();
        assert!(plan.check(&args));
        let Some((_, Inspection::Pending(mut scan))) = plan.dispatch.take() else {
            panic!()
        };
        let done = scan.advance().unwrap();
        assert!(!done.decline);
        peer.runtime_call("xar", vec![tag, symbol("changed")])
            .unwrap();
        plan.dispatch = Some((args.clone(), Inspection::Done(done)));
        assert!(plan.check(&args));
        plan.dispatch = start();
        assert!(plan.check(&args));
        let Some((_, Inspection::Pending(mut scan))) = plan.dispatch.take() else {
            panic!()
        };
        plan.dispatch = Some((args.clone(), Inspection::Done(scan.advance().unwrap())));
        assert!(!plan.check(&args));
    }

    #[test]
    fn map_scan_rejects_a_peer_edit_to_a_lookahead_cell() {
        // The first batch ends on lit. Its two lookahead cells have
        // already contributed to the decision but have not been visited.
        let tag = list([symbol("ordinary")]);
        let prefix = Value::list(
            std::iter::repeat_n(symbol("x"), 255),
            Value::pair(symbol("lit"), Value::pair(symbol("num"), tag.clone())),
        );
        let Value::Pair(root) = &prefix else {
            unreachable!()
        };
        let Inspection::Pending(mut scan) = Scan::start(root) else {
            panic!()
        };
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![tag, symbol("foreign")])
            .unwrap();
        assert!(scan.advance().unwrap().decline);
        assert!(contains_compact_candidate_for_full_traversal(&prefix));
    }

    #[test]
    fn map_scan_handles_cycles_and_a_late_tag_without_shared_marks() {
        for tagged in [false, true] {
            let end = list([Value::Nil]);
            let prefix = Value::list(std::iter::repeat_n(symbol("x"), 511), end.clone());
            let (Value::Pair(root), Value::Pair(last)) = (&prefix, &end) else {
                panic!()
            };
            last.borrow_mut().1 = prefix.clone();
            if tagged {
                last.borrow_mut().0 = list([symbol("lit"), symbol("num"), symbol("foreign")]);
            }
            let Inspection::Pending(mut scan) = Scan::start(root) else {
                panic!()
            };
            assert!(!root.compact_seen.get());
            assert_eq!(
                contains_compact_candidate_for_full_traversal(&prefix),
                tagged
            );
            assert!(scan.advance().is_none());
            assert_eq!(scan.advance().unwrap().decline, tagged);
            last.borrow_mut().1 = Value::Nil;
        }
    }
}
