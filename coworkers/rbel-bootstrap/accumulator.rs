//! Scalar counters for closed, effect-free tail-recursive regions.

use super::{build_whole, fixed_fields, named, trusted_unit, try_whole_add, whole_length};
use super::{Evaluator, Rc, Scope, Value, identical};
use crate::eval::library::closure_regions::bounded_list;

#[path = "loop_dispatch.rs"]
mod dispatch;

const MAX_WHOLE: usize = 65_535;
const SELF: &str = "rbel-compiled-self";

pub(in super::super::super) struct AccumulatorLoop {
    parameters: Vec<Rc<str>>,
    counter: usize,
    body: LoopNode,
    increments: Vec<Value>,
    direct: Option<LoopNode<dispatch::Expression>>,
}

enum LoopNode<Operand = Value> {
    Branch { test: Operand, yes: Box<LoopNode<Operand>>, no: Box<LoopNode<Operand>> },
    Repeat { next: Vec<(usize, Operand)>, increment: usize },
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
            aot: std::cell::Cell::new(None),
            aot_candidate: std::cell::Cell::new(None),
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
        if !std::ptr::fn_addr_eq(add.aot.get()?.code, try_whole_add as super::Native) {
            return None;
        }
        // Generated regions call the guarded bridge; the loop kernel itself
        // validates every whole-number operand before taking the fast path.
        let guarded_plus = evaluator.guarded_region_plus();
        let plus = guarded_plus.as_ref().unwrap_or(plus);

        let (parameters, body) = recursive_closure(lowered)?;

        for (counter, name) in parameters.iter().enumerate() {
            let mut increments = Vec::new();
            let mut budget = 1024;
            if let Some(body) = LoopNode::compile(&body, name, counter, parameters.len(),
                                                  plus, &mut increments, &mut budget) {
                if !increments.is_empty() {
                    let direct = dispatch::lower(evaluator, &body, &parameters);
                    return Some(Self { parameters, counter, body, increments, direct });
                }
            }
        }
        None
    }

    pub(in super::super) fn run(&self, evaluator: &mut Evaluator, args: &[Value],
                               captures: &Scope, depth: usize) -> Result<Option<Value>, String> {
        macro_rules! candidate {
            ($value:expr) => { match $value { Some(value) => value, None => return Ok(None) } };
        }
        macro_rules! evaluate {
            ($form:expr, $scope:expr, $depth:expr) => {
                match evaluator.eval($form, $scope, $depth) {
                    Ok(value) => value,
                    Err(error) if evaluator.optimization_diagnostic_pending.get() => return Err(error),
                    Err(_) => { evaluator.program_error_formatted.set(false); return Ok(None) },
                }
            };
        }
        if args.len() != self.parameters.len() || depth >= 1900 {
            return Ok(None);
        }
        let unit = candidate!(trusted_unit(evaluator));
        let initial = &args[self.counter];
        let mut counter = candidate!(whole_length(initial, MAX_WHOLE));
        let increments: Vec<_> = candidate!(self.increments.iter()
            .map(|value| whole_length(value, MAX_WHOLE)).collect::<Option<_>>());
        if let Some(direct) = &self.direct {
            match direct.execute(args, counter, &increments) {
                Some(dispatch::Exit::Counter(result)) => {
                    return Ok(Some(result.map_or_else(|| initial.clone(), |count| build_whole(count, unit))));
                }
                Some(dispatch::Exit::Other(form, args)) => {
                    let scope = self.bind_slots(&args, captures);
                    return Ok(Some(evaluate!(form, &scope, depth)));
                }
                None => {}
            }
        }

        let mut changed = false;
        let mut scope = self.bind_slots(args, captures);

        let mut position = &self.body;
        let mut next_values = Vec::with_capacity(args.len().saturating_sub(1));
        loop {
            match position {
                LoopNode::Branch { test, yes, no } => {
                    let condition = evaluate!(test.clone(), &scope, depth + 1);
                    position = if matches!(condition, Value::Nil) { no } else { yes };
                }
                LoopNode::Repeat { next, increment } => {
                    // Evaluate new arguments against the old scope before writing slots.
                    for (index, form) in next {
                        let value = evaluate!(form.clone(), &scope, depth + 1);
                        next_values.push((*index, value));
                    }
                    counter = candidate!(counter.checked_add(increments[*increment]).filter(|&value| value <= MAX_WHOLE));
                    changed = true;
                    for (index, value) in next_values.drain(..) {
                        scope.insert(self.parameters[index].clone(), value);
                    }
                    position = &self.body;
                }
                LoopNode::ReturnCounter => return Ok(Some(if changed { build_whole(counter, unit) } else { initial.clone() })),
                LoopNode::Return(value) => return Ok(Some(evaluate!(value.clone(), &scope, depth))),
            }
        }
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
               increments: &mut Vec<Value>, budget: &mut usize) -> Option<Self> {
        *budget = budget.checked_sub(1)?;
        if named(form, name) {
            return Some(Self::ReturnCounter);
        }
        if let Some([operator, test, yes, no]) = fixed_fields(form) {
            if named(&operator, "rbel-branch") {
                if !independent(&test, name, budget) {
                    return None;
                }
                let yes = Box::new(Self::compile(&yes, name, slot, arity, plus, increments, budget)?);
                let no = Box::new(Self::compile(&no, name, slot, arity, plus, increments, budget)?);
                return Some(Self::Branch { test, yes, no });
            }
        }
        if let Value::Pair(pair) = form {
            if named(&pair.borrow().0, SELF) {
                let call = bounded_list(form.clone(), arity + 2)?;
                if call.len() != arity + 2 || !named(&call[1], SELF) {
                    return None;
                }
                let [operator, left, right] = fixed_fields(&call[slot + 2])?;
                if !identical(&quoted(&operator)?, plus) {
                    return None;
                }
                let increment = if named(&left, name) {
                    quoted(&right)?
                } else if named(&right, name) {
                    quoted(&left)?
                } else {
                    return None;
                };

                let mut next = Vec::with_capacity(arity.saturating_sub(1));
                for (index, value) in call.into_iter().skip(2).enumerate() {
                    if index != slot {
                        if !independent(&value, name, budget) {
                            return None;
                        }
                        next.push((index, value));
                    }
                }
                let index = increments.len();
                increments.push(increment);
                return Some(Self::Repeat { next, increment: index });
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

    #[test]
    fn policy_diagnostics_escape_the_accumulator_without_reclassifying_program_errors() {
        fn decline(_: &mut Evaluator, _: &[Value]) -> Result<Option<super::super::Step>, String> { Ok(None) }
        fn ordinary(_: &mut Evaluator, _: &[Value]) -> Result<Option<super::super::Step>, String> { Err("ordinary".into()) }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(target) = e.globals["no"].clone() else { unreachable!() };
        let Some(mut native) = target.aot.get() else { return; };
        let body = Value::pair(Value::Closure(target.clone()), super::super::list([Value::Nil]));
        let plan = AccumulatorLoop {
            parameters: vec![Rc::from("counter")], counter: 0, body: LoopNode::Return(body),
            increments: Vec::new(), direct: None,
        };
        let args = [crate::eval::integer_value(1)];
        native.code = decline;
        target.aot.set(Some(native));
        e.execution_mode = crate::eval::ExecutionMode::Optimized;
        e.execution_policy_active = true;
        let Err(error) = plan.run(&mut e, &args, &Scope::default(), 0) else { panic!("expected policy diagnostic") };
        assert!(error.contains("optimization no"), "{error}");
        e.optimization_diagnostic_pending.set(false);
        native.code = ordinary;
        target.aot.set(Some(native));
        assert!(matches!(plan.run(&mut e, &args, &Scope::default(), 0), Ok(None)));
    }
}
