//! Bounded indexes per evaluator. Keep only weak references to
//! source rows. Every pair read to establish membership is watched.
use super::*;
use std::rc::Weak;

#[derive(Hash, PartialEq, Eq)]
enum Token {
    Cons,
    Nil,
    Symbol(Rc<str>),
    Unary(usize),
    Ordinal(usize),
}

fn watch(cell: &crate::Pair) {
    cell.character_watch
        .set(cell.character_watch.get() | crate::UNARY_WATCH);
}

// Admit only keys for which scan_equal is total. Unary tails have their
// own bounded traversal and share the same mutation clock.
fn tokens(value: &Value, lengths: &mut base::UnaryLengths) -> Option<Vec<Token>> {
    fn walk(
        v: &Value,
        out: &mut Vec<Token>,
        lengths: &mut base::UnaryLengths,
        depth: usize,
    ) -> Option<()> {
        if depth == 0 || out.len() >= 128 {
            return None;
        }
        match v {
            Value::Nil => out.push(Token::Nil),
            Value::Symbol(s) if !matches!(s.as_ref(), "foreign" | "nil") => {
                out.push(Token::Symbol(s.clone()))
            }
            Value::Pair(p) => {
                watch(p);
                let pair = p.borrow();
                if matches!(&pair.0, Value::Symbol(s) if s.as_ref()=="t") {
                    out.push(Token::Unary(lengths.length(p)?));
                } else {
                    out.push(Token::Cons);
                    walk(&pair.0, out, lengths, depth - 1)?;
                    walk(&pair.1, out, lengths, depth - 1)?;
                }
            }
            _ => return None,
        }
        Some(())
    }
    let mut out = Vec::new();
    walk(value, &mut out, lengths, 24)?;
    Some(out)
}

// Index (symbol symbol ordinal) and (symbol symbol (symbol ordinal))
// together. A per-reader position must not end the prefix for all later
// messages. Watch the nested key cells as well as the numeric payload.
fn ordinal_key(value: &Value, lengths: &mut base::UnaryLengths) -> Option<Vec<Token>> {
    fn parts<const N: usize>(value: &Value) -> Option<[Value; N]> {
        let fields = base::fields(value)?;
        let mut tail = value.clone();
        for _ in 0..N {
            let Value::Pair(cell) = tail else { return None };
            watch(&cell);
            tail = cell.borrow().1.clone();
        }
        Some(fields)
    }
    fn unit(v: &Value) -> Option<()> {
        let [t] = parts(v)?;
        identical(&t, &symbol("t")).then_some(())
    }
    let [Value::Symbol(a), Value::Symbol(b), number] = parts(value)? else { return None };
    let (owner, number) = match parts(&number) {
        Some([Value::Symbol(owner), n]) if owner.as_ref() != "t" => (Some(owner), n),
        _ => (None, number),
    };
    let n = if let Some([lit, num, real, imag]) = parts(&number) {
        let [sign, numerator, denominator] = parts(&real)?;
        let [plus, Value::Nil, one] = parts(&imag)? else { return None };
        if !identical(&lit, &symbol("lit")) || !identical(&num, &symbol("num"))
            || !identical(&sign, &symbol("+")) || !identical(&plus, &symbol("+")) {
            return None;
        }
        unit(&one)?;
        unit(&denominator)?;
        match numerator {
            Value::Pair(cell) => lengths.length(&cell)?,
            Value::Nil => 0,
            _ => return None,
        }
    } else {
        let [_, _, _, _, descriptor] = parts(&number)?;
        let [_, mut text] = parts(&descriptor)?;
        for _ in 0..20 {
            let Value::Pair(cell) = text else { break };
            watch(&cell);
            text = cell.borrow().1.clone();
        }
        if !matches!(text, Value::Nil) { return None; }
        base::compact_integer_text(&number)?.parse::<usize>().ok()?
    };
    Some(match owner {
        Some(owner) => vec![Token::Symbol(a), Token::Symbol(b), Token::Symbol(owner), Token::Ordinal(n)],
        None => vec![Token::Symbol(a), Token::Symbol(b), Token::Ordinal(n)],
    })
}

type Candidate = (usize, Weak<crate::Pair>);
type Entries = HashMap<Vec<Token>, Vec<Candidate>>;

// An unfamiliar key may compare equal. Keep it in every candidate stream,
// in log order. Limit the cost of rebuilding these streams on each probe.
const RESIDUAL_LIMIT: usize = 128;

const BLOCK: usize = 512;
// Ordinal keys use at most four tokens.
const ORDINAL_LIMIT: usize = 16 * 1024;

struct Prefix {
    entries: Entries,
    residual: Vec<Candidate>,
    ordinal: bool,
    rest: Option<Weak<crate::Pair>>,
}

#[derive(Default)]
pub(super) struct Index {
    root: Weak<crate::Pair>,
    width: usize,
    revision: u64,
    pub(super) policy: planner::RepeatedSearch,
    ordinal_pending: bool,
    entries: Option<Prefix>,
    extension: planner::RepeatedSearch,
}

impl Index {
    pub(super) fn record_probe(&mut self, cells: usize) {
        // A one-cell hit gives no evidence of expensive tail walks.
        if cells > 1 {
            self.extension.record_scan(cells - 1);
        }
    }

    pub(super) fn select(
        &mut self,
        rows: &Value,
        width: usize,
        key: &Value,
        guard: &character_guard::CharacterGuard,
        lengths: &mut base::UnaryLengths,
    ) -> Option<Value> {
        let Value::Pair(root) = rows else { return None };
        let revision = crate::UNARY_WRITES.get();
        if revision == u64::MAX {
            return None;
        }
        if revision != self.revision
            || self.width != width
            || self.root.as_ptr() != Rc::as_ptr(root)
        {
            *self = Self {
                root: Rc::downgrade(root),
                width,
                revision,
                ..Self::default()
            };
        }
        let initial = self.policy.should_build();
        // A symbolic lookup can reach the scan threshold first. A declined
        // generic prefix says nothing about the ordinal plan, which can
        // retain unfamiliar keys as residuals. Give each plan one attempt
        // per source revision, and only on a compatible probe.
        if initial || self.ordinal_pending {
            let ordinal = ordinal_key(key, lengths).is_some();
            if !initial && !ordinal { return None; }
            if ordinal {
                self.entries = build_prefix(rows, rows, ORDINAL_LIMIT, width, guard, lengths, true);
            }
            if initial && self.entries.is_none() {
                self.entries = build(rows, rows, BLOCK, width, guard, lengths);
            }
            self.ordinal_pending = !ordinal && self.entries.is_none();
            if self.entries.is_some() {
                if let Some(mut stats) = planner_stats::collect() {
                    stats.row_builds += 1;
                }
            }
        }
        let prefix = self.entries.as_mut()?;
        if let Some(rest) = &prefix.rest {
            if !prefix.ordinal && self.extension.should_build() {
                let tail = Value::Pair(rest.upgrade()?);
                // Validate the entire second block before changing the first.
                if let Some(extra) = build(&tail, rows, 2 * BLOCK, width, guard, lengths) {
                    for (key, bucket) in extra.entries {
                        prefix.entries.entry(key).or_default().extend(bucket);
                    }
                    prefix.rest = extra.rest;
                    if let Some(mut stats) = planner_stats::collect() {
                        stats.row_builds += 1;
                    }
                }
            }
        }
        let k = if prefix.ordinal { ordinal_key(key, lengths)? } else { tokens(key, lengths)? };
        if let Some(mut stats) = planner_stats::collect() {
            stats.row_probes += 1;
        }
        // A prefix miss (or a rejected version) must still search live rows.
        let mut selected = match &prefix.rest {
            Some(rest) => Value::Pair(rest.upgrade()?),
            None => Value::Nil,
        };
        // Merge from oldest to newest because we prepend. Ordinary (non-
        // ordinal) blocks never have residuals, even after extension.
        let hits = prefix.entries.get(&k).map(Vec::as_slice).unwrap_or_default();
        let mut other = prefix.residual.iter().rev().peekable();
        for (position, row) in hits.iter().rev() {
            while other.peek().is_some_and(|(at, _)| at > position) {
                let (_, candidate) = other.next()?;
                selected = Value::pair(Value::Pair(candidate.upgrade()?), selected);
            }
            selected = Value::pair(Value::Pair(row.upgrade()?), selected);
        }
        for (_, row) in other {
            selected = Value::pair(Value::Pair(row.upgrade()?), selected);
        }
        Some(selected)
    }
}

fn build(
    rows: &Value,
    origin: &Value,
    covered: usize,
    width: usize,
    guard: &character_guard::CharacterGuard,
    lengths: &mut base::UnaryLengths,
) -> Option<Prefix> {
    build_prefix(rows, origin, covered, width, guard, lengths, false)
}

fn build_prefix(
    rows: &Value,
    origin: &Value,
    covered: usize,
    width: usize,
    guard: &character_guard::CharacterGuard,
    lengths: &mut base::UnaryLengths,
    ordinal: bool,
) -> Option<Prefix> {
    let mut entries = Entries::new();
    let mut cursor = rows.clone();
    let mut indexed = 0;
    let mut residual = Vec::new();
    for _ in 0..(if ordinal { covered } else { BLOCK }) {
        if matches!(cursor, Value::Nil) {
            break;
        }
        let Value::Pair(link) = &cursor else {
            return None;
        };
        watch(link);
        let (row, next) = link.borrow().clone();
        if guard.is_table(&cursor) || guard.is_table(&row) {
            return None;
        }
        let Value::Pair(head) = &row else { return None };
        let mut tail = row.clone();
        for _ in 0..width {
            let Value::Pair(cell) = tail else { return None };
            watch(&cell);
            tail = cell.borrow().1.clone();
        }
        if !matches!(tail, Value::Nil) {
            return None;
        }
        let candidate = (indexed, Rc::downgrade(head));
        let key = if ordinal {
            ordinal_key(&head.borrow().0, lengths)
        } else {
            Some(tokens(&head.borrow().0, lengths)?)
        };
        match key {
            Some(k) => entries.entry(k).or_default().push(candidate),
            None if residual.len() < RESIDUAL_LIMIT => residual.push(candidate),
            None => break,
        }
        indexed += 1;
        cursor = next;
    }
    let rest = match &cursor {
        Value::Nil => None,
        Value::Pair(next) => {
            // Decline cycles within the prefix without retaining a visited set.
            let mut check = origin.clone();
            for _ in 0..if ordinal { indexed } else { covered } {
                let Value::Pair(link) = check else { return None };
                if Rc::ptr_eq(&link, next) {
                    return None;
                }
                check = link.borrow().1.clone();
            }
            Some(Rc::downgrade(next))
        }
        _ => return None,
    };
    if entries.is_empty() { return None; }
    Some(Prefix { entries, residual, rest, ordinal })
}

// Default get on short tuples of symbols and text. Only cache a fully
// validated proper list. Watch every spine, row head, tuple and text cell,
// leaving payloads live and returning the original first matching row.
#[derive(Hash, Eq, PartialEq)]
enum Part {
    Name(Rc<str>),
    Text(String),
}
pub(super) const STORED_TEXT_LIMIT: usize = 256;
type Tuples = HashMap<Vec<Part>, Weak<crate::Pair>>;

#[derive(Default)]
pub(super) struct TupleIndex {
    root: Weak<crate::Pair>,
    revision: u64,
    policy: planner::RepeatedSearch,
    entries: Option<Tuples>,
}

impl TupleIndex {
    fn key(mut cursor: Value, guard: &character_guard::CharacterGuard, stored: bool) -> Option<Vec<Part>> {
        let mut parts = Vec::new();
        while let Value::Pair(link) = &cursor {
            if parts.len() == 4 || guard.is_table(&cursor) { return None; }
            if stored { watch(link); }
            let (item, next) = link.borrow().clone();
            parts.push(match item {
                Value::Symbol(s) if !matches!(s.as_ref(), "lit" | "t") => Part::Name(s),
                Value::Pair(_) => {
                    let mut text = item;
                    let mut value = String::new();
                    let mut left = STORED_TEXT_LIMIT;
                    while let Value::Pair(cell) = &text {
                        left = left.checked_sub(1)?;
                        if guard.is_table(&text) { return None; }
                        if stored { watch(cell); }
                        let Value::Character(c) = cell.borrow().0 else { return None };
                        value.push(c);
                        let rest = cell.borrow().1.clone();
                        text = rest;
                    }
                    if !matches!(text, Value::Nil) { return None; }
                    Part::Text(value)
                }
                _ => return None,
            });
            cursor = next;
        }
        (parts.len() >= 2 && matches!(cursor, Value::Nil)).then_some(parts)
    }

    fn build(mut cursor: Value, guard: &character_guard::CharacterGuard) -> Option<Tuples> {
        let mut entries = Tuples::new();
        let mut spine = closure_regions::Spine::default();
        let mut left = 4096usize;
        while let Value::Pair(link) = &cursor {
            left = left.checked_sub(1)?;
            spine.advance(link)?;
            if guard.is_table(&cursor) { return None; }
            watch(link);
            let (row, next) = link.borrow().clone();
            if guard.is_table(&row) { return None; }
            let Value::Pair(head) = row else { return None };
            watch(&head);
            let key = Self::key(head.borrow().0.clone(), guard, true)?;
            entries.entry(key).or_insert_with(|| Rc::downgrade(&head));
            cursor = next;
        }
        matches!(cursor, Value::Nil).then_some(entries)
    }

    pub(super) fn lookup(&mut self, key: &Value, rows: &Value, guard: &character_guard::CharacterGuard) -> Option<Value> {
        let Value::Pair(root) = rows else { return None };
        let revision = crate::UNARY_WRITES.get();
        if revision == u64::MAX { return None; }
        if self.revision != revision || self.root.as_ptr() != Rc::as_ptr(root) {
            *self = Self { root: Rc::downgrade(root), revision, ..Self::default() };
        }
        if self.policy.should_build() {
            self.entries = Self::build(rows.clone(), guard);
        }
        let entries = self.entries.as_ref()?;
        let key = Self::key(key.clone(), guard, false)?;
        Some(list([match entries.get(&key) {
            Some(row) => Value::Pair(row.upgrade()?),
            None => Value::Nil,
        }]))
    }

    pub(super) fn scanned(&mut self, count: usize) {
        self.policy.record_scan(count);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ordinal_keys_decline_malformed_negative_and_cyclic_values() {
        let mut lengths = base::UnaryLengths::default();
        let mut try_key = |number| {
            let key = list([symbol("g"), symbol("k"), number]);
            ordinal_key(&key, &mut lengths)
        };
        let compact = |digits| list([symbol("lit"), symbol("num"), symbol("foreign"),
            symbol("integer"), list([symbol("foreign-integer"), digits])]);
        assert!(try_key(crate::eval::integer_value(-1)).is_none());
        assert!(try_key(compact(crate::eval::text_value("010"))).is_none());
        assert!(try_key(compact(crate::eval::text_value("18446744073709551616"))).is_none());
        let cycle = crate::eval::text_value("1");
        let Value::Pair(link) = &cycle else { unreachable!() };
        link.borrow_mut().1 = cycle.clone();
        assert!(try_key(compact(cycle.clone())).is_none());
        link.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn nested_ordinals_keep_the_prefix_and_track_reader_edits() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let key = |id| list([symbol("graph"), symbol("kind"), id]);
        let number = crate::eval::integer_value(42);
        let compact = list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
                            list([symbol("foreign-integer"), crate::eval::text_value("42")])]);
        let nested = list([symbol("reader"), compact]);
        let wanted = key(list([symbol("reader"), number.clone()]));
        let other = key(list([symbol("other"), number.clone()]));
        let plain = key(number);
        let a = list([key(nested.clone()), symbol("new")]);
        let b = list([other.clone(), symbol("different")]);
        let c = list([plain.clone(), symbol("message")]);
        let d = list([wanted.clone(), symbol("old")]);
        let rows = list([a.clone(), b.clone(), c.clone(), d.clone()]);
        index.select(&rows, 2, &plain, guard, &mut lengths);
        index.policy.record_scan(128);
        index.policy.record_scan(128);
        let mut probe = |k| index.select(&rows, 2, k, guard, &mut lengths);
        let [first, last] = base::fields(&probe(&wanted).unwrap()).unwrap();
        assert!(identical(&first, &a) && identical(&last, &d));
        for (k, row) in [(&other, &b), (&plain, &c)] {
            let [only] = base::fields(&probe(k).unwrap()).unwrap();
            assert!(identical(&only, row));
        }
        let Value::Pair(cell) = nested else { unreachable!() };
        cell.borrow_mut().0 = symbol("other");
        assert!(probe(&wanted).is_none());
    }

    #[test]
    fn mixed_ordinal_rows_are_ordered_and_invalidate_on_digit_mutation() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let key = |number| list([symbol("graph"), symbol("item"), number]);
        let digits = crate::eval::text_value("1000");
        let compact = list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
                            list([symbol("foreign-integer"), digits.clone()])]);
        let wanted = key(crate::eval::integer_value(1000));
        let first = list([key(compact), symbol("new")]);
        let last = list([wanted.clone(), symbol("old")]);
        let filler = list([key(crate::eval::integer_value(2)), symbol("other")]);
        let resource = list([symbol("resource"), symbol("initial")]);
        let rows = Value::list(std::iter::once(first.clone()).chain(
            std::iter::repeat(filler).take(2 * BLOCK)), list([last.clone(), resource.clone()]));
        index.select(&rows, 2, &wanted, guard, &mut lengths);
        index.policy.record_scan(1024);
        index.policy.record_scan(1024);
        let hits = index.select(&rows, 2, &wanted, guard, &mut lengths).unwrap();
        let [a,b,tail] = base::fields(&hits).unwrap();
        assert!(identical(&tail, &resource));
        assert!(index.select(&rows, 2, &symbol("resource"), guard, &mut lengths).is_none());
        assert!(identical(&first, &a) && identical(&last, &b));
        let Value::Pair(cell) = digits else { unreachable!() };
        cell.borrow_mut().0 = Value::Character('2');
        assert!(index.select(&rows, 2, &wanted, guard, &mut lengths).is_none());
    }

    #[test]
    fn tuple_index_keeps_first_match_and_invalidates_on_text_or_spine_edits() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut index = TupleIndex::default();
        let key = |text| list([symbol("owner"), text]);
        let name = text_value("one");
        let wanted = key(text_value("one"));
        let first = list([key(name.clone()), symbol("first")]);
        let second = list([wanted.clone(), symbol("second")]);
        let rows = list([first.clone(), second.clone()]);
        let probe = |index: &mut TupleIndex| {
            for _ in 0..2 {
                assert!(index.lookup(&wanted, &rows, guard).is_none());
                index.scanned(64);
            }
            let [found] = base::fields(&index.lookup(&wanted, &rows, guard).unwrap()).unwrap();
            found
        };
        assert!(identical(&probe(&mut index), &first));
        let Value::Pair(cell) = name else { unreachable!() };
        cell.borrow_mut().0 = Value::Character('O');
        assert!(identical(&probe(&mut index), &second));
        let Value::Pair(link) = &rows else { unreachable!() };
        link.borrow_mut().1 = Value::Nil;
        assert!(matches!(probe(&mut index), Value::Nil));
        assert!(TupleIndex::build(Value::pair(first.clone(), symbol("bad")), guard).is_none());
        assert!(TupleIndex::build(list([list([symbol("plain")])]), guard).is_none());
        link.borrow_mut().1 = rows.clone();
        assert!(TupleIndex::build(rows.clone(), guard).is_none());
        link.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn declined_generic_prefix_still_allows_an_ordinal_probe() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let key = |id| list([symbol("graph"), symbol("kind"), crate::eval::integer_value(id)]);
        let wanted = key(7);
        let row = list([wanted.clone(), symbol("value")]);
        let opaque = list([symbol("foreign"), symbol("opaque")]);
        let skip = list([key(1), symbol("other")]);
        let rows = list([skip, opaque.clone(), row.clone()]);
        let mut probe = |index: &mut Index, k| index.select(&rows, 2, k, guard, &mut lengths);
        let plain = symbol("initial");
        for _ in 0..2 {
            assert!(probe(&mut index, &plain).is_none());
            index.policy.record_scan(64);
        }
        assert!(probe(&mut index, &plain).is_none());
        assert!(index.ordinal_pending);
        assert!(probe(&mut index, &plain).is_none());
        let [a, b] = base::fields(&probe(&mut index, &wanted).unwrap()).unwrap();
        assert!(identical(&a, &opaque) && identical(&b, &row));
        assert!(!index.ordinal_pending);
        assert!(probe(&mut index, &plain).is_none());
        let Value::Pair(head) = &row else { unreachable!() };
        head.borrow_mut().0 = key(9);
        assert!(probe(&mut index, &wanted).is_none());
    }

    #[test]
    fn ordinal_probes_merge_unrecognized_keys_without_truncating_history() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let key = |id| list([symbol("graph"), symbol("kind"), crate::eval::integer_value(id)]);
        let wanted = key(7);
        let fresh = list([wanted.clone(), symbol("fresh")]);
        let old = list([wanted.clone(), symbol("old")]);
        let skip = list([key(1), symbol("skip")]);
        let opaque = list([symbol("resource"), symbol("opaque")]);
        let rows = list([opaque.clone(), fresh.clone(), opaque.clone(), skip,
                         old.clone(), opaque.clone()]);
        index.select(&rows, 2, &wanted, guard, &mut lengths);
        index.policy.record_scan(128);
        index.policy.record_scan(128);
        let selected = index.select(&rows, 2, &wanted, guard, &mut lengths).unwrap();
        let [a,b,c,d,f] = base::fields(&selected).unwrap();
        assert!(identical(&b, &fresh) && identical(&d, &old));
        assert!([a,c,f].iter().all(|r| identical(r, &opaque)));
        let miss = index.select(&rows, 2, &key(5), guard, &mut lengths).unwrap();
        assert!(base::fields::<3>(&miss).is_some());
        let Value::Pair(cell) = opaque else { unreachable!() };
        cell.borrow_mut().0 = wanted.clone();
        assert!(index.select(&rows, 2, &wanted, guard, &mut lengths).is_none());
    }

    #[test]
    fn extend_once_preserving_order_and_unindexed_rest() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let first = list([symbol("k"), symbol("new")]);
        let second = list([symbol("k"), symbol("old")]);
        let filler = list([symbol("other"), symbol("value")]);
        let block = |head, rest| Value::list(std::iter::once(head).chain(
            std::iter::repeat(filler.clone()).take(BLOCK - 1)), rest);
        let rest = list([filler.clone()]);
        let tail = block(second.clone(), rest.clone());
        let rows = block(first.clone(), tail.clone());
        let mut probe = |index: &mut Index, key| {
            index.select(&rows, 2, &symbol(key), guard, &mut lengths)
        };
        assert!(probe(&mut index, "missing").is_none());
        index.policy.record_scan(64);
        index.policy.record_scan(64);
        assert!(identical(&probe(&mut index, "missing").unwrap(), &tail));
        index.record_probe(512);
        assert!(identical(&probe(&mut index, "missing").unwrap(), &tail));
        index.record_probe(2);
        assert!(identical(&probe(&mut index, "missing").unwrap(), &rest));
        let selected = probe(&mut index, "k").unwrap();
        let [a, b, c] = base::fields(&selected).unwrap();
        assert!(identical(&a, &first) && identical(&b, &second) && identical(&c, &filler));
        let Value::Pair(cell) = &second else { unreachable!() };
        cell.borrow_mut().0 = symbol("changed");
        assert!(probe(&mut index, "k").is_none());
    }

    #[test]
    fn reject_second_block_that_loops_into_first() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let row = list([symbol("k"), symbol("v")]);
        let end = list([row.clone()]);
        let tail = Value::list(std::iter::repeat(row.clone()).take(BLOCK - 1), end.clone());
        let rows = Value::list(std::iter::repeat(row).take(BLOCK), tail.clone());
        let Value::Pair(link) = &end else { unreachable!() };
        link.borrow_mut().1 = rows.clone();
        assert!(build(&rows, &rows, BLOCK, 2, guard, &mut lengths).is_some());
        assert!(build(&tail, &rows, 2 * BLOCK, 2, guard, &mut lengths).is_none());
        link.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn prefix_preserves_live_tail() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let first = list([symbol("key"), symbol("new")]);
        let last = list([symbol("key"), symbol("old")]);
        let tail = list([last.clone()]);
        let filler = list([symbol("other"), symbol("value")]);
        let rows = Value::list(std::iter::once(first.clone()).chain(
            std::iter::repeat(filler).take(511)), tail.clone());
        index.select(&rows, 2, &symbol("key"), guard, &mut lengths);
        index.policy.record_scan(64);
        index.policy.record_scan(64);
        let selected = index.select(&rows, 2, &symbol("key"), guard, &mut lengths).unwrap();
        let [a,b] = base::fields(&selected).unwrap();
        assert!(identical(&a, &first) && identical(&b, &last));
        let miss = index.select(&rows, 2, &symbol("missing"), guard, &mut lengths).unwrap();
        assert!(identical(&miss, &tail));
        let Value::Pair(cell) = &tail else { unreachable!() };
        cell.borrow_mut().0 = list([symbol("missing"), symbol("changed")]);
        let hit = index.select(&rows, 2, &symbol("missing"), guard, &mut lengths).unwrap();
        assert!(identical(&hit, &tail));
        let Value::Pair(link) = &rows else { unreachable!() };
        link.borrow_mut().1 = Value::Nil;
        assert!(index.select(&rows, 2, &symbol("key"), guard, &mut lengths).is_none());
    }

    #[test]
    fn ordered_rows_follow_nested_edits() {
        let e = Evaluator::for_stdin_document().unwrap();
        let guard = e.character_guard.as_ref().unwrap();
        let mut lengths = base::UnaryLengths::default();
        let mut index = Index::default();
        let key = list([symbol("x"), crate::eval::integer_value(12)]);
        let same = list([symbol("x"), crate::eval::integer_value(12)]);
        let first = list([key.clone(), symbol("first")]);
        let second = list([same.clone(), symbol("second")]);
        let rows = list([first.clone(), second.clone()]);
        let mut select = || {
            let result = index.select(&rows, 2, &same, guard, &mut lengths);
            if result.is_none() {
                index.policy.record_scan(2);
            }
            result
        };
        for _ in 0..64 {
            assert!(select().is_none());
        }
        let [a, b] = base::fields(&select().unwrap()).unwrap();
        assert!(identical(&first, &a) && identical(&second, &b));
        let Value::Pair(cell) = key else {
            unreachable!()
        };
        cell.borrow_mut().0 = symbol("y");
        for _ in 0..64 {
            assert!(select().is_none());
        }
        let [b] = base::fields(&select().unwrap()).unwrap();
        assert!(identical(&second, &b));
        let Value::Pair(link) = &rows else {
            unreachable!()
        };
        link.borrow_mut().1 = rows.clone();
        for _ in 0..68 {
            assert!(select().is_none());
        }
        link.borrow_mut().1 = Value::Nil;
    }
}
