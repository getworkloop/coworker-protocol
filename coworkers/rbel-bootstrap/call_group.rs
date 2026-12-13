//! Retain only the live bindings on a selected path to a private writer.
//! A non-tail call suspends on the *actual* Bel argument future. Its stack
//! can go straight back to mev, including saved source markers and aliases.
//! No group or cached address survives public dispatch.
use super::*;
use base::aot::group_scope::{Caller, State};

#[cfg(test)]
thread_local! {
    pub(super) static REUSED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static AVOIDED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static SUSPENSIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static CHAINED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static LONGEST: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static ENTERED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static RETURNED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static RECURSIVE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static COMMITTED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

struct Registers {
    names: Vec<Rc<str>>,
    slots: Vec<Value>,
}

impl Registers {
    // A selected binding reuses its actual environment, which may already
    // have escaped. Read only the bounded spine, never any slot's payload.
    fn read(mut lexical: Value, marker: &Value) -> Option<Self> {
        let mut names = Vec::new();
        let mut slots = Vec::new();
        for _ in 0..64 {
            let (key, value) = match lexical {
                Value::Nil => {
                    names.reverse();
                    slots.reverse();
                    return Some(Self { names, slots });
                }
                Value::Pair(ref link) => {
                    let (Value::Pair(cell), rest) = link.borrow().clone() else { return None };
                    lexical = rest;
                    let binding = cell.borrow().clone();
                    binding
                }
                _ => return None,
            };
            // An uninterned sequence placeholder cannot match a symbol.
            if matches!(&key, Value::Pair(p) if identical(&p.borrow().0, marker)) { continue; }
            names.push(local(&key)?);
            slots.push(value);
        }
        None
    }
}

// A caller and a child share storage but never their lexical names. Slots
// below the current base are owned by a suspended caller. Lower only the
// current view, then translate its relative offsets before execution.
fn relocate(code: &mut Code, base: usize) {
    match code {
        Code::Read(i) => *i += base,
        Code::Sequence(args) | Code::Branch(args) | Code::Logical(_, args)
        | Code::Primitive(_, args) | Code::List(args) | Code::Call(_, args)
        | Code::Bridge(_, _, args) | Code::Prefix(_, _, args) | Code::Traversal(_, args) => {
            for arg in args { relocate(arg, base); }
        }
        Code::Bind(_, init, body) => {
            relocate(init, base);
            relocate(body, base);
        }
        // The caller's environment may be public. Only a separate fresh
        // procedure may write. Preserve the laziness of unselected arms.
        Code::Write(..) | Code::Projection(..) | Code::Cursor(..) | Code::While(..) => {
            *code = Code::Exit { #[cfg(test)] form: "shared frame write".to_owned() };
        }
        Code::Constant(_) | Code::Exit { .. } => {}
    }
}

// Before a writer, lowering reads only the current public index and the
// selected member's source. Keep that code, never its result or admission
// proofs, until the group returns to the public evaluator.
#[derive(Default)]
struct Expressions {
    stamp: Option<SourceStamp>,
    entries: Vec<Expression>,
}

type SourceStamp = (crate::eval::CompilerDependencies, u64, u64, u64, u64);

struct Expression {
    // A weak token prevents address reuse without retaining the caller.
    source: std::rc::Weak<crate::Pair>,
    names: Box<[Rc<str>]>,
    base: usize,
    charge: usize,
    code: Code,
}

impl Expressions {
    fn synchronize(&mut self, e: &Evaluator, globe: &Value) {
        let revision = crate::eval::character_guard::globe_revision();
        let index = e.public_cells.as_ref().is_some_and(|index|
            index.revision == revision && identical(&index.root, globe));
        let current = (index && e.private_controls_current()).then(|| (
            e.compiler_dependencies(), e.public_syntax_revision, COMPILED_WRITES.get(),
            crate::eval::character_guard::region_syntax_revision(), revision,
        ));
        if current != self.stamp {
            self.entries.clear();
            self.stamp = current;
        }
    }

    // A committed writer can advance expansion revisions and fill private
    // sites. Lowering neither inspects nor fills them. Execution still runs
    // every instruction with the new slots and the actual live revision.
    fn lower<'a>(
        &'a mut self, activation: &mut Activation<'_>, form: &Value, names: &[Rc<str>],
        base: usize, scratch: &'a mut Option<Code>,
    ) -> Option<&'a Code> {
        let site = match form {
            Value::Pair(pair) if self.stamp.is_some() && activation.before_writer
                && !activation.projecting && !activation.assigning => Some(pair),
            _ => None,
        };
        if let Some(pair) = site {
            if let Some(index) = self.entries.iter().position(|entry|
                entry.source.as_ptr() == Rc::as_ptr(pair) && entry.base == base
                && entry.names.as_ref() == names && activation.syntax_left > entry.charge)
            {
                let entry = &self.entries[index];
                activation.syntax_left -= entry.charge;
                #[cfg(test)] {
                    REUSED.set(REUSED.get() + 1);
                    AVOIDED.set(AVOIDED.get() + entry.charge);
                }
                return Some(&entry.code);
            }
        }
        let initial = activation.syntax_left;
        let mut code = activation.lower(form, names, 16)?;
        relocate(&mut code, base);
        if let Some(pair) = site {
            // An exhausted subtree may contain a budget-dependent Exit.
            // Keep its original lazy behavior without remembering the plan.
            let charge = initial - activation.syntax_left;
            if activation.syntax_left != 0 && charge > 1 && self.entries.len() < 64 {
                self.entries.push(Expression {
                    source: Rc::downgrade(pair), names: names.into(), base, charge, code,
                });
                return Some(&self.entries.last()?.code);
            }
        }
        Some(scratch.insert(code))
    }
}

impl Registers {
    fn bind(&mut self, pattern: &Value, value: &Value) -> Option<()> {
        if self.slots.len() >= 256 { return None; }
        if matches!(pattern, Value::Pair(_)) {
            let [a, b] = fields(pattern)?;
            let (a, b) = (local(&a)?, local(&b)?);
            if a == b { return None; }
            let pair: [Value; 2] = fields(value)?;
            self.names.extend([a, b]);
            self.slots.extend(pair);
        } else {
            self.names.push(local(pattern)?);
            self.slots.push(value.clone());
        }
        Some(())
    }
}

// Defer only the construction of a binding, never a caller's effect.
// On a private return the recipe is simply discarded. Before a write,
// materialize each still-live caller with the canonical Bel expander.
// A missing site means to use the expander's own generated next form.
enum Binding {
    Member(Value, Vec<Value>, Value),
    Wait(Option<Value>, Value),
    Ready(Option<Value>, Value, Value),
    Expand(Option<Value>),
}

#[derive(Default)]
struct Group {
    expressions: Expressions,
    returns: Vec<Value>,
    bindings: Vec<Binding>,
    entered: Vec<Value>,
    declined: Vec<Value>,
    origin: Option<Value>,
    #[cfg(test)] calls: usize,
    #[cfg(test)] returned: usize,
    #[cfg(test)] revisits: usize,
}

impl Group {
    fn link(&mut self, e: &mut Evaluator, globe: &Value, source: &Value) -> Option<()> {
        // A failed lookup alone proves nothing. The same dependency walk
        // must fail without touching even one previously cold syntax cell.
        // Only fresh-slot writes may separate segments of this invocation.
        if !self.declined.iter().any(|prior| identical(prior, source))
            && e.prepared_activation_helper(source, globe).is_none() {
            e.read_only_decline(source, globe)?;
            self.declined.push(source.clone());
        }
        let visited = self.entered.iter().any(|previous| identical(previous, source));
        if !visited {
            if self.entered.len() == 24 { return None; }
            self.entered.push(source.clone());
        }
        #[cfg(test)] {
            self.calls += 1;
            if visited { self.revisits += 1; }
        }
        Some(())
    }

    fn restore(&mut self, e: &mut Evaluator, mut state: State, caller: &Caller<'_>) -> Option<Value> {
        for binding in self.bindings.drain(..) {
            let (site, ready, expected) = match binding {
                Binding::Member(params, args, body) => {
                    state = caller.member(e, &params, args, &body, state.stack)?;
                    continue;
                }
                Binding::Wait(site, init) => (site, None, Some(init)),
                Binding::Ready(site, init, result) => (site, Some((init, result)), None),
                Binding::Expand(site) => (site, None, None),
            };
            if let Some(site) = site { state.form = site; }
            let (next, suspended) = caller.bind(e, &state, ready)?;
            if let Some(initializer) = expected {
                if !suspended || !identical(&next.form, &initializer)
                    || self.returns.len() >= 64 { return None; }
                self.returns.push(next.stack.clone());
                #[cfg(test)] SUSPENSIONS.set(SUSPENSIONS.get() + 1);
            } else if suspended { return None; }
            state = next;
        }
        Some(state.stack)
    }
}

impl Evaluator {
    // Start at a binding with another potential call ahead, or a call
    // whose own sequential bindings can suspend a recursive invocation.
    // A standalone test or projection provides no writing boundary.
    pub(in crate::eval) fn group_entry(
        &self, init: &Value, env: &Value, body: &Value, globe: &Value, nested: bool,
    ) -> bool {
        fn unwrap_body(body: &Value) -> Option<Value> {
            if !head(body, &["rbel/source-body"]) { return Some(body.clone()); }
            let [_, _, body] = fields(body)?;
            Some(body)
        }
        let user = |name: &Rc<str>| ordinary(name) && !self.library.all.expected.contains_key(name)
            && !self.library.cursor.expected.contains_key(name);
        let Value::Pair(call) = init else { return false };
        let call = call.borrow();
        if !matches!(&call.0, Value::Symbol(name) if user(name)) { return false; }
        let Some(body) = unwrap_body(body) else { return false };
        let direct = !nested && matches!(&body, Value::Pair(p)
            if matches!(&p.borrow().0, Value::Symbol(name) if user(name)));
        if !direct {
            let Some(Value::Pair(cell)) = self.compiler_public_cell(&call.0, globe, usize::MAX)
                else { return false };
            let Some([_, _, Value::Nil, _, callee]) = fields(&cell.borrow().1) else { return false };
            let Some(callee) = unwrap_body(&callee) else { return false };
            if !head(&callee, &["withs"]) {
                if !head(&callee, &["let"]) && candidate(&callee).is_none() { return false; }
                if nested {
                    let Value::Pair(site) = body else { return false };
                    if !matches!(&site.borrow().1, Value::Pair(p) if matches!(p.borrow().0, Value::Pair(_))) {
                        return false;
                    }
                } else if !head(&body, &["let", "withs"]) { return false; }
            }
        }
        // Multiple suspended calls cost more than a short text traversal.
        // A bounded local lookup here is only a reason to leave early.
        // Actual lexical and dynamic resolution still runs in the compiler.
        if let Some([key @ Value::Symbol(_)]) = fields(&call.1) {
            if let Some(Value::Pair(cell)) = base::aot::live_association(&key, env.clone()) {
                let mut value = cell.borrow().1.clone();
                for _ in 0..16 {
                    let Value::Pair(pair) = value else { break };
                    let pair = pair.borrow();
                    if !matches!(pair.0, Value::Character(_)) { break; }
                    if matches!(pair.1, Value::Nil) { return false; }
                    value = pair.1.clone();
                }
            }
        }
        true
    }

    pub(in crate::eval) fn fold_call_group(
        &mut self, state: State, caller: &Caller<'_>, globe: &Value, pending: bool,
    ) -> Option<(Value, Value, Option<Value>)> {
        if !self.private_controls_current() || !self.trusted_bundled_dependencies_current()
            || !self.region_sources_current() || !self.stable_embedded_printer_spelling()
            || !self.library_definitions_current() || !identical(globe, self.globals.get("globe")?)
            || !self.library.matches(globe) || !self.library.cursor.matches(globe)
            || !identical(self.library.cursor.expected.get("vmark")?, self.globals.get("vmark")?)
            || base::aot::no_location(&state.stack, self.globals.get("smark")?) != Some(true)
            || base::function_observer::active() {
            return None;
        }
        region_stack(state.stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        #[cfg(test)] ATTEMPTS.set(ATTEMPTS.get() + 1);
        let mut group = Group::default();
        if pending { group.returns.push(state.stack.clone()); }
        let mut entry = Some(state);
        let mut procedures = HashMap::new();
        // The last committed value owns the complete public exit. Evaluating
        // another closed writer can discard only work since this checkpoint.
        // In particular its failure cannot replay a successful predecessor.
        let mut checkpoint: Option<(Value, Value, Option<Value>)> = None;
        for _index in 0..64 {
            let attempt = self.with_expansion_history(|e| {
                let state = if let Some(state) = entry.take() {
                    state
                } else {
                    let (answer, stack, _) = checkpoint.as_ref()?;
                    caller.follow(e, stack, &group.returns.pop()?, answer)?
                };
                let stack = state.stack.clone();
                let mut activation = Activation {
                    e, globe, stack: &stack, projecting: false, assigning: false, skipped_dispatch: true,
                    skipped_primitive: false, procedures: std::mem::take(&mut procedures),
                    before_writer: true, syntax_left: 1536, steps: 131072, writes: 0, iterations: 0,
                };
                let exit = activation.segment(state, caller, &mut group)?;
                if activation.writes == 0 || activation.skipped_dispatch || activation.skipped_primitive {
                    return None;
                }
                let revision = activation.e.expansion_revision.checked_add(activation.writes as u64)?;
                procedures = activation.procedures;
                Some((exit, revision, activation.iterations))
            });
            let Some((exit, revision, _iterations)) = attempt else { break };
            self.expansion_revision = revision;
            checkpoint = Some(exit);
            #[cfg(test)] {
                ENTERED.set(ENTERED.get() + group.calls);
                RETURNED.set(RETURNED.get() + group.returned);
                RECURSIVE.set(RECURSIVE.get() + group.revisits);
                COMMITTED.set(COMMITTED.get() + 1);
                ITERATIONS.set(ITERATIONS.get() + _iterations);
                if _index > 0 { CHAINED.set(CHAINED.get() + 1); }
                LONGEST.set(LONGEST.get().max(_index + 1));
                group.calls = 0;
                group.returned = 0;
                group.revisits = 0;
            }
            if group.returns.is_empty() { break; }
        }
        checkpoint
    }
}

impl Activation<'_> {
    // Only between two actual Bel boundaries. Neither the carrier of
    // an unread tail nor the spelling to count can be used as a callback.
    // Let the existing host copy of Bel own the answer and its identity.
    pub(super) fn prefix(
        &mut self, drop: bool, host: &Value, args: &[Code], slots: &mut Vec<Value>, depth: usize,
    ) -> Option<Value> {
        // A cached helper can be entered again by the committing writer.
        if !self.before_writer || self.assigning || self.writes != 0 { return None; }
        let values = self.values(args, slots, depth)?;
        if self.writes != 0 { return None; }
        self.skipped_dispatch = true;
        if drop {
            let [n, _] = values.as_slice() else { return None };
            base::aot::whole_length(n, 16)?;
            // The installed whole-drop checks only count cells of the
            // spine and wraps the actual suffix, including a nil suffix.
            let result = self.e.call(host.clone(), values, &Scope::default(), 0).ok()?;
            let [suffix] = fields(&result)?;
            Some(suffix)
        } else {
            let [items] = values.as_slice() else { return None };
            let length = parts(items.clone())?.len();
            let result = self.e.call(host.clone(), values, &Scope::default(), 0).ok()?;
            (base::aot::whole_length(&result, 16)? == length).then_some(result)
        }
    }

    fn condition(
        &mut self, test: &Value, locals: &mut Registers, base: usize, expressions: &mut Expressions,
    ) -> Option<Value> {
        // Only the sealed, primitive operator on bounded strings. Use the
        // actual public primitive bridge, including its private expansions.
        if head(test, &["="]) {
            let [key, left, right] = fields(test)?;
            let Value::Symbol(name) = &key else { return None };
            if locals.names[base..].contains(name)
                || !matches!(base::aot::live_association(&key, self.e.globals.get("forms")?.clone())?, Value::Nil)
                || !matches!(base::aot::live_association(&key, self.e.library.all.expected.get("forms")?.clone())?, Value::Nil)
                || !identical(&self.binding(&key)?, self.e.library.all.expected.get("=")?)
                || !matches!(fields(self.e.library.all.expected.get("=")?),
                    Some([Value::Symbol(t), Value::Symbol(p), Value::Symbol(op)])
                        if t.as_ref() == "lit" && p.as_ref() == "prim" && op.as_ref() == "=")
            { return None; }
            let mut operands = self.expressions(&[left, right], &locals.names[base..], 16);
            for code in &mut operands { relocate(code, base); }
            let values = self.values(&operands, &mut locals.slots, 32)?;
            for value in &values {
                if !parts(value.clone())?.iter().all(|c| matches!(c, Value::Character(_))) { return None; }
            }
            let machine = list([Value::Nil, self.globe.clone()]);
            return self.e.runtime_call("applyprim", vec![key, list(values), Value::Nil, Value::Nil, machine]).ok();
        }
        let mut scratch = None;
        let code = expressions.lower(self, test, &locals.names[base..], base, &mut scratch)?;
        self.run(code, &mut locals.slots, 32)
    }

    fn segment(
        &mut self, mut state: State, caller: &Caller<'_>, group: &mut Group,
    ) -> Option<(Value, Value, Option<Value>)> {
        group.expressions.synchronize(self.e, self.globe);
        for _ in 0..64 {
            let mut slots = Registers::read(state.lexical.clone(), self.e.globals.get("vmark")?)?;
            group.bindings.clear();
            match self.selected(group, &mut slots, 0, &state.form, 40)? {
                Endpoint::Returned(value) => {
                    let pending = group.returns.pop()?;
                    state = caller.follow(self.e, &state.stack, &pending, &value)?;
                    #[cfg(test)] { group.returned += 1; }
                }
                Endpoint::Writer(source, args, through) => {
                    let stack = group.restore(self.e, state, caller)?;
                    self.skipped_dispatch = true;
                    self.before_writer = false;
                    let value = self.invoke(&source, args, 32, through)?;
                    return Some((value, stack, group.origin.clone()));
                }
            }
        }
        None
    }

    // Match only a writing entry or a possible user call in tail position.
    // The selected call must actually write to commit this segment.
    fn writer(&self, body: &Value) -> bool {
        let Some([_, _, _, branch]) = fields(body) else { return false };
        let Some([_, _, yes, no]) = fields(&branch) else { return false };
        [yes, no].iter().any(|arm| matches!(fields(arm), Some([Value::Symbol(op), _])
            if ordinary(&op) && !self.e.library.all.expected.contains_key(&op)
                && !self.e.library.cursor.expected.contains_key(&op)))
    }

    fn selected(
        &mut self, group: &mut Group, regs: &mut Registers, base: usize, form: &Value, depth: usize,
    ) -> Option<Endpoint> {
        self.syntax_left = self.syntax_left.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        if self.writes != 0 || group.bindings.len() > 96 { return None; }
        #[cfg(test)] if TRACE.get() {
            eprintln!("select {} depth={} live={} base={}", label(form), depth, group.bindings.len(), base);
        }
        if head(form, &["if"]) {
            let arms = parts(form.clone())?;
            for arm in arms[1..].chunks(2) {
                if let [last] = arm { return self.selected(group, regs, base, last, depth); }
                let test = self.condition(&arm[0], regs, base, &mut group.expressions)?;
                if self.writes != 0 { return None; }
                if !matches!(test, Value::Nil) {
                    return self.selected(group, regs, base, &arm[1], depth);
                }
            }
            return Some(Endpoint::Returned(Value::Nil));
        }
        let saved = (group.bindings.len(), regs.slots.len());
        let result = if head(form, &["let", "withs", "do"]) {
            if form.source_site().is_some() { group.origin = Some(form.clone()); }
            self.select_bindings(group, regs, base, form, depth)?
        } else {
            let mut scratch = None;
            let code = group.expressions.lower(self, form, &regs.names[base..], base, &mut scratch)?;
            if let Code::Call(source, operands) = code {
                if form.source_site().is_some() { group.origin = Some(form.clone()); }
                let source = source.clone();
                let args = self.values(operands, &mut regs.slots, 32)?;
                if self.writes != 0 { return None; }
                let Value::Pair(ref pair) = source else { return None };
                if self.e.library.targets.contains_key(&Rc::as_ptr(pair)) {
                    Endpoint::Returned(self.invoke(&source, args, 32, false)?)
                } else {
                    let [Value::Symbol(tag), Value::Symbol(kind), Value::Nil, params, body] =
                        fields(&source)? else { return None };
                    if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
                    let names = parts(params.clone())?;
                    if names.len() != args.len() || regs.slots.len() + args.len() > 256 { return None; }
                    let start = regs.slots.len();
                    for name in &names {
                        let name = local(name)?;
                        if regs.names[start..].contains(&name) { return None; }
                        regs.names.push(name);
                    }
                    group.link(self.e, self.globe, &source)?;
                    let entry = if head(&body, &["rbel/source-body"]) {
                        let [_, _, entry] = fields(&body)?;
                        entry
                    } else { body.clone() };
                    let through = match candidate(&entry) {
                        Some(Entry::Procedure) => Some(false),
                        Some(Entry::ThroughWrite) if self.writer(&entry) => Some(true),
                        _ => None,
                    };
                    if let Some(through) = through {
                        if args.len() == 1 && short_text_argument(&list(args.clone())) { return None; }
                        return Some(Endpoint::Writer(source, args, through));
                    }
                    regs.slots.extend_from_slice(&args);
                    group.bindings.push(Binding::Member(params, args, body));
                    self.selected(group, regs, start, &entry, depth)?
                }
            } else {
                Endpoint::Returned(self.run(code, &mut regs.slots, 32)?)
            }
        };
        if self.writes != 0 { return None; }
        if matches!(result, Endpoint::Returned(_)) {
            group.bindings.truncate(saved.0);
            regs.names.truncate(saved.1);
            regs.slots.truncate(saved.1);
        }
        Some(result)
    }

    fn select_bindings(
        &mut self, group: &mut Group, regs: &mut Registers, base: usize, form: &Value, depth: usize,
    ) -> Option<Endpoint> {
        let forms = parts(form.clone())?;
        let [op @ Value::Symbol(name), args @ ..] = forms.as_slice() else { return None };
        if !self.e.library.all.expected.contains_key(name)
            || !matches!(base::aot::live_association(op, self.e.globals.get("forms")?.clone())?, Value::Nil)
            || !matches!(base::aot::live_association(op, self.e.library.all.expected.get("forms")?.clone())?, Value::Nil)
        { return None; }
        let nested;
        let (mut pending, body) = match (name.as_ref(), args) {
            ("let", [_, _, _, ..]) => (&args[..2], &args[2..]),
            ("withs", [pairs, body @ ..]) => {
                nested = parts(pairs.clone())?;
                (nested.as_slice(), body)
            }
            ("do", _) => (&args[..0], args),
            _ => return None,
        };
        let mut site = Some(form.clone());
        while let [pattern, init, rest @ ..] = pending {
            group.bindings.push(Binding::Wait(site.clone(), init.clone()));
            let result = self.selected(group, regs, base, init, depth)?;
            let Endpoint::Returned(value) = result else { return Some(result) };
            group.bindings.pop()?;
            regs.bind(pattern, &value)?;
            group.bindings.push(Binding::Ready(site.take(), init.clone(), value));
            #[cfg(test)] { group.returned += 1; }
            pending = rest;
        }
        if !pending.is_empty() { return None; }
        if name.as_ref() == "withs" {
            // The final expansion produces a real do form, possibly with
            // just one body expression. Its source frame is observable.
            group.bindings.push(Binding::Expand(site.take()));
        }
        match body {
            [expr] => {
                if name.as_ref() != "let" { group.bindings.push(Binding::Expand(site)); }
                self.selected(group, regs, base, expr, depth)
            }
            [first, last] => {
                group.bindings.push(Binding::Wait(site.clone(), first.clone()));
                let result = self.selected(group, regs, base, first, depth)?;
                let Endpoint::Returned(value) = result else { return Some(result) };
                group.bindings.pop()?;
                group.bindings.push(Binding::Ready(site, first.clone(), value));
                self.selected(group, regs, base, last, depth)
            }
            // A longer do introduces nested immediate applications. Keep
            // their arguments and source locations in the public evaluator.
            _ => None,
        }
    }
}

enum Endpoint {
    Returned(Value),
    Writer(Value, Vec<Value>, bool),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(e: &mut Evaluator, text: &str) -> Value {
        let form = crate::Reader::new(text).read_one().unwrap();
        e.runtime_call("bootstrap-evaluator", vec![form]).unwrap()
    }

    fn sample() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for def in [
            "(def split-group (xs) (list (car xs) (cdr xs)))",
            "(def finish-group (x) (set x x) (list x))",
            "(def group-a (xs) (withs ((v rest) (split-group xs))
                (if rest (group-b rest) (finish-group v))))",
            "(def group-b (xs) (let (v rest) (split-group xs)
                (if rest (let answer (group-a rest) (join v answer)) (finish-group v))))",
            "(def group-wrap (xs) (let tail (group-a xs) (list (cdr xs) tail)))",
        ] { run(&mut e, def); }
        e
    }

    #[test]
    fn activation_group_expression_requires_the_same_slots_and_syntax_budget() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        e.public_cell(&symbol("car"), &globe).unwrap();
        let mut activation = Activation {
            e: &mut e, globe: &globe, stack: &Value::Nil, projecting: false, assigning: false,
            skipped_dispatch: true, skipped_primitive: false, procedures: HashMap::new(),
            before_writer: true, syntax_left: 128, steps: 128, writes: 0, iterations: 0,
        };
        let mut expressions = Expressions::default();
        expressions.synchronize(activation.e, &globe);
        let form = crate::Reader::new("(car x)").read_one().unwrap();
        let Value::Pair(pair) = &form else { unreachable!() };
        let names: [Rc<str>; 2] = ["x".into(), "y".into()];
        let mut slots = vec![list([symbol("a")]), list([symbol("b")]), list([symbol("c")])];
        let mut evaluate = |a: &mut Activation<'_>, table: &mut Expressions, scope: &[Rc<str>], base| {
            let mut scratch = None;
            let code = table.lower(a, &form, scope, base, &mut scratch)?;
            a.run(code, &mut slots, 16)
        };
        REUSED.set(0);
        AVOIDED.set(0);
        crate::assert_value(&evaluate(&mut activation, &mut expressions, &names, 0).unwrap(), "a");
        crate::assert_value(&evaluate(&mut activation, &mut expressions, &names, 0).unwrap(), "a");
        assert_eq!((REUSED.get(), AVOIDED.get(), activation.syntax_left), (1, 2, 124));
        crate::assert_value(&evaluate(&mut activation, &mut expressions, &names, 1).unwrap(), "b");
        let shadow = [names[0].clone(), names[0].clone()];
        crate::assert_value(&evaluate(&mut activation, &mut expressions, &shadow, 0).unwrap(), "b");
        assert!(evaluate(&mut activation, &mut expressions, &["x".into(), "car".into()], 0).is_none());
        activation.syntax_left = 1;
        assert!(evaluate(&mut activation, &mut expressions, &names, 0).is_none());
        assert_eq!(REUSED.get(), 1);
        assert!(!pair.public_syntax.get());
        // Only the ordinary preparer may mark syntax. Model an existing
        // watch and a peer source edit with no local revision change.
        pair.public_syntax.set(true);
        let revision = activation.e.public_syntax_revision;
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![form.clone(), symbol("cdr")]).unwrap();
        assert_eq!(activation.e.public_syntax_revision, revision);
        expressions.synchronize(activation.e, &globe);
        assert!(expressions.entries.is_empty());
        activation.syntax_left = 16;
        crate::assert_value(&evaluate(&mut activation, &mut expressions, &names, 0).unwrap(), "nil");
        assert_eq!(REUSED.get(), 1);
    }

    #[test]
    fn activation_group_expression_reuses_code_across_real_private_writes() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        for form in [
            "(def descend-item (xs) (let next (finish-group (cdr xs)) (visit-item (car next))))",
            "(def visit-item (xs) (if (cdr xs) (descend-item xs) (finish-group xs)))",
            "(set group-data '(a b c d e f g))",
        ] { run(&mut e, form); }
        let program = "(descend-item group-data)";
        run(&mut e, program);
        let suffix = run(&mut e, "(cdr (cdr (cdr (cdr (cdr (cdr group-data))))))");
        let before = e.expansion_revision;
        REUSED.set(0);
        CHAINED.set(0);
        let result = run(&mut e, program);
        crate::assert_value(&result, "((g))");
        assert!(identical(&fields::<1>(&result).unwrap()[0], &suffix));
        assert_eq!(e.expansion_revision, before + 7);
        assert!(CHAINED.get() > 0 && REUSED.get() > 0);
        run(&mut e, "(def visit-item (xs) (finish-group (car xs)))");
        crate::assert_value(&run(&mut e, program), "(b)");
        crate::assert_value(&run(&mut e, "(catch (dyn visit-item (fn (xs) (throw xs))
            (descend-item group-data)))"), "(b c d e f g)");
    }

    #[test]
    fn activation_group_follows_completed_writers_with_the_real_result_tail() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(def group-step (xs) (set xs (cdr xs)) (list xs))");
        run(&mut e, "(def group-sequence (xs)
            (let a (group-step xs)
              (let b (group-step (car a))
                (let c (group-step (car b)) (list (car a) (car b) (car c))))))");
        run(&mut e, "(set chain-input '(a b c d))");
        run(&mut e, "(group-sequence chain-input)");
        let expected = run(&mut e, "(cdr chain-input)");
        COMMITTED.set(0); CHAINED.set(0); LONGEST.set(0);
        let before = e.expansion_revision;
        let result = run(&mut e, "(list 'before (group-sequence chain-input) 'after)");
        crate::assert_value(&result, "(before ((b c d) (c d) (d)) after)");
        let [_, values, _] = fields(&result).unwrap();
        let [first, second, third] = fields(&values).unwrap();
        assert!(identical(&first, &expected));
        let (Value::Pair(first), Value::Pair(second)) = (&first, &second) else { unreachable!() };
        assert!(identical(&first.borrow().1, &Value::Pair(second.clone())));
        assert!(identical(&second.borrow().1, &third));
        assert_eq!(e.expansion_revision, before + 3);
        assert_eq!((COMMITTED.get(), CHAINED.get(), LONGEST.get()), (3, 2, 3));
    }

    #[test]
    fn activation_group_exits_from_the_last_commit_on_capture_or_failed_child() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(def group-resumable (x)
            (let a (finish-group x)
              (let b (finish-group (car a))
                (let tag (ccc (fn (k) (set saved-later k) 'first)) (list tag b)))))");
        run(&mut e, "(group-resumable 'warm)");
        COMMITTED.set(0); CHAINED.set(0);
        crate::assert_value(&run(&mut e, "(group-resumable 'x)"), "(first (x))");
        assert_eq!((COMMITTED.get(), CHAINED.get()), (2, 1));
        let before = e.expansion_revision;
        for tag in ["again", "last"] {
            crate::assert_value(&run(&mut e, &format!("(saved-later '{tag})")), &format!("({tag} (x))"));
        }
        assert_eq!(before, e.expansion_revision);
        run(&mut e, "(set group-events (list nil))");
        run(&mut e, "(def group-effect (x) (set x x) (xdr group-events (join x (cdr group-events))) (list x))");
        run(&mut e, "(def group-two (x) (let a (finish-group x) (let b (group-effect (car a)) b)))");
        run(&mut e, "(group-two 'warm)");
        COMMITTED.set(0); CHAINED.set(0);
        let before = e.expansion_revision;
        crate::assert_value(&run(&mut e, "(group-two 'once)"), "(once)");
        assert_eq!(e.expansion_revision, before + 3);
        assert_eq!((COMMITTED.get(), CHAINED.get()), (1, 0));
        crate::assert_value(&run(&mut e, "group-events"), "(nil once warm)");
    }

    #[test]
    fn activation_group_reenters_mutual_members_and_resumes_actual_futures() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(set group-data '(a b c d e))");
        let rest = run(&mut e, "(cdr group-data)");
        run(&mut e, "(group-wrap group-data)");
        let revision = e.expansion_revision;
        ENTERED.set(0); RETURNED.set(0); RECURSIVE.set(0); COMMITTED.set(0);
        let answer = run(&mut e, "(group-wrap group-data)");
        crate::assert_value(&answer, "((b c d e) (b d e))");
        let [tail, _] = fields(&answer).unwrap();
        assert!(identical(&tail, &rest));
        assert_eq!(e.expansion_revision, revision + 1);
        assert_eq!(COMMITTED.get(), 1);
        assert!(ENTERED.get() >= 9 && RETURNED.get() >= 5 && RECURSIVE.get() >= 3);
        for (expr, expected) in [
            ("(let group-a (fn (xs) (list 'local)) (let a (group-a group-data) a))", "(local)"),
            ("(catch (dyn split-group (fn (xs) (throw (car xs))) (group-wrap group-data)))", "a"),
            ("(onerr 'failed (group-wrap 'bad))", "failed"),
        ] { crate::assert_value(&run(&mut e, expr), expected); }
    }

    #[test]
    fn activation_group_keeps_effects_capture_and_escaping_cells_after_handoff() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(group-wrap '(x y z))");
        run(&mut e, "(def group-resume (xs) (let result (group-a xs)
            (let tag (ccc (fn (k) (set group-saved k) 'first)) (list tag result))))");
        COMMITTED.set(0);
        crate::assert_value(&run(&mut e, "(group-resume '(x y z))"), "(first (y z))");
        assert_eq!(COMMITTED.get(), 1);
        let revision = e.expansion_revision;
        for tag in ["second", "third"] {
            let result = run(&mut e, &format!("(group-saved '{tag})"));
            crate::assert_value(&result, &format!("({tag} (y z))"));
        }
        assert_eq!(e.expansion_revision, revision);
        run(&mut e, "(set group-data '(x y z))");
        run(&mut e, "(set group-read (let answer (group-a group-data) (fn () (list answer group-data))))");
        run(&mut e, "(xar group-data 'changed)");
        crate::assert_value(&run(&mut e, "(group-read)"), "((y z) (changed y z))");
        run(&mut e, "(set group-log (list nil))");
        run(&mut e, "(set finish-group (fn (x) (set x x) (xdr group-log (join x (cdr group-log))) (list x)))");
        crate::assert_value(&run(&mut e, "(group-wrap '(a b c))"), "((b c) (b c))");
        crate::assert_value(&run(&mut e, "group-log"), "(nil c)");
    }

    #[test]
    fn activation_group_rechecks_public_operators_and_peer_source_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(def group-pick (xs) (car xs))");
        run(&mut e, "(def group-call (xs) (let a (group-pick xs) (finish-group a)))");
        let source = run(&mut e, "group-pick");
        let [_, _, _, _, body] = fields(&source).unwrap();
        let form = if head(&body, &["rbel/source-body"]) {
            let [_, _, form] = fields(&body).unwrap();
            form
        } else { body };
        run(&mut e, "(group-call '(a b))");
        COMMITTED.set(0);
        crate::assert_value(&run(&mut e, "(group-call '(a b))"), "(a)");
        assert_eq!(COMMITTED.get(), 1);
        let group_form = crate::Reader::new("(let a (group-pick xs) (finish-group a))").read_one().unwrap();
        let lexical = list([Value::pair(symbol("xs"), list([symbol("a"), symbol("b")]))]);
        let probe = |e: &mut Evaluator| base::aot::group_scope::probe(e, group_form.clone(), lexical.clone());
        crate::assert_value(&probe(&mut e).unwrap(), "(a)");
        run(&mut e, "(set group-old group-pick)");
        run(&mut e, "(set group-pick (fn (xs) (car (cdr xs))))");
        crate::assert_value(&run(&mut e, "(group-call '(a b))"), "(b)");
        run(&mut e, "(set group-pick group-old)");
        crate::assert_value(&run(&mut e, "(group-call '(a b))"), "(a)");
        peer.runtime_call("xar", vec![form.clone(), symbol("cdr")]).unwrap();
        assert!(!e.region_sources_current());
        let before = (e.expansion_revision, e.public_syntax_revision);
        assert!(probe(&mut e).is_none());
        assert_eq!(before, (e.expansion_revision, e.public_syntax_revision));
        // Let the actual helper synchronize the peer's syntax clock. Even
        // if its source is restored, the old group proof must not reappear.
        for (op, expected) in [("", "(b)"), ("", "(b)"), ("car", "a")] {
            if !op.is_empty() { peer.runtime_call("xar", vec![form.clone(), symbol(op)]).unwrap(); }
            crate::assert_value(&run(&mut e, "(group-pick '(a b))"), expected);
            assert!(probe(&mut e).is_none());
        }
    }
    #[test]
    fn activation_group_keeps_operand_recursion_separate_from_the_suspended_lexical() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(def end-of (xs) (if (cdr xs) (end-of (cdr xs)) (car xs)))");
        run(&mut e, "(def sink (x) (set x x) (list x))");
        run(&mut e, "(def tail-call (xs) (let item (end-of xs)
            (if item (sink (list item (end-of xs))) (err 'missing))))");
        run(&mut e, "(def middle (xs) (withs (x (tail-call xs) y (sink (car x)))
            (if (car y) (list y xs) (err 'unselected))))");
        run(&mut e, "(set slot-rows '((a) (b) (c)))");
        let last = run(&mut e, "(car (cdr (cdr slot-rows)))");
        run(&mut e, "(middle slot-rows)");
        COMMITTED.set(0);
        let before = e.expansion_revision;
        let result = run(&mut e, "(middle slot-rows)");
        assert_eq!(e.expansion_revision, before + 2);
        crate::assert_value(&result, "((((c) (c))) ((a) (b) (c)))");
        let [ys, _] = fields(&result).unwrap();
        let [row] = fields(&ys).unwrap();
        let [x, y] = fields(&row).unwrap();
        assert!(identical(&x, &last) && identical(&x, &y));
        assert!(COMMITTED.get() > 0);
        crate::assert_value(&run(&mut e, "(onerr 'missing (middle nil))"), "missing");
        crate::assert_value(&run(&mut e, "(catch (dyn end-of (fn (_) (throw 'changed)) (middle slot-rows)))"), "changed");
    }

    #[test]
    fn activation_group_leaves_the_deferred_closure_in_the_actual_return_frame() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        for definition in [
            "(def touch-slot (v) (set v v) (list v))",
            "(def visit-slot (v) (withs (first (touch-slot v) second (touch-slot (car first)))
                (let now (ccc (fn (k) (set slot-resume k) 'initial))
                  (fn () (list now (car first) (car second) (car v))))))",
            "(set slot-live '(original))",
        ] { run(&mut e, definition); }
        run(&mut e, "(visit-slot slot-live)");
        CHAINED.set(0);
        let original = run(&mut e, "(visit-slot slot-live)");
        assert!(CHAINED.get() > 0);
        run(&mut e, "(xar slot-live 'changed)");
        let observed = e.runtime_call("bootstrap-evaluator", vec![list([original])]).unwrap();
        crate::assert_value(&observed, "(initial (changed) (changed) changed)");
        for tag in ["again", "last"] {
            let before = e.expansion_revision;
            let callback = run(&mut e, &format!("(slot-resume '{tag})"));
            let result = e.runtime_call("bootstrap-evaluator", vec![list([callback])]).unwrap();
            crate::assert_value(&result, &format!("({tag} (changed) (changed) changed)"));
            assert_eq!(before, e.expansion_revision);
        }
    }
    #[test]
    fn activation_group_reuses_the_existing_route_on_short_text() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(def forward (xs)
            (withs (first (finish-group xs) next (finish-group (car first))) next))");
        for (data, expected, links) in [
            (r#""abc""#, r#"("abc")"#, 0),
            (r#""abcdefghijklmnop""#, r#"("abcdefghijklmnop")"#, 0),
            (r#""abcdefghijklmnopq""#, r#"("abcdefghijklmnopq")"#, 1),
            ("'(a b)", "((a b))", 1),
        ] {
            let program = format!("(forward {data})");
            run(&mut e, &program);
            CHAINED.set(0);
            let revision = e.expansion_revision;
            crate::assert_value(&run(&mut e, &program), expected);
            assert_eq!(e.expansion_revision, revision + 2);
            assert_eq!(CHAINED.get(), links);
        }
    }

    fn prefix_sample() -> Evaluator {
        let mut e = sample();
        for form in [
            r#"(set window-data "prefix-abcdefghijklmnopqrstuvw")"#,
            r#"(set window-token "prefix-")"#,
            "(def window-split (xs key)
                (if (= (first (len key) xs) key)
                    (list (drop (len key) xs) key)
                    (err 'wrong-prefix)))",
            "(def window-relay (xs token)
                (let a (finish-group xs)
                  (let (after key) (window-split (car a) token)
                    (let b (finish-group after) (list b key)))))",
        ] { run(&mut e, form); }
        e
    }

    #[test]
    fn activation_group_observes_a_foreign_expansion_at_the_next_write() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |s| crate::Reader::new(s).read_one().unwrap();
        for pending in [1, 2] {
            let mut e = prefix_sample();
            let call = "(window-relay window-data window-token)";
            run(&mut e, call);
            CHAINED.set(0);
            run(&mut e, call);
            assert_eq!(CHAINED.get(), 1);
            let revision = e.expansion_revision;
            let Value::Closure(helper) = &e.globals["bootstrap-case-select"] else { unreachable!() };
            let Value::Pair(site) = helper.body.clone() else { unreachable!() };
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let alternate = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
            let registry = Value::pair(Value::pair(symbol("bootstrap-expand-if"), alternate),
                peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol("if"), e.globals["if"].clone()]).unwrap();
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            assert!(peer.expansion_revision < revision);
            assert!(matches!(peer.runtime_form(Value::Pair(site.clone())), Ok(Value::Nil)));
            while peer.expansion_revision < revision + pending {
                peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            }
            assert!(matches!(peer.runtime_form(Value::Pair(site.clone())), Ok(Value::Nil)));
            drop(peer);
            let displaced = |revision| site.host_expansion.borrow().as_ref().is_some_and(|entry|
                entry.revision == revision && matches!(entry.form, Value::Nil));
            assert!(displaced(revision + pending));
            CHAINED.set(0);
            let result = e.runtime_call("bootstrap-evaluator", vec![read(call)]);
            // The ordinary call touches the shared site between writers.
            // It observes the first replacement and evicts the second.
            if pending == 1 {
                assert_eq!(result.err().as_deref(), Some("expected a callable value"));
                assert!(displaced(revision + 1));
            } else {
                crate::assert_value(&result.unwrap(), r#"(("abcdefghijklmnopqrstuvw") "prefix-")"#);
                assert!(!displaced(revision + 2));
            }
            assert_eq!(e.expansion_revision, revision + pending);
            assert_eq!(CHAINED.get(), 0);
        }
    }

    #[test]
    fn activation_group_preserves_bounded_suffix_identity_and_late_exits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = prefix_sample();
        let call = "(window-relay window-data window-token)";
        run(&mut e, call);
        let suffix = run(&mut e, "(drop (len window-token) window-data)");
        let token = run(&mut e, "window-token");
        CHAINED.set(0);
        let revision = e.expansion_revision;
        let result = run(&mut e, call);
        let [wrapped, key] = fields(&result).unwrap();
        let [tail] = fields(&wrapped).unwrap();
        assert!(identical(&key, &token) && identical(&tail, &suffix));
        assert_eq!(e.expansion_revision, revision + 2);
        assert_eq!(CHAINED.get(), 1);

        for program in [
            r#"(onerr 'failed (window-relay window-data "other"))"#,
            r#"(onerr 'failed (window-relay window-data "abcdefghijklmnopq"))"#,
            "(catch (dyn drop (fn (n xs) (throw 'failed)) (window-relay window-data window-token)))",
            "(catch (dyn len (fn (xs) (throw 'failed)) (window-relay window-data window-token)))",
        ] {
            CHAINED.set(0);
            crate::assert_value(&run(&mut e, program), "failed");
            assert_eq!(CHAINED.get(), 0);
        }
        run(&mut e, "(def window-shadow (xs drop)
            (let a (finish-group xs) (let b (drop (car a)) (finish-group b))))");
        for _ in 0..2 {
            crate::assert_value(&run(&mut e, "(window-shadow window-data (fn (_) 'private))"), "(private)");
        }
    }

    #[test]
    fn activation_group_returns_the_actual_opaque_tail_and_rechecks_drop() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = prefix_sample();
        let call = "(window-relay window-data window-token)";
        run(&mut e, call);
        let tail = run(&mut e, "(drop (len window-token) window-data)");
        // Only the consumed prefix must be text. The suffix is opaque and
        // may not be examined, traversed or copied to prove the call.
        let Value::Pair(cell) = &tail else { unreachable!() };
        let original = cell.replace((symbol("marker"), tail.clone()));
        CHAINED.set(0);
        let answer = run(&mut e, call);
        cell.replace(original);
        let [result, _] = fields(&answer).unwrap();
        let [rest] = fields(&result).unwrap();
        assert!(identical(&rest, &tail));
        assert_eq!(CHAINED.get(), 1);
        run(&mut e, "(set old-drop drop)");
        run(&mut e, "(set drop (fn (n xs) 'changed))");
        CHAINED.set(0);
        crate::assert_value(&run(&mut e, call), r#"((changed) "prefix-")"#);
        assert_eq!(CHAINED.get(), 0);
        run(&mut e, "(set drop old-drop)");
        let [wrapped, _] = fields(&run(&mut e, call)).unwrap();
        let [rest] = fields(&wrapped).unwrap();
        assert!(identical(&rest, &tail));
    }
}
