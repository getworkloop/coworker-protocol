//! Only the comparison result escapes. The VM checks live bindings,
//! resolves leaves in source order and performs checked arithmetic.
use super::super::{base::fields, Value};

#[derive(Clone, Copy)]
pub(crate) enum Arithmetic {
    Multiply,
    Add,
}

#[derive(Clone, Copy)]
pub(crate) enum Comparison {
    Less,
    LessEqual,
}

pub(crate) struct ArithmeticComparison {
    pub operation: Arithmetic,
    pub comparison: Comparison,
    pub operator: Value,
    pub inputs: [Value; 2],
    pub limit: Value,
}

pub(crate) fn arithmetic_comparison(call: &Value) -> Option<ArithmeticComparison> {
    let Value::Pair(pair) = call else { return None };
    let comparison = match &pair.borrow().0 {
        Value::Symbol(s) => match s.as_ref() {
            "<" => Comparison::Less,
            "<=" => Comparison::LessEqual,
            _ => return None,
        },
        _ => return None,
    };
    if !super::enabled() { return None; }
    let [_, expression, limit] = fields(call)?;
    let [operator, x, y] = fields(&expression)?;
    let Value::Symbol(name) = &operator else { return None };
    let operation = match name.as_ref() {
        "*" => Arithmetic::Multiply,
        "+" => Arithmetic::Add,
        _ => return None,
    };
    Some(ArithmeticComparison { operation, comparison, operator, inputs: [x, y], limit })
}

#[test]
fn inclusive_sum_uses_checked_addition() {
    let read = |source| crate::Reader::new(source).read_one().unwrap();
    let plan = arithmetic_comparison(&read("(<= (+ x y) bound)"));
    if !super::enabled() {
        assert!(plan.is_none());
        return;
    }
    let plan = plan.unwrap();
    assert!(matches!(plan.operation, Arithmetic::Add));
    assert!(matches!(plan.comparison, Comparison::LessEqual));
    for source in ["(<= (+ x y z) bound)", "(<= (+ x y) a b)", "(<= (- x y) bound)"] {
        assert!(arithmetic_comparison(&read(source)).is_none(), "{source}");
    }
}
