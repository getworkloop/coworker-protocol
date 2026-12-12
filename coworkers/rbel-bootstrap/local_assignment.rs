//! Speculate a public while with a destructuring let and two ordered
//! local assignments. A failed proof discards only private temporaries.
//! No public cell is touched until the terminating predicate succeeds.
use super::*;

#[cfg(test)]
thread_local! {
    static ITERATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static PROOFS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static REUSES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

pub(super) struct Cursor {
    cells: [Value; 2],
    checked: HashSet<*const crate::Pair>,
    callback: Option<Callback>,
}

struct Callback {
    op: Value,
    items: Value,
    predicate: Value,
    check: Value,
    answers: Vec<(Value, Value)>,
}

impl Cursor {
    // Shadowing the two cells is sound only if the program cannot reach
    // their *old* values by another path, e.g. a saved scope, where or
    // a closure body alias. Scan incoming data and each live source once.
    // All roots are retained by the caller or the unchanged public globe.
    pub(super) fn disjoint(&mut self, root: &Value) -> Option<()> {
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
            self.callback = Some(Callback { op, items, predicate, check, answers: Vec::new() });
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
        let result = e.call(callback.check.clone(), vec![key.clone()], &Scope::default(), 0).ok()?;
        let [value] = fields(&result)?;
        // Bel chooses the first matching tail. Reuse only nil or a pair
        // that existed before speculation, never a fresh allocation.
        if atom && callback.answers.len() < 32 && (matches!(value, Value::Nil)
            || matches!(&value, Value::Pair(pair) if self.checked.contains(&Rc::as_ptr(pair))))
        {
            callback.answers.push((key, value.clone()));
        }
        Some(value)
    }
}

fn variable(value: &Value) -> Option<Rc<str>> {
    let Value::Symbol(name) = value else { return None };
    // The public while expansion emits these operators in caller scope.
    (ordinary(name) && !matches!(name.as_ref(), "loop" | "rfn" | "yc" | "when" | "do" | "set"))
        .then(|| name.clone())
}

fn assignment(form: &Value) -> Option<(Rc<str>, Value)> {
    let [Value::Symbol(op), name, expression] = fields(form)? else { return None };
    if op.as_ref() != "set" { return None; }
    Some((variable(&name)?, expression))
}

impl Evaluator {
    pub(in crate::eval) fn fold_cursor_loop(
        &mut self, operator: &Value, operands: &Value, lexical: &Value,
        stack: &Value, machine: &Value,
    ) -> Option<Value> {
        if !identical(operator, self.library.cursor.expected.get("while")?) { return None; }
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

        let [Value::Nil, globe] = fields(machine)? else { return None };
        if !self.stable_embedded_printer_spelling()
            || self.library.compiled_writes != COMPILED_WRITES.get()
            || !identical(&globe, self.globals.get("globe")?)
            || !self.library.matches(&globe) || !self.library.cursor.matches(&globe)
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
            if identical(&cell, &self.public_cell(&key, &globe)?) { return None; }
            let Value::Pair(pair) = &cell else { return None };
            if pair.compiled_syntax.get() || pair.public_syntax.get()
                || pair.character_watch.get() != 0 || pair.library_binding_fields.get() != 0 {
                return None;
            }
            Some(cell)
        };
        let mut cursor = Cursor {
            cells: [local_cell(&x)?, local_cell(&y)?],
            checked: HashSet::new(), callback: None,
        };
        cursor.disjoint(operands)?;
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

        let mut fold = Fold { evaluator: self, globe: &globe, fuel: 64, cursor: Some(cursor) };
        for iteration in 0..4096 {
            fold.fuel = 64;
            if matches!(fold.form(&condition, &slots, 16)?, Value::Nil) {
                if iteration != 0 {
                    let [left, right] = fold.cursor.take()?.cells;
                    let (vx, vy) = (slots.get(&x)?.clone(), slots.get(&y)?.clone());
                    // Both targets are checked pairs. No more decisions,
                    // callbacks or fallible reads after the first write.
                    Primitive::Xdr.call(fold.evaluator, &[left, vx]).expect("checked lexical cell");
                    Primitive::Xdr.call(fold.evaluator, &[right, vy]).expect("checked lexical cell");
                    #[cfg(test)] ITERATIONS.set(ITERATIONS.get() + iteration);
                }
                return Some(Value::Nil);
            }
            let [head, rest] = fields(&fold.form(&subject, &slots, 16)?)?;
            let mut nested = slots.clone();
            nested.insert(a.clone(), head);
            nested.insert(b.clone(), rest);
            let vx = fold.form(&next_x, &nested, 16)?;
            nested.insert(x.clone(), vx.clone());
            let vy = fold.form(&next_y, &nested, 16)?;
            slots.insert(x.clone(), vx);
            slots.insert(y.clone(), vy);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(e: &mut Evaluator, source: &str) -> Value {
        let form = crate::document_repl::read_one(e, source).unwrap();
        PROOFS.set(0);
        REUSES.set(0);
        ITERATIONS.set(0);
        e.evaluate_bel(form).unwrap()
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
