//! Recognize binary operations in recursive maps. Keep argument evaluation
//! in source order and permute only the two resulting values.
use super::super::{base::fields, identical, symbol, Document, Evaluator, Scope, Value};

#[derive(Clone, Copy)]
pub(crate) enum PairOrder {
    HeadFirst,
    TailFirst,
}

impl PairOrder {
    pub(crate) fn construct(self, first: Value, second: Value) -> Value {
        match self {
            Self::HeadFirst => Value::pair(first, second),
            Self::TailFirst => Value::pair(second, first),
        }
    }
}

pub(crate) enum Binary {
    Identity,
    Pair(PairOrder),
}

fn primitive(function: &Value, name: &str) -> bool {
    let Some([lit, prim, op]) = fields(function) else { return false };
    identical(&lit, &symbol("lit")) && identical(&prim, &symbol("prim"))
        && identical(&op, &symbol(name))
}

pub(crate) fn binary(function: &Value, resolve: impl FnOnce(&Value) -> Option<Value>) -> Option<Binary> {
    // A direct identity test needs no helper expansion, even in baseline mode.
    if primitive(function, "id") {
        return Some(Binary::Identity);
    }
    if !super::enabled() {
        return None;
    }
    let [tag, kind, Value::Nil, params, body] = fields(function)? else { return None };
    let [first, second] = fields(&params)?;
    let [operator, head, tail] = fields(&body)?;
    if !identical(&tag, &symbol("lit")) || !identical(&kind, &symbol("clo"))
        || identical(&first, &second)
    {
        return None;
    }
    for arg in [&first, &second] {
        let Value::Symbol(name) = arg else { return None };
        if identical(arg, &operator)
            || matches!(name.as_ref(), "nil" | "t" | "lit" | "apply" | "o")
            || matches!(name.as_ref(), "err" | "lock" | "ins" | "outs" | "bel/ins" | "bel/outs")
        {
            return None;
        }
    }
    // Only pass symbols into the private rule. The application cannot
    // replace its primitives or have a form evaluated as planner code.
    if !matches!(head, Value::Symbol(_)) || !matches!(tail, Value::Symbol(_)) {
        return None;
    }
    let mut facts = Scope::default();
    for (name, value) in [("first", first), ("second", second), ("head", head), ("tail", tail)] {
        facts.insert(name.into(), value);
    }
    let order = projection(&facts)?;
    let target = resolve(&operator)?;
    if primitive(&target, "id") {
        Some(Binary::Identity)
    } else if primitive(&target, "join") {
        Some(Binary::Pair(order))
    } else {
        None
    }
}

// Keep only the bootstrap evaluator and the rule between calls. Each
// attempt gets fresh facts from the live closure and its current target.
fn projection(facts: &Scope) -> Option<PairOrder> {
    thread_local! {
        static RULE: Option<(std::cell::RefCell<Evaluator>, Value)> = load_rule();
    }
    fn load_rule() -> Option<(std::cell::RefCell<Evaluator>, Value)> {
        let form = crate::Reader::new(include_str!("../../../areas/rbel/performance/projects/execution-planner/projection.bel")).read_one().ok()?;
        let evaluator = Evaluator::bootstrap_core(Document::stdin().ok()?).ok()?;
        Some((evaluator.into(), form))
    }
    RULE.with(|rule| {
        let (evaluator, form) = rule.as_ref()?;
        let answer = evaluator.try_borrow_mut().ok()?.eval(form.clone(), facts, 0).ok()?;
        let Value::Symbol(name) = answer else { return None };
        match name.as_ref() {
            "head-first" => Some(PairOrder::HeadFirst),
            "tail-first" => Some(PairOrder::TailFirst),
            _ => None,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::{list, value_for, Evaluator};

    fn eval(e: &mut Evaluator, text: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap()
    }

    #[test]
    fn projection_uses_only_the_current_arguments() {
        if !super::super::enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let mut plan = |source| {
            binary(&eval(&mut e, source), |key| value_for(key, globe.clone()))
        };
        assert!(matches!(plan("(fn (x y) (bel/join x y))"), Some(Binary::Pair(PairOrder::HeadFirst))));
        assert!(plan("(fn (x y) (bel/join y y))").is_none());
        assert!(plan("(fn (x y) (bel/join x outside))").is_none());
        assert!(plan("(fn (x y) (bel/join x (car y)))").is_none());
        assert!(matches!(plan("(fn (id head) (bel/join head id))"), Some(Binary::Pair(PairOrder::TailFirst))));
    }

    #[test]
    fn pair_helper_follows_the_live_join_alias() {
        if !super::super::enabled() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set make-pair bel/join)");
        let helper = eval(&mut e, "(fn (a b) (make-pair b a))");
        let globe = e.globals["globe"].clone();
        let plan = || binary(&helper, |key| value_for(key, globe.clone()));
        assert!(matches!(plan(), Some(Binary::Pair(PairOrder::TailFirst))));
        eval(&mut e, "(set make-pair (fn (a b) a))");
        assert!(plan().is_none());
    }

    #[test]
    fn identity_helper_requires_two_distinct_forwarded_parameters() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        eval(&mut e, "(set compare identical? same-kind? (fn (a b) (compare b a)))");
        let walk = eval(&mut e, "(let visit nil (set visit (fn (x)
            (if (same-kind? (type x) 'symbol) 'leaf (map x visit)))) visit)");
        let globe = e.globals["globe"].clone();
        let input = eval(&mut e, "'(a (b))");
        let invoke = |e: &mut Evaluator| {
            e.fast_library(&[walk.clone(), list([input.clone()]), Value::Nil, globe.clone()]).unwrap()
        };
        if !super::super::enabled() {
            assert!(matches!(invoke(&mut e), Value::Nil));
            return;
        }
        let [out] = fields(&invoke(&mut e)).unwrap();
        crate::assert_value(&out, "(leaf (leaf))");
        eval(&mut e, "(set compare (fn (a b) t))");
        assert!(matches!(invoke(&mut e), Value::Nil));
        eval(&mut e, "(set after identical? same-kind? (fn (a b) (after a b)))");
        assert!(matches!(invoke(&mut e), Value::Nil));
        eval(&mut e, "(set same-kind? (fn (a b) (identical? a a)))");
        assert!(matches!(invoke(&mut e), Value::Nil));
        eval(&mut e, "(set same-kind? (fn (a identical?) (identical? a identical?)))");
        assert!(matches!(invoke(&mut e), Value::Nil));
    }
}

// A closed forwarding call needs only its operand's outer pair. The VM
// verifies the current operator and stack before executing this plan.
pub(crate) fn unary_projection(param: &str, op: &str, arg: &Value)
    -> Option<(&'static str, super::super::Primitive)>
{
    if !super::enabled() || !matches!(arg, Value::Symbol(input) if input.as_ref() == param) {
        return None;
    }
    match op {
        "bel/car" => Some(("car", super::super::Primitive::Car)),
        "bel/cdr" => Some(("cdr", super::super::Primitive::Cdr)),
        _ => None,
    }
}
