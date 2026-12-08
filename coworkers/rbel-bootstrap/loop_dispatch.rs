//! Direct parameter slots and pure operations inside certified accumulator loops.

use super::{LoopNode, MAX_WHOLE, SELF, parameters as closure_parameters, quoted, recursive_closure};
use super::{Evaluator, Rc, Value, bounded_list, fixed_fields, identical, named};
use super::super::Primitive;
use super::super::super::pair_field;

const INLINE_ARGUMENTS: usize = 8;
type Slots = [Value; INLINE_ARGUMENTS];

pub(super) enum Exit {
    Counter(Option<usize>),
    Other(Value, Slots),
}

pub(super) enum Expression {
    Slot(usize),
    Constant(Value),
    PairField(Box<Self>, bool),
    IsNil(Box<Self>),
    Identity(Box<Self>, Box<Self>),
    Branch(Box<Self>, Box<Self>, Box<Self>),
    Call { body: Box<Self>, arguments: Vec<Self> },
    Repeat(Vec<Self>),
}

pub(super) fn lower(evaluator: &Evaluator, body: &LoopNode, parameters: &[Rc<str>])
    -> Option<LoopNode<Expression>>
{
    if parameters.len() > INLINE_ARGUMENTS {
        return None;
    }
    let no = evaluator.globals.get("no")?;
    lower_loop(body, parameters, no, &mut 256)
}

fn lower_loop(body: &LoopNode, parameters: &[Rc<str>], no: &Value, budget: &mut usize)
    -> Option<LoopNode<Expression>>
{
    Some(match body {
        LoopNode::Branch { test, yes, no: otherwise } => LoopNode::Branch {
            test: Expression::lower(test, parameters, no, false, budget)?,
            yes: Box::new(lower_loop(yes, parameters, no, budget)?),
            no: Box::new(lower_loop(otherwise, parameters, no, budget)?),
        },
        LoopNode::Repeat { next, increment } => LoopNode::Repeat {
            next: next.iter().map(|(slot, value)| Some((*slot,
                Expression::lower(value, parameters, no, false, budget)?,
            ))).collect::<Option<_>>()?,
            increment: *increment,
        },
        LoopNode::ReturnCounter => LoopNode::ReturnCounter,
        LoopNode::Return(value) => LoopNode::Return(value.clone()),
    })
}

impl LoopNode<Expression> {
    pub(super) fn execute(&self, args: &[Value], mut count: usize, increments: &[usize]) -> Option<Exit> {
        let mut slots = empty_slots();
        let mut pending = empty_slots();
        slots[..args.len()].clone_from_slice(args);
        let mut updated = false;
        let mut next_node = self;
        loop {
            match next_node {
                LoopNode::Branch { test, yes, no } => {
                    next_node = if matches!(test.evaluate(&slots)?, Value::Nil) { no } else { yes };
                }
                LoopNode::Repeat { next, increment } => {
                    for (index, expression) in next {
                        pending[*index] = expression.evaluate(&slots)?;
                    }
                    count = count.checked_add(increments[*increment]).filter(|&value| value <= MAX_WHOLE)?;
                    updated = true;
                    for (index, _) in next {
                        std::mem::swap(&mut slots[*index], &mut pending[*index]);
                    }
                    next_node = self;
                }
                LoopNode::ReturnCounter => return Some(Exit::Counter(updated.then_some(count))),
                LoopNode::Return(form) => return Some(Exit::Other(form.clone(), slots)),
            }
        }
    }
}

impl Expression {
    fn lower(form: &Value, parameters: &[Rc<str>], no: &Value, tail: bool, budget: &mut usize)
        -> Option<Self>
    {
        *budget = budget.checked_sub(1)?;
        if let Value::Symbol(name) = form {
            return parameters.iter().position(|parameter| parameter == name).map(Self::Slot);
        }
        let Value::Pair(pair) = form else { return Some(Self::Constant(form.clone())) };
        let (operator, operands) = pair.borrow().clone();
        if named(&operator, "lit") {
            return Some(Self::Constant(form.clone()));
        }
        if named(&operator, "quote") {
            return quoted(form).map(Self::Constant);
        }
        if named(&operator, "rbel-branch") {
            let [condition, yes, otherwise] = fixed_fields(&operands)?;
            return Some(Self::Branch(
                Box::new(Self::lower(&condition, parameters, no, false, budget)?),
                Box::new(Self::lower(&yes, parameters, no, tail, budget)?),
                Box::new(Self::lower(&otherwise, parameters, no, tail, budget)?),
            ));
        }

        let operands = bounded_list(operands, INLINE_ARGUMENTS + 1)?;
        let lower_operands = |operands: &[Value], budget: &mut usize| -> Option<Vec<_>> {
            operands.iter().map(|value| Self::lower(value, parameters, no, false, budget)).collect()
        };
        if named(&operator, SELF) {
            let (target, arguments) = operands.split_first()?;
            if !tail || !named(target, SELF) || arguments.len() != parameters.len() {
                return None;
            }
            return Some(Self::Repeat(lower_operands(arguments, budget)?));
        }
        if let Some(callable) = quoted(&operator) {
            return match (callable, operands.as_slice()) {
                (Value::Primitive(primitive @ (Primitive::Car | Primitive::Cdr)), [value]) => {
                    let value = Box::new(Self::lower(value, parameters, no, false, budget)?);
                    Some(Self::PairField(value, primitive == Primitive::Car))
                }
                (Value::Primitive(Primitive::Id), [left, right]) => Some(Self::Identity(
                    Box::new(Self::lower(left, parameters, no, false, budget)?),
                    Box::new(Self::lower(right, parameters, no, false, budget)?),
                )),
                (callable, [value]) if identical(&callable, no) => {
                    Some(Self::IsNil(Box::new(Self::lower(value, parameters, no, false, budget)?)))
                }
                _ => None,
            };
        }

        let (locals, body, recursive) = if let Some((locals, body)) = recursive_closure(&operator) {
            (locals, body, true)
        } else {
            let locals = closure_parameters(&operator)?;
            let [_, _, body] = fixed_fields(&operator)?;
            (locals, body, false)
        };
        if operands.len() != locals.len() || locals.len() > INLINE_ARGUMENTS {
            return None;
        }
        Some(Self::Call {
            body: Box::new(Self::lower(&body, &locals, no, recursive, budget)?),
            arguments: lower_operands(&operands, budget)?,
        })
    }

    fn evaluate(&self, slots: &Slots) -> Option<Value> {
        Some(match self {
            Self::Slot(index) => slots[*index].clone(),
            Self::Constant(value) => value.clone(),
            Self::PairField(value, head) => pair_field(&value.evaluate(slots)?, *head).ok()?,
            Self::IsNil(value) => Value::truth(matches!(value.evaluate(slots)?, Value::Nil)),
            Self::Identity(left, right) => Value::truth(identical(&left.evaluate(slots)?, &right.evaluate(slots)?)),
            Self::Branch(condition, yes, no) => {
                let branch = if matches!(condition.evaluate(slots)?, Value::Nil) { no } else { yes };
                branch.evaluate(slots)?
            }
            Self::Call { body, arguments } => {
                let mut locals = empty_slots();
                for (index, argument) in arguments.iter().enumerate() {
                    locals[index] = argument.evaluate(slots)?;
                }
                body.evaluate_call(locals)?
            }
            Self::Repeat(_) => return None,
        })
    }

    fn evaluate_call(&self, mut slots: Slots) -> Option<Value> {
        let mut pending = empty_slots();
        let mut node = self;
        loop {
            match node {
                Self::Branch(condition, yes, no) => {
                    node = if matches!(condition.evaluate(&slots)?, Value::Nil) { no } else { yes };
                }
                Self::Repeat(arguments) => {
                    for (index, expression) in arguments.iter().enumerate() {
                        pending[index] = expression.evaluate(&slots)?;
                    }
                    std::mem::swap(&mut slots, &mut pending);
                    node = self;
                }
                value => return value.evaluate(&slots),
            }
        }
    }
}


fn empty_slots() -> Slots {
    std::array::from_fn(|_| Value::Nil)
}
