//! Fold the selected path of small closed calls with supplied optionals.
//! Re-read syntax and helper cells each time. No operand can call user
//! code, inspect the stack, materialize a character or update public data.
//! Unsupported paths, including all errors, replay the original expression.
use super::*;
use base::fields;

#[cfg(rbel_startup_images)]
#[path = "local_assignment.rs"]
mod local_assignment;

struct Fold<'a> {
    evaluator: &'a mut Evaluator,
    globe: &'a Value,
    fuel: usize,
    #[cfg(rbel_startup_images)]
    cursor: Option<local_assignment::Cursor>,
}

impl Evaluator {
    pub(super) fn fold_supplied(&mut self, source: &Value, args: &Value, stack: &Value, globe: &Value) -> Option<Value> {
        let [Value::Symbol(tag), Value::Symbol(kind), Value::Nil, params, body] =
            fields(source)? else { return None };
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
        let (names, _) = base::aot::simple_optional_names(&params)?;
        // A peer can change primitive dispatch without altering this
        // closure, its supplied arguments or the local syntax revision.
        #[cfg(rbel_startup_images)]
        if !self.private_controls_current() { return None; }
        let args = closure_regions::bounded_list(args.clone(), names.len())?;
        // The local dependency seal covers runtime bindings. A different
        // evaluator can also edit a shared, protected library definition.
        if args.len() != names.len() || !self.stable_embedded_printer_spelling()
            || self.library.compiled_writes != COMPILED_WRITES.get()
            || !identical(globe, self.globals.get("globe")?) || !self.library.matches(globe)
        {
            return None;
        }
        region_stack(stack.clone(), self.globals.get("smark")?, self.globals.get("rbel/source-mark")?)?;
        let Value::Pair(cell) = self.public_cell(&symbol("bel/vmark"), globe)? else { return None };
        if !identical(&cell.borrow().1, self.globals.get("vmark")?) { return None; }
        Fold {
            evaluator: self, globe, fuel: 64,
            #[cfg(rbel_startup_images)]
            cursor: None,
        }.call(names, args, body, 16)
    }
}

// Dynamic names allowed by region_stack must never be read, including
// where a dynamic binding would take precedence over a local variable.
// Also exclude literals and implicit dependencies of let / or expansion.
pub(super) fn ordinary(name: &str) -> bool {
    !matches!(name, "t" | "nil" | "lit" | "o" | "apply" | "err" | "lock" | "ins" | "outs" | "bel/ins" | "bel/outs"
        | "scope" | "fn" | "list" | "let" | "or" | "if" | "quote" | "rbel/source-body")
}

// Named modules capture earlier definitions. A helper is
// still closed when no captured name occurs in its body.
pub(super) fn unused_captures(env: &Value, body: &Value) -> Option<()> {
    if matches!(env, Value::Nil) { return Some(()); }
    closure_regions::bounded_list(env.clone(), 128)?;
    let bindings = symbol_bindings(env.clone())?;
    if bindings.keys().any(|key| !ordinary(key)) { return None; }
    let mut pending = vec![body.clone()];
    let mut budget = 1024usize;
    while let Some(value) = pending.pop() {
        budget = budget.checked_sub(1)?;
        match value {
            Value::Symbol(key) if bindings.contains_key(&key) => return None,
            Value::Pair(pair) => {
                let (head, tail) = pair.borrow().clone();
                pending.extend([head, tail]);
            }
            _ => {}
        }
    }
    Some(())
}

impl Fold<'_> {
    fn call(&mut self, names: Vec<Value>, args: Vec<Value>, body: Value, depth: usize) -> Option<Value> {
        if names.len() != args.len() { return None; }
        let mut locals = Scope::default();
        for (name, value) in names.into_iter().zip(args) {
            let Value::Symbol(name) = name else { return None };
            if !ordinary(&name) || locals.get(&name).is_some() { return None; }
            locals.insert(name, value);
        }
        self.form(&body, &locals, depth)
    }

    fn form(&mut self, form: &Value, locals: &Scope, depth: usize) -> Option<Value> {
        let depth = depth.checked_sub(1)?;
        self.fuel = self.fuel.checked_sub(1)?;
        let (operator, operands) = match form {
            Value::Nil | Value::Character(_) => return Some(form.clone()),
            Value::Symbol(name) if name.as_ref() == "t" => return Some(form.clone()),
            Value::Symbol(name) => return locals.get(name).cloned(),
            Value::Pair(pair) => pair.borrow().clone(),
            _ => return None,
        };
        // Only a complete character list is a self-evaluating string.
        if matches!(operator, Value::Character(_)) {
            return closure_regions::bounded_list(operands, 32)?
                .iter().all(|v| matches!(v, Value::Character(_))).then(|| form.clone());
        }
        let Value::Symbol(name) = &operator else { return None };
        if locals.get(name).is_some() { return None; }
        #[cfg(rbel_startup_images)]
        if name.as_ref() == "bel/in" && self.cursor.as_ref().is_some_and(local_assignment::Cursor::single_update) {
            // As in the procedure compiler, run the sealed variadic Bel
            // closure itself, with scalar inputs only and no local shadows.
            for forms in [self.evaluator.globals.get("forms")?, self.evaluator.library.all.expected.get("forms")?] {
                if !matches!(base::aot::live_association(&operator, forms.clone())?, Value::Nil) { return None; }
            }
            let Value::Pair(public) = self.evaluator.library.all.public_bindings().get(name)? else { return None };
            let (resolved, target) = self.evaluator.library.targets.get(&Rc::as_ptr(public))?;
            if resolved.as_ref() != "in" { return None; }
            let target = target.clone();
            let args = closure_regions::bounded_list(operands, 16)?;
            let values = self.arguments(&args, locals, depth)?;
            if values.is_empty() || !values.iter().all(|value|
                matches!(value, Value::Character(_) | Value::Symbol(_) | Value::Nil)) { return None; }
            return self.evaluator.call(target, values, &Scope::default(), 0).ok();
        }
        let mut args = closure_regions::bounded_list(operands, 8)?;
        planner::plan_conditional(name, &mut args);
        match (name.as_ref(), args.as_slice()) {
            ("rbel/source-body", [_, expression]) => self.form(expression, locals, depth),
            #[cfg(rbel_startup_images)]
            ("and", [left, right]) if self.cursor.is_some() => {
                if matches!(self.form(left, locals, depth)?, Value::Nil) { Some(Value::Nil) }
                else { self.form(right, locals, depth) }
            }
            ("if", [condition, yes, no]) => {
                let test = self.form(condition, locals, depth)?;
                self.form(if matches!(test, Value::Nil) { no } else { yes }, locals, depth)
            }
            ("let", [Value::Symbol(variable), initializer, expression]) if ordinary(variable) => {
                let mut nested = locals.clone();
                nested.insert(variable.clone(), self.form(initializer, locals, depth)?);
                self.form(expression, &nested, depth)
            }
            // Do not enter the thunk of the public or transformer.
            ("or", [first, _]) => {
                let value = self.form(first, locals, depth)?;
                (!matches!(value, Value::Nil)).then_some(value)
            }
            ("list", _) => {
                let values = self.arguments(&args, locals, depth)?;
                Some(list(values))
            }
            #[cfg(rbel_startup_images)]
            ("bel/cons" | "get", [_, _]) if self.cursor.as_ref().is_some_and(|c| c.map_stack.is_some()) => {
                // Use the sealed Bel definitions. The lookup helper declines
                // virtual tables, non-text trees and numeric comparisons.
                let values = self.arguments(&args, locals, depth)?;
                if name.as_ref() == "bel/cons" {
                    return self.evaluator.runtime_call("cons", values).ok();
                }
                let stack = self.cursor.as_ref()?.map_stack.as_ref()?;
                let boxed = self.evaluator.opaque_binary_call(name, &list(values), stack, self.globe)?;
                let [value] = fields(&boxed)?;
                Some(value)
            }
            ("bel/car" | "bel/cdr" | "bel/id" | "bel/join", _) => {
                let values = self.arguments(&args, locals, depth)?;
                let primitive = match (name.as_ref(), values.len()) {
                    ("bel/car", 1) => Primitive::Car,
                    ("bel/cdr", 1) => Primitive::Cdr,
                    ("bel/id", 2) => Primitive::Id,
                    ("bel/join", 2) => Primitive::Join,
                    _ => return None,
                };
                primitive.call(self.evaluator, &values).ok()
            }
            _ if ordinary(name) => {
                // No local operators, macros, special forms or callbacks.
                for forms in [self.evaluator.globals.get("forms")?, self.evaluator.library.all.expected.get("forms")?] {
                    if !matches!(base::aot::live_association(&operator, forms.clone())?, Value::Nil) { return None; }
                }
                // The bundled Bel helper selects its own safe operations.
                // library.matches checked the original identities and the
                // stack / local checks exclude any intervening bindings.
                let expected = self.evaluator.library.all.public_bindings();
                if let [key, items, predicate @ Value::Symbol(callback)] = args.as_slice() {
                    if expected.contains_key(name) && expected.contains_key(callback)
                        && ordinary(callback) && locals.get(callback).is_none()
                    {
                        let operator = symbol(name.strip_prefix("bel/")?);
                        let predicate = symbol(callback.strip_prefix("bel/")?);
                        let key = self.form(key, locals, depth)?;
                        let items = self.form(items, locals, depth)?;
                        #[cfg(rbel_startup_images)]
                        if let Some(cursor) = &mut self.cursor {
                            if cursor.single_update() { return None; }
                            return cursor.callback(self.evaluator, operator, key, items, predicate.clone());
                        }
                        let result = self.evaluator.runtime_call("rbel/region-supplied-callback",
                            vec![operator, key, items, predicate.clone()]).ok()?;
                        let [value] = fields(&result)?;
                        return Some(value);
                    }
                }
                let Value::Pair(cell) = self.evaluator.public_cell(&operator, self.globe)? else { return None };
                let [Value::Symbol(tag), Value::Symbol(kind), env, params, body] =
                    fields(&cell.borrow().1)? else { return None };
                unused_captures(&env, &body)?;
                if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
                #[cfg(rbel_startup_images)]
                if let Some(cursor) = &mut self.cursor {
                    cursor.disjoint(&cell.borrow().1)?;
                    // The same simple binder also handles a fixed, proper list
                    // of symbol parameters. call rejects non-symbols and duplicates.
                    if let Some(names) = closure_regions::bounded_list(params.clone(), 8) {
                        if names.iter().all(|name| matches!(name, Value::Symbol(_))) {
                            let values = self.arguments(&args, locals, depth)?;
                            return self.call(names, values, body, depth);
                        }
                    }
                }
                let (names, _) = base::aot::simple_optional_names(&params)?;
                let values = self.arguments(&args, locals, depth)?;
                self.call(names, values, body, depth)
            }
            _ => None,
        }
    }

    fn arguments(&mut self, args: &[Value], locals: &Scope, depth: usize) -> Option<Vec<Value>> {
        args.iter().map(|arg| self.form(arg, locals, depth)).collect()
    }
}

#[cfg(all(test, rbel_startup_images))]
mod tests {
    use super::*;

    fn read(text: &str) -> Value {
        crate::Reader::new(text).read_one().unwrap()
    }

    fn eval(e: &mut Evaluator, source: &str) -> Value {
        e.evaluate_bel(read(source)).unwrap()
    }

    fn fixture() -> (Evaluator, [Value; 4]) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set supplied-events (list nil))");
        eval(&mut e, "(def supplied-member (key (o table))
            (if (bel/mem key (or table (bel/xar supplied-events 'default)) bel/caris) t nil))");
        eval(&mut e, r#"(def supplied-step (xs (o table))
            (let key (bel/car xs)
              (if (bel/id key (bel/car "!")) (bel/xar supplied-events 'escape)
                  (if (if table (supplied-member key table) (supplied-member key))
                      (bel/xar supplied-events 'match)
                      (list key (bel/cdr xs))))))"#);
        let source = eval(&mut e, "supplied-step");
        let args = read(r#"("xyz" ((\a) (\b)))"#);
        let globe = e.globals["globe"].clone();
        (e, [source, args, Value::Nil, globe])
    }

    #[test]
    fn supplied_branch_rechecks_displaced_primitive_dispatch() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut peer = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set supplied-data '(a b c d))");
        eval(&mut e, "(def choose-tail (xs (o flag)) (if flag (bel/cdr xs) xs))");
        let source = eval(&mut e, "choose-tail");
        let args = read("((a b c d) t)");
        let globe = e.globals["globe"].clone();
        let Value::Closure(helper) = &e.globals["applyprim"] else { panic!() };
        let [_, _, _, site] = fields(&helper.body).unwrap();
        let alternate = peer.runtime_form(read("(rbel-closure args nil)")).unwrap();
        let entry = Value::pair(symbol("bootstrap-expand-if"), alternate);
        let registry = Value::pair(entry, peer.globals["bootstrap-primitives"].clone());
        peer.runtime_call("rbel-bind", vec![symbol("if"), e.globals["if"].clone()]).unwrap();
        peer.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        while peer.expansion_revision + 1 >= e.expansion_revision {
            e.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        let call = "(choose-tail supplied-data t)";
        for _ in 0..2 { crate::assert_value(&eval(&mut e, call), "(b c d)"); }
        let result = e.fold_supplied(&source, &args, &Value::Nil, &globe).unwrap();
        crate::assert_value(&result, "(b c d)");
        let revision = e.expansion_revision;
        if matches!(&site, Value::Pair(p) if p.host_expansion.borrow().as_ref()
            .is_some_and(|entry| entry.revision == peer.expansion_revision)) {
            peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        assert!(peer.expansion_revision < revision);
        assert!(matches!(peer.runtime_form(site.clone()), Ok(Value::Nil)));
        while peer.expansion_revision < revision {
            peer.runtime_call("xar", vec![read("(a)"), symbol("b")]).unwrap();
        }
        assert!(matches!(peer.runtime_form(site), Ok(Value::Nil)));
        drop(peer);
        crate::assert_value(&eval(&mut e, call), "nil");
        assert_eq!(e.expansion_revision, revision);
        assert!(e.fold_supplied(&source, &args, &Value::Nil, &globe).is_none());
    }

    #[test]
    fn supplied_predicate_returns_the_same_first_suffix_as_mem() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        if base::aot::has_generated_native_entries() && std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            for name in ["rbel/region-id-suffix", "rbel/region-row-suffix",
                         "rbel/region-character-rows", "rbel/region-character-suffix"] {
                let Value::Closure(helper) = &e.globals[name] else { panic!("{name}") };
                assert!(helper.aot.get().is_some(), "{name}");
            }
        }

        let key = read("(same)");
        let items = list([read("(same)"), key.clone(), Value::Nil, key.clone()]);
        let row = Value::pair(Value::Surrogate(0xd800), symbol("opaque"));
        let rows = list([read(r"(\a)"), row.clone(), row]);
        for (predicate, items, keys) in [
            ("id", items, [key, Value::Nil, read("(same)")]),
            ("caris", rows, [Value::Surrogate(0xd800), Value::Character('a'), Value::Character('b')]),
        ] {
            let check = e.runtime_call("rbel/region-supplied-predicate",
                vec![symbol("mem"), items.clone(), symbol(predicate)]).unwrap();
            for key in keys {
                let reference = e.runtime_call("mem",
                    vec![key.clone(), items.clone(), e.globals[predicate].clone()]).unwrap();
                let answer = e.call(check.clone(), vec![key], &Scope::default(), 0).unwrap();
                let [found] = fields(&answer).expect("a miss must still be boxed");
                assert!(identical(&reference, &found));
            }
        }
    }

    #[test]
    fn supplied_predicate_declines_invalid_rows_even_after_a_match() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        for items in [r"((\a) bad)", r"((\a) (sym))", r"((\a) . bad)"] {
            let answer = e.runtime_call("rbel/region-supplied-callback",
                vec![symbol("mem"), Value::Character('a'), read(items), symbol("caris")]).unwrap();
            assert!(matches!(answer, Value::Nil), "{items}");
        }
    }

    #[test]
    fn supplied_conditional_selects_one_arm_before_effects() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set events (list nil))");
        eval(&mut e, "(def choose (xs (o flag))
            (if flag xs
                (bel/car xs) (bel/cdr xs)
                (bel/xdr events (bel/join t (bel/cdr events)))))");
        let source = eval(&mut e, "choose");
        let globe = e.globals["globe"].clone();
        for (args, expected) in [("((a b) t)", "(a b)"), ("((a b) nil)", "(b)")] {
            let folded = e.fold_supplied(&source, &read(args), &Value::Nil, &globe);
            if planner::enabled() {
                crate::assert_value(&folded.unwrap(), expected);
            } else {
                assert!(folded.is_none());
            }
        }
        // A selected write must replay through Bel exactly once.
        assert!(e.fold_supplied(&source, &read("((nil) nil)"), &Value::Nil, &globe).is_none());
        crate::assert_value(&eval(&mut e, "events"), "(nil)");
        eval(&mut e, "(choose '(nil) nil)");
        crate::assert_value(&eval(&mut e, "events"), "(nil t)");
    }

    #[test]
    fn supplied_branch_preserves_fresh_lists_and_opaque_tails() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let (mut e, mut call) = fixture();
        let opaque = read("(lit num foreign integer (foreign-integer nil))");
        let tail = list([opaque, eval(&mut e, "get"), eval(&mut e, "bel/chars")]);
        call[1] = list([Value::pair(Value::Character('x'), tail.clone()), read(r"((\a) (\b))")]);
        let [first] = fields(&e.fast_library(&call).unwrap()).expect("supplied branch declined");
        let [second] = fields(&e.fast_library(&call).unwrap()).unwrap();
        assert!(!identical(&first, &second));
        let [Value::Character('x'), rest] = fields(&first).unwrap() else { panic!() };
        assert!(identical(&tail, &rest));
        crate::assert_value(&eval(&mut e, "supplied-events"), "(nil)");

        // The original suffix, including mutable rows, must be returned.
        call[0] = eval(&mut e, "(fn (k (o rows)) (bel/mem k rows bel/caris))");
        let row = list([Value::Character('b')]);
        let suffix = list([row.clone()]);
        call[1] = list([Value::Character('b'), Value::pair(read(r"(\a)"), suffix.clone())]);
        let [found] = fields(&e.fast_library(&call).unwrap()).unwrap();
        assert!(identical(&suffix, &found));
        e.runtime_call("xar", vec![row, Value::Character('c')]).unwrap();
        crate::assert_value(&e.fast_library(&call).unwrap(), "(nil)");
    }

    #[test]
    fn supplied_branch_declines_before_effects_and_observes_live_helpers() {
        let (mut e, mut call) = fixture();
        for args in [r#"("!x" ((\a)))"#, r#"("ax" ((\a)))"#, r#"("x" nil)"#,
                     r#"("x")"#, r#"("x" nil extra)"#, r#"("x" . bad)"#] {
            call[1] = read(args);
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "{args}");
        }
        crate::assert_value(&eval(&mut e, "supplied-events"), "(nil)");
        crate::assert_value(&eval(&mut e, r#"(supplied-step "!x" '((\a)))"#), "escape");
        crate::assert_value(&eval(&mut e, r#"(supplied-step "ax" '((\a)))"#), "match");
        crate::assert_value(&eval(&mut e, r#"(dyn supplied-member (fn (k rows) t) (supplied-step "x" '((\a))))"#), "match");
        crate::assert_value(&eval(&mut e, r#"(dyn bel/caris (fn (row key) t) (supplied-step "x" '((\a))))"#), "match");
        eval(&mut e, "(set supplied-member (fn (k (o rows)) (bel/xdr supplied-events (bel/join k (bel/cdr supplied-events)))))");
        call[1] = read(r#"("x" ((\a)))"#);
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        crate::assert_value(&eval(&mut e, "(bel/cdr supplied-events)"), "nil");
        eval(&mut e, r#"(supplied-step "x" '((\a)))"#);
        crate::assert_value(&eval(&mut e, "(bel/cdr supplied-events)"), r#""x""#);
    }

    #[test]
    fn supplied_branch_checks_parameters_source_and_protected_dependencies() {
        let (mut e, mut call) = fixture();
        for source in [
            "(lit clo nil (x (t y pair)) x)",
            "(lit clo nil (x (o y (bel/xar supplied-events 'default))) x)",
            "(lit clo nil (bel/car (o y)) (bel/car y))",
            "(lit clo nil (x (o bel/caris)) (bel/mem x x bel/caris))",
            "(lit clo nil (x (o y) . rest) y)",
            "(lit clo ((x . captured)) (x (o y)) x)",
            "(lit clo nil (x (o y)) (rbel/source-body site (bel/xar supplied-events y)))",
            "(lit clo nil (x (o y)) (get x y))",
        ] {
            call[0] = read(source);
            assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil), "{source}");
        }
        let body = read("(bel/car x)");
        call[0] = list([symbol("lit"), symbol("clo"), Value::Nil, read("(x (o y))"), body.clone()]);
        if std::env::var_os("RBEL_AOT_DISABLE").is_none() {
            crate::assert_value(&e.fast_library(&call).unwrap(), r"(\x)");
        }
        let mut other = Evaluator::for_stdin_document().unwrap();
        other.runtime_call("xar", vec![body, symbol("xar")]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
        call[0] = eval(&mut e, "supplied-step");
        let public = eval(&mut e, "bel/caris");
        other.runtime_call("xdr", vec![public, Value::Nil]).unwrap();
        assert!(matches!(e.fast_library(&call).unwrap(), Value::Nil));
    }
}
