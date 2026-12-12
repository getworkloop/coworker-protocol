//! A branch can consume a pure predicate without exposing a future frame.
//! Read the live syntax on every visit. A decline has performed no public
//! writes, calls to user code, error delivery or character materialization.
use super::*;
use crate::eval::library::closure_regions::bounded_list;

#[cfg(test)]
thread_local! {
    static HITS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

struct Predicate<'a> {
    e: &'a mut Evaluator,
    globe: &'a Value,
    stack: &'a Value,
    forms: Value,
    fuel: usize,
}

#[inline(never)]
pub(super) fn evaluate(
    e: &mut Evaluator, condition: &Value, lexical: &Value, stack: &Value, globe: &Value,
) -> Option<Value> {
    let forms = e.branch_forms(stack, globe)?;
    let value = Predicate { e, globe, stack, forms, fuel: 64 }.form(condition, lexical, 16)?;
    #[cfg(test)]
    HITS.set(HITS.get() + 1);
    Some(value)
}

fn ordinary(name: &str) -> bool {
    !matches!(name, "err" | "lock" | "ins" | "outs" | "scope" | "globe")
}

fn atom_or_text(value: &Value) -> bool {
    matches!(value, Value::Nil | Value::Symbol(_) | Value::Character(_))
        || bounded_list(value.clone(), 32).is_some_and(|items|
            items.iter().all(|v| matches!(v, Value::Character(_))))
}

impl Predicate<'_> {
    fn form(&mut self, form: &Value, lexical: &Value, depth: usize) -> Option<Value> {
        self.fuel = self.fuel.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        let (operator, operands) = match form {
            Value::Nil | Value::Character(_) => return Some(form.clone()),
            Value::Symbol(name) if matches!(name.as_ref(), "t" | "o" | "apply") => return Some(form.clone()),
            Value::Symbol(name) if ordinary(name) => {
                let local = live_association(form, lexical.clone())?;
                let cell = if matches!(local, Value::Nil) { self.e.public_cell(form, self.globe)? } else { local };
                let Value::Pair(cell) = cell else { return None };
                return Some(cell.borrow().1.clone());
            }
            Value::Pair(pair) => pair.borrow().clone(),
            _ => return None,
        };
        if matches!(operator, Value::Character(_)) {
            return atom_or_text(form).then(|| form.clone());
        }
        let Value::Symbol(name) = &operator else { return None };
        // The embedded handler registry is sealed. A program-defined form
        // still takes precedence over an ordinary call with the same name.
        if !matches!(live_association(&operator, self.forms.clone())?, Value::Nil) { return None; }
        match name.as_ref() {
            "quote" if self.e.public_leaf_quote => return Some(fixed_fields::<1>(&operands)?[0].clone()),
            "rbel/source-body" => {
                let [_, expression] = fixed_fields(&operands)?;
                return self.form(&expression, lexical, depth);
            }
            "if" => {
                let choices = bounded_list(operands, 3)?;
                let [condition, yes, rest @ ..] = choices.as_slice() else { return None };
                if matches!(self.form(condition, lexical, depth)?, Value::Nil) {
                    return self.form(rest.first().unwrap_or(&Value::Nil), lexical, depth);
                }
                return self.form(yes, lexical, depth);
            }
            _ => {}
        }
        if !ordinary(name) || !ordinary_parameter_symbol(&operator)
            || !matches!(live_association(&operator, lexical.clone())?, Value::Nil)
        {
            return None;
        }
        let handler = live_association(&operator, self.e.globals.get("forms")?.clone())?;
        if !matches!(handler, Value::Nil) {
            // The installed and form precedes macro dispatch and returns
            // the first nil or the actual final value.
            if name.as_ref() != "and"
                || !identical(&pair_field(&handler, false).ok()?, self.e.globals.get("bootstrap-and")?)
            {
                return None;
            }
            let mut value = symbol("t");
            for expression in bounded_list(operands, 12)? {
                value = self.form(&expression, lexical, depth)?;
                if matches!(value, Value::Nil) { break; }
            }
            return Some(value);
        }
        let Value::Pair(cell) = self.e.public_cell(&operator, self.globe)? else { return None };
        let target = cell.borrow().1.clone();
        let args = bounded_list(operands.clone(), 12)?;
        if identical(&target, self.e.globals.get("rbel/canonical-and")?) {
            // Use the same expansion and short-circuit order as applym.
            let result = rbel_expand_canonical_macro(self.e, &[target, operands]).ok()?;
            let [expression] = fixed_fields(&result)?;
            return self.form(&expression, lexical, depth);
        }
        match literal_call(&target)? {
            LiteralCall::Primitive(registered) => {
                let primitive = warm_public_primitive(self.e, &registered)?;
                match (primitive, args.as_slice()) {
                    (Primitive::Car | Primitive::Cdr, [arg]) => {
                        let value = self.form(arg, lexical, depth)?;
                        primitive.call(self.e, &[value]).ok()
                    }
                    (Primitive::Id | Primitive::CompactEqual, [a, b]) => {
                        let left = self.form(a, lexical, depth)?;
                        let right = self.form(b, lexical, depth)?;
                        if primitive == Primitive::CompactEqual && !(atom_or_text(&left) && atom_or_text(&right)) {
                            return None;
                        }
                        primitive.call(self.e, &[left, right]).ok()
                    }
                    _ => None,
                }
            }
            // The library seal and absence of intervening bindings prove
            // the existing, read-only Bel bridge. Never speculate a lookup
            // or an arbitrary callback via fast_library.
            LiteralCall::Closure(_) if self.e.library.character_predicate(&target) => {
                let mut values = Vec::with_capacity(args.len());
                for arg in &args {
                    let value = self.form(arg, lexical, depth)?;
                    if !matches!(value, Value::Character(_)) { return None; }
                    values.push(value);
                }
                let result = self.e.fast_library(&[target, list(values), self.stack.clone(), self.globe.clone()]).ok()?;
                let [value] = fixed_fields(&result)?;
                Some(value)
            }
            LiteralCall::Closure([Value::Nil, params, body]) => {
                let [param] = fixed_fields(&params)?;
                let [arg] = args.as_slice() else { return None };
                if !ordinary_parameter_symbol(&param) { return None; }
                let value = self.form(arg, lexical, depth)?;
                self.form(&body, &list([Value::pair(param, value)]), depth)
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Value {
        crate::Reader::new(text).read_one().unwrap()
    }

    fn run(e: &mut Evaluator, source: &str) -> Value {
        let form = crate::document_repl::read_one(e, source).unwrap();
        HITS.set(0);
        e.evaluate_bel(form).unwrap()
    }

    #[test]
    fn branch_predicate_enters_decoder_and_schedules_the_original_arm() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        crate::assert_value(&run(&mut e, r#"(std/json/decode "true")"#), "t");
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        assert!(HITS.get() > 0);

        let lexical = list([Value::pair(symbol("items"), read(r#""abc""#))]);
        let arm = read("(cdr items)");
        let predicate = read(r"(and items (id (car items) \a) (no nil))");
        let forms = list([predicate, arm.clone(), read("(err 'eager)")]);
        let stack = list([list([symbol("prior"), Value::Nil])]);
        assert_eq!(no_location(&stack, &e.globals["smark"]), Some(true));
        let results = list([symbol("result")]);
        let machine = list([Value::Nil, e.globals["globe"].clone()]);
        let args = [forms, lexical.clone(), stack.clone(), results.clone(), machine.clone()];
        let Some(Step::Call(mev, state)) = try_start_public_branch(&mut e, &args).unwrap() else { panic!() };
        assert!(identical(&mev, &e.globals["mev"]));
        let [selected, environment] = fixed_fields(&pair_field(&state[0], true).unwrap()).unwrap();
        assert!(identical(&selected, &arm) && identical(&environment, &lexical));
        assert!(identical(&pair_field(&state[0], false).unwrap(), &stack));
        assert!(identical(&state[1], &results) && identical(&state[2], &machine));
    }

    #[test]
    fn branch_predicate_rechecks_shared_syntax_and_dispatch() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.runtime_call("bootstrap-evaluator", vec![read("(car '(warm))")]).unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let condition = read("(id (car item) 'after)");
        let item = read("(before)");
        let lexical = list([Value::pair(symbol("item"), item.clone())]);
        let probe = |e: &mut Evaluator| evaluate(e, &condition, &lexical, &Value::Nil, &globe);
        assert!(matches!(probe(&mut e), Some(Value::Nil)));
        writer.runtime_call("xar", vec![item, symbol("after")]).unwrap();
        assert!(matches!(probe(&mut e), Some(Value::Symbol(_))));
        writer.runtime_call("xar", vec![condition.clone(), symbol("xar")]).unwrap();
        assert!(probe(&mut e).is_none());
        writer.runtime_call("xar", vec![condition.clone(), symbol("id")]).unwrap();
        assert!(matches!(probe(&mut e), Some(Value::Symbol(_))));
        let registry = live_association(&symbol("id"), e.globals["bootstrap-primitives"].clone()).unwrap();
        writer.runtime_call("xdr", vec![registry, Value::Primitive(Primitive::Join)]).unwrap();
        assert!(probe(&mut e).is_none());
    }

    #[test]
    fn branch_predicate_declines_an_edited_closure_before_writing() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let mut writer = Evaluator::for_stdin_document().unwrap();
        run(&mut e, "(def branch-check (x) (id (car x) 'before))");
        let mut body_slot = run(&mut e, "branch-check");
        for _ in 0..4 {
            body_slot = pair_field(&body_slot, false).unwrap();
        }
        e.runtime_call("bootstrap-evaluator", vec![read("(car '(warm))")]).unwrap();
        let globe = e.globals["globe"].clone();
        let condition = read("(branch-check item)");
        let item = read("(before)");
        let lexical = list([Value::pair(symbol("item"), item.clone())]);
        let probe = |e: &mut Evaluator| evaluate(e, &condition, &lexical, &Value::Nil, &globe);
        assert!(matches!(probe(&mut e), Some(Value::Symbol(_))));
        writer.runtime_call("xar", vec![body_slot, read("(xar x 'after)")]).unwrap();
        assert!(probe(&mut e).is_none());
        crate::assert_value(&item, "(before)");
        let result = run(&mut e, "(let item (join 'before nil)
            (if (branch-check item) (car item) 'wrong))");
        crate::assert_value(&result, "after");
    }

    #[test]
    fn branch_predicate_leaves_shadows_locations_and_pending_threads_to_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.runtime_call("bootstrap-evaluator", vec![read("(car '(warm))")]).unwrap();
        let globe = e.globals["globe"].clone();
        let test = read("(and t (id 'same 'same))");
        for name in ["and", "id"] {
            let shadow = Value::pair(symbol(name), Value::Nil);
            let lexical = list([shadow.clone()]);
            assert!(evaluate(&mut e, &test, &lexical, &Value::Nil, &globe).is_none());
            let frame = list([e.globals["smark"].clone(), symbol("bind"), shadow]);
            let stack = list([list([frame, Value::Nil])]);
            assert!(evaluate(&mut e, &test, &Value::Nil, &stack, &globe).is_none());
        }
        let location = list([e.globals["smark"].clone(), symbol("loc"), Value::Nil]);
        let stack = list([list([location, Value::Nil])]);
        assert!(evaluate(&mut e, &test, &Value::Nil, &stack, &globe).is_none());
        let pending = list([list([symbol("worker")]), globe]);
        let args = [list([test, symbol("t")]), Value::Nil, Value::Nil, Value::Nil, pending];
        assert!(try_start_public_branch(&mut e, &args).unwrap().is_none());

        for source in [
            "(let id (fn args nil) (if (id t t) 'wrong 'shadow))",
            "(dyn id (fn args nil) (if (id t t) 'wrong 'shadow))",
            "(let or (list 'lit 'mac (fn args nil)) (if (or t nil) 'wrong 'shadow))",
        ] {
            crate::assert_value(&run(&mut e, source), "shadow");
        }
    }

    #[test]
    fn branch_predicate_replays_errors_and_effects_once() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        e.runtime_call("bootstrap-evaluator", vec![read("(car '(warm))")]).unwrap();
        let globe = e.globals["globe"].clone();
        for source in [r"(get \a chars)", "(car 'atom)", "(id missing-variable t)", "(ccc idfn)"] {
            assert!(evaluate(&mut e, &read(source), &Value::Nil, &Value::Nil, &globe).is_none());
        }
        crate::assert_value(&run(&mut e, "(onerr 'caught (if (car 'atom) 'wrong 'wrong))"), "caught");
        crate::assert_value(&run(&mut e, "(let seen (join nil nil)
            (if (and t (xdr seen (join 'once (cdr seen)))) (cdr seen) 'wrong))"), "(once)");
        crate::assert_value(&run(&mut e, "(if (and nil (err 'eager)) 'wrong 'ok)"), "ok");
    }
}
