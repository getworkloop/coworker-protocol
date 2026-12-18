//! Retain only the live bindings on a selected path to a private writer.
//! A non-tail call suspends on the *actual* Bel argument future. Its stack
//! can go straight back to mev, including saved source markers and aliases.
//! No group or cached address survives public dispatch.
use super::*;
use base::aot::group_scope::{Caller, State};

#[cfg(test)]
thread_local! {
    pub(super) static PARTIAL: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static SUSPENSIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static CHAINED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    pub(super) static INITIALIZERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
    may_exit: bool,
    returns: Vec<Value>,
    bindings: Vec<Binding>,
    entered: Vec<Value>,
    declined: Vec<Value>,
    origin: Option<Value>,
    #[cfg(test)] calls: usize,
    #[cfg(test)] returned: usize,
    #[cfg(test)] revisits: usize,
    #[cfg(test)] nested_initializer: bool,
}

impl Group {
    fn link(&mut self, a: &mut Activation<'_>, source: &Value, args: &[Value]) -> Option<()> {
        // A failed lookup alone proves nothing. The same dependency walk
        // must fail without touching even one previously cold syntax cell.
        // Only fresh-slot writes may separate segments of this invocation.
        if !self.declined.iter().any(|prior| identical(prior, source))
            && a.e.prepared_activation_helper(source, a.globe).is_none() {
            if a.e.read_only_decline(source, a.globe).is_some() {
                self.declined.push(source.clone());
            } else {
                if !self.may_exit { return None; }
                a.text_argument(source, args)?;
            }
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
        let user = |name: &Rc<str>| ordinary(name) && !self.library.all.public_bindings().contains_key(name)
            && !self.library.cursor.public_bindings().contains_key(name);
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
            if !head(&callee, &["bel/withs"]) {
                if !head(&callee, &["let"]) && candidate(&callee).is_none() { return false; }
                if nested {
                    let Value::Pair(site) = body else { return false };
                    if !matches!(&site.borrow().1, Value::Pair(p) if matches!(p.borrow().0, Value::Pair(_))) {
                        return false;
                    }
                } else if !head(&body, &["let", "bel/withs"]) { return false; }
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
        let mut group = Group { may_exit: pending, ..Group::default() };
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
                    before_writer: true, text: None, syntax_left: 1536, steps: 131072, writes: 0, iterations: 0,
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
                if std::mem::take(&mut group.nested_initializer) { INITIALIZERS.set(INITIALIZERS.get() + 1); }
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

    fn condition(&mut self, test: &Value, locals: &mut Registers, base: usize) -> Option<Value> {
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
            return base::aot::activation_primitive(self.e, key, values, self.globe);
        }
        let mut code = self.lower(test, &locals.names[base..], 16)?;
        relocate(&mut code, base);
        self.run(&code, &mut locals.slots, 32)
    }

    fn segment(
        &mut self, mut state: State, caller: &Caller<'_>, group: &mut Group,
    ) -> Option<(Value, Value, Option<Value>)> {
        for _ in 0..64 {
            let mut slots = Registers::read(state.lexical.clone(), self.e.globals.get("vmark")?)?;
            group.bindings.clear();
            match self.selected(group, &mut slots, 0, &state.form, 40)? {
                Endpoint::Returned(value) => {
                    if self.text.is_some() { return None; }
                    let pending = group.returns.pop()?;
                    state = caller.follow(self.e, &state.stack, &pending, &value)?;
                    #[cfg(test)] { group.returned += 1; }
                }
                Endpoint::Writer(source, args, through) => {
                    let stack = group.restore(self.e, state, caller)?;
                    self.skipped_dispatch = true;
                    self.before_writer = false;
                    if self.text.is_some() {
                        if through { return None; }
                        let exit = self.sequence_exit(caller, &source, args, stack, group.origin.clone())?;
                        // Leave consumption of this ordinary future to mev.
                        group.returns.clear();
                        #[cfg(test)] PARTIAL.set(PARTIAL.get() + 1);
                        return Some(exit);
                    }
                    let value = self.invoke(&source, args, 32, through)?;
                    return Some((value, stack, group.origin.clone()));
                }
            }
        }
        None
    }

    // Stop at a complete assignment in a fresh procedure, even if the
    // suffix might observe or edit its lexical environment. The actual
    // continuation, with its source marks, owns the rest of the sequence.
    fn sequence_exit(
        &mut self, caller: &Caller<'_>, source: &Value, mut args: Vec<Value>, stack: Value,
        origin: Option<Value>,
    ) -> Option<(Value, Value, Option<Value>)> {
        self.text_argument(source, &args)?;
        let [_, _, Value::Nil, params, body] = fields(source)? else { return None };
        let [name] = fields(&params)?;
        let names = [local(&name)?];
        let state = caller.member(self.e, &params, args.clone(), &body, stack)?;
        let sequence = parts(state.form.clone())?;
        let [Value::Symbol(op), first, second, _, ..] = sequence.as_slice() else { return None };
        if op.as_ref() != "do" || !head(second, &["if", "set"]) { return None; }
        let [cell] = fields(&state.lexical)?;
        let Value::Pair(binding) = &cell else { return None };
        if !identical(&binding.borrow().0, &name) || !identical(&binding.borrow().1, &args[0])
            || binding.compiled_syntax.get() || binding.public_syntax.get() { return None; }

        let guard = self.lower(first, &names, 16)?;
        let answer = self.run(&guard, &mut args, 32)?;
        if self.writes != 0 { return None; }
        let (active, false) = caller.bind(self.e, &state, Some((first.clone(), answer)))?
            else { return None };
        let stack = caller.sequence_argument(self.e, &active, second)?;
        let code = self.lower(second, &names, 16)?;
        let mut selected = &code;
        if let Code::Branch(arms) = selected {
            let [test, yes, no] = arms.as_slice() else { return None };
            let test = self.run(test, &mut args, 32)?;
            selected = if matches!(test, Value::Nil) { no } else { yes };
        }
        let Code::Write(0, rhs) = selected else { return None };
        if self.writes != 0 { return None; }
        let value = self.write_slot(0, rhs, &mut args, 32, Some(cell))?;
        let site = if state.form.source_site().is_some() { Some(state.form) } else { origin };
        Some((value, stack, site))
    }

    // A let may schedule another complete procedure before it assigns
    // anything. Follow that initializer first. Only the real argument
    // future may bind its answer and execute the caller's later write.
    fn pending_initializer(&self, body: &Value) -> bool {
        let Some([Value::Symbol(op), _, Value::Pair(call), assignment, _]) = fields(body)
            else { return false };
        if op.as_ref() != "let" || !head(&assignment, &["set"]) { return false; }
        let call = call.borrow();
        matches!(&call.0, Value::Symbol(name) if ordinary(name)
            && !self.e.library.all.public_bindings().contains_key(name)
            && !self.e.library.cursor.public_bindings().contains_key(name))
    }

    // A call-only let/if wrapper can normally go straight to its writer.
    // An existing binding index may instead suggest a nested initializer.
    // This hint installs nothing and admits nothing. Actual selection
    // still resolves the chosen call, its dynamic environment and syntax.
    fn writer(&self, body: &Value) -> bool {
        let Some([_, _, _, branch]) = fields(body) else { return false };
        let Some([_, _, yes, no]) = fields(&branch) else { return false };
        let mut writer = false;
        for arm in [yes, no] {
            let Some([op, _]) = fields(&arm) else { continue };
            let Value::Symbol(name) = &op else { continue };
            if !ordinary(name) || self.e.library.all.public_bindings().contains_key(name)
                || self.e.library.cursor.public_bindings().contains_key(name) { continue; }
            writer = true;
            let Some(Value::Pair(cell)) = self.e.compiler_public_cell(&op, self.globe, usize::MAX)
                else { continue };
            let Some([_, _, Value::Nil, _, mut entry]) = fields(&cell.borrow().1) else { continue };
            if head(&entry, &["rbel/source-body"]) {
                let Some([_, _, inner]) = fields(&entry) else { continue };
                entry = inner;
            }
            if self.pending_initializer(&entry) { return false; }
        }
        writer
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
                let test = self.condition(&arm[0], regs, base)?;
                if self.writes != 0 { return None; }
                if !matches!(test, Value::Nil) {
                    return self.selected(group, regs, base, &arm[1], depth);
                }
            }
            return Some(Endpoint::Returned(Value::Nil));
        }
        let saved = (group.bindings.len(), regs.slots.len());
        let result = if head(form, &["let", "bel/withs", "do"]) {
            if form.source_site().is_some() { group.origin = Some(form.clone()); }
            self.select_bindings(group, regs, base, form, depth)?
        } else {
            let mut code = self.lower(form, &regs.names[base..], 16)?;
            relocate(&mut code, base);
            if let Code::Call(source, operands) = code {
                if form.source_site().is_some() { group.origin = Some(form.clone()); }
                let args = self.values(&operands, &mut regs.slots, 32)?;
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
                    group.link(self, &source, &args)?;
                    let entry = if head(&body, &["rbel/source-body"]) {
                        let [_, _, entry] = fields(&body)?;
                        entry
                    } else { body.clone() };
                    let through = match candidate(&entry) {
                        Some(Entry::Procedure) if !group.returns.is_empty() && self.pending_initializer(&entry) => {
                            #[cfg(test)] { group.nested_initializer = true; }
                            None
                        }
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
                Endpoint::Returned(self.run(&code, &mut regs.slots, 32)?)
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
        if !self.e.library.all.public_bindings().contains_key(name)
            || !matches!(base::aot::live_association(op, self.e.globals.get("forms")?.clone())?, Value::Nil)
            || !matches!(base::aot::live_association(op, self.e.library.all.expected.get("forms")?.clone())?, Value::Nil)
        { return None; }
        let nested;
        let (mut pending, body) = match (name.as_ref(), args) {
            ("let", [_, _, _, ..]) => (&args[..2], &args[2..]),
            ("bel/withs", [pairs, body @ ..]) => {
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
        if name.as_ref() == "bel/withs" {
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

    #[test]
    fn activation_segment_witness_counts_the_actual_outer_argument_cell() {
        for n in [0, 1, 511, 512, 513] {
            let input = text_value(&"a".repeat(n));
            let ordinary = base::contains_compact_candidate(&list([input.clone()]));
            assert_eq!(ordinary, n >= 512);
            assert_eq!(base::compact_declines_text(&input), ordinary);
        }
        let opaque = list([symbol("lit"), symbol("num"), symbol("foreign")]);
        let mixed = Value::pair(Value::Character('a'), list([opaque]));
        assert!(base::contains_compact_candidate(&list([mixed.clone()])));
        assert!(!base::compact_declines_text(&mixed));
        let cycle = Value::pair(Value::Character('a'), Value::Nil);
        let Value::Pair(pair) = &cycle else { unreachable!() };
        pair.borrow_mut().1 = cycle.clone();
        assert!(!base::compact_declines_text(&cycle));
        pair.borrow_mut().1 = Value::Nil;
    }

    fn segment_sample() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(set saved-segment nil)");
        run(&mut e, "(def segment-read (xs)
            (if (bel/no xs) (bel/err 'empty))
            (if (bel/cdr xs) (set xs (bel/cdr xs)) (set xs xs))
            (let tag (ccc (fn (resume) (set saved-segment resume) 'first)) (list tag xs)))");
        run(&mut e, "(def segment-wrap (xs) (let answer (segment-read xs) (let result answer result)))");
        run(&mut e, &format!(r#"(set segment-input "ab{}")"#, "x".repeat(520)));
        e
    }

    #[test]
    fn activation_segment_preserves_the_captured_suffix_and_real_return() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = segment_sample();
        let suffix = run(&mut e, "(bel/cdr segment-input)");
        for _ in 0..2 {
            PARTIAL.set(0);
            let before = e.expansion_revision;
            let [tag, actual] = fields(&run(&mut e, "(segment-wrap segment-input)")).unwrap();
            assert!(identical(&tag, &symbol("first")) && identical(&suffix, &actual));
            assert_eq!(e.expansion_revision, before + 2);
            assert_eq!(PARTIAL.get(), 1);
            let after = e.expansion_revision;
            for name in ["again", "last"] {
                let [tag, actual] = fields(&run(&mut e, &format!("(saved-segment '{name})"))).unwrap();
                assert!(identical(&tag, &symbol(name)) && identical(&suffix, &actual));
                assert_eq!(e.expansion_revision, after);
                assert_eq!(PARTIAL.get(), 1);
            }
        }
        PARTIAL.set(0);
        let [_, answer] = fields(&run(&mut e, r#"(segment-wrap "ab")"#)).unwrap();
        crate::assert_value(&answer, r#""b""#);
        assert_eq!(PARTIAL.get(), 0);
        run(&mut e, "(def segment-read (xs) (if xs nil) (set xs (if lock xs (bel/cdr xs))) xs)");
        let input = run(&mut e, "segment-input");
        assert!(identical(&input, &run(&mut e, "(segment-wrap segment-input)")));
        assert_eq!(PARTIAL.get(), 0);
    }

    #[test]
    fn activation_segment_resumed_write_changes_the_original_escaped_cell() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = segment_sample();
        run(&mut e, "(set saved-reader nil)");
        run(&mut e, "(def segment-read (xs)
            (if (bel/no xs) (bel/err 'empty))
            (set xs (bel/cdr xs))
            (set saved-reader (fn () xs))
            (let tag (ccc (fn (resume) (set saved-segment resume) 'first))
              (if (bel/id tag 'again) (set xs (bel/cdr xs)))
              (list tag xs)))");
        let suffix = run(&mut e, "(bel/cdr segment-input)");
        let later = run(&mut e, "(bel/cdr (bel/cdr segment-input))");
        PARTIAL.set(0);
        let start = e.expansion_revision;
        let [_, first] = fields(&run(&mut e, "(segment-wrap segment-input)")).unwrap();
        assert!(identical(&first, &suffix));
        assert!(identical(&run(&mut e, "(saved-reader)"), &first));
        assert_eq!(e.expansion_revision, start + 3);
        assert_eq!(PARTIAL.get(), 1);
        for label in ["again", "last"] {
            let [tag, now] = fields(&run(&mut e, &format!("(saved-segment '{label})"))).unwrap();
            assert!(identical(&tag, &symbol(label)));
            assert!(identical(&now, &later));
            assert!(identical(&run(&mut e, "(saved-reader)"), &now));
            assert_eq!(e.expansion_revision, start + 4);
            assert_eq!(PARTIAL.get(), 1);
        }
    }

    #[test]
    fn activation_segment_reloads_edited_nested_code_and_replays_no_caller_effect() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = segment_sample();
        run(&mut e, "(def segment-step (xs) (bel/cdr xs))");
        run(&mut e, "(def segment-read (xs) (if xs nil) (set xs (segment-step xs)) xs)");
        let suffix = run(&mut e, "(bel/cdr segment-input)");
        let helper = run(&mut e, "segment-step");
        let [_, _, _, _, mut body] = fields(&helper).unwrap();
        if head(&body, &["rbel/source-body"]) { body = fields::<3>(&body).unwrap()[2].clone(); }
        PARTIAL.set(0);
        assert!(identical(&run(&mut e, "(segment-wrap segment-input)"), &suffix));
        assert_eq!(PARTIAL.get(), 1);
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![body.clone(), symbol("bel/car")]).unwrap();
        assert!(matches!(run(&mut e, "(segment-wrap segment-input)"), Value::Character('a')));
        peer.runtime_call("xar", vec![body, symbol("bel/cdr")]).unwrap();
        assert!(identical(&run(&mut e, "(segment-wrap segment-input)"), &suffix));
        run(&mut e, "(set segment-events (list nil))");
        run(&mut e, "(def segment-step (xs)
            (bel/xdr segment-events (bel/join 'once (bel/cdr segment-events))) (bel/cdr xs))");
        PARTIAL.set(0);
        let start = e.expansion_revision;
        assert!(identical(&run(&mut e, "(segment-wrap segment-input)"), &suffix));
        crate::assert_value(&run(&mut e, "segment-events"), "(nil once)");
        assert_eq!(e.expansion_revision, start + 2);
        assert_eq!(PARTIAL.get(), 0);
    }

    #[test]
    fn activation_segment_declines_after_a_foreign_private_control_fill() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = segment_sample();
        let [_, suffix] = fields(&run(&mut e, "(segment-wrap segment-input)")).unwrap();
        let Value::Closure(helper) = &e.globals["bootstrap-case-select"] else { unreachable!() };
        let site = helper.body.clone();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let replacement = peer.runtime_form(crate::Reader::new("(rbel-closure args nil)").read_one().unwrap()).unwrap();
        let registry = Value::pair(Value::pair(symbol("bootstrap-expand-if"), replacement),
            peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), e.globals["if"].clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        assert!(peer.expansion_revision < e.expansion_revision);
        assert!(matches!(peer.runtime_form(site), Ok(Value::Nil)));
        assert!(!e.private_controls_current());
        PARTIAL.set(0);
        let [_, actual] = fields(&run(&mut e, "(segment-wrap segment-input)")).unwrap();
        assert!(identical(&suffix, &actual));
        assert_eq!(PARTIAL.get(), 0);
    }

    fn wrapper_sample() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for form in [
            "(set wrapper-saved (list nil) wrapper-data '(a b c d))",
            "(def wrapper-producer (xs) (set xs (bel/cdr xs)) (list xs xs))",
            "(def wrapper-consumer (xs)
               (let (before rest) (wrapper-producer xs)
                 (set rest (bel/cdr rest))
                 (let tag (ccc (fn (resume) (bel/xar wrapper-saved resume) 'first))
                   (list tag before rest))))",
            "(def wrapper-select (xs) (let tail (bel/cdr xs) (if tail (wrapper-consumer tail) nil)))",
            "(def wrapper-run (xs) (let result (wrapper-select xs) (let saved result saved)))",
        ] { run(&mut e, form); }
        e
    }

    #[test]
    fn activation_wrapper_resumes_the_actual_initializer_before_assignment() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = wrapper_sample();
        run(&mut e, "(wrapper-run wrapper-data)");
        let expected = run(&mut e, "(bel/cdr (bel/cdr wrapper-data))");
        let tail = run(&mut e, "(bel/cdr (bel/cdr (bel/cdr wrapper-data)))");
        // The dependency check guards every *value* reached in the
        // selected helper graph, even the destination of a later set.
        // Keep the holder itself stable during the positive case.
        let ready = |e: &Evaluator| {
            let globe = &e.globals["globe"];
            let Some(Value::Pair(cell)) = e.compiler_public_cell(&symbol("wrapper-select"), globe, usize::MAX)
                else { return false };
            let source = cell.borrow().1.clone();
            e.prepared_activation_helper(&source, globe).is_some()
        };
        assert!(ready(&e));
        let start = e.expansion_revision;
        INITIALIZERS.set(0);
        let [tag, before, after] = fields(&run(&mut e, "(wrapper-run wrapper-data)")).unwrap();
        assert!(identical(&tag, &symbol("first")));
        assert!(identical(&before, &expected) && identical(&after, &tail));
        assert_eq!(e.expansion_revision, start + 3);
        assert_eq!(INITIALIZERS.get(), 1);
        for name in ["again", "last"] {
            let [tag, before, after] = fields(&run(&mut e, &format!("((bel/car wrapper-saved) '{name})"))).unwrap();
            assert!(identical(&tag, &symbol(name)));
            assert!(identical(&before, &expected) && identical(&after, &tail));
            assert_eq!(e.expansion_revision, start + 3);
            assert_eq!(INITIALIZERS.get(), 1);
        }
        // Replacing the holder invalidates the wrapper proof, even if
        // nothing in the prefix reads its contents. Reprepare normally.
        run(&mut e, "(set wrapper-saved (list nil))");
        assert!(!ready(&e));
        INITIALIZERS.set(0);
        crate::assert_value(&run(&mut e, "(wrapper-run wrapper-data)"), "(first (c d) (d))");
        assert_eq!(INITIALIZERS.get(), 0);
        crate::assert_value(&run(&mut e, "(wrapper-run wrapper-data)"), "(first (c d) (d))");
        assert_eq!(INITIALIZERS.get(), 1);
    }

    #[test]
    fn activation_wrapper_resolves_real_helpers_and_preserves_effect_order() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = wrapper_sample();
        run(&mut e, "(wrapper-run wrapper-data)");
        INITIALIZERS.set(0);
        crate::assert_value(&run(&mut e, "(wrapper-run '(a))"), "nil");
        crate::assert_value(&run(&mut e, "(dyn wrapper-producer (fn (xs) (list 'shadow xs))
            (wrapper-run wrapper-data))"), "(first shadow (c d))");
        run(&mut e, "(set wrapper-events (list nil))");
        run(&mut e, "(def wrapper-producer (xs) (set xs (bel/cdr xs))
            (bel/xdr wrapper-events (bel/join xs (bel/cdr wrapper-events))) (list 'edited xs))");
        crate::assert_value(&run(&mut e, "(wrapper-run wrapper-data)"), "(first edited (d))");
        crate::assert_value(&run(&mut e, "wrapper-events"), "(nil (c d))");
        assert_eq!(INITIALIZERS.get(), 0);
    }

    fn sample() -> Evaluator {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for def in [
            "(def split-group (xs) (list (bel/car xs) (bel/cdr xs)))",
            "(def finish-group (x) (set x x) (list x))",
            "(def group-a (xs) (bel/withs ((v rest) (split-group xs))
                (if rest (group-b rest) (finish-group v))))",
            "(def group-b (xs) (let (v rest) (split-group xs)
                (if rest (let answer (group-a rest) (bel/join v answer)) (finish-group v))))",
            "(def group-wrap (xs) (let tail (group-a xs) (list (bel/cdr xs) tail)))",
        ] { run(&mut e, def); }
        e
    }

    #[test]
    fn activation_group_follows_completed_writers_with_the_real_result_tail() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(def group-step (xs) (set xs (bel/cdr xs)) (list xs))");
        run(&mut e, "(def group-sequence (xs)
            (let a (group-step xs)
              (let b (group-step (bel/car a))
                (let c (group-step (bel/car b)) (list (bel/car a) (bel/car b) (bel/car c))))))");
        run(&mut e, "(set chain-input '(a b c d))");
        run(&mut e, "(group-sequence chain-input)");
        let expected = run(&mut e, "(bel/cdr chain-input)");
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
              (let b (finish-group (bel/car a))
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
        run(&mut e, "(def group-effect (x) (set x x) (bel/xdr group-events (bel/join x (bel/cdr group-events))) (list x))");
        run(&mut e, "(def group-two (x) (let a (finish-group x) (let b (group-effect (bel/car a)) b)))");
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
        let rest = run(&mut e, "(bel/cdr group-data)");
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
            ("(bel/catch (dyn split-group (fn (xs) (throw (bel/car xs))) (group-wrap group-data)))", "a"),
            ("(bel/onerr 'failed (group-wrap 'bad))", "failed"),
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
        run(&mut e, "(bel/xar group-data 'changed)");
        crate::assert_value(&run(&mut e, "(group-read)"), "((y z) (changed y z))");
        run(&mut e, "(set group-log (list nil))");
        run(&mut e, "(set finish-group (fn (x) (set x x) (bel/xdr group-log (bel/join x (bel/cdr group-log))) (list x)))");
        crate::assert_value(&run(&mut e, "(group-wrap '(a b c))"), "((b c) (b c))");
        crate::assert_value(&run(&mut e, "group-log"), "(nil c)");
    }

    #[test]
    fn activation_group_rechecks_public_operators_and_peer_source_edits() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(def group-pick (xs) (bel/car xs))");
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
        run(&mut e, "(set group-pick (fn (xs) (bel/car (bel/cdr xs))))");
        crate::assert_value(&run(&mut e, "(group-call '(a b))"), "(b)");
        run(&mut e, "(set group-pick group-old)");
        crate::assert_value(&run(&mut e, "(group-call '(a b))"), "(a)");
        peer.runtime_call("xar", vec![form.clone(), symbol("bel/cdr")]).unwrap();
        assert!(!e.region_sources_current());
        let before = (e.expansion_revision, e.public_syntax_revision);
        assert!(probe(&mut e).is_none());
        assert_eq!(before, (e.expansion_revision, e.public_syntax_revision));
        // Let the actual helper synchronize the peer's syntax clock. Even
        // if its source is restored, the old group proof must not reappear.
        for (op, expected) in [("", "(b)"), ("", "(b)"), ("bel/car", "a")] {
            if !op.is_empty() { peer.runtime_call("xar", vec![form.clone(), symbol(op)]).unwrap(); }
            crate::assert_value(&run(&mut e, "(group-pick '(a b))"), expected);
            assert!(probe(&mut e).is_none());
        }
    }
    #[test]
    fn activation_group_keeps_operand_recursion_separate_from_the_suspended_lexical() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        run(&mut e, "(def end-of (xs) (if (bel/cdr xs) (end-of (bel/cdr xs)) (bel/car xs)))");
        run(&mut e, "(def sink (x) (set x x) (list x))");
        run(&mut e, "(def tail-call (xs) (let item (end-of xs)
            (if item (sink (list item (end-of xs))) (bel/err 'missing))))");
        run(&mut e, "(def middle (xs) (bel/withs (x (tail-call xs) y (sink (bel/car x)))
            (if (bel/car y) (list y xs) (bel/err 'unselected))))");
        run(&mut e, "(set slot-rows '((a) (b) (c)))");
        let last = run(&mut e, "(bel/car (bel/cdr (bel/cdr slot-rows)))");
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
        crate::assert_value(&run(&mut e, "(bel/onerr 'missing (middle nil))"), "missing");
        crate::assert_value(&run(&mut e, "(bel/catch (dyn end-of (fn (_) (throw 'changed)) (middle slot-rows)))"), "changed");
    }

    #[test]
    fn activation_group_leaves_the_deferred_closure_in_the_actual_return_frame() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = sample();
        for definition in [
            "(def touch-slot (v) (set v v) (list v))",
            "(def visit-slot (v) (bel/withs (first (touch-slot v) second (touch-slot (bel/car first)))
                (let now (ccc (fn (k) (set slot-resume k) 'initial))
                  (fn () (list now (bel/car first) (bel/car second) (bel/car v))))))",
            "(set slot-live '(original))",
        ] { run(&mut e, definition); }
        run(&mut e, "(visit-slot slot-live)");
        CHAINED.set(0);
        let original = run(&mut e, "(visit-slot slot-live)");
        assert!(CHAINED.get() > 0);
        run(&mut e, "(bel/xar slot-live 'changed)");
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
            (bel/withs (first (finish-group xs) next (finish-group (bel/car first))) next))");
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
                (if (= (bel/first (bel/len key) xs) key)
                    (list (bel/drop (bel/len key) xs) key)
                    (bel/err 'wrong-prefix)))",
            "(def window-relay (xs token)
                (let a (finish-group xs)
                  (let (after key) (window-split (bel/car a) token)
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
        let suffix = run(&mut e, "(bel/drop (bel/len window-token) window-data)");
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
            r#"(bel/onerr 'failed (window-relay window-data "other"))"#,
            r#"(bel/onerr 'failed (window-relay window-data "abcdefghijklmnopq"))"#,
            "(bel/catch (dyn bel/drop (fn (n xs) (throw 'failed)) (window-relay window-data window-token)))",
            "(bel/catch (dyn bel/len (fn (xs) (throw 'failed)) (window-relay window-data window-token)))",
        ] {
            CHAINED.set(0);
            crate::assert_value(&run(&mut e, program), "failed");
            assert_eq!(CHAINED.get(), 0);
        }
        run(&mut e, "(def window-shadow (xs drop)
            (let a (finish-group xs) (let b (drop (bel/car a)) (finish-group b))))");
        for _ in 0..2 {
            crate::assert_value(&run(&mut e, "(window-shadow window-data (fn (_) 'private))"), "(private)");
        }
        run(&mut e, "(def window-qualified-shadow (xs bel/drop)
            (let a (finish-group xs) (let b (bel/drop (bel/car a)) (finish-group b))))");
        for _ in 0..2 {
            crate::assert_value(&run(&mut e, "(window-qualified-shadow window-data (fn (_) 'private))"), "(private)");
        }
    }

    #[test]
    fn activation_group_returns_the_actual_opaque_tail_and_rechecks_drop() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = prefix_sample();
        let call = "(window-relay window-data window-token)";
        run(&mut e, call);
        let tail = run(&mut e, "(bel/drop (bel/len window-token) window-data)");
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
        run(&mut e, "(set old-drop bel/drop)");
        run(&mut e, "(set bel/drop (fn (n xs) 'changed))");
        CHAINED.set(0);
        crate::assert_value(&run(&mut e, call), r#"((changed) "prefix-")"#);
        assert_eq!(CHAINED.get(), 0);
        run(&mut e, "(set bel/drop old-drop)");
        let [wrapped, _] = fields(&run(&mut e, call)).unwrap();
        let [rest] = fields(&wrapped).unwrap();
        assert!(identical(&rest, &tail));
    }
}
