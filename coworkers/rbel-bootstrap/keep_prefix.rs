//! Skip only a contiguous run of rows that fail the first whole-number
//! comparison of a conjunction. At the first possible hit return the live
//! suffix: later tests may mutate the list, the captured limit or the code.
use super::*;
use base::fields;

fn ordinary(name: &str) -> bool {
    supplied::ordinary(name) && closure_regions::dynamic_flag(name) == 0
        && !matches!(name, "and" | ">" | "globe")
}

impl Evaluator {
    pub(super) fn canonical_keep(&self, target: &Value) -> bool {
        let Value::Closure(host) = target else { return false };
        if !self.private_controls_current()
            || !matches!(self.globals.get("keep"), Some(Value::Closure(c)) if Rc::ptr_eq(c, host))
        { return false; }
        // Splitting is valid only for this exact distributive list operation.
        thread_local! {
            static BODY: Value = crate::Reader::new(
                "(if (no xs) nil (f (car xs)) (cons (car xs) (keep f (cdr xs))) (keep f (cdr xs)))"
            ).read_one().unwrap();
        }
        base::aot::same_syntax(&list([symbol("f"), symbol("xs")]), &host.parameters)
            && BODY.with(|body| base::aot::same_syntax(body, &host.body))
    }

    pub(super) fn batched_keep(&mut self, target: &Value, callback: &Value, items: &Value)
        -> Option<(Value, usize)>
    {
        // Reject malformed spines before calling anything. Only the input
        // spine is copied. Element identity and the original closure (including
        // captures that alias the input) survive across all batches.
        let rows = closure_regions::bounded_list(items.clone(), usize::MAX)?;
        let mut retained = Vec::new();
        for chunk in rows.chunks(planner::KEEP_BATCH) {
            let input = list(chunk.iter().cloned());
            let output = self.call(target.clone(), vec![callback.clone(), input], &Scope::default(), 0).ok()?;
            retained.extend(closure_regions::bounded_list(output, chunk.len())?);
        }
        Some((list(retained), rows.len()))
    }

    // Resolve a closed composition of unary car/cdr wrappers from its
    // current definitions. Do not infer a projection from the helper name.
    fn field_projection(&mut self, name: &str, globe: &Value) -> Option<usize> {
        let forms = self.library.all.expected.get("forms")?.clone();
        let mut resolve = |name: &str| {
            if !ordinary(name)
                || !matches!(base::aot::live_association(&symbol(name), forms.clone())?, Value::Nil)
            { return None; }
            let Value::Pair(cell) = self.public_cell(&symbol(name), globe)? else { return None };
            let value = cell.borrow().1.clone();
            tagged_prefix::unary_helper(&value)
        };
        let (param, head, mut arg) = resolve(name)?;
        let (p, op, x) = resolve(&head)?;
        if op.as_ref() != "bel/car" || !identical(&x, &Value::Symbol(p)) { return None; }
        for depth in 0..=8 {
            if matches!(&arg, Value::Symbol(s) if s == &param) {
                return Some(depth);
            }
            let [Value::Symbol(tail), next] = fields(&arg)? else { return None };
            if tail == param { return None; }
            let (p, op, x) = resolve(&tail)?;
            if op.as_ref() != "bel/cdr" || !identical(&x, &Value::Symbol(p)) { return None; }
            arg = next;
        }
        None
    }

    pub(super) fn keep_prefix(&mut self, source: &Value, args: &Value,
                              stack: &Value, globe: &Value) -> Option<Value> {
        let [callback, items] = fields(args)?;
        let [Value::Symbol(tag), Value::Symbol(kind), env, params, body] = fields(&callback)? else { return None };
        if tag.as_ref() != "lit" || kind.as_ref() != "clo" { return None; }
        let [Value::Symbol(item)] = fields(&params)? else { return None };
        let tests = closure_regions::bounded_list(body, 16)?;
        let [Value::Symbol(and), first, _, ..] = tests.as_slice() else { return None };
        let [Value::Symbol(gt), access, Value::Symbol(limit)] = fields(first)? else { return None };
        let [Value::Symbol(field), Value::Symbol(input)] = fields(&access)? else { return None };
        if and.as_ref() != "and" || gt.as_ref() != ">" || input != item || field == item
            || limit == item || limit == field || !ordinary(&item) || !ordinary(&limit)
            || !ordinary(&field) || !self.integer_context_current(stack, globe)
            || !self.trusted_bundled_dependencies_current()
        { return None; }
        let captures = self.search_captures(env, stack, globe, &[("car", Primitive::Car), ("cdr", Primitive::Cdr)])?;
        if captures.contains_key("and") || captures.contains_key(">") || captures.contains_key(&field) { return None; }
        let forms = self.library.all.expected.get("forms")?;
        for name in ["and", ">", "bel/car", "bel/cdr"] {
            self.library.all.expected.get(name)?;
            if !matches!(base::aot::live_association(&symbol(name), forms.clone())?, Value::Nil) { return None; }
        }
        let depth = self.field_projection(&field, globe)?;
        let limit = Self::whole_count(captures.get(&limit)?, usize::MAX)?;
        let guard = self.character_guard.as_ref()?;
        if !guard.matches(globe, stack) { return None; }
        let mut suffix = items.clone();
        let mut skipped = 0;
        let mut seen = closure_regions::Spine::default();
        while let Value::Pair(link) = &suffix {
            if skipped == 512 || guard.is_table(&suffix) { break; }
            seen.advance(link)?;
            let (mut row, next) = link.borrow().clone();
            for _ in 0..depth {
                if guard.is_table(&row) { return None; }
                let Value::Pair(cell) = row else { return None };
                row = cell.borrow().1.clone();
            }
            if guard.is_table(&row) { return None; }
            let Value::Pair(cell) = row else { return None };
            if Self::whole_count(&cell.borrow().0, usize::MAX)? > limit { break; }
            skipped += 1;
            suffix = next;
        }
        if skipped == 0 || identical(&items, &suffix) || !matches!(suffix, Value::Nil | Value::Pair(_)) {
            return None;
        }
        if let Some(mut stats) = planner_stats::collect() { stats.keep_skipped += skipped; }
        if matches!(suffix, Value::Nil) { return Some(list([Value::Nil])); }
        Some(list([source.clone(), list([callback, suffix])]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(e: &mut Evaluator, source: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(source).read_one().unwrap()).unwrap()
    }

    #[test]
    fn keep_prefix_rechecks_live_rows_across_chunks_and_declines_cycles() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = eval(&mut e, "bel/keep");
        let globe = e.globals["globe"].clone();
        let pred = eval(&mut e, "(let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero) (fn (row) (and (> (third row) limit) t)))");
        let row = |n| list([symbol("a"), symbol("b"), crate::eval::integer_value(n)]);
        let call = |e: &mut Evaluator, xs: &Value| {
            e.keep_prefix(&op, &list([pred.clone(), xs.clone()]), &Value::Nil, &globe)
        };
        let suffix = list([row(1), row(4)]);
        let rows = (0..512).fold(suffix.clone(), |xs, _| Value::pair(row(2), xs));
        let [_, args] = fields(&call(&mut e, &rows).unwrap()).unwrap();
        let [_, live] = fields(&args).unwrap();
        assert!(identical(&live, &suffix));
        assert!(call(&mut e, &live).is_some());
        let mut peer = Evaluator::for_stdin_document().unwrap();
        peer.runtime_call("xar", vec![suffix.clone(), row(3)]).unwrap();
        assert!(call(&mut e, &live).is_none());
        let dotted = Value::pair(row(1), symbol("bad"));
        assert!(call(&mut e, &dotted).is_none());
        let cycle = list([row(1), row(2), row(1)]);
        let Value::Pair(start) = &cycle else { panic!() };
        let Value::Pair(mid) = start.borrow().1.clone() else { panic!() };
        let Value::Pair(last) = mid.borrow().1.clone() else { panic!() };
        last.borrow_mut().1 = cycle.clone();
        let result = call(&mut e, &cycle);
        last.borrow_mut().1 = Value::Nil;
        assert!(result.is_none());
    }

    #[test]
    fn keep_prefix_observes_effects_in_original_order() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let result = eval(&mut e, "(bel/withs
            (one (bel/litnum (list '+ bel/i1 bel/i1) bel/srzero)
             two (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero)
             limit one log nil
             rows (list (list 'a nil one) (list 'b nil two) (list 'c nil two)))
            (bel/keep (fn (row) (and (> (third row) limit)
              (do (set log (bel/join (bel/car row) log)) (set limit two) t))) rows)
            log)");
        crate::assert_value(&result, "(b)");
        let caught = eval(&mut e, "(bel/withs
            (limit (bel/litnum (list '+ bel/i1 bel/i1) bel/srzero)
             two (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero))
            (bel/onerr 'caught (bel/keep (fn (row) (and (> (third row) limit)
              (bel/err 'expected))) (list (list 'a nil limit) (list 'b nil two)))))");
        crate::assert_value(&caught, "caught");
    }

    #[test]
    fn keep_prefix_resumes_before_effects_and_rechecks_bounds() {
        if !planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = eval(&mut e, "bel/keep");
        let globe = e.globals["globe"].clone();
        let pred = eval(&mut e, "(let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero) (fn (row) (and (> (third row) limit) (bel/err 'not-yet))))");
        let rows = list([1,2,3,1].map(|i| list([symbol("a"), symbol("b"), crate::eval::integer_value(i)])));
        let call = |e: &mut Evaluator, p: &Value, xs: &Value| {
            e.keep_prefix(&op, &list([p.clone(), xs.clone()]), &Value::Nil, &globe)
        };
        let [next, args] = fields(&call(&mut e, &pred, &rows).expect("expected continuation")).unwrap();
        let [same, tail] = fields(&args).unwrap();
        assert!(identical(&op, &next) && identical(&same, &pred));
        let Value::Pair(first) = &rows else { panic!() };
        let Value::Pair(second) = &first.borrow().1 else { panic!() };
        assert!(identical(&tail, &second.borrow().1));
        let [_, _, env, _, _] = fields(&pred).unwrap();
        let Value::Pair(binding) = base::aot::live_association(&symbol("limit"), env).unwrap() else { panic!() };
        binding.borrow_mut().1 = crate::eval::integer_value(0);
        assert!(call(&mut e, &pred, &rows).is_none());
        binding.borrow_mut().1 = crate::eval::integer_value(4);
        crate::assert_value(&call(&mut e, &pred, &rows).unwrap(), "(nil)");
        let malformed = list([list([symbol("a"), symbol("b"), symbol("unknown")])]);
        assert!(call(&mut e, &pred, &malformed).is_none());
        let shadow = eval(&mut e, "(let third (fn (x) (bel/err 'shadow)) (let limit (bel/litnum (list '+ bel/i2 bel/i1) bel/srzero) (fn (row) (and (> (third row) limit) t))))");
        assert!(call(&mut e, &shadow, &rows).is_none());
        let Value::Pair(helper) = e.public_cell(&symbol("third"), &globe).unwrap() else { panic!() };
        let replacement = eval(&mut e, "(fn (row) (bel/err 'changed))");
        helper.borrow_mut().1 = replacement;
        assert!(call(&mut e, &pred, &rows).is_none());
    }
}
