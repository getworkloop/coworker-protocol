//! A product used only as the left input to strict order cannot escape.
//! Leave all evaluation, live binding checks and arithmetic to the VM.
use super::super::{base::fields, Value};

pub(crate) struct ProductOrder {
    pub multiply: Value,
    pub factors: [Value; 2],
    pub limit: Value,
}

pub(crate) fn product_order(call: &Value) -> Option<ProductOrder> {
    let Value::Pair(pair) = call else { return None };
    if !matches!(&pair.borrow().0, Value::Symbol(s) if s.as_ref() == "<") || !super::enabled() {
        return None;
    }
    let [_, product, limit] = fields(call)?;
    let [multiply, x, y] = fields(&product)?;
    if !matches!(&multiply, Value::Symbol(s) if s.as_ref() == "*") { return None; }
    Some(ProductOrder { multiply, factors: [x, y], limit })
}
