//! Resumable public library calls. The owning evaluation keeps the input
//! and the Bel return continuation alive. No pair borrow crosses a turn.
use super::*;
use crate::eval::planner::{Addend, CountOrder};
use crate::eval::Closure;

const CHUNK: usize = 256;
const DIGIT_BATCH: usize = 4 * CHUNK;
const TAKE_LIMIT: usize = 4096;

enum Filter {
    Pair,
    ExceptSymbol(Value),
}

enum BinaryAction {
    Add(Value),
    Compare(CountOrder),
}

enum Operation {
    Proper,
    MapSymbol { last: Value },
    Take { items: Value, last: Value },
    TakeCompact { remaining: usize, last: Value },
    Snoc { item: Value, last: Value },
    FindPair { return_suffix: bool },
    AllPairs,
    Keep { test: Filter, last: Value },
    String { valid: bool },
    Reverse,
    Length(Value),
    CountText(Value),
    ReleaseCount { previous: Option<Value> },
    Compare { previous: Option<Value>, digits: Value, limit: usize, limit_first: bool, order: CountOrder },
    FirstNumber { first: Value, second: Value, action: BinaryAction },
    LastAddend { digits: Value, unit: Value, addend: Addend, previous: Option<Value> },
    BuildSum { unit: Value, previous: Option<Value> },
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
    let (cursor, operation) = operation(e, target, operands, stack, globe)?;
    let walk = Walk {
        operation,
        cursor,
        output: Value::Nil,
        count: 0,
        checkpoint: Default::default(),
        call: std::array::from_fn(|i| args[i].clone()),
    };
    Some(Box::new(walk).advance(e))
}

fn operation(
    e: &mut Evaluator,
    target: &Value,
    operands: &Value,
    stack: &Value,
    globe: &Value,
) -> Option<(Value, Operation)> {
    let Some((name, root)) = e.list_walk_target(target, stack, globe) else {
        if let Some([input]) = fixed_fields(operands) {
            e.scheduled_count_text(target, stack, globe)?;
            let digits = signed_whole_digits(&input, "+")?;
            return Some((digits.clone(), Operation::CountText(digits)));
        }
        let [count, items] = fixed_fields(operands)?;
        if let Some(plan) = e.scheduled_binary(target, &count, &items, stack, globe) {
            use crate::eval::planner::BinaryWalk;
            return Some(match plan {
                BinaryWalk::AddOffset(input, addend) => {
                    let unit = whole_add_unit(e)?;
                    let digits = signed_whole_digits(input, "+")?;
                    (digits.clone(), Operation::LastAddend { digits, unit, addend, previous: None })
                }
                BinaryWalk::CompareLimit { input, limit, limit_first, order } => {
                    let digits = signed_whole_digits(input, "+")?;
                    (digits.clone(), Operation::Compare { previous: None, digits, limit, limit_first, order })
                }
                BinaryWalk::Compare(left, right, _) | BinaryWalk::AddBoth(left, right) => {
                    let first = signed_whole_digits(left, "+")?;
                    let second = signed_whole_digits(right, "+")?;
                    let action = if let BinaryWalk::Compare(_, _, order) = plan {
                        BinaryAction::Compare(order)
                    } else {
                        BinaryAction::Add(whole_add_unit(e)?)
                    };
                    (first.clone(), Operation::FirstNumber { first, second, action })
                }
            });
        }
        // take calls bel/first with the count first. A finite count can
        // bound a cyclic input. Validate unary digits as we walk, or check
        // the entire compact descriptor before copying any items.
        let last = Value::Nil;
        let walk = if let Some(digits) = signed_whole_digits(&count, "+") {
            (digits, Operation::Take { items, last })
        } else {
            let max_digits = TAKE_LIMIT.ilog10() as usize + 1;
            let text = crate::eval::base::bounded_compact_integer_text(&count, max_digits)?;
            let remaining = text.parse::<usize>().ok()?;
            if remaining > TAKE_LIMIT {
                return None;
            }
            (items, Operation::TakeCompact { remaining, last })
        };
        e.scheduled_first(target, stack, globe)?;
        return Some(walk);
    };
    let (items, operation) = if name.as_ref() == "snoc" {
        let [items @ Value::Pair(_), item] = fixed_fields(operands)? else {
            return None;
        };
        RightInsertion::public_push(e, &root)?;
        (
            items,
            Operation::Snoc {
                item,
                last: Value::Nil,
            },
        )
    } else if name.as_ref() == "map" {
        let [predicate, items @ Value::Pair(_)] = fixed_fields(operands)? else {
            return None;
        };
        if !e.standard_symbol_predicate(&predicate) {
            return None;
        }
        (items, Operation::MapSymbol { last: Value::Nil })
    } else if matches!(name.as_ref(), "find" | "some" | "all" | "keep") {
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
    Some((items, operation))
}

fn length_unit(e: &mut Evaluator, root: &Rc<Closure>) -> Option<Value> {
    // With a plain read, the first cell can leave the composition wrappers
    // only partly expanded. Exercise a second cell in the sealed helper,
    // then require the ordinary fold proof before walking the caller's list.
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
        let sample = list([Value::Nil, Value::Nil]);
        let two = e.public_unary_call(root, vec![sample]).ok()?;
        if whole_length(&two, 2) != Some(2) || !proof.admits(e, &compose) {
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
    revision: u64,
}

impl Append {
    pub(super) fn start(
        target: &Rc<Closure>,
        prefix: &Value,
        tail: &Value,
        retry: &mut Option<Box<Self>>,
    ) -> Option<Step> {
        // Only reuse an unpublished prefix for the exact next suffix.
        // Any edit to a watched cell invalidates it, even via another host.
        let revision = crate::UNARY_WRITES.get();
        if let Some(mut copy) = retry.take() {
            if revision != u64::MAX
                && revision == copy.revision
                && Rc::ptr_eq(&copy.target, target)
                && identical(&copy.prefix, prefix)
            {
                copy.tail = tail.clone();
                return copy.advance(retry).ok();
            }
        }
        let copy = Box::new(Self {
            revision,
            target: target.clone(),
            prefix: prefix.clone(),
            tail: tail.clone(),
            cursor: prefix.clone(),
            output: Value::Nil,
            last: Value::Nil,
            // Use the same limit as the synchronous native plan.
            fuel: APPEND_SCAN_FUEL.with(Clone::clone),
        });
        copy.advance(retry).ok()
    }

    pub(in crate::eval::base) fn advance(
        mut self: Box<Self>,
        retry: &mut Option<Box<Self>>,
    ) -> std::result::Result<Step, Step> {
        for _ in 0..CHUNK {
            let Value::Pair(cell) = &self.cursor else {
                break;
            };
            let next = {
                let fields = cell.borrow();
                cell.character_watch
                    .set(cell.character_watch.get() | crate::UNARY_WATCH);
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
            _ => {
                let original = Step::Call(
                    Value::Closure(self.target.clone()),
                    vec![
                        self.prefix.clone(),
                        std::mem::replace(&mut self.tail, Value::Nil),
                    ],
                );
                // The ordinary body retries on the next suffix. Discard the
                // first fresh cell and retain the rest privately. One cell of
                // fuel restores the same limit for that suffix. Never publish
                // the partial copy or skip the ordinary recursive call.
                if matches!(self.cursor, Value::Pair(_))
                    && self.revision == crate::UNARY_WRITES.get()
                {
                    self.prefix = cdr(&self.prefix).expect("nonempty append prefix");
                    self.output = cdr(&self.output).expect("nonempty append copy");
                    self.fuel = list([Value::Nil]);
                    *retry = Some(self);
                }
                Err(original)
            }
        }
    }
}

impl Walk {
    pub(in crate::eval::base) fn advance(mut self: Box<Self>, e: &Evaluator) -> Step {
        if matches!(self.operation, Operation::ReleaseCount { .. } | Operation::BuildSum { .. }) {
            return self.release_count(e);
        }
        if let Operation::TakeCompact { remaining, last } = &mut self.operation {
            // The cursor follows the input, so stop at the count even if
            // the next tail is improper. Keep the original call for Bel.
            for _ in 0..(*remaining).min(CHUNK) {
                let cell = match &self.cursor {
                    Value::Nil => break,
                    Value::Pair(cell) => cell,
                    _ => return self.decline(e),
                };
                let next = {
                    let input = cell.borrow();
                    push_copy(&mut self.output, last, &input.0);
                    input.1.clone()
                };
                self.cursor = next;
                *remaining -= 1;
            }
            if *remaining == 0 || matches!(self.cursor, Value::Nil) {
                return complete(e, self.call, self.output);
            }
            return Step::ListWalk(self);
        }
        // Checking a unary digit only reads its tag. Amortize suspension
        // across more cells than the walks that allocate list output.
        let batch = if matches!(self.operation,
            Operation::CountText(_) | Operation::Compare { .. }
            | Operation::FirstNumber { .. } | Operation::LastAddend { .. })
        {
            DIGIT_BATCH
        } else { CHUNK };
        for _ in 0..batch {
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
                    Operation::ReleaseCount { .. }
                    | Operation::BuildSum { .. }
                    | Operation::TakeCompact { .. } => unreachable!(),
                    Operation::CountText(_) | Operation::Compare { .. }
                    | Operation::FirstNumber { .. } | Operation::LastAddend { .. } => {
                        if !named(&fields.0, "t") {
                            drop(fields);
                            return self.decline(e);
                        }
                    }
                    Operation::MapSymbol { last } => {
                        let result = Value::truth(fields.0.type_name() == "symbol");
                        push_copy(&mut self.output, last, &result);
                    }
                    Operation::Take { items, last } => {
                        // Keep the typed traversal's 4096-digit admission limit.
                        // A short list still needs the complete whole check.
                        if self.count > TAKE_LIMIT || !named(&fields.0, "t") {
                            drop(fields);
                            return self.decline(e);
                        }
                        match items {
                            Value::Pair(pair) => {
                                let next = {
                                    let input = pair.borrow();
                                    push_copy(&mut self.output, last, &input.0);
                                    input.1.clone()
                                };
                                *items = next;
                            }
                            Value::Nil => {}
                            _ => {
                                drop(fields);
                                return self.decline(e);
                            }
                        }
                    }
                    Operation::Snoc { last, .. } => push_copy(&mut self.output, last, &fields.0),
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
            Operation::Snoc { item, mut last } => {
                // snoc appends a fresh rest list, even when the item is a pair.
                push_copy(&mut self.output, &mut last, &item);
                self.output
            }
            Operation::AllPairs => Value::truth(true),
            Operation::FindPair { .. } => Value::Nil,
            Operation::Reverse
            | Operation::Keep { .. }
            | Operation::Take { .. }
            | Operation::MapSymbol { .. } => self.output,
            Operation::ReleaseCount { .. }
            | Operation::BuildSum { .. }
            | Operation::TakeCompact { .. } => unreachable!(),
            Operation::FirstNumber { first, second, action } => {
                // The next operand may alias any part of the first spine.
                self.checkpoint = Default::default();
                self.cursor = second.clone();
                self.operation = match action {
                    BinaryAction::Add(unit) => Operation::LastAddend {
                        digits: second, unit, addend: Addend::Known(self.count), previous: Some(first),
                    },
                    BinaryAction::Compare(order) => Operation::Compare {
                        previous: Some(first), digits: second, limit: self.count, limit_first: true, order,
                    },
                };
                self.count = 0;
                return Step::ListWalk(self);
            }
            Operation::LastAddend { ref digits, ref unit, addend, ref previous } => {
                let addend = match addend {
                    Addend::Known(n) => n,
                    Addend::Same => self.count,
                };
                // The shared final unit contributes one digit to the sum.
                let Some(fresh) = self.count.checked_add(addend) else { return self.decline(e) };
                self.count = fresh - 1;
                // Only allocate after validation. A late decline must retain
                // the operands and must not drop a partial sum synchronously.
                self.cursor = digits.clone();
                self.output = unit.clone();
                self.operation = Operation::BuildSum { unit: unit.clone(), previous: previous.clone() };
                self.call[1] = Value::Nil;
                return self.release_count(e);
            }
            Operation::Compare { previous, digits, limit, limit_first, order } => {
                // Keep the scanned spines alive when releasing the argument list.
                let (a, b) = if limit_first { (limit, self.count) } else { (self.count, limit) };
                self.output = Value::truth(match order {
                    CountOrder::Less => a < b,
                    CountOrder::LessEqual => a <= b,
                });
                self.cursor = digits;
                self.operation = Operation::ReleaseCount { previous };
                self.call[1] = Value::Nil;
                return self.release_count(e);
            }
            Operation::CountText(ref digits) => {
                // Only now is fallback impossible. Keep the numerator alive
                // while dropping the original operands and their wrappers.
                self.cursor = digits.clone();
                self.output = crate::eval::text_value(&self.count.to_string());
                self.operation = Operation::ReleaseCount { previous: None };
                self.call[1] = Value::Nil;
                return self.release_count(e);
            }
            Operation::Length(unit) => integer_from_digits("+", self.output, unit),
        };
        complete(e, self.call, result)
    }

    fn release_count(mut self: Box<Self>, e: &Evaluator) -> Step {
        for _ in 0..DIGIT_BATCH {
            // Retain the next cell before dropping this one. At a shared
            // suffix, release our reference before inspecting the other
            // operand, which may itself own that suffix.
            if let Value::Pair(cell) = &self.cursor {
                if Rc::strong_count(cell) == 1 {
                    let next = cell.borrow().1.clone();
                    self.cursor = next;
                    continue;
                }
            }
            let previous = match &mut self.operation {
                Operation::BuildSum { previous, .. } | Operation::ReleaseCount { previous } => previous,
                _ => unreachable!(),
            };
            let Some(first) = previous.take() else { break };
            self.cursor = first;
        }
        if let Operation::BuildSum { unit, .. } = &self.operation {
            // All cells before the final unit must be fresh, even for shared inputs.
            let batch = self.count.min(DIGIT_BATCH);
            let digits = std::iter::repeat_n(Rc::<str>::from("t"), batch).map(Value::Symbol);
            self.output = Value::list(digits, self.output);
            self.count -= batch;
            if self.count != 0 { return Step::ListWalk(self); }
            return complete(e, self.call, integer_from_digits("+", self.output, unit.clone()));
        }
        if matches!(self.operation, Operation::ReleaseCount { previous: Some(_) })
            || matches!(&self.cursor, Value::Pair(cell) if Rc::strong_count(cell) == 1)
        {
            return Step::ListWalk(self);
        }
        complete(e, self.call, self.output)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_symbol_checks_live_helpers_and_returns_improper_input_to_bel() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let binding = |e: &mut Evaluator, name: &str| {
            let Value::Pair(cell) = e.public_cell(&symbol(name), &globe).unwrap() else {
                unreachable!()
            };
            cell
        };
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = binding(&mut e, "bel/map").borrow().1.clone();
        let predicate = binding(&mut e, "symbol?").borrow().1.clone();
        let input = Value::list(std::iter::repeat_n(symbol("x"), CHUNK + 1), symbol("dot"));
        call[1] = list([predicate, input]);
        let Some(Step::ListWalk(next)) = start(&mut e, &call, &globe) else {
            panic!("expected a second batch")
        };
        let Step::Call(target, args) = next.advance(&e) else {
            panic!("expected Bel fallback")
        };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
        assert!(identical(&args[1], &call[1]));

        for name in ["type", "=", "bel/map"] {
            let cell = binding(&mut e, name);
            let saved = cell.borrow().1.clone();
            e.runtime_call("xdr", vec![Value::Pair(cell.clone()), symbol("changed")])
                .unwrap();
            assert!(start(&mut e, &call, &globe).is_none(), "{name}");
            e.runtime_call("xdr", vec![Value::Pair(cell), saved])
                .unwrap();
            assert!(start(&mut e, &call, &globe).is_some(), "{name} restored");
        }
    }

    #[test]
    fn scheduled_increment_builds_fresh_digits_and_preserves_fallback() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol("+"), &globe).unwrap() else {
            unreachable!()
        };
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        let number = |digits| integer_from_digits("+", digits, list([symbol("t")]));
        let one = number(list([symbol("t")]));
        let prefix = |tail| Value::list(std::iter::repeat_n(symbol("t"), DIGIT_BATCH), tail);
        let digits = prefix(list([symbol("t")]));
        let input = number(digits.clone());
        call[1] = list([one.clone(), one.clone()]);
        assert!(start(&mut e, &call, &globe).is_none());

        let limit = crate::eval::planner::TREE_INTEGER_LIMIT;
        for (n, reverse) in [(0, false), (1, false), (1, true), (2, false), (2, true),
                             (limit, false), (limit, true), (limit + 1, true)] {
            let short = number(list(std::iter::repeat_n(symbol("t"), n)));
            call[1] = if reverse { list([input.clone(), short]) } else { list([short, input.clone()]) };
            let step = start(&mut e, &call, &globe);
            if !crate::eval::planner::enabled() || n == 0 {
                assert!(step.is_none());
                continue;
            }
            let Some(Step::ListWalk(scan)) = step else { panic!("expected a second scan batch") };
            let scan = if n > limit {
                let Step::ListWalk(second) = scan.advance(&e) else { panic!("expected second operand") };
                second
            } else { scan };
            let Step::ListWalk(build) = scan.advance(&e) else { panic!("expected a second build batch") };
            let Step::Call(target, args) = build.advance(&e) else { panic!("expected result") };
            assert!(identical(&target, &e.globals["mev"]));
            let sum = pair_field(&args[1], true).unwrap();
            let mut tail = signed_whole_digits(&sum, "+").unwrap();
            let expected = DIGIT_BATCH + 1 + n;
            assert_eq!(unary_length(tail.clone(), expected), Some(expected));
            for _ in 0..n {
                tail = pair_field(&tail, false).unwrap();
            }
            assert!(!identical(&tail, &digits));
            for _ in 0..DIGIT_BATCH {
                tail = pair_field(&tail, false).unwrap();
            }
            assert!(identical(&tail, &e.globals["i1"]));
            assert_eq!(unary_length(digits.clone(), DIGIT_BATCH + 1), Some(DIGIT_BATCH + 1));
        }

        if !crate::eval::planner::enabled() { return; }
        call[1] = list([number(prefix(list([symbol("bad")]))), one]);
        let Some(Step::ListWalk(scan)) = start(&mut e, &call, &globe) else {
            panic!("expected a second scan batch")
        };
        let Step::Call(target, args) = scan.advance(&e) else { panic!("expected fallback") };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
        assert!(identical(&args[1], &call[1]));
    }

    #[test]
    fn scheduled_sum_scans_aliases_once_and_keeps_both_operands_for_decline() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol("+"), &globe).unwrap() else {
            unreachable!()
        };
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        let number = |last| {
            let digits = Value::list(std::iter::repeat_n(symbol("t"), DIGIT_BATCH), list([last]));
            integer_from_digits("+", digits, list([symbol("t")]))
        };
        let input = number(symbol("t"));
        let bad = number(symbol("bad"));
        // One validation yield per operand, a yield between distinct
        // operands, and two build yields only after successful validation.
        for (left, right, valid, expected_yields) in [
            (input.clone(), input.clone(), true, 3),
            (input.clone(), number(symbol("t")), true, 5),
            (input.clone(), bad.clone(), false, 3),
            (bad.clone(), bad, false, 1),
        ] {
            call[1] = list([left, right]);
            let step = start(&mut e, &call, &globe);
            if !crate::eval::planner::enabled() {
                assert!(step.is_none());
                continue;
            }
            let mut step = step.unwrap();
            let mut yields = 0;
            while let Step::ListWalk(walk) = step {
                yields += 1;
                assert!(yields <= 5);
                step = walk.advance(&e);
            }
            let Step::Call(target, args) = step else { panic!("expected continuation") };
            assert_eq!(yields, expected_yields);
            if valid {
                assert!(identical(&target, &e.globals["mev"]));
                let sum = pair_field(&args[1], true).unwrap();
                assert_eq!(whole_length(&sum, usize::MAX), Some(2 * (DIGIT_BATCH + 1)));
                assert_eq!(whole_length(&input, usize::MAX), Some(DIGIT_BATCH + 1));
            } else {
                assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
                assert!(identical(&args[1], &call[1]));
            }
        }
    }

    #[test]
    fn scheduled_order_validates_both_counts_before_releasing_either() {
        for op in ["<=", ">=", "<", ">"] {
            check_scheduled_order(op);
        }
    }

    fn check_scheduled_order(op: &str) {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol(op), &globe).unwrap() else {
            unreachable!()
        };
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        let number = |n, tail| {
            let digits = Value::list(std::iter::repeat_n(symbol("t"), n), tail);
            integer_from_digits("+", digits, list([symbol("t")]))
        };
        let compact = |text: &str| list([
            symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
            list([symbol("foreign-integer"), crate::eval::text_value(text)]),
        ]);
        let a = number(DIGIT_BATCH, Value::Nil);
        let b = number(DIGIT_BATCH + 1, Value::Nil);
        for text in ["-1", "01", "1x", "18446744073709551616"] {
            call[1] = list([b.clone(), compact(text)]);
            assert!(start(&mut e, &call, &globe).is_none());
        }
        let limit = compact(&(DIGIT_BATCH + 1).to_string());
        let short = number(crate::eval::planner::TREE_INTEGER_LIMIT, Value::Nil);
        call[1] = list([short.clone(), number(1, Value::Nil)]);
        assert!(start(&mut e, &call, &globe).is_none());
        let malformed = number(DIGIT_BATCH, list([symbol("bad")]));
        // The last digit of the first batch is the cycle checkpoint.
        let tail = list([symbol("t")]);
        let Value::Pair(last) = &tail else { unreachable!() };
        last.borrow_mut().1 = tail.clone();
        let cyclic = number(DIGIT_BATCH - 1, tail.clone());
        for (left, right, expected) in [
            (b.clone(), b.clone(), Some(true)),
            (malformed.clone(), malformed, None),
            (cyclic.clone(), cyclic, None),
            (b.clone(), short.clone(), Some(false)),
            (short.clone(), b.clone(), Some(true)),
            (number(0, Value::Nil), b.clone(), Some(true)),
            (b.clone(), number(0, Value::Nil), Some(false)),
            (number(DIGIT_BATCH, list([symbol("bad")])), short.clone(), None),
            (short, number(DIGIT_BATCH, symbol("dot")), None),
            (b.clone(), limit.clone(), Some(true)),
            (limit.clone(), b.clone(), Some(true)),
            (b.clone(), compact("0"), Some(false)),
            (compact("0"), b.clone(), Some(true)),
            (number(DIGIT_BATCH, list([symbol("bad")])), limit.clone(), None),
            (limit, number(DIGIT_BATCH, symbol("dot")), None),
            (a.clone(), a.clone(), Some(true)),
            (a.clone(), b.clone(), Some(true)),
            (b.clone(), a.clone(), Some(false)),
            (a.clone(), number(DIGIT_BATCH, list([symbol("bad")])), None),
            (number(DIGIT_BATCH, symbol("dot")), b.clone(), None),
        ] {
            let shared = identical(&left, &right);
            let second_batch = identical(&left, &b);
            // Reuse the ascending <= cases. For strict comparisons, swap
            // the operands and invert the expected answer (a > b iff !(a <= b)).
            let expected = expected.map(|answer| if matches!(op, "<" | ">") { !answer } else { answer });
            call[1] = if matches!(op, ">=" | "<") { list([right, left]) } else { list([left, right]) };
            let step = start(&mut e, &call, &globe);
            if !crate::eval::planner::enabled() {
                assert!(step.is_none());
                continue;
            }
            let mut step = step.unwrap();
            let mut yields = 0;
            while let Step::ListWalk(walk) = step {
                yields += 1;
                assert!(yields <= 2);
                step = walk.advance(&e);
            }
            let Step::Call(target, args) = step else { panic!("expected continuation") };
            if let Some(answer) = expected {
                if shared {
                    assert_eq!(yields, usize::from(second_batch), "scan shared digits only once");
                } else {
                    assert!(yields > 0);
                }
                assert!(identical(&target, &e.globals["mev"]));
                assert!(identical(&pair_field(&args[1], true).unwrap(), &Value::truth(answer)));
            } else {
                assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
                assert!(identical(&args[0], &call[0]));
                assert!(identical(&args[1], &call[1]));
            }
        }
        last.borrow_mut().1 = Value::Nil;
        assert_eq!(whole_length(&b, usize::MAX), Some(DIGIT_BATCH + 1));
    }

    #[test]
    fn scheduled_count_text_checks_short_digits_on_every_call() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol("rbel/integer/to-text"), &globe).unwrap() else {
            unreachable!()
        };
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        for n in [0, 1, 512, 513] {
            let digits = list(std::iter::repeat_n(symbol("t"), n));
            call[1] = list([integer_from_digits("+", digits.clone(), list([symbol("t")]))]);
            let step = start(&mut e, &call, &globe);
            if !crate::eval::planner::enabled() {
                assert!(step.is_none());
                continue;
            }
            let Some(Step::Call(target, args)) = step else { panic!("expected immediate result") };
            assert!(identical(&target, &e.globals["mev"]));
            crate::assert_value(&pair_field(&args[1], true).unwrap(), &format!(r#""{n}""#));
            if let Value::Pair(first) = digits {
                first.borrow_mut().0 = symbol("bad");
                let Some(Step::Call(target, args)) = start(&mut e, &call, &globe) else {
                    panic!("expected fallback after editing a digit")
                };
                assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
                assert!(identical(&args[1], &call[1]));
            }
        }
    }

    #[test]
    fn count_text_releases_only_the_owned_prefix_in_batches() {
        if !crate::eval::planner::enabled() || std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return;
        }
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol("rbel/integer/to-text"), &globe).unwrap() else {
            unreachable!()
        };
        let batch = DIGIT_BATCH;
        let prepend = |tail| Value::list(std::iter::repeat_n(symbol("t"), batch), tail);
        let weak = |value: &Value| {
            let Value::Pair(cell) = value else { unreachable!() };
            Rc::downgrade(cell)
        };
        let shared = prepend(Value::Nil);
        let second = prepend(shared.clone());
        let middle = weak(&second);
        let digits = prepend(second);
        let first = weak(&digits);
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        call[1] = list([integer_from_digits("+", digits, list([symbol("t")]))]);
        let Some(Step::ListWalk(scan)) = start(&mut e, &call, &globe) else {
            panic!("expected a second scan batch")
        };
        drop(call);
        let Step::ListWalk(scan) = scan.advance(&e) else { panic!("expected the final scan batch") };
        assert!(first.upgrade().is_some(), "fallback still needs the original operand");
        let Step::ListWalk(cleanup) = scan.advance(&e) else { panic!("expected cleanup to yield") };
        assert!(first.upgrade().is_none());
        assert!(middle.upgrade().is_some());
        let Step::Call(target, _) = cleanup.advance(&e) else { panic!("walked a shared suffix") };
        assert!(identical(&target, &e.globals["mev"]));
        assert!(middle.upgrade().is_none());
        assert_eq!(unary_length(shared, batch), Some(batch));
    }

    fn compact_count(text: &str) -> Value {
        list([
            symbol("lit"),
            symbol("num"),
            symbol("foreign"),
            symbol("integer"),
            list([symbol("foreign-integer"), crate::eval::text_value(text)]),
        ])
    }

    fn take_call() -> (Evaluator, Value, [Value; 6]) {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol("bel/first"), &globe).unwrap() else {
            unreachable!()
        };
        let mut call = std::array::from_fn(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        (e, globe, call)
    }

    fn take_result(e: &Evaluator, step: Step) -> Value {
        let Step::Call(target, args) = step else {
            panic!("expected a completed prefix")
        };
        assert!(identical(&target, &e.globals["mev"]));
        let Value::Pair(results) = &args[1] else {
            panic!("missing result")
        };
        let result = results.borrow().0.clone();
        result
    }

    #[test]
    fn take_with_a_compact_count_copies_batches_and_shares_elements() {
        let (mut e, globe, mut call) = take_call();
        let tokens = [list([symbol("a")]), list([symbol("b")])];
        for (len, n) in [
            (0usize, 2048),
            (3, 2048),
            (1, 0),
            (511, 256),
            (511, 257),
            (1001, 999),
            (1001, 1000),
            (8192, 2048),
            (4096, 4096),
        ] {
            let input = Value::list((0..len).map(|i| tokens[i % 2].clone()), Value::Nil);
            call[1] = list([compact_count(&n.to_string()), input.clone()]);
            let mut step = start(&mut e, &call, &globe).expect("expected a compact count");
            for _ in 1..len.min(n).div_ceil(CHUNK) {
                let Step::ListWalk(next) = step else {
                    panic!("missing batch")
                };
                step = next.advance(&e);
            }
            let result = take_result(&e, step);
            if len.min(n) > 0 {
                assert!(!identical(&result, &input));
            }
            let items = crate::eval::proper_list(result).unwrap();
            assert_eq!(items.len(), len.min(n));
            for (item, token) in items.iter().zip(tokens.iter().cycle()) {
                assert!(identical(item, token));
            }
        }
    }

    #[test]
    fn take_with_a_compact_count_only_checks_the_requested_prefix() {
        let (mut e, globe, mut call) = take_call();
        let input = Value::list(std::iter::repeat_n(symbol("x"), CHUNK), symbol("dot"));
        call[1] = list([compact_count("2048"), input.clone()]);
        let Some(Step::ListWalk(next)) = start(&mut e, &call, &globe) else {
            panic!("missing batch")
        };
        let Step::Call(target, args) = next.advance(&e) else {
            panic!("expected Bel fallback")
        };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
        assert_eq!(args.len(), call.len());
        for (actual, original) in args.iter().zip(&call) {
            assert!(identical(actual, original));
        }

        call[1] = list([compact_count("256"), input]);
        let step = start(&mut e, &call, &globe).unwrap();
        assert_eq!(
            crate::eval::proper_list(take_result(&e, step))
                .unwrap()
                .len(),
            CHUNK
        );

        let cycle = list([symbol("x")]);
        let Value::Pair(cell) = &cycle else {
            unreachable!()
        };
        cell.borrow_mut().1 = cycle.clone();
        call[1] = list([compact_count("257"), cycle.clone()]);
        let Some(Step::ListWalk(next)) = start(&mut e, &call, &globe) else {
            panic!("missing batch")
        };
        let result = take_result(&e, next.advance(&e));
        cell.borrow_mut().1 = Value::Nil;
        assert_eq!(crate::eval::proper_list(result).unwrap().len(), CHUNK + 1);
    }

    #[test]
    fn take_checks_compact_counts_and_live_integer_dependencies() {
        let (mut e, globe, mut call) = take_call();
        for text in ["-1", "4097", "0001", "20480", "204a", "-0", ""] {
            call[1] = list([compact_count(text), Value::Nil]);
            assert!(start(&mut e, &call, &globe).is_none(), "{text}");
        }
        let count = compact_count("2048");
        call[1] = list([count.clone(), list([symbol("item")])]);
        assert!(start(&mut e, &call, &globe).is_some());
        let [_, _, _, _, descriptor] = fixed_fields(&count).unwrap();
        let [_, text] = fixed_fields(&descriptor).unwrap();
        e.runtime_call("xar", vec![text.clone(), Value::Character('0')])
            .unwrap();
        assert!(start(&mut e, &call, &globe).is_none());
        e.runtime_call("xar", vec![text, Value::Character('2')])
            .unwrap();
        assert!(start(&mut e, &call, &globe).is_some());

        for name in [
            "=",
            "-",
            "bel/whole",
            "bel/first",
            "bel/int",
            "rbel/integer/reference-whole",
            "rbel/integer/reference-subtract",
            "rbel/integer/public-int",
        ] {
            let cell = e.public_cell(&symbol(name), &globe).unwrap();
            let Value::Pair(pair) = &cell else {
                unreachable!()
            };
            let saved = pair.borrow().1.clone();
            e.runtime_call("xdr", vec![cell.clone(), symbol("changed")])
                .unwrap();
            assert!(start(&mut e, &call, &globe).is_none(), "{name} rebound");
            e.runtime_call("xdr", vec![cell, saved]).unwrap();
            assert!(start(&mut e, &call, &globe).is_some(), "{name} restored");
        }
    }

    #[test]
    fn take_declines_a_late_invalid_digit_even_with_no_items() {
        let mut e = Evaluator::for_stdin_document().unwrap();
        let globe = e.globals["globe"].clone();
        let Value::Pair(cell) = e.public_cell(&symbol("bel/first"), &globe).unwrap() else {
            unreachable!()
        };
        let digits = Value::list(
            std::iter::repeat_n(symbol("t"), CHUNK),
            list([symbol("bad")]),
        );
        let count = integer_from_digits("+", digits, list([symbol("t")]));
        let mut call = std::array::from_fn::<_, 6, _>(|_| Value::Nil);
        call[0] = cell.borrow().1.clone();
        call[1] = list([count, Value::Nil]);
        let Some(Step::ListWalk(next)) = start(&mut e, &call, &globe) else {
            panic!("expected a second digit batch")
        };
        let Step::Call(target, args) = next.advance(&e) else {
            panic!("expected Bel fallback")
        };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
        assert!(identical(&args[1], &call[1]));
    }

    #[test]
    fn snoc_returns_the_original_call_to_bel_after_a_late_improper_tail() {
        let e = Evaluator::for_stdin_document().unwrap();
        let prefix = Value::list(std::iter::repeat_n(symbol("x"), CHUNK + 1), symbol("dot"));
        let item = symbol("end");
        let mut call = std::array::from_fn(|_| list([symbol("frame")]));
        call[1] = list([prefix.clone(), item.clone()]);
        let walk = Box::new(Walk {
            operation: Operation::Snoc {
                item,
                last: Value::Nil,
            },
            cursor: prefix,
            output: Value::Nil,
            count: 0,
            checkpoint: Default::default(),
            call: call.clone(),
        });
        let Step::ListWalk(next) = walk.advance(&e) else {
            panic!("expected a second batch")
        };
        let Step::Call(target, args) = next.advance(&e) else {
            panic!("expected Bel fallback")
        };
        assert!(identical(&target, &e.globals["rbel/builtin-applylit"]));
        assert_eq!(args.len(), call.len());
        assert!(args.iter().zip(&call).all(|(a, b)| identical(a, b)));
    }

    #[test]
    fn append_retry_requires_an_unchanged_suffix() {
        let e = Evaluator::for_stdin_document().unwrap();
        let Value::Closure(target) = &e.globals["append"] else {
            unreachable!()
        };
        for edit in [false, true] {
            let prefix = list(std::iter::repeat_n(symbol("x"), 2049));
            let suffix = cdr(&prefix).unwrap();
            let mut retry = None;
            let mut step = Append::start(target, &prefix, &Value::Nil, &mut retry);
            while let Some(Step::Append(copy)) = step {
                step = copy.advance(&mut retry).ok();
            }
            assert!(step.is_none() && retry.is_some());
            if edit {
                let Value::Pair(cell) = &suffix else {
                    unreachable!()
                };
                cell.borrow_mut().0 = symbol("changed");
            }
            let tail = list([symbol("tail")]);
            let mut step = Append::start(target, &suffix, &tail, &mut retry);
            assert_eq!(matches!(step, Some(Step::Append(_))), edit);
            while let Some(Step::Append(copy)) = step {
                step = copy.advance(&mut retry).ok();
            }
            let Some(Step::Done(mut result)) = step else {
                panic!("append did not finish")
            };
            assert!(!identical(&result, &suffix));
            assert!(named(
                &car(&result).unwrap(),
                if edit { "changed" } else { "x" }
            ));
            for _ in 0..2048 {
                result = cdr(&result).unwrap();
            }
            assert!(identical(&result, &tail));
        }
    }
}
