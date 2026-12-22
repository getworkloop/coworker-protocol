//! Plan one private scalar across every tail call in a pure loop.
//! The evaluator supplies only verified literal additions or unchanged slots.
use super::super::Value;

#[derive(Clone, Copy)]
pub(crate) enum CounterStep {
    Keep,
    Add(usize),
}

#[derive(Default)]
pub(crate) struct CounterPlan {
    pub increments: Vec<Value>,
    pub conditional: bool,
}

impl CounterPlan {
    pub(crate) fn step(&mut self, increment: Option<Value>) -> Option<CounterStep> {
        if let Some(amount) = increment {
            let index = self.increments.len();
            self.increments.push(amount);
            return Some(CounterStep::Add(index));
        }
        // Unconditional addition already runs in baseline builds. Only the
        // planner combines it with branches that pass the counter through.
        if !cfg!(rbel_startup_images) || !super::enabled() {
            return None;
        }
        self.conditional = true;
        Some(CounterStep::Keep)
    }

    pub(crate) fn select(&self, direct: bool) -> bool {
        // A parameter that never changes saves no arithmetic. Limit the
        // conditional strategy to loops with a direct slot implementation.
        !self.increments.is_empty() && (!self.conditional || direct)
    }
}
