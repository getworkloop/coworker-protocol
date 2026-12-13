//! Speculate public while and map traversals with local assignments.
//! A failed proof discards only private temporaries. No public cell
//! is touched until the complete traversal succeeds.
use super::*;

#[path = "activation.rs"]
mod activation;

#[cfg(test)]
thread_local! {
    static PREFIX_WRITES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static MAPPED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static ITERATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REFERENCE_SUFFIX: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static EXCLUDED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PROOFS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REUSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) struct Cursor {
    cells: [Value; 2],
    pub(super) map_stack: Option<Value>,
    checked: HashSet<*const crate::Pair>,
    callback: Option<Callback>,
}

struct Callback {
    op: Value,
    items: Value,
    predicate: Value,
    check: Value,
    answers: Vec<(Value, Value)>,
    exclusions: Option<Exclusions>,
}

// The private constructor validated every row. Its unary callback
// forwards the current key and a captured list to a native scan that
// boxes its answer. Retain the real tail and omit the transient box.
// A complete miss can rule out later character searches without an
// extra pass. Equal low bytes still need an exact comparison.
struct Exclusions {
    bits: [u64; 4],
    writes: u64,
    revision: u64,
}

impl Callback {
    fn suffix(&mut self, e: &Evaluator, key: &Value) -> Option<Value> {
        use base::aot::SuffixRead;
        #[cfg(test)] if REFERENCE_SUFFIX.get() { return None; }
        let Value::Character(needle) = key else { return None };
        let read = base::aot::suffix_read(e, &self.check, &self.items)?;
        let writes = crate::SYNTAX_WRITES.get();
        if writes == u64::MAX { return None; }
        let bit = |c: char| ((c as usize >> 6) & 3, 1u64 << (c as usize & 63));
        let (word, mask) = bit(*needle);
        if self.exclusions.as_ref().is_some_and(|known| known.writes == writes
            && known.revision == e.expansion_revision && known.bits[word] & mask == 0)
        {
            #[cfg(test)] EXCLUDED.set(EXCLUDED.get() + 1);
            return Some(Value::Nil);
        }
        let mut bits = [0u64; 4];
        let mut cursor = self.items.clone();
        for _ in 0..128 {
            let Value::Pair(link) = &cursor else { return None };
            let parts = link.borrow();
            let ch = match (&read, &parts.0) {
                (SuffixRead::Head, Value::Character(c)) => *c,
                (SuffixRead::RowHead, Value::Pair(row)) => {
                    let Value::Character(c) = row.borrow().0 else { return None };
                    c
                }
                _ => return None,
            };
            if ch == *needle { return Some(cursor.clone()); }
            let (word, mask) = bit(ch);
            bits[word] |= mask;
            if matches!(parts.1, Value::Nil) {
                self.exclusions = Some(Exclusions { bits, writes, revision: e.expansion_revision });
                return Some(Value::Nil);
            }
            let next = parts.1.clone();
            drop(parts);
            cursor = next;
        }
        None
    }
}

impl Cursor {
    // Only a single-update loop has one live cell and no map stack.
    pub(super) fn single_update(&self) -> bool {
        self.map_stack.is_none() && matches!(self.cells[0], Value::Pair(_))
            && matches!(self.cells[1], Value::Nil)
    }

    // Shared templates can observe each write's expansion revision.
    // Finish every fallible check before replaying the original order.
    fn commit(self, evaluator: &mut Evaluator, writes: Vec<(Value, Option<Value>)>) {
        let [left, right] = self.cells;
        for (vx, vy) in writes {
            Primitive::Xdr.call(evaluator, &[left.clone(), vx]).expect("checked lexical cell");
            if let Some(vy) = vy {
                Primitive::Xdr.call(evaluator, &[right.clone(), vy]).expect("checked lexical cell");
            }
        }
    }

    // Shadowing the two cells is sound only if the program cannot reach
    // their *old* values by another path, e.g. a saved scope, where or
    // a closure body alias. Scan incoming data and each live source once.
    // All roots are retained by the caller or the unchanged public globe.
    pub(super) fn disjoint(&mut self, root: &Value) -> Option<()> {
        // An activation's fresh slots do not have public binding cells.
        if matches!(self.cells[0], Value::Nil) { return Some(()); }
        let mut pending = vec![root.clone()];
        while let Some(value) = pending.pop() {
            let Value::Pair(pair) = &value else { continue };
            if !self.checked.insert(Rc::as_ptr(pair)) { continue; }
            if self.checked.len() > 65536 || self.cells.iter().any(|cell| identical(&value, cell)) {
                return None;
            }
            let (head, tail) = pair.borrow().clone();
            pending.push(head);
            pending.push(tail);
        }
        Some(())
    }

    pub(super) fn callback(
        &mut self, e: &mut Evaluator, op: Value, key: Value, items: Value, predicate: Value,
    ) -> Option<Value> {
        // The proof and all its answers expire together. No writes or
        // observable calls can intervene inside this speculative loop.
        if !self.callback.as_ref().is_some_and(|c|
            identical(&c.op, &op) && identical(&c.items, &items) && identical(&c.predicate, &predicate))
        {
            let check = e.runtime_call("rbel/region-supplied-predicate",
                vec![op.clone(), items.clone(), predicate.clone()]).ok()?;
            if !matches!(check, Value::Closure(_)) { return None; }
            self.callback = Some(Callback { op, items, predicate, check, answers: Vec::new(), exclusions: None });
            #[cfg(test)] PROOFS.set(PROOFS.get() + 1);
        }
        let callback = self.callback.as_mut()?;
        let atom = matches!(key, Value::Nil | Value::Character(_) | Value::Symbol(_));
        if atom {
            if let Some((_, answer)) = callback.answers.iter().find(|(k, _)| identical(k, &key)) {
                #[cfg(test)] REUSES.set(REUSES.get() + 1);
                return Some(answer.clone());
            }
        }
        let value = if let Some(suffix) = callback.suffix(e, &key) {
            suffix
        } else {
            let result = e.call(callback.check.clone(), vec![key.clone()], &Scope::default(), 0).ok()?;
            let [value] = fields(&result)?;
            value
        };
        // Bel chooses the first matching tail. Reuse only nil or a pair
        // that existed before speculation, never a fresh allocation.
        if atom && callback.answers.len() < 32 && (matches!(value, Value::Nil)
            || matches!(self.cells[0], Value::Nil) // fresh activation owns no public cells
            || matches!(&value, Value::Pair(pair) if self.checked.contains(&Rc::as_ptr(pair))))
        {
            callback.answers.push((key, value.clone()));
        }
        Some(value)
    }
}

fn variable(value: &Value) -> Option<Rc<str>> {
    let Value::Symbol(name) = value else { return None };
    // Loop and assignment expansions use these operators in caller scope.
    (ordinary(name) && !matches!(name.as_ref(), "loop" | "rfn" | "yc" | "when" | "do" | "set"))
        .then(|| name.clone())
}

fn assignment(form: &Value) -> Option<(Rc<str>, Value)> {
    let [Value::Symbol(op), name, expression] = fields(form)? else { return None };
    if op.as_ref() != "set" { return None; }
    Some((variable(&name)?, expression))
}

impl Evaluator {
    fn local_cursor(
        &mut self, lexical: &Value, stack: &Value, globe: &Value, x: &Rc<str>, y: Option<&Rc<str>>,
    ) -> Option<(Cursor, Scope)> {
        // An omitted lookup or primitive can see another evaluator's
        // expansion before any assignment, or at a pending revision.
        if !self.private_controls_current() || !self.stable_embedded_printer_spelling()
            || self.library.compiled_writes != COMPILED_WRITES.get()
            || !identical(globe, self.globals.get("globe")?)
            || !self.library.matches(globe) || !self.library.cursor.matches(globe)
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
            || base::function_observer::active()
        {
            return None;
        }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        let marker = self.globals.get("vmark")?.clone();
        if !identical(&marker, self.library.cursor.expected.get("vmark")?) { return None; }
        let mut local_cell = |name: &Rc<str>| {
            let key = Value::Symbol(name.clone());
            let cell = base::aot::live_association(&key, lexical.clone())?;
            // Force a complete public binding index before accepting a
            // private cell. Global aliases must retain source ownership.
            if identical(&cell, &self.public_cell(&key, globe)?) { return None; }
            let Value::Pair(pair) = &cell else { return None };
            if pair.compiled_syntax.get() || pair.public_syntax.get()
                || pair.character_watch.get() != 0 || pair.library_binding_fields.get() != 0 {
                return None;
            }
            Some(cell)
        };
        let mut cursor = Cursor {
            cells: [local_cell(x)?, match y { Some(name) => local_cell(name)?, None => Value::Nil }],
            map_stack: None,
            checked: HashSet::new(), callback: None,
        };
        let mut slots = Scope::default();
        for entry in closure_regions::bounded_list(lexical.clone(), 128)? {
            let Value::Pair(cell) = entry else { return None };
            let (name, value) = cell.borrow().clone();
            // Fresh do temporaries cannot be named by the admitted syntax.
            if matches!(&name, Value::Pair(pair) if identical(&pair.borrow().0, &marker)) {
                continue;
            }
            let name = variable(&name)?;
            if slots.get(&name).is_none() {
                cursor.disjoint(&value)?;
                slots.insert(name, value);
            }
        }

        Some((cursor, slots))
    }

    // Enter at map, after any each transformer and the input expression
    // have actually run. Only the installed single-list map reaches here.
    // The callback can return its updated accumulator, so retain every
    // intermediate result with its original identity, including nil skips.
    pub(in crate::eval::library) fn fold_local_map(
        &mut self, args: &Value, stack: &Value, globe: &Value,
    ) -> Option<Value> {
        let [callback, items] = fields(args)?;
        let [Value::Symbol(tag), Value::Symbol(kind), lexical, params, source] =
            fields(&callback)? else { return None };
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" || matches!(lexical, Value::Nil) { return None; }
        let [param] = fields(&params)?;
        let param = variable(&param)?;
        let body = match fields::<3>(&source)? {
            [Value::Symbol(op), _, body] if op.as_ref() == "rbel/source-body" => body,
            _ => source.clone(),
        };
        let [Value::Symbol(op), test, branch] = fields(&body)? else { return None };
        if op.as_ref() != "if" { return None; }
        let [Value::Symbol(op), first, second] = fields(&branch)? else { return None };
        let ((x, next_x), other) = match op.as_ref() {
            "do" => (assignment(&first)?, Some(assignment(&second)?)),
            "set" => (assignment(&branch)?, None),
            _ => return None,
        };
        if x == param || other.as_ref().is_some_and(|(y, _)| y == &x || y == &param) { return None; }
        let y = other.as_ref().map(|(y, _)| y);
        let (mut cursor, mut slots) = self.local_cursor(&lexical, stack, globe, &x, y)?;
        cursor.disjoint(&source)?;
        cursor.disjoint(&items)?;
        cursor.map_stack = Some(stack.clone());
        let items = closure_regions::bounded_list(items, 4096)?;
        let mut answers = Vec::with_capacity(items.len());
        let mut fold = Fold { evaluator: self, globe, fuel: 64, cursor: Some(cursor) };
        let mut writes = Vec::with_capacity(items.len());
        for item in items {
            fold.fuel = 64;
            slots.insert(param.clone(), item);
            if matches!(fold.form(&test, &slots, 16)?, Value::Nil) {
                answers.push(Value::Nil);
                continue;
            }
            let vx = fold.form(&next_x, &slots, 16)?;
            slots.insert(x.clone(), vx.clone());
            let vy = if let Some((y, next_y)) = &other {
                let value = fold.form(next_y, &slots, 16)?;
                slots.insert(y.clone(), value.clone());
                Some(value)
            } else { None };
            answers.push(vy.as_ref().unwrap_or(&vx).clone());
            writes.push((vx, vy));
        }

        fold.cursor.take()?.commit(fold.evaluator, writes);
        #[cfg(test)] MAPPED.set(MAPPED.get() + answers.len());
        Some(list(answers))
    }

    // Keep the last successful turn in Bel. Starting a fresh loop on
    // the exhausted input would warm its setup at the final revision and
    // skip the actual continuation from the assignment to the exit test.
    pub(in crate::eval) fn advance_cursor_prefix(
        &mut self, operator: &Value, operands: &Value, lexical: &Value,
        stack: &Value, machine: &Value,
    ) -> Option<()> {
        if !identical(operator, self.library.cursor.expected.get("while")?) { return None; }
        let [condition, body] = fields(operands)?;
        let (x, update) = assignment(&body)?;
        // The only RHS admitted here reads a field from the current
        // cursor. No helper or user code can observe the assignment lock.
        let [Value::Symbol(field), Value::Symbol(input)] = fields(&update)? else { return None };
        if x != input || !matches!(field.as_ref(), "car" | "cdr") { return None; }
        let [Value::Nil, globe] = fields(machine)? else { return None };
        let (mut cursor, mut slots) = self.local_cursor(lexical, stack, &globe, &x, None)?;
        if slots.get("rbel/assign").is_some() || slots.get(field.as_ref()).is_some() { return None; }
        cursor.disjoint(operands)?;

        // Even a successful proof must leave no speculative macro fills
        // behind. Replay only the prefix writes after proving the exit.
        let (cursor, mut writes) = self.isolated_expansions(|e| {
            let mut writes = Vec::new();
            for step in 0..=4096 {
                let (saved, next) = e.at_pending_writes(step, |evaluator| {
                    let mut fold = Fold { evaluator, globe: &globe, fuel: 64, cursor: Some(cursor) };
                    let next = if matches!(fold.form(&condition, &slots, 16)?, Value::Nil) {
                        None
                    } else {
                        Some(fold.form(&update, &slots, 16)?)
                    };
                    Some((fold.cursor?, next))
                })?;
                cursor = saved;
                let Some(value) = next else { return Some((cursor, writes)) };
                slots.insert(x.clone(), value.clone());
                writes.push((value, None));
            }
            None
        })?;
        if writes.len() < 2 { return None; }
        writes.pop();
        #[cfg(test)] PREFIX_WRITES.set(PREFIX_WRITES.get() + writes.len());
        cursor.commit(self, writes);
        Some(())
    }

    pub(in crate::eval) fn fold_cursor_loop(
        &mut self, operator: &Value, operands: &Value, lexical: &Value,
        stack: &Value, machine: &Value,
    ) -> Option<Value> {
        if !identical(operator, self.library.cursor.expected.get("while")?) { return None; }
        let plan = CursorLoop::parse(operands)?;
        let [Value::Nil, globe] = fields(machine)? else { return None };
        let (mut cursor, slots) = self.local_cursor(lexical, stack, &globe, &plan.x, Some(&plan.y))?;
        cursor.disjoint(operands)?;
        let mut fold = Fold { evaluator: self, globe: &globe, fuel: 64, cursor: Some(cursor) };
        let writes = plan.run(&mut fold, slots)?;
        #[cfg(test)] ITERATIONS.set(ITERATIONS.get() + writes.len());
        fold.cursor.take()?.commit(fold.evaluator, writes);
        Some(Value::Nil)
    }
}

// Both entry points must select the same predicate helper and defer all
// writes until the terminating test, including when a caller owns the slots.
struct CursorLoop {
    condition: Value,
    a: Rc<str>,
    b: Rc<str>,
    subject: Value,
    x: Rc<str>,
    y: Rc<str>,
    next_x: Value,
    next_y: Value,
}

impl CursorLoop {
    fn parse(operands: &Value) -> Option<Self> {
        let [condition, body] = fields(operands)?;
        let [Value::Symbol(binding), pattern, subject, first, second] = fields(&body)? else { return None };
        if binding.as_ref() != "let" { return None; }
        let [a, b] = fields(&pattern)?;
        let (a, b) = (variable(&a)?, variable(&b)?);
        let (x, next_x) = assignment(&first)?;
        let (y, next_y) = assignment(&second)?;
        if a == b || x == y || [a.clone(), b.clone()].iter().any(|n| n == &x || n == &y) {
            return None;
        }

        Some(Self { condition, a, b, subject, x, y, next_x, next_y })
    }

    fn run(&self, fold: &mut Fold<'_>, mut slots: Scope) -> Option<Vec<(Value, Option<Value>)>> {
        let Self { condition, a, b, subject, x, y, next_x, next_y } = self;
        let mut writes = Vec::new();
        for _ in 0..4096 {
            fold.fuel = 64;
            if matches!(fold.form(condition, &slots, 16)?, Value::Nil) {
                return Some(writes);
            }
            let [head, rest] = fields(&fold.form(subject, &slots, 16)?)?;
            let mut nested = slots.clone();
            nested.insert(a.clone(), head);
            nested.insert(b.clone(), rest);
            let vx = fold.form(next_x, &nested, 16)?;
            nested.insert(x.clone(), vx.clone());
            let vy = fold.form(next_y, &nested, 16)?;
            slots.insert(x.clone(), vx.clone());
            slots.insert(y.clone(), vy.clone());
            writes.push((vx, Some(vy)));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(e: &mut Evaluator, source: &str) -> Value {
        run_counted(e, source).0
    }

    fn run_counted(e: &mut Evaluator, source: &str) -> (Value, u64) {
        let form = crate::document_repl::read_one(e, source).unwrap();
        PREFIX_WRITES.set(0);
        MAPPED.set(0);
        PROOFS.set(0);
        REUSES.set(0);
        ITERATIONS.set(0);
        let before = e.expansion_revision;
        (e.evaluate_bel(form).unwrap(), e.expansion_revision - before)
    }

    #[test]
    fn local_map_preserves_shared_primitive_resolution_after_two_writes() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        for (peer_revision, expected) in [(1, "(t)"), (2, "nil")] {
            let mut e = Evaluator::for_stdin_document().unwrap();
            let mut peer = Evaluator::for_stdin_document().unwrap();
            let template = e.runtime_form(read("(rbel-closure nil ((lit prim join) t nil))")).unwrap();
            let call = |vm: &mut Evaluator| vm.call(template.clone(), vec![], &Scope::default(), 0).unwrap();
            // The peer resolves join to id. Its cached target is reused
            // only at the same revision as the two ordinary Bel writes.
            let registry = Value::pair(Value::pair(symbol("join"), Value::Primitive(Primitive::Id)),
                peer.globals["bootstrap-primitives"].clone());
            peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
            if peer_revision == 2 {
                peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
            }
            assert_eq!(peer.expansion_revision, peer_revision);
            crate::assert_value(&call(&mut peer), "nil");
            MAPPED.set(0);
            let answer = e.evaluate_bel(read("(let out nil (map (fn (x) (if x (set out x))) '(a b)))")).unwrap();
            crate::assert_value(&answer, "(a b)");
            assert_eq!(MAPPED.get(), 2);
            assert_eq!(e.expansion_revision, 2);
            crate::assert_value(&call(&mut e), expected);
        }
    }

    #[test]
    fn local_map_keeps_ordered_assignments_skips_and_shared_results() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let (result, writes) = run_counted(&mut e, r#"(withs (rows (list (list "ab" 'first) (list "ab" 'ignored)
                                                   (list "cd" 'last))
                                           index nil history nil)
            (let visits (each row rows
                          (if (no (get (car row) index))
                              (do (set index (cons row index))
                                  (set history (cons index history)))))
              (list (id (car rows) (cadr index)) (id (car visits) (cdr history))
                    (cadr visits) (id (caddr visits) history)
                    (id (car history) index) (id (cadr history) (cdr index)))))"#);
        crate::assert_value(&result, "(t t nil t t t)");
        assert_eq!(writes, 4, "two writes per new key, none on the duplicate");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(MAPPED.get(), 3); }

        let (result, writes) = run_counted(&mut e, "(let prior nil
            (let visits (map (fn (entry) (if entry (set prior (join entry prior)))) '(a nil b))
              (list visits prior (id (car visits) (cdr prior)))))");
        crate::assert_value(&result, "(((a) nil (b a)) (b a) t)");
        assert_eq!(writes, 2);
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(MAPPED.get(), 3); }
    }

    #[test]
    fn local_map_duplicate_keys_keep_first_positions_and_original_last_rows() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, r#"(let (rows rest) (std/json/reader/node-object-items
                "\"active\":false,\"owner\":\"Ada\",\"active\":true}!")
            (let kept (std/json/last-fields rows)
              (list kept rest (id (car kept) (caddr rows)) (id (cadr kept) (cadr rows))
                    (id (car (car kept)) (car (car rows))))))"#);
        crate::assert_value(&result,
            r#"((("active" ("boolean" t)) ("owner" ("string" "Ada"))) "!" t t nil)"#);
        // The two opposite traversals each see all three input rows.
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(MAPPED.get(), 6); }
    }

    #[test]
    fn local_map_leaves_calls_visible_to_observers_and_queued_threads() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(def local-map-add (item acc) (join item acc))");
        let call = "(let out nil (each item '(a b) (if item (set out (local-map-add item out)))))";
        crate::assert_value(&run(&mut e, call), "((a) (b a))");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(MAPPED.get(), 2); }

        run(&mut e, "(std/profile/start)");
        crate::assert_value(&run(&mut e, call), "((a) (b a))");
        assert_eq!(MAPPED.get(), 0);
        let report = crate::document_repl::bel_text(run(&mut e, "(std/profile/stop)")).unwrap();
        assert!(report.contains("function\tlocal-map-add\t2\t2\t"), "{report}");

        // Keep another Bel thread runnable throughout the same map.
        run(&mut e, &format!("(do (set local-map-done nil)
            (thread (while (no local-map-done) nil))
            (let visits {call} (set local-map-result visits))
            (set local-map-done t))"));
        assert_eq!(MAPPED.get(), 0);
        crate::assert_value(&run(&mut e, "local-map-result"), "((a) (b a))");
    }

    #[test]
    fn local_map_replays_late_errors_and_control_transfers_once() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, "(let out nil
            (list (onerr 'caught (each item '((a) bad)
                    (if item (set out (join (car item) out))))) out))");
        crate::assert_value(&result, "(caught (a))");
        assert_eq!(MAPPED.get(), 0);
        let result = run(&mut e, "(let out nil
            (list (catch (each item '(a nil)
                    (if t (set out (if item (join item out) (throw 'stop)))))) out))");
        crate::assert_value(&result, "(stop (a))");
        assert_eq!(MAPPED.get(), 0);
    }

    #[test]
    fn local_map_declines_observable_cells_and_shadowed_operations() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, "(withs (out nil saved (car (where out)))
            (each item '(a b) (if item (set out (join (cdr saved) out))))
            out)");
        crate::assert_value(&result, "((nil) nil)");
        assert_eq!(MAPPED.get(), 0);
        let result = run(&mut e, "(let out nil
            (dyn out nil (each item '(a b) (if item (set out (join item out)))))
            out)");
        crate::assert_value(&result, "nil");
        assert_eq!(MAPPED.get(), 0);
        let result = run(&mut e, "(let out nil
            (let set (macro args ''substitute)
              (each item '(a b) (if item (set out item)))))");
        crate::assert_value(&result, "(substitute substitute)");
        assert_eq!(MAPPED.get(), 0);
    }

    #[test]
    fn local_map_rechecks_shared_syntax_and_lookup_dependencies() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut other = Evaluator::for_stdin_document().unwrap();
        let map = run(&mut e, "map");
        let callback = run(&mut e, "(let out nil (fn (item)
            (if (no (get (car item) out)) (set out (join item out)))))");
        let [_, _, _, _, source] = fields(&callback).unwrap();
        let [operator, _, _] = fields(&source).unwrap();
        let rows = run(&mut e, "'((a) (b))");
        let binding = Value::pair(symbol("lock"), symbol("t"));
        let stack = list([list([list([e.globals["smark"].clone(), symbol("bind"), binding.clone()])])]);
        let call = [map, list([callback, rows.clone()]), stack, e.globals["globe"].clone()];
        crate::assert_value(&e.fast_library(&call).unwrap(), "((((a)) ((b) (a))))");
        assert_eq!(MAPPED.get(), 2);
        // Reuse the exact same stack after changing its dynamic binding.
        other.runtime_call("xar", vec![binding.clone(), symbol("out")]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        other.runtime_call("xar", vec![binding, symbol("lock")]).unwrap();
        other.runtime_call("xar", vec![source.clone(), symbol("unknown-operation")]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        other.runtime_call("xar", vec![source, operator]).unwrap();
        other.runtime_call("xar", vec![rows, list([symbol("c")])]).unwrap();
        crate::assert_value(&e.fast_library(&call).unwrap(), "((((c) (b) (a)) nil))");
        assert_eq!(MAPPED.get(), 4);
        let equal = run(&mut e, "(get '= globe id)");
        other.runtime_call("xdr", vec![equal, Value::Nil]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        assert_eq!(MAPPED.get(), 0);
    }

    #[test]
    fn cursor_loop_enters_installed_decoder_and_reuses_only_the_read_only_proof() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let decoded = run(&mut e, r#"(std/json/decode "\"abcd\"")"#);
        crate::assert_value(&decoded, r#""abcd""#);
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert_eq!(ITERATIONS.get(), 4);
            assert_eq!(PROOFS.get(), 1);
            assert_eq!(REUSES.get(), 0);
        }
        let result = run(&mut e, r#"(onerr 'caught (std/json/reader/string
            (list (car "\"") \a \b \lf (car "\""))))"#);
        crate::assert_value(&result, "caught");
        assert_eq!(ITERATIONS.get(), 0);
    }

    #[test]
    fn cursor_loop_reuses_live_suffixes_and_misses_but_builds_fresh_results() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        run(&mut e, r"(set cursor-rows '((\z) (\a first) (\a second)))");
        run(&mut e, "(def cursor-collect (keys rows)
            (let out nil
              (while keys
                (let (item rest) (list (list (mem (car keys) rows caris)) (cdr keys))
                  (set out (join item out)) (set keys rest)))
              out))");
        let call = r#"(let out (cursor-collect "ababa" cursor-rows)
            (list (id (car (car out)) (cdr cursor-rows))
                  (id (car (caddr out)) (cdr cursor-rows))
                  (id (car out) (caddr out)) (cadr out)))"#;
        crate::assert_value(&run(&mut e, call), "(t t nil (nil))");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert_eq!(ITERATIONS.get(), 5);
            assert_eq!(PROOFS.get(), 1);
            assert_eq!(REUSES.get(), 3);
        }

        run(&mut e, r"(xar (cadr cursor-rows) \b)");
        crate::assert_value(&run(&mut e, call), r"(nil nil nil (((\b first) (\a second))))");

        // A key outside the proved domain still declines after a hit.
        let mixed = r"(cursor-collect (list \a \a 'other) cursor-rows)";
        crate::assert_value(&run(&mut e, mixed), r"((nil) (((\a second))) (((\a second))))");
        assert_eq!(ITERATIONS.get(), 0);
    }

    #[test]
    fn cursor_loop_forgets_answers_when_the_table_changes() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, "(withs (tables '((a b) (c) (z a)) key 'a out nil)
            (while tables
              (let (item rest) (list (mem key (car tables) id) (cdr tables))
                (set out (join item out)) (set tables rest)))
            out)");
        crate::assert_value(&result, "((a) nil (a b))");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            assert_eq!(ITERATIONS.get(), 3);
            assert_eq!(PROOFS.get(), 3);
            assert_eq!(REUSES.get(), 0);
        }
    }

    #[test]
    fn cursor_prefix_leaves_the_last_write_and_exit_in_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (input, count) in [("]", 0u64), ("7]", 1), ("52]", 2), ("1229438585]", 10)] {
            let (tail, writes) = run_counted(&mut e, &format!(r#"(std/json/reader/skip-digits "{input}")"#));
            crate::assert_value(&tail, r#""]""#);
            assert_eq!(writes, count, "{input}");
            if std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                assert_eq!(PREFIX_WRITES.get(), count.saturating_sub(1) as usize, "{input}");
            }
        }
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        // A peer edit distinguishes the real exit's warm primitive
        // dispatch from a proof that returned the tail directly.
        let mut peer = Evaluator::for_stdin_document().unwrap();
        let read = |s: &str| crate::Reader::new(s).read_one().unwrap();
        let Value::Closure(helper) = &e.globals["applyprim"] else { panic!() };
        let mut arm = helper.body.clone();
        for direction in b"dddadd" {
            let Value::Pair(link) = arm else { panic!() };
            let pair = link.borrow();
            arm = if *direction == b'a' { pair.0.clone() } else { pair.1.clone() };
        }
        peer.runtime_call("xar", vec![arm, read("(mev s (cons (quote changed) r) m)")]).unwrap();
        let probe = |vm: &mut Evaluator| {
            vm.runtime_call("bootstrap-evaluator", vec![read("(car '(a b))")]).unwrap()
        };
        crate::assert_value(&probe(&mut e), "a");
        e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        crate::assert_value(&probe(&mut e), "changed");
    }

    #[test]
    fn cursor_prefix_keeps_lexical_cells_nested_caller_and_dynamic_lock() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, "(withs (walk while xs '(a b c) stop (cddr xs))
            (list (dyn lock t (walk (and xs (no (id xs stop))) (set xs (cdr xs))))
                  (id stop xs) xs))");
        crate::assert_value(&result, "(nil t (c))");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(PREFIX_WRITES.get(), 1); }
        for source in [
            "(let xs '(a b c) (while xs (set xs (if lock (cdr xs) (err 'unlocked)))) xs)",
            "(withs (xs '(a b c) saved (car (where xs)))
               (while (cdr saved) (set xs (cdr xs))) xs)",
            "(withs (xs '(a b c) cdr (fn (v) nil)) (while xs (set xs (cdr xs))) xs)",
        ] {
            crate::assert_value(&run(&mut e, source), "nil");
            assert_eq!(PREFIX_WRITES.get(), 0, "{source}");
        }
    }

    #[test]
    fn cursor_prefix_declines_late_effect_and_error_before_any_write() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(set cursor-log (list nil))");
        run(&mut e, "(def cursor-more (item)
            (if (id item nil) (do (xdr cursor-log (join 'hit (cdr cursor-log))) nil) t))");
        let (value, writes) = run_counted(&mut e, "(let xs '(a b nil)
            (while (and xs (cursor-more (car xs))) (set xs (cdr xs)))
            (list xs cursor-log))");
        crate::assert_value(&value, "((nil) (nil hit))");
        assert_eq!(writes, 3);
        assert_eq!(PREFIX_WRITES.get(), 0);
        let (value, writes) = run_counted(&mut e, "(let xs '(a b . bad)
            (list (onerr 'caught (while (car xs) (set xs (cdr xs)))) xs))");
        crate::assert_value(&value, "(caught bad)");
        assert_eq!(writes, 2);
        assert_eq!(PREFIX_WRITES.get(), 0);
    }

    #[test]
    fn cursor_loop_preserves_every_write_and_replays_late_failure_once() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for (items, expected, writes, iterations) in [
            ("nil", "(nil nil nil)", 0, 0),
            ("((a))", "(nil (a) nil)", 2, 1),
            ("((a) (b))", "(nil (b a) nil)", 4, 2),
            ("((a) bad)", "(caught (a) (bad))", 2, 0),
        ] {
            let (result, actual) = run_counted(&mut e, &format!(
                "(withs (xs '{items} out nil)
                   (list (onerr 'caught
                           (while xs
                             (let (item tail) (list (car xs) (cdr xs))
                               (set out (join (car item) out))
                               (set xs tail))))
                         out xs))"));
            crate::assert_value(&result, expected);
            assert_eq!(actual, writes, "{items}");
            if std::env::var_os("RBEL_AOT_DISABLE").is_none() {
                assert_eq!(ITERATIONS.get(), iterations, "{items}");
            }
        }
    }

    #[test]
    fn cursor_loop_alias_keeps_ordered_updates_and_live_tail_identity() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, "(withs (walk while xs '((a) b c) first-item (car xs)
                                         out nil suffix (cddr xs))
            (let result (walk (and xs (no (id xs suffix)))
                          (let (item tail) (list (car xs) (cdr xs))
                            (set out (join item out))
                            (set xs tail)))
              (list out (id first-item (cadr out)) (id suffix xs) result)))");
        crate::assert_value(&result, "((b (a)) t t nil)");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(ITERATIONS.get(), 2); }
        let result = run(&mut e, "(withs (items '(a b) saved nil)
            (while items (let (x rest) (list (car items) (cdr items))
                           (set items rest) (set saved (join items saved))))
            saved)");
        crate::assert_value(&result, "(nil (b))");
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(ITERATIONS.get(), 2); }
    }

    #[test]
    fn cursor_loop_declines_before_effects_and_rechecks_edited_helpers() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(set cursor-events (list nil))");
        run(&mut e, "(def cursor-step (items) (list (car items) (cdr items)))");
        run(&mut e, "(def cursor-walk (items)
              (let out nil
                (while items (let (x rest) (cursor-step items)
                               (set out (join x out)) (set items rest)))
                out))");
        let call = r#"(cursor-walk "abc")"#;
        crate::assert_value(&run(&mut e, call), r#""cba""#);
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() { assert_eq!(ITERATIONS.get(), 3); }

        run(&mut e, r#"(set cursor-step (fn (items)
            (if (id (car items) \b)
                (do (xdr cursor-events (join items (cdr cursor-events)))
                    (list \x (cdr items)))
                (list (car items) (cdr items)))))"#);
        crate::assert_value(&run(&mut e, call), r#""cxa""#);
        assert_eq!(ITERATIONS.get(), 0);
        crate::assert_value(&run(&mut e, "cursor-events"), r#"(nil "bc")"#);
        let result = run(&mut e, r#"(catch (dyn cursor-step (fn (_) (throw 'stop)) (cursor-walk "abc")))"#);
        crate::assert_value(&result, "stop");
        assert_eq!(ITERATIONS.get(), 0);
    }

    #[test]
    fn cursor_loop_keeps_observable_cells_and_shadowed_expansions_in_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = run(&mut e, "(withs (xs '(a b c) out nil saved (car (where xs)))
            (while xs (let (x rest) (list (car (cdr saved)) (cdr xs))
                        (set out (join x out)) (set xs rest)))
            out)");
        crate::assert_value(&result, "(c b a)");
        assert_eq!(ITERATIONS.get(), 0);
        let result = run(&mut e, "(withs (xs '(a b) out nil loop (macro args ''shadowed))
            (while xs (let (x rest) (list (car xs) (cdr xs))
                        (set out (join x out)) (set xs rest))))");
        crate::assert_value(&result, "shadowed");
        assert_eq!(ITERATIONS.get(), 0);
    }
}
