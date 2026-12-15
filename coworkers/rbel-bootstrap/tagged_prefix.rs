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

impl Evaluator {
    // (and (pair x) (id 'tag (cadr x)) ...). Only extend the prefix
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
        if !identical(&pair, &symbol("pair")) || !identical(&id, &symbol("id"))
            || !identical(&cadr, &symbol("cadr")) || !identical(&arg, &field)
            || !self.public_leaf_quote || !self.direct_scope { return None; }
        let forms = self.library.all.expected.get("forms")?.clone();
        let local = |name: &str| captures.contains_key(name)
            || names.iter().any(|x| matches!(x, Value::Symbol(v) if v.as_ref() == name));
        if local("quote") { return None; }
        for name in ["pair", "id", "cadr"] {
            if local(name) || !self.library.all.expected.contains_key(name)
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
    fn tagged_prefix_rechecks_inputs_and_operator_shadowing() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let some = eval(&mut e, "some");
        let globe = e.globals["globe"].clone();
        let rows = eval(&mut e, "'((atom ()) ((a z) ()) ((b ok) ((status done))) ((c ok) ((status open))))");
        let predicate = "(fn ((ref data)) (and (pair ref) (id 'ok (cadr ref))
                          (id wanted (record/get data 'status)) (check ref)))";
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
        for name in ["id", "pair", "cadr"] {
            let shadowed = eval(&mut e, &format!("(let {name} (fn args t) (let wanted 'open {predicate}))"));
            assert!(scan(&mut e, shadowed).is_none(), "{name}");
        }
        let shadowed = eval(&mut e, &format!("(let record/get (fn args 'open) (let wanted 'open {predicate}))"));
        let [_, args] = fields(&scan(&mut e, shadowed).unwrap()).unwrap();
        let [_, suffix] = fields(&args).unwrap();
        crate::assert_value(&suffix, "(((b ok) ((status done))) ((c ok) ((status open))))");
    }

    #[test]
    fn tagged_prefix_keeps_lazy_untrusted_calls_and_live_rows() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = eval(&mut e, "(with (seen nil rows '(((a x) skip) ((b y) first) ((c x) skip) ((d y) second)))
            (let hit (find (fn ((r value))
                       (and (pair r) (id 'y (cadr r))
                            (do (push value seen)
                                (if (id value 'first) (do (xar (cdr (car (caddr rows))) 'y) (xar (cdr (caddr rows)) 'changed) nil) t)))) rows)
              (list (id hit (caddr rows)) seen)))");
        crate::assert_value(&result, "(t (changed first))");
    }
}
