//! Disposable counts-only instrumentation. No per-step clocks.
use std::{cell::RefCell, collections::{BTreeMap, HashMap}, rc::Rc};
use super::{eval::Closure, Value};

struct Counts {
    steps: [u64; 5],
    pairs: u64,
    identities: HashMap<usize, Vec<String>>,
    entries: BTreeMap<String, u64>,
    routes: BTreeMap<String, u64>,
    // Keep snapshots alive so their addresses cannot be reused during this phase.
    _roots: Vec<Rc<Closure>>,
}
thread_local! {
    static ACTIVE: RefCell<Option<Counts>> = const { RefCell::new(None) };
    static ENTER_NUMBER: RefCell<u64> = const { RefCell::new(0) };
}
pub(crate) fn begin<'a>(globals: impl Iterator<Item = (&'a Rc<str>, &'a Value)>) {
    // The unchanged driver submits load first, then the two moves. Do not count load.
    let armed = ENTER_NUMBER.with(|n| {
        *n.borrow_mut() += 1;
        matches!(*n.borrow(), 2 | 3)
    });
    if !armed { return; }
    let mut counts = Counts {
        steps: [0; 5], pairs: 0, identities: HashMap::new(),
        entries: BTreeMap::new(), routes: BTreeMap::new(), _roots: Vec::new(),
    };
    for (name, value) in globals {
        if let Value::Closure(closure) = value {
            counts.identities.entry(Rc::as_ptr(closure) as usize)
                .or_default().push(name.to_string());
            counts._roots.push(closure.clone());
        }
    }
    for names in counts.identities.values_mut() { names.sort(); }
    ACTIVE.with(|slot| *slot.borrow_mut() = Some(counts));
}
pub(crate) fn step(kind: usize) {
    ACTIVE.with(|slot| {
        if let Some(counts) = slot.borrow_mut().as_mut() { counts.steps[kind] += 1; }
    });
}
pub(crate) fn pair() {
    ACTIVE.with(|slot| {
        if let Some(counts) = slot.borrow_mut().as_mut() { counts.pairs += 1; }
    });
}
fn identity(counts: &Counts, closure: &Rc<Closure>) -> String {
    counts.identities.get(&(Rc::as_ptr(closure) as usize))
        .map(|names| names.join("|")).unwrap_or_else(|| "<unknown-private-closure>".into())
}
pub(crate) fn closure(closure: &Rc<Closure>) {
    ACTIVE.with(|slot| {
        if let Some(counts) = slot.borrow_mut().as_mut() {
            let name = identity(counts, closure);
            *counts.entries.entry(name).or_default() += 1;
        }
    });
}
pub(crate) fn route(closure: &Rc<Closure>, route: &'static str) {
    ACTIVE.with(|slot| {
        if let Some(counts) = slot.borrow_mut().as_mut() {
            let name = format!("{}::{}", identity(counts, closure), route);
            *counts.routes.entry(name).or_default() += 1;
        }
    });
}
pub(crate) fn region(event: &'static str) {
    ACTIVE.with(|slot| {
        if let Some(counts) = slot.borrow_mut().as_mut() {
            *counts.routes.entry(format!("<region>::{}", event)).or_default() += 1;
        }
    });
}
fn json_quote(value: &str) -> String {
    let mut out = String::from("\"");
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn json_counts(counts: &BTreeMap<String, u64>) -> String {
    counts.iter().map(|(key, value)| format!("{}:{}", json_quote(key), value))
        .collect::<Vec<_>>().join(",")
}
pub(crate) fn finish() -> Option<String> {
    ACTIVE.with(|slot| slot.borrow_mut().take().map(|counts| {
        format!("RBEL_VM_COUNTS_V1 {{\"steps\":{{\"fold\":{},\"done\":{},\"eval\":{},\"call\":{},\"template\":{}}},\"pair_at_allocations\":{},\"private_identity_entries\":{{{}}},\"private_identity_routes\":{{{}}}}}",
            counts.steps[0], counts.steps[1], counts.steps[2], counts.steps[3], counts.steps[4],
            counts.pairs, json_counts(&counts.entries), json_counts(&counts.routes))
    }))
}
