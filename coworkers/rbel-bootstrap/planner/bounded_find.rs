//! Additional row patterns and short-circuit guards for the existing scan.
use super::super::{base::fields, Value};
use std::rc::Rc;
use std::sync::OnceLock;

pub(crate) fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    super::enabled() && *ENABLED.get_or_init(|| std::env::var("RBEL_GUARDED_FIND").as_deref() != Ok("0"))
}

// A rest binding can shadow an operator or capture just like a field.
// Include it in the name checks, but never use it as a version column.
// The scan still requires exactly the fixed fields, so the rest is nil.
pub(crate) fn pattern(mut row: Value) -> Option<(Vec<Value>, usize)> {
    let mut names = Vec::new();
    while let Value::Pair(cell) = row {
        if names.len() == 16 { return None; }
        let pair = cell.borrow();
        names.push(pair.0.clone());
        row = pair.1.clone();
    }
    let width = names.len();
    if width < 2 { return None; }
    match row {
        Value::Nil => (),
        Value::Symbol(_) if enabled() => names.push(row),
        _ => return None,
    }
    Some((names, width))
}

// The caller must prove both the live negation and the nil capture.
// Never inspect or evaluate the other arm.
pub(crate) fn negated_flag(test: &Value) -> Option<(Rc<str>, Rc<str>)> {
    let [Value::Symbol(or), first, _] = fields(test)? else { return None };
    let [Value::Symbol(op), Value::Symbol(flag)] = fields(&first)? else { return None };
    (or.as_ref() == "or" && matches!(op.as_ref(), "not" | "no" | "bel/no")).then_some((op, flag))
}
