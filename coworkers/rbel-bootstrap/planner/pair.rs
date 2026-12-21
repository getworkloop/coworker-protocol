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
    let [join, head, tail] = fields(&body)?;
    if !identical(&tag, &symbol("lit")) || !identical(&kind, &symbol("clo"))
        || !identical(&join, &symbol("bel/join")) || identical(&first, &second)
    {
        return None;
    }
    for arg in [&first, &second] {
        let Value::Symbol(name) = arg else { return None };
        if matches!(name.as_ref(), "bel/join" | "nil" | "t" | "lit" | "apply" | "o" | "err" | "lock" | "ins" | "outs") {
            return None;
        }
    }
    if !primitive(&resolve(&join)?, "join") {
        return None;
    }
    let order = if identical(&head, &first) && identical(&tail, &second) {
        PairOrder::HeadFirst
    } else if identical(&head, &second) && identical(&tail, &first) {
        PairOrder::TailFirst
    } else {
        return None;
    };
    Some(Binary::Pair(order))
}
