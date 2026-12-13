//! A closed dependency walk may exhaust its budget without installing a
//! template. Repeat only that failure, never a shorter malformed walk or
//! a cold path. Its exact public syntax prefix has already been watched.
//! Unwatched descriptors are compared directly. Do not mark extra data.

use super::*;
use crate::Pair;
use crate::eval::character_guard::{globe_revision, region_syntax_revision};
use std::rc::Weak;

// Weak identities avoid keeping a data argument, captured environment or
// template alive. An address cannot be reused while its Weak exists.
enum Field {
    Link(Weak<Pair>),
    Atom(Value),
}

impl Field {
    fn capture(value: &Value) -> Option<Self> {
        match value {
            Value::Pair(cell) => Some(Self::Link(Rc::downgrade(cell))),
            Value::Closure(_) | Value::Process(_) => None,
            atom => Some(Self::Atom(atom.clone())),
        }
    }

    fn matches(&self, value: &Value) -> bool {
        match self {
            Self::Link(link) => matches!(value, Value::Pair(p) if link.as_ptr() == Rc::as_ptr(p)),
            Self::Atom(atom) => identical(atom, value),
        }
    }
}

pub(super) struct Limit {
    params: Weak<Pair>,
    body: Weak<Pair>,
    checked_only: bool,
    globe: u64,
    syntax: u64,
    error: Option<bool>,
    unmarked: Vec<(Weak<Pair>, Field, Field)>,
}

#[cfg(test)]
thread_local! {
    static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

// A check-only traversal skips warming canonical host masks. Its evidence
// may discharge another check but never the first ordinary preparation.
pub(super) fn exhausted(
    e: &Evaluator, globe: &Value, params: &Value, body: &Value, captures: &[Rc<str>], checking: bool,
) -> bool {
    let (Value::Pair(p), Value::Pair(b)) = (params, body) else { return false };
    if !eligible(e, globe, captures) { return false; }
    let hit = e.library.regions.limits.iter().rev().any(|entry| {
        (checking || !entry.checked_only) && entry.body.as_ptr() == Rc::as_ptr(b)
            && entry.params.as_ptr() == Rc::as_ptr(p)
            && entry.globe == globe_revision() && entry.syntax == region_syntax_revision()
            && entry.unmarked.iter().all(|(link, first, rest)| link.upgrade().is_some_and(|pair| {
                let fields = pair.borrow();
                first.matches(&fields.0) && rest.matches(&fields.1)
            }))
            && entry.error.is_none_or(|previous| previous == error_is_private(e))
    });
    #[cfg(test)]
    if hit { HITS.set(HITS.get() + 1); }
    hit
}

fn eligible(e: &Evaluator, globe: &Value, captures: &[Rc<str>]) -> bool {
    captures.is_empty() && e.stable_embedded_printer_spelling() && e.library_definitions_current()
        && e.has_region_binding_index(globe) && e.region_sources_current()
        && e.globals.get("globe").is_some_and(|original| identical(globe, original))
}

fn error_is_private(e: &Evaluator) -> bool {
    e.indexed_region_binding("err").is_some_and(|value| canonical_public_error(e, &value))
}

pub(super) fn remember(
    e: &mut Evaluator, globe: &Value, params: &Value, body: &Value, captures: &[Rc<str>],
    checking: bool, dependencies: &HashMap<Rc<str>, Option<Value>>,
    pending: &[(Value, bool)], private_error_seen: bool,
) -> Option<()> {
    let (Value::Pair(p), Value::Pair(b)) = (params, body) else { return None };
    if pending.len() > 4096 || dependencies.len() > 512 || !eligible(e, globe, captures) {
        return None;
    }
    // Operator classification consults a binding before pushing its
    // name. At exhaustion it can still be pending, including the very
    // next item. A private error operator is never pushed at all.
    let mut keys: HashSet<_> = dependencies.keys().map(|name| name.as_ref()).collect();
    for (value, _) in pending {
        if let Value::Symbol(name) = value { keys.insert(name.as_ref()); }
    }
    let error = (private_error_seen || keys.contains("err")).then(|| error_is_private(e));
    let mut seen = HashSet::new();
    let mut unmarked = Vec::new();
    for name in keys {
        let Some(mut value) = e.indexed_region_binding(name) else { continue };
        // The longest descriptor read is bounded_list(value, 6).
        // A nonclosure can become a macro or a closed dependency by
        // editing an interior pair without replacing the global cell.
        for _ in 0..6 {
            let Value::Pair(cell) = value else { break };
            let fields = cell.borrow();
            if !cell.public_syntax.get() && !cell.compiled_syntax.get() && seen.insert(Rc::as_ptr(&cell)) {
                if unmarked.len() == 64 { return None; }
                unmarked.push((Rc::downgrade(&cell), Field::capture(&fields.0)?, Field::capture(&fields.1)?));
            }
            value = fields.1.clone();
        }
    }
    let limits = &mut e.library.regions.limits;
    if limits.len() == 16 { limits.pop_front(); }
    limits.push_back(Limit {
        params: Rc::downgrade(p), body: Rc::downgrade(b), checked_only: checking,
        globe: globe_revision(), syntax: region_syntax_revision(), error, unmarked,
    });
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Value { crate::Reader::new(text).read_one().unwrap() }
    fn setup() -> (Evaluator, Value) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        e.public_cell(&symbol("car"), &globe).unwrap();
        HITS.set(0);
        (e, globe)
    }
    fn bind(e: &mut Evaluator, globe: &Value, value: Value) {
        e.runtime_call("bootstrap-bind-global", vec![globe.clone(), symbol("limit-op"), value]).unwrap();
        e.public_cell(&symbol("limit-op"), globe).unwrap();
    }
    // Each branch has its own source cell. The whole graph exhausts
    // the dependency budget without requiring a deeply nested tree.
    fn tree(level: usize) -> Value {
        if level == 0 { return Value::Nil; }
        list([symbol("if"), tree(level - 1), tree(level - 1), tree(level - 1)])
    }
    fn root(body: Value) -> Value {
        list([symbol("lit"), symbol("clo"), Value::Nil, read("(unused)"), body])
    }
    fn decline(e: &mut Evaluator, globe: &Value, source: &Value) {
        assert!(e.prepare_public_root(source, globe, 0, None).is_none());
    }
    fn warm(e: &mut Evaluator, globe: &Value, source: &Value) {
        decline(e, globe, source);
        assert_eq!(HITS.replace(0), 0);
        let state = |e: &Evaluator| (e.syntax_revision, e.public_syntax_revision, e.expansion_revision,
            e.primitive_resolution.0, e.primitive_resolution.1.len(), e.library.regions.order.len());
        let before = state(e);
        decline(e, globe, source);
        assert_eq!(HITS.replace(0), 1);
        assert_eq!(state(e), before);
    }


    #[test]
    fn exhausted_walk_remembers_only_work_beyond_the_limit() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, globe) = setup();
        let params = read("(limit-unbound-parameter)");
        assert!(e.indexed_region_binding("limit-unbound-parameter").is_none());
        // Three formal visits, the application and its nil head, and
        // 1,021 structural pairs with nil elements and a nil terminator.
        let data = list(std::iter::repeat_n(Value::Nil, 1021));
        let exact = list([Value::Nil, data.clone()]);
        let over = list([Value::Nil, data, Value::Nil]);
        let prepare = |e: &mut Evaluator, body: &Value| {
            dependencies(e, &globe, &params, body, &[], |e, name| e.indexed_region_binding(name))
        };
        for _ in 0..2 { assert!(prepare(&mut e, &exact).is_some()); }
        assert!(e.library.regions.limits.is_empty());
        for _ in 0..2 { assert!(prepare(&mut e, &over).is_none()); }
        assert_eq!(HITS.get(), 1);
    }

    #[test]
    fn exhausted_check_only_walk_requires_a_real_first_preparation() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, globe) = setup();
        let source = root(tree(7));
        decline(&mut e, &globe, &source);
        // Simulate eviction of this proof while retaining syntax marks.
        e.library.regions.limits.clear();
        assert!(e.read_only_decline(&source, &globe).is_some());
        assert!(e.read_only_decline(&source, &globe).is_some());
        assert_eq!(HITS.replace(0), 1);
        warm(&mut e, &globe, &source);
    }

    #[test]
    fn exhausted_walk_rechecks_root_identity_and_peer_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, globe) = setup();
        let body = tree(7);
        let source = root(body.clone());
        warm(&mut e, &globe, &source);
        // Sharing the body does not imply identical parameters.
        warm(&mut e, &globe, &root(body.clone()));
        e.runtime_call("xdr", vec![read("(private)"), Value::Nil]).unwrap();
        decline(&mut e, &globe, &source);
        assert_eq!(HITS.replace(0), 1);
        let [_, _, _, last] = base::fields(&body).unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let revision = e.public_syntax_revision;
        peer.runtime_call("xar", vec![last, symbol("or")]).unwrap();
        decline(&mut e, &globe, &source);
        assert_eq!(HITS.get(), 0);
        assert!(e.public_syntax_revision > revision);
    }

    #[test]
    fn exhausted_walk_detects_a_new_closed_target_in_an_unwatched_descriptor() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, globe) = setup();
        let definition = read("(lit opaque nil (x) (if x x nil))");
        let Value::Pair(cell) = &definition else { panic!() };
        let kind = cell.borrow().1.clone();
        bind(&mut e, &globe, definition.clone());
        let source = root(list([symbol("if"), Value::Nil, tree(7), symbol("limit-op")]));
        let original = Rc::strong_count(cell);
        warm(&mut e, &globe, &source);
        assert!(!cell.public_syntax.get());
        assert_eq!(Rc::strong_count(cell), original);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let revisions = (globe_revision(), region_syntax_revision());
        peer.runtime_call("xar", vec![kind, symbol("clo")]).unwrap();
        assert_eq!(revisions, (globe_revision(), region_syntax_revision()));
        decline(&mut e, &globe, &source);
        assert_eq!(HITS.get(), 0);
        assert!(cell.public_syntax.get());
    }

    #[test]
    fn exhausted_walk_pending_operator_does_not_hide_new_macro_syntax() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, globe) = setup();
        let operator = read("(lit prim pending)");
        let Value::Pair(first) = &operator else { panic!() };
        let kind = first.borrow().1.clone();
        bind(&mut e, &globe, operator);
        let payload = read("(unwatched)");
        let Value::Pair(cell) = &payload else { panic!() };
        // The operator stays pending behind the huge first argument.
        // A macro makes both arguments structural, including quoted data.
        let root = root(list([symbol("limit-op"), tree(7), list([symbol("quote"), payload.clone()])]));
        warm(&mut e, &globe, &root);
        assert!(!cell.public_syntax.get());
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let before = (globe_revision(), region_syntax_revision());
        peer.runtime_call("xar", vec![kind, symbol("mac")]).unwrap();
        assert_eq!(before, (globe_revision(), region_syntax_revision()));
        assert!(e.read_only_decline(&root, &globe).is_none());
        assert!(!cell.public_syntax.get());
        decline(&mut e, &globe, &root);
        assert_eq!(HITS.get(), 0);
        assert!(cell.public_syntax.get());
    }

    #[test]
    fn exhausted_walk_loses_eligibility_on_rebinding_and_malformed_spines() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, globe) = setup();
        bind(&mut e, &globe, Value::Nil);
        let source = root(list([symbol("if"), Value::Nil, tree(7), symbol("limit-op")]));
        warm(&mut e, &globe, &source);
        let fresh = read("(lit clo nil (x) x)");
        let Value::Pair(cell) = &fresh else { panic!() };
        bind(&mut e, &globe, fresh.clone());
        decline(&mut e, &globe, &source);
        assert_eq!(HITS.get(), 0);
        assert!(cell.public_syntax.get());
        let malformed = root(read("(if a . b)"));
        for _ in 0..2 { decline(&mut e, &globe, &malformed); }
        assert_eq!(HITS.get(), 0);
    }
}
