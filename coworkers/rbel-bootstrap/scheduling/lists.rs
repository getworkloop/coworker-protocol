//! Resumable public library calls. The owning evaluation keeps the input
//! and the Bel return continuation alive. No pair borrow crosses a turn.
use super::*;
use crate::eval::Closure;

const CHUNK: usize = 256;

enum Filter {
    Pair,
    ExceptSymbol(Value),
}

enum Operation {
    Proper,
    FindPair { return_suffix: bool },
    AllPairs,
    Keep { test: Filter, last: Value },
    String { valid: bool },
    Reverse,
    Length(Value),
}

pub(in crate::eval::base) struct Walk {
    operation: Operation,
    cursor: Value,
    output: Value,
    count: usize,
    checkpoint: std::rc::Weak<crate::Pair>,
    call: [Value; 6],
}

pub(super) fn start(e: &mut Evaluator, args: &[Value], globe: &Value) -> Option<Step> {
    let [target, operands, _, stack, _, _] = args else {
        return None;
    };
    let (name, root) = e.list_walk_target(target, stack, globe)?;
    let (items, operation) = if matches!(name.as_ref(), "find" | "some" | "all" | "keep") {
        // These Bel operations take the predicate first.
        let [predicate, items @ Value::Pair(_)] = fixed_fields(operands)? else {
            return None;
        };
        let filter = match e.list_walk_target(&predicate, stack, globe) {
            Some((test, closure)) if test.as_ref() == "pair" => {
                closure.aot.for_evaluator(e)?;
                Filter::Pair
            }
            None if name.as_ref() == "keep" => {
                Filter::ExceptSymbol(e.excluded_symbol(&predicate, stack, globe)?)
            }
            _ => return None,
        };
        let operation = match name.as_ref() {
            "all" => Operation::AllPairs,
            "keep" => Operation::Keep {
                test: filter,
                last: Value::Nil,
            },
            "some" => Operation::FindPair {
                return_suffix: true,
            },
            _ => Operation::FindPair {
                return_suffix: false,
            },
        };
        (items, operation)
    } else {
        let [items @ Value::Pair(_)] = fixed_fields(operands)? else {
            return None;
        };
        let operation = match name.as_ref() {
            "proper" => {
                root.aot.for_evaluator(e)?;
                Operation::Proper
            }
            "string" => {
                root.aot.for_evaluator(e)?;
                Operation::String { valid: true }
            }
            "rev" => {
                // Reuse the insertion plan's live checks and cold expansion.
                RightInsertion::public(e, &root, &Value::Nil)?;
                Operation::Reverse
            }
            "len" => Operation::Length(length_unit(e, &root)?),
            _ => return None,
        };
        (items, operation)
    };
    let walk = Walk {
        operation,
        cursor: items,
        output: Value::Nil,
        count: 0,
        checkpoint: Default::default(),
        call: std::array::from_fn(|i| args[i].clone()),
    };
    Some(Box::new(walk).advance(e))
}

fn length_unit(e: &mut Evaluator, root: &Rc<Closure>) -> Option<Value> {
    // A cold composition has no cached wrappers yet. Run the sealed private
    // helper on one cell to install them, then require the same proof as the
    // ordinary fold. Never replace an existing edited expansion.
    let Value::Pair(site) = &root.body else {
        return None;
    };
    let Value::Closure(compose) = e.globals.get("compose")?.clone() else {
        return None;
    };
    let mut proof = ApplicationFoldProof::default();
    let cold = site
        .host_expansion
        .borrow()
        .as_ref()
        .is_none_or(|x| x.revision != e.expansion_revision);
    if cold || !proof.admits(e, &compose) {
        if !canonical_private_if(e)
            || !protected_closure_source(root)
            || !e.stable_embedded_printer_spelling()
        {
            return None;
        }
        let one = e.public_unary_call(root, vec![list([Value::Nil])]).ok()?;
        if whole_length(&one, 1) != Some(1) || !proof.admits(e, &compose) {
            return None;
        }
    }
    let functions = [
        e.globals.get("inc")?.clone(),
        Value::Closure(root.clone()),
        Value::Primitive(Primitive::Cdr),
    ];
    let (0, 1, unit) = tail_add_terms(e, &compose, &functions)? else {
        return None;
    };
    Some(unit)
}

// Both filtering and appending link fresh output cells in input order.
fn push_copy(output: &mut Value, last: &mut Value, item: &Value) {
    let next = Value::pair(item.clone(), Value::Nil);
    if let Value::Pair(cell) = last {
        cell.borrow_mut().1 = next.clone();
    } else {
        *output = next.clone();
    }
    *last = next;
}

// Compiled append returns directly to the private machine. Retain its
// arguments so a declined scan can enter the original closure body.
pub(in crate::eval::base) struct Append {
    target: Rc<Closure>,
    prefix: Value,
    tail: Value,
    cursor: Value,
    output: Value,
    last: Value,
    fuel: Value,
}

impl Append {
    pub(super) fn start(target: &Rc<Closure>, args: &[Value]) -> Option<Step> {
        let [prefix @ Value::Pair(_), tail] = args else {
            return None;
        };
        let copy = Box::new(Self {
            target: target.clone(),
            prefix: prefix.clone(),
            tail: tail.clone(),
            cursor: prefix.clone(),
            output: Value::Nil,
            last: Value::Nil,
            // Use the same limit as the synchronous native plan.
            fuel: APPEND_SCAN_FUEL.with(Clone::clone),
        });
        copy.advance().ok()
    }

    pub(in crate::eval::base) fn advance(mut self: Box<Self>) -> std::result::Result<Step, Step> {
        for _ in 0..CHUNK {
            let Value::Pair(cell) = &self.cursor else {
                break;
            };
            let next = {
                let fields = cell.borrow();
                push_copy(&mut self.output, &mut self.last, &fields.0);
                fields.1.clone()
            };
            self.cursor = next;
            self.fuel = cdr(&self.fuel).expect("append fuel is a proper list");
            if matches!(self.fuel, Value::Nil) {
                break;
            }
        }
        match self.cursor {
            Value::Nil => {
                // Share the final argument, including a dotted tail.
                if let Value::Pair(last) = self.last {
                    last.borrow_mut().1 = self.tail;
                }
                Ok(Step::Done(self.output))
            }
            Value::Pair(_) if !matches!(self.fuel, Value::Nil) => Ok(Step::Append(self)),
            _ => Err(Step::Call(
                Value::Closure(self.target),
                vec![self.prefix, self.tail],
            )),
        }
    }
}

impl Walk {
    pub(in crate::eval::base) fn advance(mut self: Box<Self>, e: &Evaluator) -> Step {
        for _ in 0..CHUNK {
            let Value::Pair(cell) = &self.cursor else {
                break;
            };
            // Same power-of-two cycle check as the private reverse plan.
            if Rc::as_ptr(cell) == self.checkpoint.as_ptr() {
                return self.decline(e);
            }
            self.count += 1;
            if self.count.is_power_of_two() {
                self.checkpoint = Rc::downgrade(cell);
            }
            let next = {
                let fields = cell.borrow();
                match &mut self.operation {
                    Operation::Proper => {}
                    Operation::Keep { test, last } => {
                        let keep = match test {
                            Filter::Pair => fields.0.type_name() == "pair",
                            Filter::ExceptSymbol(key) => {
                                if !matches!(fields.0, Value::Symbol(_)) {
                                    drop(fields);
                                    return self.decline(e);
                                }
                                !identical(&fields.0, key)
                            }
                        };
                        if keep {
                            push_copy(&mut self.output, last, &fields.0);
                        }
                    }
                    Operation::AllPairs => {
                        if fields.0.type_name() != "pair" {
                            drop(fields);
                            return complete(e, self.call, Value::Nil);
                        }
                    }
                    Operation::FindPair { return_suffix } => {
                        if fields.0.type_name() == "pair" {
                            // bel/some returns the actual tail starting at the
                            // match. Only the any? wrapper converts it to t.
                            let found = if *return_suffix {
                                self.cursor.clone()
                            } else {
                                fields.0.clone()
                            };
                            drop(fields);
                            return complete(e, self.call, found);
                        }
                    }
                    Operation::String { valid } => {
                        // Bel checks properness first. Keep walking after a bad
                        // character so a cyclic spine still goes back to Bel.
                        *valid &= matches!(fields.0, Value::Character(_) | Value::Surrogate(_));
                    }
                    Operation::Reverse => self.output = Value::pair(fields.0.clone(), self.output),
                    // Build the unary numerator along the way. The last
                    // digit shares the live i1 cell just like build_integer.
                    Operation::Length(unit) => {
                        self.output = if self.count == 1 {
                            unit.clone()
                        } else {
                            Value::pair(Value::truth(true), self.output)
                        }
                    }
                }
                fields.1.clone()
            };
            self.cursor = next;
        }
        if matches!(self.cursor, Value::Pair(_)) {
            return Step::ListWalk(self);
        }
        let proper = matches!(self.cursor, Value::Nil);
        let result = match self.operation {
            Operation::Proper => Value::truth(proper),
            Operation::String { valid } => Value::truth(proper && valid),
            _ if !proper => return self.decline(e),
            Operation::AllPairs => Value::truth(true),
            Operation::FindPair { .. } => Value::Nil,
            Operation::Reverse | Operation::Keep { .. } => self.output,
            Operation::Length(unit) => integer_from_digits("+", self.output, unit),
        };
        complete(e, self.call, result)
    }

    fn decline(&self, e: &Evaluator) -> Step {
        // Let Bel handle improper arguments with the original error stack.
        dispatch_step(e, "rbel/builtin-applylit", self.call.to_vec())
    }
}

fn complete(e: &Evaluator, call: [Value; 6], result: Value) -> Step {
    let [_, _, _, stack, results, machine] = call;
    dispatch_step(e, "mev", vec![stack, Value::pair(result, results), machine])
}
