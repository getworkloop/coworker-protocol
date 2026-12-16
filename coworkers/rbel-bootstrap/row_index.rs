//! A single bounded index per evaluator. Keep only weak references to
//! source rows. Every pair read to establish membership is watched.
use super::*;
use std::rc::Weak;

#[derive(Hash, PartialEq, Eq)]
enum Token {
    Cons,
    Nil,
    Symbol(Rc<str>),
    Unary(usize),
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

type Entries = HashMap<Vec<Token>, Vec<Weak<crate::Pair>>>;

struct Prefix {
    entries: Entries,
    rest: Option<Weak<crate::Pair>>,
}

#[derive(Default)]
pub(super) struct Index {
    root: Weak<crate::Pair>,
    width: usize,
    revision: u64,
    pub(super) policy: planner::RepeatedSearch,
    entries: Option<Prefix>,
}

impl Index {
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
        if self.policy.should_build() {
            self.entries = build(rows, width, guard, lengths);
            if self.entries.is_some() {
                if let Some(mut stats) = planner_stats::collect() {
                    stats.row_builds += 1;
                }
            }
        }
        let prefix = self.entries.as_ref()?;
        let k = tokens(key, lengths)?;
        if let Some(mut stats) = planner_stats::collect() {
            stats.row_probes += 1;
        }
        // A prefix miss (or a rejected version) must still search live rows.
        let mut selected = match &prefix.rest {
            Some(rest) => Value::Pair(rest.upgrade()?),
            None => Value::Nil,
        };
        if let Some(bucket) = prefix.entries.get(&k) {
            for row in bucket.iter().rev() {
                selected = Value::pair(Value::Pair(row.upgrade()?), selected);
            }
        }
        Some(selected)
    }
}

fn build(
    rows: &Value,
    width: usize,
    guard: &character_guard::CharacterGuard,
    lengths: &mut base::UnaryLengths,
) -> Option<Prefix> {
    let mut entries = Entries::new();
    let mut cursor = rows.clone();
    for _ in 0..512 {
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
        let k = tokens(&head.borrow().0, lengths)?;
        entries.entry(k).or_default().push(Rc::downgrade(head));
        cursor = next;
    }
    let rest = match &cursor {
        Value::Nil => None,
        Value::Pair(next) => {
            // Decline cycles within the prefix without retaining a visited set.
            let mut check = rows.clone();
            for _ in 0..512 {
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
    Some(Prefix { entries, rest })
}

#[cfg(test)]
mod tests {
    use super::*;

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
