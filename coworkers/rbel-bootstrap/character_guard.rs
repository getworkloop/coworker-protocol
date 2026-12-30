//! A conservative, always-built proof for the public character-table lookup.
//! This module does not itself change lookup behavior.
use super::{identical, list, proper_list, structurally_equal, symbol, text_value, Rc, Value};
use crate::Pair;
use std::cell::{Cell, Ref, RefCell};
use std::collections::{HashMap, HashSet};

const LIMIT: usize = 65_536;

// A fresh character cell costs two visits. A list suffix with a
// single incoming edge cannot loop back or join an already marked
// cell. In either case another owner would keep that cell alive.
// This proof can only decline a region, never authorize a lookup.
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
fn exhausts_text_budget(tail: &Value, remaining: usize) -> bool {
    let mut cursor = tail.clone();
    for _ in 0..remaining.div_ceil(2) {
        let Value::Pair(cell) = cursor else { return false };
        // Count the incoming edge and our temporary cursor.
        if Rc::strong_count(&cell) != 2 { return false; }
        let (head, rest) = &*cell.borrow();
        if !matches!(head, Value::Character(_)) { return false; }
        cursor = rest.clone();
    }
    true
}

// Bel pairs can be shared by evaluators on the same thread. A watched globe
// write invalidates every evaluator's cached view of its bindings.
thread_local! { static GLOBE_REVISION: Cell<u64> = const { Cell::new(0) }; }
pub(super) fn globe_revision() -> u64 { GLOBE_REVISION.with(Cell::get) }
thread_local! { static WATCHED_REVISION: Cell<u64> = const { Cell::new(0) }; }

// Public syntax can be shared by evaluators on the same thread.
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
thread_local! { static REGION_SYNTAX_REVISION: Cell<u64> = const { Cell::new(0) }; }
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
pub(super) fn region_syntax_revision() -> u64 { REGION_SYNTAX_REVISION.with(Cell::get) }
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
pub(super) fn note_region_write(pair: &Pair) {
    if pair.public_syntax.get() {
        REGION_SYNTAX_REVISION.with(|revision| revision.set(revision.get().wrapping_add(1)));
    }
}


// These are mutable program data, not definitions of get/gets. The character
// table is checked separately by the materializer before any change.
fn live_data(name: &str) -> bool {
    matches!(name, "bel/chars" | "bel/bbuf" | "bel/cbuf" | "ins" | "outs" | "bel/ins" | "bel/outs" | "err" | "lock")
}

fn collect_bindings(mut globe: Value, watch: bool) -> Option<HashMap<Rc<str>, Value>> {
    let mut found = HashMap::new();
    let mut seen = HashSet::new();
    for _ in 0..LIMIT {
        match globe {
            Value::Nil => return Some(found),
            Value::Pair(link) => {
                if !seen.insert(Rc::as_ptr(&link)) { return None; }
                if watch { link.character_watch.set(link.character_watch.get() | 12); }
                let (cell, tail) = link.borrow().clone();
                let Value::Pair(cell) = cell else { return None };
                if watch { cell.character_watch.set(cell.character_watch.get() | 12); }
                let (key, value) = cell.borrow().clone();
                if let Value::Symbol(key) = key { found.entry(key).or_insert(value); }
                globe = tail;
            }
            _ => return None,
        }
    }
    None
}

fn bindings(globe: Value) -> Option<HashMap<Rc<str>, Value>> { collect_bindings(globe, false) }

// Preserve the exact children of each reachable pair. Comparing these to live
// children detects in-place edits without relying on AOT-only mutation epochs.
struct Node {
    pair: Rc<Pair>,
    head: Value,
    tail: Value,
}

pub(super) struct CharacterGuard {
    globe: Value,
    marker: Value,
    source_marker: Option<Value>,
    expected: HashMap<Rc<str>, Value>,
    absent: HashSet<Rc<str>>,
    nodes: Vec<Node>,
    nodes_valid_revision: Cell<Option<u64>>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    bindings_valid_revision: Cell<Option<u64>>,
    table: Value,
    table_nodes: Vec<Node>,
    rows: Vec<Value>,
    materialized: HashSet<char>,
    watched: HashMap<*const Pair, Rc<Pair>>,
    pending: HashMap<*const Pair, Pending>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    text_budget: super::planner::TextBudget,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    lookup_retry: super::planner::LookupRetry,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    pub(super) callback_retry: super::planner::CallbackRetry,
    scan_bindings: RefCell<Option<(u64, HashMap<Rc<str>, Value>)>>,
}

struct Pending {
    token: std::rc::Weak<Pair>,
    call: [Value; 4],
    versions: Vec<(Rc<Pair>, u64)>,
}

impl CharacterGuard {
    pub(super) fn capture(globe: Value, marker: Value, source_marker: Option<Value>) -> Option<Self> {
        let all = bindings(globe.clone())?;
        let live_values: Vec<_> = all.iter().filter(|(name, _)| live_data(name)).map(|(_, value)| value.clone()).collect();
        let mut expected = HashMap::new();
        let mut absent = HashSet::new();
        let mut nodes = Vec::new();
        let mut seen = HashSet::new();
        let mut closures = HashSet::new();
        let mut pending: Vec<Value> = ["get", "bel/gets", "bel/forms", "bel/locfns", "bel/virfns"]
            .into_iter().map(symbol).collect();
        while let Some(value) = pending.pop() {
            if nodes.len() + expected.len() >= LIMIT { return None; }
            match value {
                Value::Symbol(name) if !live_data(&name) && !expected.contains_key(&name) && !absent.contains(&name) => {
                    if let Some(value) = all.get(&name) {
                        expected.insert(name, value.clone());
                        pending.push(value.clone());
                    } else {
                        absent.insert(name);
                    }
                }
                Value::Closure(closure) if closures.insert(Rc::as_ptr(&closure)) => {
                    pending.push(closure.parameters.clone());
                    pending.push(closure.body.clone());
                    pending.extend(closure.lexical.local_pair.iter().flatten().map(|(_, value)| value.clone()));
                    pending.extend(closure.lexical.other_locals.values().cloned());
                }
                Value::Pair(pair) if seen.insert(Rc::as_ptr(&pair)) => {
                    // Do not walk the live globe via a reachable alias.
                    let candidate = Value::Pair(pair.clone());
                    if identical(&candidate, &globe) || live_values.iter().any(|value| identical(&candidate, value)) { continue; }
                    let (head, tail) = pair.borrow().clone();
                    pending.push(head.clone());
                    pending.push(tail.clone());
                    nodes.push(Node { pair, head, tail });
                }
                _ => {}
            }
        }
        if !expected.contains_key("get") || !expected.contains_key("bel/gets") { return None; }
        let table = all.get("bel/chars")?.clone();
        if !super::super::streams::standard_characters_intact(table.clone()) { return None; }
        let mut table_nodes = Vec::new();
        let mut table_seen = HashSet::new();
        snapshot_pairs(table.clone(), &mut table_nodes, &mut table_seen);
        let mut watched = HashMap::new();
        for node in nodes.iter().chain(table_nodes.iter()) {
            node.pair.character_watch.set(node.pair.character_watch.get() | 3);
            watched.insert(Rc::as_ptr(&node.pair), node.pair.clone());
        }
        let mut cursor = globe.clone();
        while let Value::Pair(link) = cursor {
            link.character_watch.set(link.character_watch.get() | 3);
            watched.insert(Rc::as_ptr(&link), link.clone());
            let (cell, tail) = link.borrow().clone();
            let Value::Pair(cell) = cell else { return None };
            let key = cell.borrow().0.clone();
            let relevant = matches!(&key, Value::Symbol(name) if name.as_ref() == "bel/chars" || expected.contains_key(name) || absent.contains(name));
            cell.character_watch.set(cell.character_watch.get() | if relevant { 3 } else { 1 });
            watched.insert(Rc::as_ptr(&cell), cell.clone());
            cursor = tail;
        }
        Some(Self { globe, marker, source_marker, expected, absent, nodes, nodes_valid_revision: Cell::new(None),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    bindings_valid_revision: Cell::new(None), table, table_nodes,
                    rows: Vec::new(), materialized: HashSet::new(), watched, pending: HashMap::new(),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    text_budget: Default::default(),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    lookup_retry: Default::default(),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    callback_retry: Default::default(),
                    scan_bindings: RefCell::new(None) })
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn scan_bindings(&self) -> Option<Ref<'_, HashMap<Rc<str>, Value>>> {
        let revision = GLOBE_REVISION.with(Cell::get);
        if self.scan_bindings.borrow().as_ref().is_none_or(|(seen, _)| *seen != revision) {
            let current = collect_bindings(self.globe.clone(), true)?;
            *self.scan_bindings.borrow_mut() = Some((revision, current));
        }
        Some(Ref::map(self.scan_bindings.borrow(), |cached| &cached.as_ref().unwrap().1))
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn watch_binding_structure(&self) {
        // scan_bindings has already checked that the spine is finite and all
        // entries are pairs. Watch new cells before caching the validation.
        let mut cursor = self.globe.clone();
        while let Value::Pair(link) = cursor {
            link.character_watch.set(link.character_watch.get() | 3);
            let (entry, rest) = link.borrow().clone();
            let Value::Pair(cell) = entry else { return };
            let relevant = matches!(&cell.borrow().0, Value::Symbol(name)
                if name.as_ref() == "bel/chars" || self.expected.contains_key(name) || self.absent.contains(name));
            cell.character_watch.set(cell.character_watch.get() | if relevant { 3 } else { 1 });
            cursor = rest;
        }
    }

    pub(super) fn note_write(pair: &Pair, head: bool) {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        note_region_write(pair);
        let mask = if head { 1 } else { 2 };
        if pair.character_watch.get() & (mask << 2) != 0 {
            GLOBE_REVISION.with(|revision| revision.set(revision.get().wrapping_add(1)));
        }
        if pair.character_watch.get() & mask != 0 {
            WATCHED_REVISION.with(|revision| revision.set(revision.get().wrapping_add(1)));
            pair.character_revision.set(pair.character_revision.get().wrapping_add(1));
        }
    }

    pub(super) fn pending_eligible(&self, call: &[Value]) -> bool {
        self.pending_admit(call).is_some()
    }

    fn pending_admit(&self, call: &[Value]) -> Option<()> {
        let [callable, arguments, stack, globe] = call else { return None };
        let get = self.callable("get", callable);
        if !get && !self.callable("bel/gets", callable) { return None; }
        let args = proper_list(arguments.clone()).ok()?;
        let [key, table] = args.as_slice() else { return None };
        if !identical(table, &self.table) || (get && !matches!(key, Value::Character(_))) { return None; }
        (self.matches(globe, stack) && nodes_match(&self.table_nodes)).then_some(())
    }

    pub(super) fn pending_start(&mut self, call: &[Value]) -> Option<Value> {
        self.pending_admit(call)?;
        self.sweep_pending();
        let [callable, arguments, stack, globe] = call else { return None };
        let token = Value::pair(Value::Nil, Value::Nil);
        let Value::Pair(pair) = &token else { unreachable!() };
        let mut versions: Vec<_> = self.watched.values().map(|pair| (pair.clone(), pair.character_revision.get())).collect();
        let roots = vec![arguments.clone(), stack.clone()];
        let mut seen: HashSet<_> = self.watched.keys().copied().collect();
        for root in roots {
            let mut pending = vec![root];
            let mut work = 0;
            while let Some(value) = pending.pop() {
                if identical(&value, &self.table) || identical(&value, &self.globe) { continue; }
                let Value::Pair(pair) = value else { continue };
                if !seen.insert(Rc::as_ptr(&pair)) { continue; }
                work += 1;
                if work > LIMIT { return None; }
                let (head, tail) = pair.borrow().clone();
                pending.push(head);
                pending.push(tail);
                pair.character_watch.set(pair.character_watch.get() | 3);
                versions.push((pair.clone(), pair.character_revision.get()));
            }
        }
        self.pending.insert(Rc::as_ptr(pair), Pending { token: Rc::downgrade(pair),
            call: [callable.clone(), arguments.clone(), stack.clone(), globe.clone()], versions });
        Some(token)
    }

    pub(super) fn sweep_pending(&mut self) {
        self.pending.retain(|_, pending| pending.token.strong_count() != 0);
    }

    pub(super) fn pending_finish(&mut self, token: &Value, call: &[Value]) -> bool {
        let Value::Pair(pair) = token else { return false };
        let Some(pending) = self.pending.remove(&Rc::as_ptr(pair)) else { return false };
        pending.token.upgrade().is_some_and(|saved| Rc::ptr_eq(&saved, pair))
            && call.len() == 4 && pending.call.iter().zip(call).all(|(a, b)| identical(a, b))
            && pending.versions.iter().all(|(pair, revision)| pair.character_revision.get() == *revision)
    }

    // Return a completed Bel fast-library result only for a certified default
    // lookup. A missing guard or any mutation declines to the original code.
    pub(super) fn is_table(&self, value: &Value) -> bool { identical(&self.table, value) }

    pub(super) fn lookup(&mut self, call: &[Value]) -> Option<(Value, Option<Rc<Pair>>)> {
        self.lookup_inner(call, false)
    }

    pub(super) fn lookup_stream(&mut self, call: &[Value]) -> Option<(Value, Option<Rc<Pair>>)> {
        self.lookup_inner(call, true)
    }

    fn lookup_inner(&mut self, call: &[Value], finite_bits: bool) -> Option<(Value, Option<Rc<Pair>>)> {
        let [callable, arguments, stack, globe] = call else { return None };
        let get = self.callable("get", callable);
        if !get && !self.callable("bel/gets", callable) { return None; }
        let args = proper_list(arguments.clone()).ok()?;
        let [key, table] = args.as_slice() else { return None };
        if !identical(table, &self.table) { return None; }
        if get && !matches!(key, Value::Character(_)) { return None; }
        if !self.matches(globe, stack) || !nodes_match(&self.table_nodes) { return None; }
        let mut cursor = self.table.clone();
        for _ in 0..LIMIT {
            let Value::Pair(link) = &cursor else { break };
            let (entry, rest) = link.borrow().clone();
            let Value::Pair(row) = &entry else { return None };
            let (character, bits) = row.borrow().clone();
            let found = if get { identical(key, &character) } else { structurally_equal(key, &bits) };
            if found { return Some((list([entry]), None)); }
            cursor = rest;
        }
        if !matches!(cursor, Value::Nil) { return None; }
        // Re-read each real pair so edits to its key or bits take effect.
        for entry in &self.rows {
            let Value::Pair(row) = entry else { return None };
            let (character, bits) = row.borrow().clone();
            let found = if get { identical(key, &character) } else if finite_bits {
                finite_bits_equal(key, &bits)?
            } else { bounded_equal(key, &bits)? };
            if found { return Some((list([entry.clone()]), None)); }
        }
        let character = if get {
            let Value::Character(character) = key else { return None };
            *character
        } else {
            let text = super::super::document_repl::bel_text(key.clone()).ok()?;
            if text.len() > 32 || text.is_empty() || text.len() % 8 != 0 || !text.bytes().all(|b| b == b'0' || b == b'1') {
                return Some((list([Value::Nil]), None));
            }
            let bytes: Vec<_> = text.as_bytes().chunks(8)
                .map(|bits| bits.iter().fold(0u8, |v, b| (v << 1) | (b - b'0'))).collect();
            let Ok(text) = std::str::from_utf8(&bytes) else { return Some((list([Value::Nil]), None)) };
            let mut chars = text.chars();
            let Some(character) = chars.next() else { return Some((list([Value::Nil]), None)) };
            if chars.next().is_some() { return Some((list([Value::Nil]), None)); }
            character
        };
        // An edited row must not silently regenerate its original mapping.
        if self.materialized.contains(&character) { return Some((list([Value::Nil]), None)); }
        Some((list([self.materialize(character)]), None))
    }

    // Preserve first-lookup order, observable when a program edits cached rows.
    pub(super) fn remember_text(&mut self, text: &str) {
        for c in text.chars().filter(|c| *c as u32 > 255) {
            if !self.materialized.contains(&c) && !super::super::streams::physical_characters().contains(&c) {
                self.materialize(c);
            }
        }
    }

    fn materialize(&mut self, character: char) -> Value {
        let bits: String = character.to_string().bytes().flat_map(|byte| (0..8).rev().map(move |shift|
            if byte & (1 << shift) == 0 { '0' } else { '1' })).collect();
        let entry = Value::pair(Value::Character(character), text_value(&bits));
        self.materialized.insert(character);
        self.rows.push(entry.clone());
        entry
    }

    // A cached row may have user-edited bits that are not valid UTF-8.
    pub(super) fn has_matching_virtual_bits(&self, bits: &Value) -> Option<bool> {
        for entry in &self.rows {
            let Value::Pair(row) = entry else { return None };
            if finite_bits_equal(bits, &row.borrow().1)? { return Some(true); }
        }
        Some(false)
    }

    // The full proof below rejects typed and optional bindings even when
    // the caller supplies every argument. Catch common cases before walking
    // the actuals. Bound the walk since Bel can edit or cycle the formals.
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    pub(super) fn rejects_region_parameters(&self, source: &Value) -> bool {
        let Some([Value::Symbol(tag), Value::Symbol(kind), _, mut params, _]) =
            super::base::fields(source) else { return false };
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return false; }
        for _ in 0..4 {
            let Value::Pair(cell) = params else { break };
            let (param, tail) = cell.borrow().clone();
            if let Value::Pair(pattern) = param {
                if matches!(&pattern.borrow().0, Value::Symbol(s) if matches!(s.as_ref(), "o" | "t")) {
                    return true;
                }
            }
            params = tail;
        }
        false
    }

    // Inspect public source and actual data, not the compiler's private
    // dispatcher. Binding positions and quoted data are not global calls.
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    pub(super) fn region_avoids_lookup(&self, source: &Value, arguments: &Value, globals: &super::GlobalBindings) -> bool {
        fn fields(mut value: Value, limit: usize) -> Option<Vec<Value>> {
            let mut out = Vec::new();
            let mut seen = HashSet::new();
            loop {
                match value {
                    Value::Nil => return Some(out),
                    Value::Pair(pair) if out.len() < limit && seen.insert(Rc::as_ptr(&pair)) => {
                        let (head, tail) = pair.borrow().clone();
                        out.push(head); value = tail;
                    }
                    _ => return None,
                }
            }
        }
        fn names(pattern: Value, bound: &mut HashSet<Rc<str>>) -> bool {
            let mut pending = vec![pattern];
            let mut seen = HashSet::new();
            while let Some(value) = pending.pop() {
                match value {
                    Value::Nil => {}
                    Value::Symbol(name) => { bound.insert(name); }
                    Value::Pair(pair) if seen.insert(Rc::as_ptr(&pair)) && seen.len() < 256 => {
                        let (head, tail) = pair.borrow().clone();
                        // Typed and optional patterns can evaluate code.
                        if identical(&head, &symbol("t")) || identical(&head, &symbol("o")) { return false; }
                        pending.push(head); pending.push(tail);
                    }
                    _ => return false,
                }
            }
            true
        }
        let Some(bel_globals) = self.scan_bindings() else { return false };
        // Both binding maps are immutable for this inspection. Keep the
        // current entries for this walk only, never for the next call.
        let watched = [self.expected.get("get"), self.expected.get("bel/gets"),
            globals.get("get"), globals.get("gets")];
        let blocked = |value: &Value| matches!(value, Value::Primitive(super::Primitive::FastLibrary))
            || identical(value, &self.table)
            || watched.iter().any(|entry| entry.is_some_and(|v| identical(v, value)));
        let mut pending = vec![(source.clone(), false, HashSet::new()), (arguments.clone(), false, HashSet::new())];
        // This walk never calls the evaluator or starts a compact scan.
        // Mark even single-owner data because syntax can reach it again.
        // Drop clears the marks on success, a blocked alias or a budget exit.
        let mut data_seen = super::base::ScanMarks::default();
        let mut closure_seen = HashSet::new();
        let mut global_seen = HashSet::new();
        let mut characters = 0;
        let mut remaining = self.lookup_retry.budget(LIMIT);
        let mut unary_budget = super::base::UNARY_LIMIT;
        while remaining > 0 {
            remaining -= 1;
            let Some((value, expression, bound)) = pending.pop() else { return true };
            if blocked(&value) { return false; }
            match value {
                Value::Symbol(name) if expression && !bound.contains(&name) => {
                    if matches!(name.as_ref(), "get" | "gets" | "chars" | "bel/gets" | "bel/chars" | "apply" | "bel" | "eval") { return false; }
                    if global_seen.insert(name.clone()) {
                        if let Some(value) = bel_globals.get(&name) { pending.push((value.clone(), false, bound)); }
                    }
                }
                Value::Closure(closure) if closure_seen.insert(Rc::as_ptr(&closure)) => {
                    let mut local = HashSet::new();
                    if !names(closure.parameters.clone(), &mut local) { return false; }
                    for (name, value) in closure.lexical.local_pair.iter().flatten() {
                        local.insert(name.clone()); pending.push((value.clone(), false, HashSet::new()));
                    }
                    for (name, value) in &closure.lexical.other_locals {
                        local.insert(name.clone()); pending.push((value.clone(), false, HashSet::new()));
                    }
                    pending.push((closure.body.clone(), true, local));
                }
                Value::Pair(pair) if !expression => {
                    if !data_seen.visit(&pair) { continue; }
                    let (head, tail) = &*pair.borrow();
                    // Use the compact scan's limit for unary data. A decline
                    // leaves the public call intact, including its lookups.
                    if matches!(head, Value::Symbol(n) if n.as_ref() == "t") {
                        if unary_budget == 0 { return false; }
                        unary_budget -= 1;
                    }
                    // Only a literal can introduce a closure in data. Match
                    // the exact remaining arity without building a vector
                    // and a cycle set for every suffix of an ordinary list.
                    if matches!(head, Value::Symbol(name) if name.as_ref() == "lit") {
                        if let Some([Value::Symbol(kind), lexical, parameters, body]) = super::base::fields(tail) {
                            if kind.as_ref() == "clo" {
                                let mut local = HashSet::new();
                                if !names(parameters, &mut local) { return false; }
                                let Some(captures) = bindings(lexical) else { return false };
                                for (name, value) in captures { local.insert(name); pending.push((value, false, HashSet::new())); }
                                pending.push((body, true, local));
                                continue;
                            }
                        }
                    }
                    // Data never reads the enclosing lexical scope. Only a
                    // pair or closure can enqueue more work. Charge each leaf
                    // its original visit and check even atomic lookup aliases.
                    if matches!(head, Value::Pair(_) | Value::Closure(_)) {
                        if super::planner::visit_head_first(pending.len()) {
                            pending.push((tail.clone(), false, bound));
                            pending.push((head.clone(), false, HashSet::new()));
                            continue;
                        }
                        pending.push((head.clone(), false, HashSet::new()));
                    } else {
                        if remaining == 0 {
                            self.text_budget.exhausted(characters);
                            self.lookup_retry.exhausted();
                            return false;
                        }
                        if blocked(head) { return false; }
                        remaining -= 1;
                        if matches!(head, Value::Character(_)) {
                            characters += 1;
                            if self.text_budget.should_probe(characters)
                                && exhausts_text_budget(tail, remaining)
                            {
                                self.text_budget.exhausted(characters);
                                self.lookup_retry.exhausted();
                                return false;
                            }
                        }
                    }
                    pending.push((tail.clone(), false, bound));
                }
                Value::Pair(pair) => {
                    let Some(parts) = fields(Value::Pair(pair.clone()), 256) else { return false };
                    let Some(head) = parts.first() else { continue };
                    if identical(head, &symbol("quote")) {
                        for item in parts.into_iter().skip(1) { pending.push((item, false, bound.clone())); }
                        continue;
                    }
                    if identical(head, &symbol("lit")) {
                        pending.push((Value::Pair(pair), false, bound));
                        continue;
                    }
                    if identical(head, &symbol("fn")) && parts.len() == 3 {
                        let mut local = bound;
                        if !names(parts[1].clone(), &mut local) { return false; }
                        pending.push((parts[2].clone(), true, local));
                    } else if identical(head, &symbol("let")) && parts.len() == 4 {
                        pending.push((parts[2].clone(), true, bound.clone()));
                        let mut local = bound;
                        if !names(parts[1].clone(), &mut local) { return false; }
                        pending.push((parts[3].clone(), true, local));
                    } else {
                        for item in parts { pending.push((item, true, bound.clone())); }
                    }
                }
                _ => {}
            }
        }
        self.text_budget.exhausted(characters);
        self.lookup_retry.exhausted();
        false
    }

    // A specialized reader must prove the materializer is available before
    // it consumes any bit. Later denial cannot safely replay an input stream.
    pub(super) fn permits_stream(&self, stack: &Value, globe: &Value) -> bool {
        self.matches(globe, stack) && nodes_match(&self.table_nodes)
    }

    pub(super) fn permits_utf8(&self, stack: &Value, globe: &Value) -> bool {
        if !self.permits_stream(stack, globe) { return false; }
        // Virtual Unicode rows can be edited independently of chars.
        let mut seen = HashSet::new();
        self.rows.iter().all(|entry| {
            let Value::Pair(row) = entry else { return false };
            let (key, bits) = row.borrow().clone();
            let Value::Character(c) = key else { return false };
            self.materialized.contains(&c) && seen.insert(c) && complete_scalar_bits(bits) == Some(c)
        })
    }

    pub(super) fn binding(&self, name: &str) -> Option<Value> {
        self.expected.get(name).cloned()
    }

    pub(super) fn callable(&self, name: &str, value: &Value) -> bool {
        self.expected.get(name).is_some_and(|expected| identical(expected, value))
    }

    pub(super) fn matches(&self, globe: &Value, stack: &Value) -> bool {
        if !identical(&self.globe, globe) || !ordinary_stack(stack.clone(), &self.marker, self.source_marker.as_ref(), &self.expected, &self.absent) { return false; }
        let revision = WATCHED_REVISION.with(Cell::get);
        if self.nodes_valid_revision.get() != Some(revision) {
            if self.nodes.iter().any(|node| {
                let pair = node.pair.borrow();
                !identical(&pair.0, &node.head) || !identical(&pair.1, &node.tail)
            }) { return false; }
            self.nodes_valid_revision.set(Some(revision));
        }
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        {
            let revision = WATCHED_REVISION.with(Cell::get);
            if self.bindings_valid_revision.get() == Some(revision) { return true; }
            let Some(current) = self.scan_bindings() else { return false };
            let valid = current.get("bel/chars").is_some_and(|value| identical(value, &self.table))
                && self.absent.iter().all(|name| !current.contains_key(name))
                && self.expected.iter().all(|(name, value)| current.get(name).is_some_and(|v| identical(v, value)));
            if valid {
                self.watch_binding_structure();
                self.bindings_valid_revision.set(Some(revision));
            }
            valid
        }
        #[cfg(not(any(rbel_startup_images, rbel_compile_builder)))]
        {
            let Some(current) = bindings(globe.clone()) else { return false };
            current.get("bel/chars").is_some_and(|value| identical(value, &self.table))
                && self.absent.iter().all(|name| !current.contains_key(name))
                && self.expected.iter().all(|(name, value)| current.get(name).is_some_and(|v| identical(v, value)))
        }
    }
}

// Stream prefixes are finite character lists. Compare along that
// finite spine so an edited, cyclic cached row cannot force a late decline.
fn finite_bits_equal(left: &Value, right: &Value) -> Option<bool> {
    let mut left = left.clone();
    let mut right = right.clone();
    let mut seen = HashSet::new();
    loop {
        match (&left, &right) {
            (Value::Nil, Value::Nil) => return Some(true),
            (Value::Pair(a), Value::Pair(b)) => {
                if !seen.insert(Rc::as_ptr(a)) { return None; }
                let (ah, at) = a.borrow().clone();
                let (bh, bt) = b.borrow().clone();
                if !matches!(ah, Value::Character(_)) { return None; }
                if !identical(&ah, &bh) { return Some(false); }
                left = at;
                right = bt;
            }
            (Value::Nil, _) | (Value::Pair(_), _) => return Some(false),
            _ => return None,
        }
    }
}

// The private reader already checked explicit mappings. Reject incomplete or
// invalid UTF-8 prefixes before checking the full captured dependency graph.
pub(super) fn complete_scalar_bits(mut bits: Value) -> Option<char> {
    let mut bytes = [0u8; 4];
    let mut length = 0usize;
    while let Value::Pair(pair) = bits {
        if length == 32 { return None; }
        let (bit, tail) = pair.borrow().clone();
        let Value::Character(bit @ ('0' | '1')) = bit else { return None };
        bytes[length / 8] = (bytes[length / 8] << 1) | u8::from(bit == '1');
        length += 1;
        bits = tail;
    }
    if !matches!(bits, Value::Nil) || length == 0 || length % 8 != 0 { return None; }
    let mut chars = std::str::from_utf8(&bytes[..length / 8]).ok()?.chars();
    let character = chars.next()?;
    chars.next().is_none().then_some(character)
}

// Structural equality with cycle and work bounds; unprovable comparisons
// decline rather than looping in the native shortcut.
fn bounded_equal(left: &Value, right: &Value) -> Option<bool> {
    let mut pending = vec![(left.clone(), right.clone())];
    let mut visited = HashSet::new();
    for _ in 0..LIMIT {
        let Some((left, right)) = pending.pop() else { return Some(true) };
        if identical(&left, &right) { continue; }
        let (Value::Pair(a), Value::Pair(b)) = (left, right) else { return Some(false) };
        if !visited.insert((Rc::as_ptr(&a), Rc::as_ptr(&b))) { return None; }
        let (a_head, a_tail) = a.borrow().clone();
        let (b_head, b_tail) = b.borrow().clone();
        pending.push((a_head, b_head)); pending.push((a_tail, b_tail));
    }
    None
}

fn nodes_match(nodes: &[Node]) -> bool {
    nodes.iter().all(|node| {
        let fields = node.pair.borrow();
        identical(&fields.0, &node.head) && identical(&fields.1, &node.tail)
    })
}

fn snapshot_pairs(value: Value, nodes: &mut Vec<Node>, seen: &mut HashSet<*const Pair>) {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        if let Value::Pair(pair) = value {
            if seen.insert(Rc::as_ptr(&pair)) {
                let (head, tail) = pair.borrow().clone();
                pending.push(head.clone());
                pending.push(tail.clone());
                nodes.push(Node { pair, head, tail });
            }
        }
    }
}

fn ordinary_stack(stack: Value, marker: &Value, source_marker: Option<&Value>, expected: &HashMap<Rc<str>, Value>, absent: &HashSet<Rc<str>>) -> bool {
    // The terminating nil also counts toward the character guard's limit.
    super::StackWalk::guard_except(stack, marker, LIMIT - 1, source_marker, |key| {
        matches!(key, Value::Symbol(name) if matches!(name.as_ref(), "err" | "ins" | "outs" | "bel/ins" | "bel/outs" | "lock")
            || (!expected.contains_key(name) && !absent.contains(name)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::list;

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn cached_matches_watch_inserted_bindings_and_shared_writes() {
        let (first, globe, marker, _) = fixture();
        let second = CharacterGuard::capture(globe.clone(), marker, None).unwrap();
        assert!(first.matches(&globe, &Value::Nil));
        assert!(second.matches(&globe, &Value::Nil));
        let Value::Pair(link) = &globe else { unreachable!() };
        let old_tail = link.borrow().1.clone();
        let entry = Value::pair(symbol("unrelated"), symbol("before"));
        let Value::Pair(cell) = &entry else { unreachable!() };
        CharacterGuard::note_write(link, false);
        link.borrow_mut().1 = Value::pair(entry.clone(), old_tail.clone());
        assert!(first.matches(&globe, &Value::Nil));
        assert!(second.matches(&globe, &Value::Nil));
        let revision = WATCHED_REVISION.with(Cell::get);
        CharacterGuard::note_write(cell, false);
        cell.borrow_mut().1 = symbol("after");
        assert_eq!(WATCHED_REVISION.with(Cell::get), revision);
        assert!(first.matches(&globe, &Value::Nil));
        assert!(second.matches(&globe, &Value::Nil));
        CharacterGuard::note_write(cell, true);
        cell.borrow_mut().0 = symbol("bel/forms");
        assert!(!first.matches(&globe, &Value::Nil));
        assert!(!second.matches(&globe, &Value::Nil));
        CharacterGuard::note_write(link, false);
        link.borrow_mut().1 = old_tail;
        assert!(first.matches(&globe, &Value::Nil));
        assert!(second.matches(&globe, &Value::Nil));
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn cached_scan_bindings_follow_shared_globe_writes_and_malformed_spines() {
        let (first, globe, marker, _) = fixture();
        let second = CharacterGuard::capture(globe.clone(), marker, None).unwrap();
        let Value::Pair(link) = &globe else { unreachable!() };
        let Value::Pair(cell) = link.borrow().0.clone() else { unreachable!() };
        let old = cell.borrow().1.clone();
        assert!(identical(first.scan_bindings().unwrap().get("get").unwrap(), &old));
        assert!(identical(second.scan_bindings().unwrap().get("get").unwrap(), &old));
        let replacement = symbol("replacement");
        cell.borrow_mut().1 = replacement.clone();
        CharacterGuard::note_write(&cell, false);
        assert!(identical(first.scan_bindings().unwrap().get("get").unwrap(), &replacement));
        assert!(identical(second.scan_bindings().unwrap().get("get").unwrap(), &replacement));
        cell.borrow_mut().0 = symbol("renamed");
        CharacterGuard::note_write(&cell, true);
        assert!(!first.scan_bindings().unwrap().contains_key("get"));
        assert!(second.scan_bindings().unwrap().contains_key("renamed"));
        link.borrow_mut().1 = globe.clone();
        CharacterGuard::note_write(link, false);
        assert!(first.scan_bindings().is_none());
        assert!(second.scan_bindings().is_none());
        link.borrow_mut().1 = Value::Nil; // break the test's cycle
    }

    #[test]
    fn finite_stream_bits_compare_long_and_cyclic_rows_without_declining() {
        let mut prefix = Value::Nil;
        for _ in 0..33_000 { prefix = Value::pair(Value::Character('1'), prefix); }
        let cycle = Value::pair(Value::Character('1'), Value::Nil);
        let Value::Pair(pair) = &cycle else { unreachable!() };
        pair.borrow_mut().1 = cycle.clone();
        assert_eq!(finite_bits_equal(&prefix, &cycle), Some(false));
        assert_eq!(finite_bits_equal(&prefix, &prefix), Some(true));
        assert_eq!(finite_bits_equal(&prefix, &Value::pair(symbol("bad"), Value::Nil)), Some(false));
        // Avoid recursively dropping this intentionally very long linked list.
        std::mem::forget(prefix);
    }

    #[test]
    fn pending_revision_remembers_restored_dependency_changes() {
        let (mut guard, globe, marker, dependency) = fixture();
        let _other_evaluator_guard = CharacterGuard::capture(globe.clone(), marker, None).unwrap();
        let get = guard.binding("get").unwrap();
        let call = [get, list([Value::Character('😀'), guard.table.clone()]), Value::Nil, globe];
        let before = guard.pending_start(&call).unwrap();
        let original = dependency.borrow().0.clone();
        CharacterGuard::note_write(&dependency, true);
        dependency.borrow_mut().0 = symbol("temporary-override");
        CharacterGuard::note_write(&dependency, true);
        dependency.borrow_mut().0 = original;
        assert!(!guard.pending_finish(&before, &call));
        assert!(guard.pending_eligible(&call));
        let unrelated = Value::pair(symbol("unrelated"), Value::Nil);
        let Value::Pair(unrelated) = unrelated else { unreachable!() };
        let after = guard.pending_start(&call).unwrap();
        assert!(!guard.pending_finish(&Value::pair(Value::Nil, Value::Nil), &call), "a fabricated token must decline");
        CharacterGuard::note_write(&unrelated, true);
        assert!(guard.pending_finish(&after, &call));
        assert!(!guard.pending_finish(&after, &call), "a token must not be replayed");
    }

    #[test]
    fn pending_revision_watches_arguments_but_uses_live_cached_rows() {
        let (mut guard, globe, _, _) = fixture();
        let get = guard.binding("get").unwrap();
        let args = list([Value::Character('😀'), guard.table.clone()]);
        let call = [get, args.clone(), Value::Nil, globe];
        let (entry, _) = guard.lookup(&call).unwrap();
        let Value::Pair(envelope) = entry else { unreachable!() };
        let Value::Pair(row) = envelope.borrow().0.clone() else { unreachable!() };
        let Value::Pair(argument) = &args else { unreachable!() };
        let token = guard.pending_start(&call).unwrap();
        CharacterGuard::note_write(argument, true);
        let original = argument.borrow().0.clone();
        argument.borrow_mut().0 = Value::Character('😃');
        CharacterGuard::note_write(argument, true);
        argument.borrow_mut().0 = original;
        assert!(!guard.pending_finish(&token, &call), "argument edits must invalidate the pending call");
        let token = guard.pending_start(&call).unwrap();
        CharacterGuard::note_write(&row, false);
        row.borrow_mut().1 = text_value("11111111");
        assert!(guard.pending_finish(&token, &call), "cached row edits should be observed at completion");
        let reverse = [guard.binding("bel/gets").unwrap(), list([text_value("11111111"), guard.table.clone()]), Value::Nil, guard.globe.clone()];
        let (result, _) = guard.lookup(&reverse).unwrap();
        let Value::Pair(envelope) = result else { unreachable!() };
        assert!(identical(&envelope.borrow().0, &Value::Pair(row)));
    }

    #[test]
    fn pending_lookup_observes_unrelated_new_edited_row() {
        let (mut guard, globe, _, _) = fixture();
        let get = guard.binding("get").unwrap();
        let first = [get.clone(), list([Value::Character('😀'), guard.table.clone()]), Value::Nil, globe.clone()];
        let token = guard.pending_start(&first).unwrap();
        let other = [get, list([Value::Character('😁'), guard.table.clone()]), Value::Nil, globe];
        let (entry, _) = guard.lookup(&other).unwrap();
        let Value::Pair(envelope) = entry else { unreachable!() };
        let Value::Pair(row) = envelope.borrow().0.clone() else { unreachable!() };
        CharacterGuard::note_write(&row, false);
        row.borrow_mut().1 = text_value("0");
        assert!(guard.pending_finish(&token, &first), "an unrelated new edited row blocked pending lookup");
        let (result, _) = guard.lookup(&first).unwrap();
        let Value::Pair(envelope) = result else { unreachable!() };
        assert!(matches!(envelope.borrow().0, Value::Pair(_)));
    }

    #[test]
    fn pending_lookup_observes_new_row_renamed_to_requested_key() {
        let (mut guard, globe, _, _) = fixture();
        let get = guard.binding("get").unwrap();
        let first = [get.clone(), list([Value::Character('😀'), guard.table.clone()]), Value::Nil, globe.clone()];
        let token = guard.pending_start(&first).unwrap();
        let other = [get, list([Value::Character('😁'), guard.table.clone()]), Value::Nil, globe];
        let (entry, _) = guard.lookup(&other).unwrap();
        let Value::Pair(envelope) = entry else { unreachable!() };
        let Value::Pair(row) = envelope.borrow().0.clone() else { unreachable!() };
        CharacterGuard::note_write(&row, true);
        row.borrow_mut().0 = Value::Character('😀');
        assert!(guard.pending_finish(&token, &first));
        let (result, _) = guard.lookup(&first).unwrap();
        let Value::Pair(envelope) = result else { unreachable!() };
        assert!(identical(&envelope.borrow().0, &Value::Pair(row)));
    }

    #[test]
    fn abandoned_pending_tokens_are_swept() {
        let (mut guard, globe, _, _) = fixture();
        let call = [guard.binding("get").unwrap(),
            list([Value::Character('😀'), guard.table.clone()]), Value::Nil, globe];
        for _ in 0..100 {
            drop(guard.pending_start(&call).unwrap());
        }
        guard.sweep_pending();
        assert!(guard.pending.is_empty());
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_declines_optional_defaults_for_omitted_and_supplied_arguments() {
        let (guard, _, _, _) = fixture();
        let source = crate::Reader::new("(lit clo nil ((o x (get key chars))) x)").read_one().unwrap();
        let globals = super::super::GlobalBindings::default();
        assert!(guard.rejects_region_parameters(&source));
        assert!(!guard.region_avoids_lookup(&source, &Value::Nil, &globals));
        assert!(!guard.region_avoids_lookup(&source, &list([symbol("supplied")]), &globals));
        let later = crate::Reader::new("(lit clo nil (a b c d (o x (get key chars))) x)").read_one().unwrap();
        assert!(!guard.rejects_region_parameters(&later));
        assert!(!guard.region_avoids_lookup(&later, &Value::Nil, &globals));
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_parameter_precheck_reads_live_patterns_and_bounds_cycles() {
        let (guard, _, _, _) = fixture();
        let params = list([symbol("x"), list([symbol("t"), symbol("n"), symbol("whole")])]);
        let source = list([symbol("lit"), symbol("clo"), Value::Nil, params.clone(), symbol("x")]);
        assert!(guard.rejects_region_parameters(&source));
        assert!(!guard.region_avoids_lookup(&source, &Value::Nil, &super::super::GlobalBindings::default()));
        let Value::Pair(cell) = &params else { unreachable!() };
        cell.borrow_mut().1 = list([symbol("n")]);
        assert!(!guard.rejects_region_parameters(&source));
        cell.borrow_mut().1 = params.clone();
        assert!(!guard.rejects_region_parameters(&source));
        cell.borrow_mut().1 = Value::Nil;
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_rechecks_lookup_aliases_in_data_and_cyclic_literal_tails() {
        let (guard, _, _, _) = fixture();
        let mut globals = super::super::GlobalBindings::default();
        let alias = list([symbol("opaque")]);
        let text = text_value("ordinary text");
        let source = crate::Reader::new("(lit clo nil (x) x)").read_one().unwrap();
        let values = list([text, alias.clone()]);
        assert!(guard.region_avoids_lookup(&source, &values, &globals));
        let Value::Pair(cell) = &values else { unreachable!() };
        assert!(!cell.compact_seen.get());
        globals.insert("gets".into(), alias);
        assert!(!guard.region_avoids_lookup(&source, &values, &globals));
        assert!(!cell.compact_seen.get());
        let tail = list([symbol("lit")]);
        let Value::Pair(cell) = &tail else { unreachable!() };
        cell.borrow_mut().1 = Value::pair(guard.table.clone(), tail.clone());
        assert!(!guard.region_avoids_lookup(&source, &tail, &globals));
        cell.borrow_mut().1 = Value::Nil;
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_retries_after_large_walks_and_keeps_live_alias_checks() {
        let (guard, _, _, _) = fixture();
        let mut globals = super::super::GlobalBindings::default();
        let huge = text_value(&"z".repeat(LIMIT / 2));
        let medium = text_value(&"x".repeat(3000));
        assert!(guard.region_avoids_lookup(&Value::Nil, &medium, &globals));
        assert!(!guard.region_avoids_lookup(&Value::Nil, &huge, &globals));
        for _ in 0..7 {
            assert!(guard.region_avoids_lookup(&Value::Nil, &Value::Nil, &globals));
            assert_eq!(guard.region_avoids_lookup(&Value::Nil, &medium, &globals),
                !super::super::planner::enabled());
        }
        assert!(guard.region_avoids_lookup(&Value::Nil, &medium, &globals));
        globals.insert("gets".into(), Value::Character('x'));
        assert!(!guard.region_avoids_lookup(&Value::Nil, &medium, &globals));
        assert!(!guard.region_avoids_lookup(&Value::Nil, &huge, &globals));
        assert!(!guard.region_avoids_lookup(&Value::Nil, &medium, &globals));
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_checks_both_sides_of_wide_record_lists() {
        let (guard, _, _, _) = fixture();
        let globals = super::super::GlobalBindings::default();
        let shared = list([symbol("data")]);
        for index in [0, 511, 512, 599] {
            let row = list([shared.clone()]);
            let rows = Value::list((0..600).map(|i| {
                if i == index { row.clone() } else { shared.clone() }
            }), Value::Nil);
            let Value::Pair(cell) = &row else { unreachable!() };
            assert!(guard.region_avoids_lookup(&Value::Nil, &rows, &globals));
            cell.borrow_mut().0 = guard.table.clone();
            assert!(!guard.region_avoids_lookup(&Value::Nil, &rows, &globals));
            assert!(!cell.compact_seen.get());
            cell.borrow_mut().0 = shared.clone();
            assert!(guard.region_avoids_lookup(&Value::Nil, &rows, &globals));
        }
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_data_walk_charges_leaves_and_rechecks_atomic_aliases() {
        // A shared or cyclic suffix must go through the ordinary
        // identity-aware walk, even when it looks like long text.
        let text = text_value("xy");
        assert!(exhausts_text_budget(&text, 4));
        assert!(!exhausts_text_budget(&text, 5));
        let Value::Pair(first) = &text else { unreachable!() };
        let alias = first.borrow().1.clone();
        assert!(!exhausts_text_budget(&text, 4));
        let Value::Pair(last) = &alias else { unreachable!() };
        last.borrow_mut().1 = text.clone();
        assert!(!exhausts_text_budget(&text, 6));
        last.borrow_mut().1 = Value::Nil;
        drop(alias);
        assert!(exhausts_text_budget(&text, 3));

        let (guard, _, _, _) = fixture();
        let mut globals = super::super::GlobalBindings::default();
        // The arguments cost 2*n + 3 visits (each list cell and head,
        // the terminator, the root and the repeated suffix). The literal
        // and its body add two for LIMIT - 1. An ordinary list adds three.
        let suffix = list([Value::Character('x')]);
        let tail = Value::list((0..(LIMIT / 2 - 4)).map(|_| Value::Character('y')), suffix.clone());
        let shared = Value::pair(suffix, tail);
        let source = crate::Reader::new("(lit clo nil nil nil)").read_one().unwrap();
        assert!(!guard.text_budget.should_probe(512));
        assert!(guard.region_avoids_lookup(&source, &shared, &globals));
        assert!(!guard.region_avoids_lookup(&list([Value::Nil]), &shared, &globals));
        // Seven capped retries must expire even when the text probe
        // declines early. The next full inspection can accept the alias.
        if super::super::planner::enabled() {
            for _ in 0..7 {
                assert!(!guard.region_avoids_lookup(&source, &shared, &globals));
            }
        }
        assert!(guard.region_avoids_lookup(&source, &shared, &globals));
        assert!(!guard.text_budget.should_probe(512));
        let Value::Pair(root) = &shared else { unreachable!() };
        assert!(!root.compact_seen.get());
        globals.insert("gets".into(), Value::Character('x'));
        assert!(!guard.region_avoids_lookup(&source, &shared, &globals));
        let primitive = list([Value::Primitive(super::super::Primitive::FastLibrary)]);
        assert!(!guard.region_avoids_lookup(&Value::Nil, &primitive, &globals));
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    #[test]
    fn region_inspects_quoted_callable_bodies() {
        let (guard, _, _, _) = fixture();
        let source = crate::Reader::new("(lit clo nil nil (let f '(lit clo nil nil (get (rbel/char-from-codepoint (rbel/integer/from-text \"128512\")) chars)) (f)))").read_one().unwrap();
        assert!(!guard.region_avoids_lookup(&source, &Value::Nil, &super::super::GlobalBindings::default()));
    }

    #[test]
    fn pending_lookup_has_no_lifetime_limit_for_valid_cached_rows() {
        let (mut guard, globe, _, _) = fixture();
        for code in 0x1000..0x2000 {
            let character = char::from_u32(code).unwrap();
            let bits: String = character.to_string().bytes().flat_map(|byte| (0..8).rev().map(move |shift|
                if byte & (1 << shift) == 0 { '0' } else { '1' })).collect();
            guard.rows.push(Value::pair(Value::Character(character), text_value(&bits)));
        }
        let call = [guard.binding("get").unwrap(),
            list([Value::Character('😀'), guard.table.clone()]), Value::Nil, globe];
        let token = guard.pending_start(&call).expect("valid cached rows must not exhaust a lifetime limit");
        assert!(guard.pending_finish(&token, &call));
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn other_evaluator_write_invalidates_pending_token() {
        let mut owner = super::super::Evaluator::for_stdin_document().unwrap();
        let mut writer = super::super::Evaluator::for_stdin_document().unwrap();
        let globe = owner.globals["globe"].clone();
        let guard = owner.character_guard.as_mut().unwrap();
        let dependency = guard.nodes.first().unwrap().pair.clone();
        let original = dependency.borrow().0.clone();
        let call = [guard.binding("get").unwrap(),
            list([Value::Character('😀'), guard.table.clone()]), Value::Nil, globe];
        let token = guard.pending_start(&call).unwrap();
        writer.runtime_call("xar", vec![Value::Pair(dependency.clone()), symbol("temporary")]).unwrap();
        writer.runtime_call("xar", vec![Value::Pair(dependency), original]).unwrap();
        assert!(!owner.character_guard.as_mut().unwrap().pending_finish(&token, &call));
    }

    fn fixture() -> (CharacterGuard, Value, Value, Rc<Pair>) {
        let dependency = Value::pair(symbol("some-body"), Value::Nil);
        let get = list([symbol("find"), symbol("some")]);
        let gets = list([symbol("find"), symbol("some")]);
        let some = Value::pair(symbol("some"), dependency.clone());
        let globe = list([
            Value::pair(symbol("get"), get),
            Value::pair(symbol("bel/gets"), gets),
            some,
            Value::pair(symbol("bel/chars"), super::super::super::streams::characters()),
        ]);
        let marker = Value::pair(Value::Nil, Value::Nil);
        let guard = CharacterGuard::capture(globe.clone(), marker.clone(), None).unwrap();
        let Value::Pair(dependency) = dependency else { unreachable!() };
        (guard, globe, marker, dependency)
    }

    #[test]
    fn real_runtime_guard_captures_and_can_materialize() {
        let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
        let mut guard = evaluator.character_guard.take().expect("character guard not captured");
        let get = guard.expected.get("get").expect("missing get").clone();
        let args = list([Value::Character('😀'), guard.table.clone()]);
        let call = vec![get, args, Value::Nil, guard.globe.clone()];
        assert!(guard.lookup(&call).is_some(), "guard declined its own initial table");
    }

    #[test]
    fn mutated_public_lookup_closures_disable_character_materialization() {
        for name in ["get", "bel/gets"] {
            let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
            let guard = evaluator.character_guard.as_ref().unwrap();
            let callable = guard.binding(name).unwrap();
            let globe = guard.globe.clone();
            let table = guard.table.clone();
            let key = if name == "get" { Value::Character('😀') } else { text_value("11110000100111111001100010000000") };
            evaluator.runtime_call("xdr", vec![callable.clone(), Value::Nil]).unwrap();
            let guard = evaluator.character_guard.as_mut().unwrap();
            assert!(guard.lookup(&[callable, list([key, table]), Value::Nil, globe]).is_none(), "mutated {name} must decline");
        }
    }

    #[test]
    fn restored_runtime_fast_library_can_materialize() {
        let mut evaluator = super::super::Evaluator::for_stdin_document().unwrap();
        let guard = evaluator.character_guard.as_ref().expect("character guard not captured");
        let get = guard.expected.get("get").unwrap().clone();
        let call = vec![get, list([Value::Character('😀'), guard.table.clone()]), Value::Nil, guard.globe.clone()];
        let result = evaluator.runtime_call("rbel/fast-library", call).unwrap();
        assert!(!matches!(result, Value::Nil), "host fast-library declined");
    }

    #[test]
    fn detects_transitive_in_place_mutation_and_rebinding() {
        let (guard, globe, _, dependency) = fixture();
        assert!(guard.matches(&globe, &Value::Nil));
        CharacterGuard::note_write(&dependency, true);
        dependency.borrow_mut().0 = symbol("changed");
        assert!(!guard.matches(&globe, &Value::Nil));
        let (guard, globe, _, _) = fixture();
        let Value::Pair(first) = &globe else { unreachable!() };
        let Value::Pair(binding) = first.borrow().0.clone() else { unreachable!() };
        CharacterGuard::note_write(&binding, false);
        binding.borrow_mut().1 = symbol("rebound");
        assert!(!guard.matches(&globe, &Value::Nil));
    }

    #[test]
    fn materialized_lookup_returns_stable_real_row_and_reflects_mutation() {
        let (mut guard, globe, _, _) = fixture();
        let get = guard.expected.get("get").unwrap().clone();
        let gets = guard.expected.get("bel/gets").unwrap().clone();
        let table = guard.table.clone();
        let key = Value::Character('😀');
        let call = |f: Value, key: Value| vec![f, list([key, table.clone()]), Value::Nil, globe.clone()];
        let (first, changed) = guard.lookup(&call(get.clone(), key.clone())).unwrap();
        assert!(changed.is_none());
        let first = proper_list(first).unwrap().remove(0);
        let (again, changed) = guard.lookup(&call(get, key)).unwrap();
        assert!(changed.is_none());
        assert!(identical(&first, &proper_list(again).unwrap()[0]));
        let Value::Pair(row) = &first else { panic!("expected row") };
        let bits = row.borrow().1.clone();
        let (reverse, _) = guard.lookup(&call(gets, bits)).unwrap();
        assert!(identical(&first, &proper_list(reverse).unwrap()[0]));
        row.borrow_mut().1 = text_value("11111111");
        let gets = guard.expected.get("bel/gets").unwrap().clone();
        let (edited, _) = guard.lookup(&call(gets, text_value("11111111"))).unwrap();
        assert!(identical(&first, &proper_list(edited).unwrap()[0]));
        row.borrow_mut().0 = Value::Character('😃');
        let get = guard.expected.get("get").unwrap().clone();
        let (missing, _) = guard.lookup(&call(get, Value::Character('😀'))).unwrap();
        assert!(matches!(proper_list(missing).unwrap()[0], Value::Nil));
    }

    #[test]
    fn cached_row_collisions_preserve_physical_and_first_cached_priority() {
        let (mut guard, globe, _, _) = fixture();
        let get = guard.expected.get("get").unwrap().clone();
        let table = guard.table.clone();
        let call = |key| vec![get.clone(), list([Value::Character(key), table.clone()]), Value::Nil, globe.clone()];
        let (first, _) = guard.lookup(&call('😀')).unwrap();
        let first = proper_list(first).unwrap().remove(0);
        let (second, _) = guard.lookup(&call('😃')).unwrap();
        let second = proper_list(second).unwrap().remove(0);
        let Value::Pair(row) = &first else { panic!("expected row") };
        row.borrow_mut().0 = Value::Character('😃');
        let (found, _) = guard.lookup(&call('😃')).unwrap();
        assert!(identical(&first, &proper_list(found).unwrap()[0]));
        row.borrow_mut().0 = Value::Character('a');
        let (physical, _) = guard.lookup(&call('a')).unwrap();
        assert!(!identical(&first, &proper_list(physical).unwrap()[0]));
        let (found, _) = guard.lookup(&call('😃')).unwrap();
        assert!(identical(&second, &proper_list(found).unwrap()[0]));
    }

    #[test]
    fn watches_absent_names_without_rejecting_unrelated_definitions() {
        let (guard, globe, _, _) = fixture();
        let Value::Pair(first) = &globe else { unreachable!() };
        let Value::Pair(second) = first.borrow().1.clone() else { unreachable!() };
        let Value::Pair(third) = second.borrow().1.clone() else { unreachable!() };
        let Value::Pair(last) = third.borrow().1.clone() else { unreachable!() };
        let extra = Value::pair(symbol("unrelated-definition"), symbol("value"));
        let link = Value::pair(extra, Value::Nil);
        last.borrow_mut().1 = link.clone();
        assert!(guard.matches(&globe, &Value::Nil));
        let Value::Pair(link) = link else { unreachable!() };
        CharacterGuard::note_write(&link, false);
        link.borrow_mut().1 = Value::pair(Value::pair(symbol("some-body"), symbol("changed")), Value::Nil);
        assert!(!guard.matches(&globe, &Value::Nil));
    }

    #[test]
    fn borrowed_stack_character_guard_rechecks_keys_and_counts_the_terminator() {
        let marker = list([Value::Nil]);
        let cell = Value::pair(symbol("unrelated"), Value::Nil);
        let frame = list([list([marker.clone(), symbol("bind"), cell.clone()])]);
        let expected = HashMap::new();
        let absent = HashSet::from([Rc::<str>::from("absent")]);
        let allowed = |stack| ordinary_stack(stack, &marker, None, &expected, &absent);
        let stack = list([frame.clone()]);
        assert!(allowed(stack.clone()));
        let Value::Pair(pair) = &cell else { unreachable!() };
        pair.borrow_mut().0 = symbol("absent");
        assert!(!allowed(stack.clone()));
        pair.borrow_mut().0 = Value::Character('x');
        assert!(!allowed(stack));
        let plain = list([Value::Character('x')]);
        let limit = list(std::iter::repeat_n(plain.clone(), LIMIT - 1));
        assert!(allowed(limit.clone()));
        assert!(!allowed(Value::pair(plain, limit)));
    }

    #[test]
    fn rejects_dynamic_bindings_and_cyclic_stacks() {
        let (guard, globe, marker, _) = fixture();
        let cell = Value::pair(symbol("some"), Value::Nil);
        let frame = Value::pair(list([marker, symbol("bind"), cell]), Value::Nil);
        let stack = list([frame]);
        assert!(!guard.matches(&globe, &stack));
        let unrelated = Value::pair(symbol("unrelated-dynamic-name"), Value::Nil);
        let frame = Value::pair(list([guard.marker.clone(), symbol("bind"), unrelated]), Value::Nil);
        assert!(guard.matches(&globe, &list([frame])));
        let frame = Value::pair(Value::Nil, Value::Nil);
        let stack = Value::pair(frame, Value::Nil);
        let Value::Pair(link) = &stack else { unreachable!() };
        link.borrow_mut().1 = stack.clone();
        assert!(!guard.matches(&globe, &stack));
        link.borrow_mut().1 = Value::Nil;
    }
}
