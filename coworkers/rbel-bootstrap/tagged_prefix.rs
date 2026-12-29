//! Reject nonmatching rows of a destructuring conjunction. Never decide
//! that a row matches. The original callback handles all possible hits.
use super::*;
use base::fields;

pub(super) struct Prefix {
    slot: usize,
    tag: Value,
    checks: Vec<(usize, Value, Value)>,
    accessor: Option<Value>,
}

fn quoted(expr: &Value) -> Option<Value> {
    let [quote, value @ Value::Symbol(_)] = fields(expr)? else { return None };
    identical(&quote, &symbol("quote")).then_some(value)
}

// Accept only a closed unary helper with a single application as its body.
pub(super) fn unary_helper(value: &Value) -> Option<(Rc<str>, Rc<str>, Value)> {
    let [tag, kind, Value::Nil, params, body] = fields(value)? else { return None };
    if !identical(&tag, &symbol("lit")) || !identical(&kind, &symbol("clo")) { return None; }
    let [Value::Symbol(param)] = fields(&params)? else { return None };
    let [Value::Symbol(op), arg] = fields(&body)? else { return None };
    if param == op || !supplied::ordinary(&param) || closure_regions::dynamic_flag(&param) != 0 {
        return None;
    }
    Some((param, op, arg))
}

impl Evaluator {
    // Recognize an alias of pair and a composition of two closed wrappers
    // around car and cdr. Resolve every operator anew for this scan.
    fn projection_aliases(
        &mut self, pair: &Value, projection: &Value, forms: &Value, globe: &Value,
        local: impl Fn(&str) -> bool,
    ) -> Option<()> {
        let (Value::Symbol(test), Value::Symbol(access)) = (pair, projection) else { return None };
        let expected = self.library.all.expected.get("pair")?.clone();
        let mut live = |name: &str| -> Option<Value> {
            if local(name) || !supplied::ordinary(name) || closure_regions::dynamic_flag(name) != 0 {
                return None;
            }
            let key = symbol(name);
            if !matches!(base::aot::live_association(&key, forms.clone())?, Value::Nil) { return None; }
            let Value::Pair(cell) = self.public_cell(&key, globe)? else { return None };
            let value = cell.borrow().1.clone();
            Some(value)
        };
        if !identical(&live(test)?, &expected) { return None; }
        let (param, outer, nested) = unary_helper(&live(access)?)?;
        let [Value::Symbol(inner), Value::Symbol(arg)] = fields(&nested)? else { return None };
        if param != arg || param == inner { return None; }
        for (name, primitive) in [(outer, "bel/car"), (inner, "bel/cdr")] {
            let (param, op, arg) = unary_helper(&live(&name)?)?;
            if op.as_ref() != primitive || !identical(&arg, &Value::Symbol(param))
                || !matches!(base::aot::live_association(&symbol(primitive), forms.clone())?, Value::Nil)
            { return None; }
        }
        Some(())
    }

    // (and (pair x) (id 'tag (bel/cadr x)) ...). Only extend the prefix
    // through a closed projection certified by the VM. If any
    // guard declines, leave that comparison and all later tests in Bel.
    pub(super) fn tagged_prefix(
        &mut self, tests: &[Value], names: &[Value], captures: &HashMap<Rc<str>, Value>,
        stack: &Value, globe: &Value,
    ) -> Option<Prefix> {
        let [pair_test, tag_test, more @ ..] = tests else { return None };
        let [pair, field] = fields(pair_test)?;
        let [id, expected, access] = fields(tag_test)?;
        let [cadr, arg] = fields(&access)?;
        if !identical(&id, &symbol("bel/id")) || !identical(&arg, &field)
            || !self.public_leaf_quote || !self.direct_scope { return None; }
        let forms = self.library.all.expected.get("forms")?.clone();
        let local = |name: &str| captures.contains_key(name)
            || names.iter().any(|x| matches!(x, Value::Symbol(v) if v.as_ref() == name));
        if !identical(&pair, &symbol("bel/pair")) || !identical(&cadr, &symbol("bel/cadr")) {
            if !planner::enabled() { return None; }
            self.projection_aliases(&pair, &cadr, &forms, globe, &local)?;
        }
        if local("quote") { return None; }
        for name in ["bel/pair", "bel/id", "bel/cadr"] {
            if local(name) || !self.library.all.public_bindings().contains_key(name)
                || !matches!(base::aot::live_association(&symbol(name), forms.clone())?, Value::Nil)
            { return None; }
        }
        self.search_captures(Value::Nil, stack, globe, &[
            ("id", Primitive::Id), ("type", Primitive::Type),
            ("car", Primitive::Car), ("cdr", Primitive::Cdr),
        ])?;
        let slot = |field: &Value| names.iter().position(|name| identical(name, field));
        let mut result = Prefix { slot: slot(&field)?, tag: quoted(&expected)?, checks: vec![], accessor: None };
        let mut helper = None;
        for test in more {
            let Some([op, expected, expr]) = fields(test) else { break };
            if !identical(&op, &id) { break; }
            let Some([Value::Symbol(name), arg, key]) = fields(&expr) else { break };
            let (Some(index), Some(key)) = (slot(&arg), quoted(&key)) else { break };
            let expected = match expected {
                Value::Symbol(ref s) if slot(&expected).is_none() && closure_regions::dynamic_flag(s) == 0
                    && !matches!(s.as_ref(), "t" | "o" | "apply" | "nil" | "lit") => captures.get(s).cloned(),
                _ => quoted(&expected),
            };
            let Some(expected @ Value::Symbol(_)) = expected else { break };
            if helper.is_none() {
                if local(&name) || closure_regions::dynamic_flag(&name) != 0
                    || matches!(name.as_ref(), "t" | "o" | "apply" | "lit" | "nil" | "quote")
                    || !matches!(base::aot::live_association(&Value::Symbol(name.clone()), forms.clone()), Some(Value::Nil))
                { break; }
                let Some(Value::Pair(binding)) = self.public_cell(&Value::Symbol(name.clone()), globe) else { break };
                let source = binding.borrow().1.clone();
                let shadows = region_stack(stack.clone(), &self.globals["smark"], &self.globals["rbel/source-mark"])?;
                let Some(accessor) = self.pure_public_closure_with_shadows(&source, globe, shadows) else { break };
                result.accessor = Some(accessor);
                helper = Some(name.clone());
            }
            if helper.as_ref() != Some(&name) { break; }
            result.checks.push((index, key, expected));
        }
        Some(result)
    }
}

impl Prefix {
    pub(super) fn possible(&self, e: &mut Evaluator, cells: &[Value]) -> Option<bool> {
        let item = cells.get(self.slot)?;
        if item.type_name() != "pair" { return Some(false); }
        let Value::Pair(first) = item else { return None };
        let Value::Pair(second) = &first.borrow().1 else { return None };
        if !identical(&self.tag, &second.borrow().0) { return Some(false); }
        let Some(accessor) = &self.accessor else { return Some(true) };
        for (index, key, expected) in &self.checks {
            // A private lookup cannot safely traverse an unbounded
            // or dotted association list. Unsupported data stays public.
            let record = cells.get(*index)?;
            let mut tail = record.clone();
            let mut remaining = 64usize;
            while let Value::Pair(link) = tail {
                remaining = remaining.checked_sub(1)?;
                let [Value::Symbol(_), _] = fields(&link.borrow().0)? else { return None };
                tail = link.borrow().1.clone();
            }
            if !matches!(tail, Value::Nil) { return None; }
            let args = vec![record.clone(), key.clone()];
            let actual = e.call(accessor.clone(), args, &Scope::default(), 0).ok()?;
            if !identical(&actual, expected) { return Some(false); }
        }
        Some(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(e: &mut Evaluator, code: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(code).read_one().unwrap()).unwrap()
    }

    #[test]
    fn unary_projection_follows_live_pairs_and_rejects_shadowed_operators() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let head = eval(&mut e, "(fn (x) (bel/car x))");
        let tail = eval(&mut e, "(fn (x) (bel/cdr x))");
        let globe = e.globals["globe"].clone();
        let shared = list([symbol("a")]);
        let row = Value::pair(shared.clone(), symbol("rest"));
        let args = list([row.clone()]);
        let project = |e: &mut Evaluator, op: &Value, args: &Value| {
            e.closed_projection(op, args, &Value::Nil, &globe)
        };
        for op in [&head, &tail] {
            assert!(project(&mut e, op, &args).is_none());
            let _ = e.fast_library(&[op.clone(), args.clone(), Value::Nil, globe.clone()]).unwrap();
        }
        e.runtime_form(list([symbol("quote"), symbol("ready")])).unwrap();
        let prior = e.primitive_resolution.1.remove("cdr").unwrap();
        assert!(project(&mut e, &head, &args).is_none());
        e.primitive_resolution.1.insert("cdr".into(), prior);
        assert!(identical(&project(&mut e, &head, &args).unwrap(), &shared));
        assert!(identical(&project(&mut e, &tail, &args).unwrap(), &symbol("rest")));
        let Value::Pair(cell) = &row else { unreachable!() };
        cell.borrow_mut().0 = symbol("changed");
        assert!(identical(&project(&mut e, &head, &args).unwrap(), &symbol("changed")));
        assert!(project(&mut e, &head, &list([row.clone(), row.clone()])).is_none());
        assert!(project(&mut e, &head, &list([symbol("atom")])).is_none());
        assert!(project(&mut e, &head, &list([list([symbol("lit"), symbol("x")])])).is_none());
        for code in ["(fn (bel/car) (bel/car bel/car))", "(fn (x) (bel/car (bel/cdr x)))",
                     "(let bel/car bel/cdr (fn (x) (bel/car x)))"] {
            let op = eval(&mut e, code);
            assert!(project(&mut e, &op, &args).is_none());
        }
        let Value::Pair(binding) = e.public_cell(&symbol("bel/car"), &globe).unwrap() else { panic!() };
        crate::eval::character_guard::CharacterGuard::note_write(&binding, false);
        notify_binding_write(&binding, false);
        binding.borrow_mut().1 = tail;
        assert!(project(&mut e, &head, &args).is_none());
    }

    #[test]
    fn tagged_prefix_rechecks_inputs_and_operator_shadowing() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let some = eval(&mut e, "bel/some");
        let globe = e.globals["globe"].clone();
        let rows = eval(&mut e, "'((bel/atom ()) ((a z) ()) ((b ok) ((status done))) ((c ok) ((status open))))");
        let predicate = "(fn ((ref data)) (and (bel/pair ref) (bel/id 'ok (bel/cadr ref))
                          (bel/id wanted (record/get data 'status)) (check ref)))";
        let callback = eval(&mut e, &format!("(let wanted 'open {predicate})"));
        eval(&mut e, "(record/get '((status done)) 'status)");
        let scan = |e: &mut Evaluator, pred: Value| {
            e.skip_mismatches(&some, &list([pred, rows.clone()]), &Value::Nil, &globe)
        };
        let [callee, args] = fields(&scan(&mut e, callback.clone()).unwrap()).unwrap();
        let [predicate_value, suffix] = fields(&args).unwrap();
        assert!(identical(&callee, &some) && identical(&predicate_value, &callback));
        crate::assert_value(&suffix, "(((c ok) ((status open))))");
        let [_, _, env, _, _] = fields(&callback).unwrap();
        let Value::Pair(binding) = base::aot::live_association(&symbol("wanted"), env).unwrap() else { unreachable!() };
        binding.borrow_mut().1 = symbol("gone");
        crate::assert_value(&scan(&mut e, callback).unwrap(), "(nil)");
        for name in ["bel/id", "bel/pair", "bel/cadr"] {
            let shadowed = eval(&mut e, &format!("(let {name} (fn args t) (let wanted 'open {predicate}))"));
            assert!(scan(&mut e, shadowed).is_none(), "{name}");
        }
        let shadowed = eval(&mut e, &format!("(let record/get (fn args 'open) (let wanted 'open {predicate}))"));
        let [_, args] = fields(&scan(&mut e, shadowed).unwrap()).unwrap();
        let [_, suffix] = fields(&args).unwrap();
        crate::assert_value(&suffix, "(((b ok) ((status done))) ((c ok) ((status open))))");
    }

    #[test]
    fn tagged_alias_resumes_at_unchecked_row_and_rechecks_helpers() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set is-pair bel/pair take-head (fn (x) (bel/car x)) take-tail (fn (x) (bel/cdr x))
                      tag-of (fn (x) (take-head (take-tail x))))");
        let some = eval(&mut e, "bel/some");
        let globe = e.globals["globe"].clone();
        let code = "(fn ((ref data)) (and (is-pair ref) (bel/id 'ok (tag-of ref)) (check data)))";
        let pred = eval(&mut e, code);
        let skip = eval(&mut e, "'((a no) ())");
        let hit = eval(&mut e, "'(((b ok) ()))");
        let tail = Value::pair(skip.clone(), hit.clone());
        let rows = (0..512).fold(tail.clone(), |xs, _| Value::pair(skip.clone(), xs));
        let scan = |e: &mut Evaluator, callback: Value, xs: Value| {
            e.skip_mismatches(&some, &list([callback, xs]), &Value::Nil, &globe)
        };
        for (xs, expected) in [(rows.clone(), tail.clone()), (tail, hit)] {
            let [callee, args] = fields(&scan(&mut e, pred.clone(), xs).unwrap()).unwrap();
            let [callback, suffix] = fields(&args).unwrap();
            assert!(identical(&callee, &some) && identical(&callback, &pred));
            assert!(identical(&suffix, &expected));
        }
        let shadow = eval(&mut e, &format!("(let tag-of (fn args 'ok) {code})"));
        assert!(scan(&mut e, shadow, rows.clone()).is_none());
        eval(&mut e, "(set take-tail (fn args '(ok)))");
        assert!(scan(&mut e, pred, rows).is_none());
    }
}
