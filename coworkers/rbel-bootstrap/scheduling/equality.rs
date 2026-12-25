//! Incremental flat-list case of the tagged binary equality primitive.
use super::*;

const CHUNK: usize = 256;

pub(super) struct Scan {
    operands: Value,
    left: Value,
    right: Value,
    count: usize,
    checkpoint: std::rc::Weak<Pair>,
}

pub(super) fn begin(e: &Evaluator, operands: &Value) -> Option<Step> {
    let [left @ Value::Pair(_), right @ Value::Pair(_)] = fields(operands)? else {
        return None;
    };
    Scan {
        operands: operands.clone(),
        left,
        right,
        count: 0,
        checkpoint: Default::default(),
    }
    .advance(e)
}

fn done(equal: bool) -> Step {
    Step::Done(entry(symbol("t"), Value::truth(equal)))
}

impl Scan {
    pub(super) fn resume(self: Box<Self>, e: &mut Evaluator) -> Result<Step> {
        let operands = self.operands.clone();
        if let Some(step) = self.advance(e) {
            return Ok(step);
        }
        // Replay only the comparison, never the operand expressions.
        Primitive::PrimitiveResult
            .call(e, &[Value::Primitive(Primitive::CompactEqual), operands])
            .map(Step::Done)
    }

    fn advance(mut self, e: &Evaluator) -> Option<Step> {
        if !e.trusted_bundled_dependencies_current() {
            return None;
        }
        for _ in 0..CHUNK {
            let (Value::Pair(a), Value::Pair(b)) = (&self.left, &self.right) else {
                break;
            };
            // Even identical tails may be cyclic. If both spines continue
            // forever the left one must repeat, so one checkpoint suffices.
            if Rc::as_ptr(a) == self.checkpoint.as_ptr() {
                return None;
            }
            self.count += 1;
            if self.count.is_power_of_two() {
                self.checkpoint = Rc::downgrade(a);
            }
            let next = {
                let (x, y) = (a.borrow(), b.borrow());
                // Every suffix is a possible compact numeric descriptor.
                // Leave those and nested comparisons to the full primitive.
                if compact_named(&x.0, "lit")
                    || compact_named(&y.0, "lit")
                    || !equality_atom(&x.0)
                    || !equality_atom(&y.0)
                {
                    return None;
                }
                if !identical(&x.0, &y.0) {
                    return Some(done(false));
                }
                (x.1.clone(), y.1.clone())
            };
            (self.left, self.right) = next;
        }
        match (&self.left, &self.right) {
            (Value::Pair(_), Value::Pair(_)) => Some(Step::FlatEqual(Box::new(self))),
            (a, b) if equality_atom(a) && equality_atom(b) => Some(done(identical(a, b))),
            (Value::Pair(cell), atom) | (atom, Value::Pair(cell))
                if equality_atom(atom) && !compact_named(&cell.borrow().0, "lit") =>
            {
                Some(done(false))
            }
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flat_equality_defers_repeated_cells_and_possible_number_descriptors() {
        let e = Evaluator::for_stdin_document().unwrap();
        let cycle = list([symbol("x")]);
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        let result = begin(&e, &list([cycle.clone(), cycle.clone()]));
        cell.borrow_mut().1 = Value::Nil;
        assert!(result.is_none());
        let descriptor = list([symbol("lit"), symbol("num")]);
        assert!(begin(&e, &list([descriptor.clone(), descriptor])).is_none());
    }
}
