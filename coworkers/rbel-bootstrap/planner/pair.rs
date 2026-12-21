//! Recognize binary operations in recursive maps. Keep argument evaluation
//! in source order and permute only the two resulting values.
use super::super::{base::fields, identical, symbol, Value};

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
    let order = if identical(&head, &first) && identical(&tail, &second) {
        PairOrder::HeadFirst
    } else if identical(&head, &second) && identical(&tail, &first) {
        PairOrder::TailFirst
    } else {
        return None;
    };
    // Both arguments must be forwarded exactly once. Swapping them
    // changes a pair, but identity is symmetric.
    let target = resolve(&operator)?;
    if primitive(&target, "id") {
        Some(Binary::Identity)
    } else if primitive(&target, "join") {
        Some(Binary::Pair(order))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::super::{list, value_for, Evaluator};

    fn eval(e: &mut Evaluator, text: &str) -> Value {
        e.evaluate_bel(crate::Reader::new(text).read_one().unwrap()).unwrap()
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
