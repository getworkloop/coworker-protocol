// Common report data: proper lists, strings, simple names and integers.
// Keep first-visit order for Bel's #n= labels. Shared tails, cycles,
// unusual spellings and other literal forms stay with the Bel printer.
use super::{integer, Value};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

type Key = *const super::super::Pair;
#[derive(Default)]
struct Writer {
    text: String,
    cells: HashSet<Key>,
    starts: HashMap<Key, usize>,
    completed: HashSet<Key>,
    references: Vec<(usize, usize)>,
}

fn bounded(value: &Value, budget: &mut usize, depth: usize) -> bool {
    if let Value::Pair(p) = value {
        if depth == 0 || *budget == 0 { return false; }
        *budget -= 1;
        let (a, b) = &*p.borrow();
        bounded(a, budget, depth - 1) && bounded(b, budget, depth - 1)
    } else { true }
}

impl Writer {
    fn item(&mut self, value: &Value, depth: usize) -> Option<()> {
        if depth == 0 { return None; }
        match value {
            Value::Nil => self.text.push_str("nil"),
            Value::Symbol(name) if name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_/".contains(&c))
                => self.text.push_str(name),
            Value::Pair(p) => {
                let start = Rc::as_ptr(p);
                if let Some(&offset) = self.starts.get(&start) {
                    if !self.completed.contains(&start) { return None; }
                    self.references.push((offset, self.text.len()));
                    self.text.push('#');
                    return Some(());
                }
                if matches!(&p.borrow().0, Value::Symbol(s) if &**s == "lit") {
                    if !bounded(value, &mut 512, 256) { return None; }
                    self.text.push_str(&integer(value)?.to_string());
                    return Some(());
                }
                self.starts.insert(start, self.text.len());
                let string = matches!(p.borrow().0, Value::Character(_));
                self.text.push(if string { '"' } else { '(' });
                let mut rest = value.clone();
                while let Value::Pair(cell) = rest {
                    let key = Rc::as_ptr(&cell);
                    if !self.cells.insert(key) { return None; }
                    let (head, tail) = &*cell.borrow();
                    if string {
                        let Value::Character(c) = head else { return None };
                        if matches!(*c, '"' | '\\') { self.text.push('\\'); }
                        self.text.push(*c);
                    } else {
                        if key != start { self.text.push(' '); }
                        self.item(head, depth - 1)?;
                    }
                    rest = tail.clone();
                }
                if !matches!(rest, Value::Nil) { return None; }
                self.text.push(if string { '"' } else { ')' });
                self.completed.insert(start);
            }
            _ => return None,
        }
        Some(())
    }
}

pub(super) fn render(value: &Value) -> Option<String> {
    // A single large integer exceeds the Bel printer's short numeric scan.
    // Check its canonical spine iteratively, including cycle detection.
    #[cfg(rbel_startup_images)]
    if super::planner::enabled() && !super::base::function_observer::active() {
        use super::base::aot::{negative_integer, whole_length};
        let number = whole_length(value, usize::MAX).map(|n| n as i128)
            .or_else(|| negative_integer(value));
        if let Some(n) = number.filter(|n| n.abs() > 1024) { return Some(n.to_string()); }
    }
    let mut w = Writer::default();
    w.item(value, 64)?;
    if w.cells.len() < 256 { return None; }
    if w.references.is_empty() { return Some(w.text); }
    let mut starts: Vec<_> = w.references.iter().map(|&(start, _)| start).collect();
    starts.sort_unstable();
    starts.dedup();
    let mut inserts: Vec<_> = starts.iter().enumerate()
        .map(|(n, &pos)| (pos, format!("#{}=", n + 1))).collect();
    for (start, pos) in w.references {
        inserts.push((pos + 1, (starts.binary_search(&start).ok()? + 1).to_string()));
    }
    inserts.sort_by_key(|row| row.0);
    let mut result = String::new();
    let mut last = 0;
    for (pos, label) in inserts {
        result.push_str(&w.text[last..pos]);
        result.push_str(&label);
        last = pos;
    }
    result.push_str(&w.text[last..]);
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::{integer_value, list, symbol, text_value};

    #[test]
    fn report_labels_follow_first_visit_even_when_later_values_repeat_first() {
        let long = "é".repeat(300);
        let a = text_value(&long);
        let b = list([symbol("room_name"), integer_value(-2), text_value("a\"b\\c")]);
        let report = list([a.clone(), b.clone(), b, a]);
        assert_eq!(render(&report).unwrap(),
            format!("(#1=\"{long}\" #2=(room_name -2 \"a\\\"b\\\\c\") #2 #1)"));
    }

    #[test]
    fn decline_cycles_and_shared_tails_in_large_reports() {
        let tail = text_value(&"x".repeat(300));
        let text = Value::pair(Value::Character('a'), tail.clone());
        assert!(render(&list([text, tail.clone()])).is_none());
        let cycle = list([symbol("item")]);
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        assert!(render(&list([tail, cycle.clone()])).is_none());
        cell.borrow_mut().1 = Value::Nil;
    }
}
