//! Lower closed or self-capturing, unary conditionals that map their own closure over
//! sublists. Discard the whole activation on unsupported input.
use super::*;
use base::fields;

enum Op {
    Input,
    Literal(Value),
    Test(Test),
    Branch(Vec<Op>),
    Pair(planner::PairOrder, Box<Op>, Box<Op>),
    List(Vec<Op>),
    Name,
    IntegerText,
    Map,
    Decline,
}
enum Test {
    Nil,
    Symbol,
    Is(Value),
    Text,
    Integer,
    Proper,
}

fn named(v: &Value, name: &str) -> bool {
    matches!(v, Value::Symbol(n) if n.as_ref()==name)
}

struct Compiler<'a> {
    source: &'a Value,
    param: Value,
    globe: &'a Value,
    forms: [&'a Value; 2],
    lexical_self: Option<Value>,
    recursive: bool,
    remaining: usize,
}

impl Compiler<'_> {
    // Special forms dispatch before global lookup, even if a function
    // with the same name is bound. Check the helper body the same way.
    fn global_operator(&self, key: &Value) -> Option<Value> {
        let Value::Symbol(name) = key else { return None };
        if !supplied::ordinary(name) {
            return None;
        }
        for forms in self.forms {
            if !matches!(base::aot::live_association(key, forms.clone())?, Value::Nil) {
                return None;
            }
        }
        value_for(key, self.globe.clone())
    }

    fn lower(&mut self, form: &Value, depth: usize) -> Option<Op> {
        self.remaining = self.remaining.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        if identical(form, &self.param) {
            return Some(Op::Input);
        }
        if matches!(form, Value::Nil | Value::Character(_)) {
            return Some(Op::Literal(form.clone()));
        }
        let parts = closure_regions::bounded_list(form.clone(), 16)?;
        let (operator, args) = parts.split_first()?;
        if parts.iter().all(|x| matches!(x, Value::Character(_))) {
            return Some(Op::Literal(form.clone()));
        }
        let Value::Symbol(name) = operator else { return None };
        if identical(operator, &self.param) {
            return None;
        }
        Some(match (name.as_ref(), args) {
            ("if", _) => Op::Branch(args.iter().map(|a| self.lower(a, depth)).collect::<Option<_>>()?),
            ("quote", [v]) => Op::Literal(v.clone()),
            ("list", _) => Op::List(args.iter().map(|a| self.lower(a, depth)).collect::<Option<_>>()?),
            ("bel/cons", [a, b]) => Op::Pair(planner::PairOrder::HeadFirst, Box::new(self.lower(a, depth)?), Box::new(self.lower(b, depth)?)),
            ("map", [x, f @ Value::Symbol(n)])
                if identical(x, &self.param)
                    && !identical(f, &self.param)
                    && !matches!(n.as_ref(), "t" | "o" | "apply")
                    && closure_regions::dynamic_flag(n) == 0 =>
            {
                let same = match &self.lexical_self {
                    Some(key) => identical(key, f),
                    None => identical(&value_for(f, self.globe.clone())?, self.source),
                };
                if !same {
                    return None;
                }
                self.recursive = true;
                Op::Map
            }
            ("bel/err" | "error", _) => Op::Decline,
            (_, [a, b]) => {
                // A captured recursive name shadows its global binding.
                if self.lexical_self.as_ref().is_some_and(|k| identical(k, operator)) {
                    return None;
                }
                let function = self.global_operator(operator)?;
                match planner::binary(&function, |key| self.global_operator(key))? {
                    planner::Binary::Identity => {
                        let [ty, x] = fields(a)?;
                        let [q, k] = fields(b)?;
                        if !named(&ty, "type")
                            || !identical(&x, &self.param)
                            || !named(&q, "quote")
                            || identical(&ty, &self.param)
                        {
                            return None;
                        }
                        Op::Test(Test::Is(k))
                    }
                    planner::Binary::Pair(order) => Op::Pair(
                        order, Box::new(self.lower(a, depth)?), Box::new(self.lower(b, depth)?),
                    ),
                }
            }
            (name, [x]) if identical(&self.param, x) => match name {
                "bel/no" => Op::Test(Test::Nil),
                "symbol?" | "string?" | "list?" | "integer?" | "not" => {
                    let (original, test) = match name {
                        "symbol?" => ("bel/symbol", Test::Symbol),
                        "string?" => ("bel/string", Test::Text),
                        "not" => ("bel/no", Test::Nil),
                        "integer?" => ("bel/int", Test::Integer),
                        _ => ("bel/proper", Test::Proper),
                    };
                    let original = symbol(original);
                    if !identical(&value_for(operator, self.globe.clone())?,
                                  &value_for(&original, self.globe.clone())?) {
                        return None;
                    }
                    Op::Test(test)
                }
                "bel/symbol" => Op::Test(Test::Symbol),
                "bel/string" => Op::Test(Test::Text),
                "bel/proper" => Op::Test(Test::Proper),
                "bel/int" => Op::Test(Test::Integer),
                "rbel/integer/to-text" => Op::IntegerText,
                "symbol-to-text" => {
                    if !identical(&value_for(operator, self.globe.clone())?,
                                  &value_for(&symbol("bel/nom"), self.globe.clone())?) {
                        return None;
                    }
                    Op::Name
                }
                "bel/nom" => Op::Name,
                _ => return None,
            },
            _ => return None,
        })
    }
}

fn integer(x: &Value, fuel: usize) -> Option<bool> {
    let Value::Pair(first) = x else { return Some(false) };
    if !named(&first.borrow().0, "lit") {
        return Some(false);
    }
    // A compact timestamp has decimal digits instead of a unary numerator.
    // Keep unrecognized numeric representations on the interpreter path.
    if base::bounded_compact_integer_text(x, fuel.min(1024)).is_none() {
        base::aot::whole_length(x, planner::TREE_INTEGER_LIMIT)?;
    }
    Some(true)
}

impl Op {
    fn run(&self, e: &mut Evaluator, root: &Op, x: &Value, fuel: &mut usize, depth: usize) -> Option<Value> {
        if matches!(x, Value::Closure(_) | Value::Primitive(_)) {
            return None;
        }
        *fuel = fuel.checked_sub(1)?;
        let depth = depth.checked_sub(1)?;
        Some(match self {
            Op::Input => x.clone(),
            Op::Literal(v) => v.clone(),
            Op::Test(test) => Value::truth(match test {
                Test::Nil => matches!(x, Value::Nil),
                Test::Symbol => matches!(x, Value::Nil | Value::Symbol(_)),
                Test::Is(kind) => identical(&x.type_symbol(), kind),
                Test::Integer => integer(x, *fuel)?,
                Test::Text | Test::Proper if matches!(x, Value::Pair(_) | Value::Nil) => {
                    let items = closure_regions::bounded_list(x.clone(), 1024)?;
                    matches!(test, Test::Proper)
                        || items
                            .iter()
                            .all(|v| matches!(v, Value::Character(_) | Value::Surrogate(_)))
                }
                _ => false,
            }),
            Op::Branch(forms) => {
                for arm in forms.chunks(2) {
                    if arm.len() == 1 {
                        return arm[0].run(e, root, x, fuel, depth);
                    }
                    if !matches!(arm[0], Op::Test(_)) {
                        return None;
                    }
                    if !matches!(arm[0].run(e, root, x, fuel, depth)?, Value::Nil) {
                        return arm[1].run(e, root, x, fuel, depth);
                    }
                }
                Value::Nil
            }
            Op::Pair(order, a, b) => order.construct(a.run(e, root, x, fuel, depth)?, b.run(e, root, x, fuel, depth)?),
            Op::List(ops) => list(
                ops.iter()
                    .map(|a| a.run(e, root, x, fuel, depth))
                    .collect::<Option<Vec<_>>>()?,
            ),
            Op::Name => Primitive::Nom.call(e, std::slice::from_ref(x)).ok()?,
            Op::IntegerText => {
                if let Some(digits) = base::bounded_compact_integer_text(x, (*fuel).min(1024)) {
                    *fuel -= digits.len();
                    return Some(crate::eval::text_value(&digits));
                }
                base::aot::whole_length(x, planner::TREE_INTEGER_LIMIT)?;
                let [text] = fields(&e.runtime_call("rbel/prs-tree-certified", vec![x.clone()]).ok()?)?;
                text
            }
            Op::Map => {
                let items = closure_regions::bounded_list(x.clone(), 1024)?;
                list(
                    items
                        .iter()
                        .map(|v| root.run(e, root, v, fuel, depth))
                        .collect::<Option<Vec<_>>>()?,
                )
            }
            Op::Decline => return None,
        })
    }
}

impl Evaluator {
    #[inline(never)]
    pub(super) fn tree_map(
        &mut self,
        source: &Value,
        args: &Value,
        stack: &Value,
        globe: &Value,
    ) -> Option<Value> {
        let [input @ Value::Pair(_)] = fields(args)? else {
            return None;
        };
        let [tag, kind, captures, params, body] = fields(source)? else {
            return None;
        };
        let [param @ Value::Symbol(_)] = fields(&params)? else {
            return None;
        };
        let Value::Pair(form) = &body else { return None };
        if !named(&form.borrow().0, "if") || !named(&tag, "lit") || !named(&kind, "clo") {
            return None;
        }
        let Value::Symbol(name) = &param else { return None };
        if matches!(name.as_ref(), "t" | "nil" | "o" | "lit" | "apply" | "quote" | "if")
            || closure_regions::dynamic_flag(name) != 0
        {
            return None;
        }
        if !identical(globe, self.globals.get("globe")?) || !self.library.matches(globe) {
            return None;
        }
        if self.library.tree_dependencies.expected.get("rbel/integer/to-text")
            .is_some_and(|original| identical(source, original))
        {
            let count = planner::long_count_text(&input)?;
            self.check_tree_controls(stack, globe)?;
            return Some(crate::eval::text_value(&count.to_string()));
        }
        // A namespace can capture a private recursive function in its own
        // binding cell. Recheck the live cell on every call. Only the map
        // operand may read it, never an operator, special name or parameter.
        let lexical_self = if matches!(captures, Value::Nil) {
            None
        } else {
            let [Value::Pair(cell)] = fields(&captures)? else { return None };
            let binding = cell.borrow();
            let Value::Symbol(key) = &binding.0 else { return None };
            if !identical(&binding.1, source)
                || identical(&binding.0, &param)
                || closure_regions::dynamic_flag(key) != 0
                || matches!(key.as_ref(),
                    "nil" | "t" | "o" | "apply" | "lit" | "quote" | "if" | "map" |
                    "list" | "bel/cons" | "type" | "bel/no" | "bel/symbol" | "bel/string" | "symbol?" | "string?" |
                    "not" | "integer?" | "list?" | "bel/proper" | "bel/int" | "bel/nom" | "symbol-to-text" | "rbel/integer/to-text")
            {
                return None;
            }
            Some(binding.0.clone())
        };
        let mut c = Compiler {
            lexical_self,
            source,
            param,
            globe,
            // Public forms dispatch first, followed by the evaluator's own forms.
            forms: [self.library.all.expected.get("forms")?, self.globals.get("forms")?],
            recursive: false,
            remaining: 128,
        };
        let op = c.lower(&body, 16)?;
        if !c.recursive {
            return None;
        }
        self.check_tree_controls(stack, globe)?;
        self.isolated_expansions(|e| op.run(e, &op, &input, &mut 65536, 128))
    }

    // Scheduled calls enter before fast_library, so check its dependency
    // and observer guards before admitting the same formatter.
    #[cfg(feature = "scheduling")]
    pub(in crate::eval) fn scheduled_count_text(&mut self, target: &Value, stack: &Value, globe: &Value) -> Option<()> {
        if !planner::enabled()
            || !identical(target, self.library.tree_dependencies.expected.get("rbel/integer/to-text")?)
            || base::function_observer::active() || !self.library_definitions_current()
            || !identical(globe, self.globals.get("globe")?) || !self.library.matches(globe)
        {
            return None;
        }
        self.check_tree_controls(stack, globe)
    }

    fn check_tree_controls(&mut self, stack: &Value, globe: &Value) -> Option<()> {
        if !self.stable_embedded_printer_spelling()
            || !self.private_controls_current()
            || !self.region_sources_current()
            || self.trace.is_some()
            || self.compiled_character_check
            || base::aot::no_location(stack, self.globals.get("smark")?) != Some(true)
        {
            return None;
        }
        region_stack(
            stack.clone(),
            self.globals.get("smark")?,
            self.globals.get("rbel/source-mark")?,
        )?;
        let map = value_for(&symbol("map"), globe.clone())?;
        if !base::aot::same_syntax(
            &map,
            &crate::Reader::new("(lit clo nil (items transform) (bel/map transform items))")
                .read_one()
                .ok()?,
        ) {
            return None;
        }
        if !self.library.tree_dependencies.matches(globe) {
            return None;
        }
        for (name, primitive) in [
            ("nom", Primitive::Nom),
            ("id", Primitive::Id),
            ("type", Primitive::Type),
            ("join", Primitive::Join),
            ("car", Primitive::Car),
            ("cdr", Primitive::Cdr),
            ("=", Primitive::CompactEqual),
        ] {
            let live = value_for(&symbol(name), self.globals.get("bootstrap-primitives")?.clone())?;
            if !identical(&live, &Value::Primitive(primitive)) {
                return None;
            }
        }
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn eval(e: &mut Evaluator, expression: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(expression).read_one().unwrap())
            .unwrap()
    }

    #[test]
    fn long_count_text_reads_live_digits_and_respects_rebinding() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = eval(&mut e, "rbel/integer/to-text");
        let globe = e.globals["globe"].clone();
        let invoke = |e: &mut Evaluator, arg: &Value| {
            e.fast_library(&[op.clone(), list([arg.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let input = crate::eval::integer_value(65536);
        let [_, _, real, _] = fields(&input).unwrap();
        let [_, Value::Pair(first), _] = fields(&real).unwrap() else { unreachable!() };
        if !planner::enabled() {
            // A disabled plan must decline without reading the numerator.
            let _guard = first.borrow_mut();
            assert!(e.tree_map(&op, &list([input.clone()]), &Value::Nil, &globe).is_none());
            return;
        }
        let [result] = fields(&invoke(&mut e, &input)).expect("long count should use the text plan");
        crate::assert_value(&result, r#""65536""#);
        first.borrow_mut().0 = symbol("other");
        assert!(matches!(invoke(&mut e, &input), Value::Nil));
        first.borrow_mut().0 = symbol("t");
        first.borrow_mut().1 = list(std::iter::repeat_n(symbol("t"), 512));
        let [shorter] = fields(&invoke(&mut e, &input)).unwrap();
        crate::assert_value(&shorter, r#""513""#);
        assert!(matches!(invoke(&mut e, &crate::eval::integer_value(512)), Value::Nil));
        eval(&mut e, "(set bel/int (fn (x) nil))");
        assert!(matches!(invoke(&mut e, &input), Value::Nil));
    }

    #[test]
    fn recursive_identity_uses_the_live_operator() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set same-kind? identical?)");
        let walk = eval(&mut e, "(let visit nil (set visit (fn (x)
            (if (same-kind? (type x) 'symbol) 'leaf (map x visit)))) visit)");
        let globe = e.globals["globe"].clone();
        let input = eval(&mut e, "'(a (b))");
        let invoke = |e: &mut Evaluator, op: &Value| {
            e.fast_library(&[op.clone(), list([input.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let [out] = fields(&invoke(&mut e, &walk)).unwrap();
        crate::assert_value(&out, "(leaf (leaf))");
        let shadow = eval(&mut e, "(let same-kind? nil (set same-kind? (fn (x)
            (if (same-kind? (type x) 'symbol) 'leaf (map x same-kind?)))) same-kind?)");
        assert!(matches!(invoke(&mut e, &shadow), Value::Nil));
        eval(&mut e, "(set after identical?)");
        let special = eval(&mut e, "(let visit nil (set visit (fn (x)
            (if (after (type x) 'symbol) 'leaf (map x visit)))) visit)");
        assert!(matches!(invoke(&mut e, &special), Value::Nil));
        eval(&mut e, "(set same-kind? (fn (a b) t))");
        assert!(matches!(invoke(&mut e, &walk), Value::Nil));
    }

    #[test]
    fn recursive_map_handles_public_identity_and_compact_integers() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() || !planner::enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = eval(&mut e, r#"(let visit nil
            (set visit (fn (x)
              (if (not x) 'null
                  (symbol? x) (list 'array "symbol" (symbol-to-text x))
                  (identical? (type x) 'char) (list 'array "char" (list x))
                  (string? x) x
                  (integer? x) (list 'array "integer" (rbel/integer/to-text x))
                  (list? x) (prepend (prepend (map x visit) "list") 'array)
                  (error 'unsupported))))
            visit)"#);
        let globe = e.globals["globe"].clone();
        let input = eval(&mut e, r#"(list 'ok \a (rbel/integer/from-text "2") (rbel/integer/from-text "1797888000000") (rbel/integer/from-text "-9007199254740993"))"#);
        let invoke = |e: &mut Evaluator| {
            e.fast_library(&[op.clone(), list([input.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let [result] = fields(&invoke(&mut e)).unwrap();
        crate::assert_value(&result, r#"(array "list" (array "symbol" "ok") (array "char" "a") (array "integer" "2") (array "integer" "1797888000000") (array "integer" "-9007199254740993"))"#);
        eval(&mut e, "(set identical? (fn (a b) nil))");
        assert!(matches!(invoke(&mut e), Value::Nil));
    }

    #[test]
    fn recursive_pair_helpers_follow_live_argument_order() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let input = eval(&mut e, "'(a (b))");
        let invoke = |e: &mut Evaluator, op: &Value| {
            e.fast_library(&[op.clone(), list([input.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        let walk = eval(&mut e, "(let walk nil (set walk (fn (x) (if (symbol? x) x (prepend (prepend (map x walk) 'inner) 'outer)))) walk)");
        let result = invoke(&mut e, &walk);
        if !planner::enabled() {
            assert!(matches!(result, Value::Nil));
            return;
        }
        let [out] = fields(&result).unwrap();
        crate::assert_value(&out, "(outer inner a (outer inner b))");
        eval(&mut e, "(def attach (h rest) (bel/join h rest))");
        let other = eval(&mut e, "(let visit nil (set visit (fn (x) (if (symbol? x) x (attach 'tag (map x visit))))) visit)");
        let [out] = fields(&invoke(&mut e, &other)).unwrap();
        crate::assert_value(&out, "(tag a (tag b))");
        eval(&mut e, "(set attach (fn (a b) (bel/join a a)))");
        assert!(matches!(invoke(&mut e, &other), Value::Nil));
        eval(&mut e, "(set bel/join (fn (a b) b))");
        assert!(matches!(invoke(&mut e, &walk), Value::Nil));
    }

    #[test]
    fn private_recursive_map_rechecks_the_single_self_cell() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return;
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let op = eval(&mut e, r#"(let pack nil
            (set pack (fn (x)
              (if (bel/no x) 'null
                  (bel/symbol x) (list 'array "symbol" (bel/nom x))
                  (bel/id (type x) 'char) (list 'array "char" (list x))
                  (bel/string x) x
                  (bel/int x) (list 'array "integer" (rbel/integer/to-text x))
                  (bel/proper x) (bel/cons 'array (bel/cons "list" (map x pack)))
                  (bel/err 'unsupported-log-value))))
            pack)"#);
        let [_, _, env, _, _] = fields(&op).unwrap();
        let [Value::Pair(cell)] = fields(&env).unwrap() else { panic!() };
        let input = list([symbol("ok"), crate::eval::integer_value(2)]);
        let globe = e.globals["globe"].clone();
        let mut invoke = || e.fast_library(&[op.clone(), list([input.clone()]), Value::Nil, globe.clone()]).unwrap();
        let [result] = fields(&invoke()).unwrap();
        crate::assert_value(&result, r#"(array "list" (array "symbol" "ok") (array "integer" "2"))"#);
        cell.borrow_mut().1 = Value::Nil;
        assert!(matches!(invoke(), Value::Nil));
    }

    #[test]
    fn recursive_map_respects_live_bindings_and_character_lists() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return;
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(def walk (node) (if (not node) 'null (symbol? node) (symbol-to-text node) (string? node) node (integer? node) (rbel/integer/to-text node) (list? node) (map node walk) (bel/err 'bad)))");
        let op = eval(&mut e, "walk");
        let globe = e.globals["globe"].clone();
        let invoke = |e: &mut Evaluator, input: Value| {
            e.fast_library(&[op.clone(), list([input]), Value::Nil, globe.clone()])
                .unwrap()
        };
        let input = eval(&mut e, "'(a 2 (b 3))");
        let [result] = fields(&invoke(&mut e, input.clone())).unwrap();
        crate::assert_value(&result, r#"("a" "2" ("b" "3"))"#);
        let text = list([Value::Surrogate(0xd800)]);
        let [result] = fields(&invoke(&mut e, text.clone())).unwrap();
        assert!(identical(&result, &text));
        assert!(matches!(
            invoke(&mut e, list([Value::Primitive(Primitive::Nom)])),
            Value::Nil
        ));
        assert!(matches!(
            invoke(&mut e, Value::pair(symbol("a"), symbol("b"))),
            Value::Nil
        ));
        for name in [
            "map",
            "walk",
            "bel/int",
            "bel/nom",
            "symbol-to-text",
            "rbel/integer/to-text",
            "bel/map",
            "bel/string",
            "string?",
            "symbol?",
            "list?",
            "integer?",
            "not",
            "bel/proper",
        ] {
            let Value::Pair(cell) = association(&symbol(name), globe.clone()).unwrap() else {
                unreachable!()
            };
            let old = cell.borrow().1.clone();
            cell.borrow_mut().1 = Value::Nil;
            notify_binding_write(&cell, false);
            assert!(matches!(invoke(&mut e, input.clone()), Value::Nil), "{name}");
            cell.borrow_mut().1 = old;
            notify_binding_write(&cell, false);
            assert!(fields::<1>(&invoke(&mut e, input.clone())).is_some());
        }
    }
}
