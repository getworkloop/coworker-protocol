//! Recognize a closed binary projection into join. Keep argument evaluation
//! in source order and permute only the two resulting values.
use super::super::{base::fields, identical, symbol, value_for, Value};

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

pub(crate) fn pair_order(function: &Value, globe: &Value) -> Option<PairOrder> {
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
    let [lit, prim, op] = fields(&value_for(&join, globe.clone())?)?;
    if !identical(&lit, &symbol("lit")) || !identical(&prim, &symbol("prim"))
        || !identical(&op, &symbol("join"))
    {
        return None;
    }
    if identical(&head, &first) && identical(&tail, &second) {
        Some(PairOrder::HeadFirst)
    } else if identical(&head, &second) && identical(&tail, &first) {
        Some(PairOrder::TailFirst)
    } else {
        None
    }
}
