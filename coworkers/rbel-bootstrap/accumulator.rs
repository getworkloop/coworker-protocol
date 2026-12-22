//! Scalar counters for closed, effect-free tail-recursive regions.

use super::{build_whole, fixed_fields, named, trusted_unit, try_whole_add, whole_length};
use super::{Evaluator, Rc, Scope, Value, identical};
use crate::eval::planner::{CounterPlan, CounterStep};
use crate::eval::library::closure_regions::bounded_list;

#[path = "loop_dispatch.rs"]
mod dispatch;

const MAX_WHOLE: usize = 65_535;
const SELF: &str = "rbel-compiled-self";

pub(in super::super::super) struct AccumulatorLoop {
    parameters: Vec<Rc<str>>,
    counter: usize,
    body: LoopNode,
    plan: CounterPlan,
    direct: Option<LoopNode<dispatch::Expression>>,
}

// Both dispatch paths use the same checked update. None means the original
// argument is still live, even after any number of skipped rows.
#[derive(Clone, Copy)]
struct Counter {
    initial: usize,
    result: Option<usize>,
}

impl Counter {
    fn advance(&mut self, step: CounterStep, increments: &[usize]) -> Option<()> {
        if let CounterStep::Add(index) = step {
            let current = self.result.unwrap_or(self.initial);
            let next = current.checked_add(increments[index])?;
            if next > MAX_WHOLE { return None; }
            self.result = Some(next);
        }
        Some(())
    }
}

enum LoopNode<Operand = Value> {
    Branch { test: Operand, yes: Box<LoopNode<Operand>>, no: Box<LoopNode<Operand>> },
    Repeat { next: Vec<(usize, Operand)>, step: CounterStep },
    ReturnCounter,
    Return(Value),
}

// Mark only proven loops in the emitted region, including closures called
// through a surrounding receiver. The opaque metadata belongs to the VM.
pub(super) fn decorate(evaluator: &Evaluator, body: &Value) -> Option<Value> {
    if trusted_unit(evaluator).is_none() {
        return None;
    }
    decorate_form(evaluator, body, &mut 2048)
}

fn decorate_form(evaluator: &Evaluator, form: &Value, budget: &mut usize) -> Option<Value> {
    *budget = budget.checked_sub(1)?;
    let Value::Pair(pair) = form else { return Some(form.clone()) };
    let (operator, operands) = pair.borrow().clone();
    if named(&operator, "quote") || named(&operator, "lit") {
        return Some(form.clone());
    }
    if named(&operator, "rbel-closure") {
        let [parameters, body] = fixed_fields(&operands)?;
        let annotated_body = decorate_form(evaluator, &body, budget)?;
        let annotated = if identical(&body, &annotated_body) {
            form.clone()
        } else {
            super::list([operator, parameters.clone(), annotated_body.clone()])
        };
        let Some(plan) = AccumulatorLoop::compile(evaluator, &annotated) else {
            return Some(annotated);
        };
        let metadata = Value::Closure(Rc::new(crate::eval::Closure {
            aot: Default::default(),
            accumulator: Some(Rc::new(plan)),
            parameters: Value::Nil,
            body: Value::Nil,
            program: std::cell::OnceCell::new(),
            lexical: Rc::new(Scope::default()),
        }));
        return Some(super::list([super::symbol("rbel-accumulator-closure"), parameters, annotated_body, metadata]));
    }
    let operands = bounded_list(operands, 128)?;
    let annotated_operator = decorate_form(evaluator, &operator, budget)?;
    let mut changed = !identical(&operator, &annotated_operator);
    let mut annotated = Vec::with_capacity(operands.len() + 1);
    annotated.push(annotated_operator);
    for operand in operands {
        let value = decorate_form(evaluator, &operand, budget)?;
        changed |= !identical(&operand, &value);
        annotated.push(value);
    }
    Some(if changed { super::list(annotated) } else { form.clone() })
}

impl AccumulatorLoop {
    pub(super) fn compile(evaluator: &Evaluator, lowered: &Value) -> Option<Self> {
        let plus = evaluator.globals.get("+")?;
        let Value::Closure(add) = plus else { return None };
        if !std::ptr::fn_addr_eq(add.aot.for_evaluator(evaluator)?.code, try_whole_add as super::Native) {
            return None;
        }
        // Generated regions call the guarded bridge; the loop kernel itself
        // validates every whole-number operand before taking the fast path.
        let guarded_plus = evaluator.guarded_region_plus();
        let plus = guarded_plus.as_ref().unwrap_or(plus);

        let (parameters, body) = recursive_closure(lowered)?;

        for (counter, name) in parameters.iter().enumerate() {
            let mut plan = CounterPlan::default();
            let mut budget = 1024;
            if let Some(body) = LoopNode::compile(&body, name, counter, parameters.len(),
                                                  plus, &mut plan, &mut budget) {
                let direct = dispatch::lower(evaluator, &body, &parameters);
                if plan.select(direct.is_some()) {
                    return Some(Self { parameters, counter, body, plan, direct });
                }
            }
        }
        None
    }

    fn inputs(&self, args: &[Value]) -> Option<(Counter, Vec<usize>)> {
        if args.len() != self.parameters.len() { return None; }
        let initial = whole_length(&args[self.counter], MAX_WHOLE)?;
        let increments = self.plan.increments.iter()
            .map(|value| whole_length(value, MAX_WHOLE)).collect::<Option<_>>()?;
        Some((Counter { initial, result: None }, increments))
    }

    // The slot interpreter only reads pairs, tests identity and updates
    // integers. It cannot call Bel or consult the character table. Never
    // evaluate an arbitrary return form or retry in the evaluator here.
    #[cfg(rbel_startup_images)]
    pub(in crate::eval) fn direct_count(&self, evaluator: &Evaluator, args: &[Value]) -> Option<Value> {
        if !self.plan.conditional { return None; }
        let direct = self.direct.as_ref()?;
        let unit = trusted_unit(evaluator)?;
        let (counter, increments) = self.inputs(args)?;
        let dispatch::Exit::Counter(result) = direct.execute(args, counter, &increments)? else {
            return None;
        };
        Some(self.finish(result, &args[self.counter], unit))
    }

    pub(in super::super) fn run(&self, evaluator: &mut Evaluator, args: &[Value],
                               captures: &Scope, depth: usize) -> Option<Value> {
        if depth >= 1900 { return None; }
        let unit = trusted_unit(evaluator)?;
        let (mut counter, increments) = self.inputs(args)?;
        let initial = &args[self.counter];
        if let Some(direct) = &self.direct {
            match direct.execute(args, counter, &increments) {
                Some(dispatch::Exit::Counter(result)) => {
                    return Some(self.finish(result, initial, unit));
                }
                Some(dispatch::Exit::Other(form, args)) => {
                    let scope = self.bind_slots(&args, captures);
                    return evaluator.eval(form, &scope, depth).ok();
                }
                None => {}
            }
        }

        let mut scope = self.bind_slots(args, captures);

        let mut position = &self.body;
        let mut next_values = Vec::with_capacity(args.len().saturating_sub(1));
        loop {
            match position {
                LoopNode::Branch { test, yes, no } => {
                    let condition = evaluator.eval(test.clone(), &scope, depth + 1).ok()?;
                    position = if matches!(condition, Value::Nil) { no } else { yes };
                }
                LoopNode::Repeat { next, step } => {
                    // Evaluate new arguments against the old scope before writing slots.
                    for (index, form) in next {
                        let value = evaluator.eval(form.clone(), &scope, depth + 1).ok()?;
                        next_values.push((*index, value));
                    }
                    counter.advance(*step, &increments)?;
                    for (index, value) in next_values.drain(..) {
                        scope.insert(self.parameters[index].clone(), value);
                    }
                    position = &self.body;
                }
                LoopNode::ReturnCounter => return Some(self.finish(counter.result, initial, unit)),
                LoopNode::Return(value) => return evaluator.eval(value.clone(), &scope, depth).ok(),
            }
        }
    }

    fn finish(&self, result: Option<usize>, initial: &Value, unit: Value) -> Value {
        #[cfg(rbel_startup_images)]
        if self.plan.conditional {
            if let Some(mut stats) = crate::eval::planner_stats::collect() {
                stats.conditional_counts += 1;
            }
        }
        // Carrying an argument through a loop must preserve its identity.
        result.map_or_else(|| initial.clone(), |count| build_whole(count, unit))
    }

    #[cfg(test)]
    pub(in crate::eval) fn has_direct_dispatch(&self) -> bool {
        self.direct.is_some()
    }

    fn bind_slots(&self, args: &[Value], captures: &Scope) -> Scope {
        let mut scope = captures.clone();
        for (index, (name, value)) in self.parameters.iter().zip(args).enumerate() {
            if index != self.counter {
                scope.insert(name.clone(), value.clone());
            }
        }
        scope
    }
}

fn recursive_closure(lowered: &Value) -> Option<(Vec<Rc<str>>, Value)> {
    // The region lowerer passes the private tail target to itself through
    // a wrapper. Verify its argument forwarding before replacing entry.
    let parameters = parameters(lowered)?;
    let [_, _, inner_call] = fixed_fields(lowered)?;
    let [forward, target] = fixed_fields(&inner_call)?;
    let [_, binder, forwarded_call] = fixed_fields(&forward)?;
    let [Value::Symbol(binding)] = fixed_fields(&binder)? else { return None };
    if !closure(&forward) || !closure(&target) {
        return None;
    }
    let forwarded = bounded_list(forwarded_call, 130)?;
    if forwarded.len() != parameters.len() + 2
        || !forwarded[..2].iter().all(|value| named(value, &binding))
        || !forwarded[2..].iter().zip(&parameters).all(|(value, name)| named(value, name))
    {
        return None;
    }
    let [_, target_parameters, body] = fixed_fields(&target)?;
    let target_parameters = bounded_list(target_parameters, 129)?;
    if target_parameters.len() != parameters.len() + 1
        || !named(&target_parameters[0], SELF)
        || !target_parameters[1..].iter().zip(&parameters).all(|(value, name)| named(value, name))
    {
        return None;
    }

    Some((parameters, body))
}

fn closure(value: &Value) -> bool {
    fixed_fields::<3>(value).is_some_and(|[operator, _, _]| named(&operator, "rbel-closure"))
}

fn parameters(value: &Value) -> Option<Vec<Rc<str>>> {
    let [operator, parameters, _] = fixed_fields(value)?;
    if !named(&operator, "rbel-closure") {
        return None;
    }
    bounded_list(parameters, 128)?.into_iter().map(|name| match name {
        Value::Symbol(name) if name.as_ref() != SELF => Some(name),
        _ => None,
    }).collect()
}

impl LoopNode {
    fn compile(form: &Value, name: &str, slot: usize, arity: usize, plus: &Value,
               plan: &mut CounterPlan, budget: &mut usize) -> Option<Self> {
        *budget = budget.checked_sub(1)?;
        if named(form, name) {
            return Some(Self::ReturnCounter);
        }
        if let Some([operator, test, yes, no]) = fixed_fields(form) {
            if named(&operator, "rbel-branch") {
                if !independent(&test, name, budget) {
                    return None;
                }
                let yes = Box::new(Self::compile(&yes, name, slot, arity, plus, plan, budget)?);
                let no = Box::new(Self::compile(&no, name, slot, arity, plus, plan, budget)?);
                return Some(Self::Branch { test, yes, no });
            }
        }
        if let Value::Pair(pair) = form {
            if named(&pair.borrow().0, SELF) {
                let call = bounded_list(form.clone(), arity + 2)?;
                if call.len() != arity + 2 || !named(&call[1], SELF) {
                    return None;
                }
                let argument = &call[slot + 2];
                let increment = if named(argument, name) {
                    None
                } else {
                    let [operator, left, right] = fixed_fields(argument)?;
                    if !identical(&quoted(&operator)?, plus) {
                        return None;
                    }
                    Some(if named(&left, name) {
                        quoted(&right)?
                    } else if named(&right, name) {
                        quoted(&left)?
                    } else {
                        return None;
                    })
                };
                let step = plan.step(increment)?;
                let mut next = Vec::with_capacity(arity.saturating_sub(1));
                for (index, value) in call.into_iter().skip(2).enumerate() {
                    if index != slot {
                        if !independent(&value, name, budget) {
                            return None;
                        }
                        next.push((index, value));
                    }
                }
                return Some(Self::Repeat { next, step });
            }
        }
        independent(form, name, budget).then(|| Self::Return(form.clone()))
    }
}

fn quoted(form: &Value) -> Option<Value> {
    let [operator, value] = fixed_fields(form)?;
    named(&operator, "quote").then_some(value)
}

fn independent(form: &Value, name: &str, budget: &mut usize) -> bool {
    let Some(remaining) = budget.checked_sub(1) else { return false };
    *budget = remaining;
    let Value::Pair(pair) = form else { return !named(form, name) };
    let (operator, mut operands) = pair.borrow().clone();
    // The surrounding region already certifies the static callees. Keep
    // dynamic dispatch out of this plan so replay remains effect-free.
    if named(&operator, "rbel-region-dispatch") {
        return false;
    }
    if named(&operator, "lit") || quoted(form).is_some() {
        return true;
    }
    if !independent(&operator, name, budget) {
        return false;
    }
    while let Value::Pair(pair) = operands {
        let (operand, rest) = pair.borrow().clone();
        if !independent(&operand, name, budget) {
            return false;
        }
        operands = rest;
    }
    matches!(operands, Value::Nil)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Reader;

    #[test]
    fn conditional_counter_checks_limits_and_distinguishes_adding_zero() {
        let mut counter = Counter { initial: MAX_WHOLE, result: None };
        counter.advance(CounterStep::Keep, &[]).unwrap();
        assert_eq!(counter.result, None);
        counter.advance(CounterStep::Add(0), &[0]).unwrap();
        assert_eq!(counter.result, Some(MAX_WHOLE));
        assert!(counter.advance(CounterStep::Add(0), &[1]).is_none());
        assert_eq!(counter.result, Some(MAX_WHOLE));
    }

    #[test]
    fn closure_without_restored_metadata_uses_its_body() {
        let mut evaluator = Evaluator::for_stdin_document().unwrap();
        let metadata = evaluator.runtime_form(
            Reader::new("(rbel-closure nil nil)").read_one().unwrap()
        ).unwrap();
        let closure = evaluator.runtime_form(super::super::list([
            super::super::symbol("rbel-accumulator-closure"),
            Value::Nil,
            Reader::new("(quote preserved)").read_one().unwrap(),
            metadata,
        ])).unwrap();
        let result = evaluator.call(closure, vec![], &Scope::default(), 0).unwrap();
        crate::assert_value(&result, "preserved");
    }

    #[test]
    fn proof_checks_arguments_after_literal_named_symbols() {
        let form = Reader::new("(id quote counter)").read_one().unwrap();
        assert!(!independent(&form, "counter", &mut 64));
        let quoted = Reader::new("(id key (quote counter))").read_one().unwrap();
        assert!(independent(&quoted, "counter", &mut 64));
    }
}
