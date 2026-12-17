//! Scratch-only generated lookup counts. No clocks and no per-node aggregation.
use std::{cell::RefCell, collections::BTreeMap};
use super::{eval::identical, Value};
type Result<T> = std::result::Result<T, String>;

#[derive(Default)]
struct Summary {
    calls: u64, nodes: u64, hits: u64, misses: u64, budget_errors: u64,
    other_errors: u64, max_nodes: u64,
    bins: BTreeMap<&'static str, u64>, hit_positions: BTreeMap<u64, u64>,
}
#[derive(Default)]
struct ScopeData { outcome: &'static str, categories: BTreeMap<&'static str, Summary> }
struct Context { id: usize, globe: Value, fuel: Value }
#[derive(Default)]
struct Phase { scopes: Vec<ScopeData>, active: Vec<Context>, valid: bool }
thread_local! { static ACTIVE: RefCell<Option<Phase>> = const { RefCell::new(None) }; }

pub(crate) fn begin() { ACTIVE.with(|slot| *slot.borrow_mut() = Some(Phase { valid: true, ..Phase::default() })); }
pub(crate) struct RegionScope { id: Option<usize> }
impl RegionScope {
    pub(crate) fn enter(globe: Value, fuel: Value) -> Self {
        let id = ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let phase = borrowed.as_mut()?;
            let id = phase.scopes.len();
            phase.scopes.push(ScopeData { outcome: "open", ..ScopeData::default() });
            phase.active.push(Context { id, globe, fuel });
            Some(id)
        });
        Self { id }
    }
    pub(crate) fn finish(&self, result: &Result<Value>) {
        let Some(id) = self.id else { return };
        ACTIVE.with(|slot| {
            if let Some(phase) = slot.borrow_mut().as_mut() {
                phase.scopes[id].outcome = match result {
                    Ok(Value::Pair(_)) => "lowered", Ok(Value::Nil) => "nil",
                    Ok(_) => "other_value", Err(_) => "error",
                };
            }
        });
    }
}
impl Drop for RegionScope {
    fn drop(&mut self) {
        let Some(id) = self.id else { return };
        ACTIVE.with(|slot| {
            if let Some(phase) = slot.borrow_mut().as_mut() {
                if phase.active.pop().map(|context| context.id) != Some(id) { phase.valid = false; }
            }
        });
    }
}

pub(crate) struct Lookup {
    context: Option<(usize, &'static str)>,
    pub(crate) nodes: u64,
    pub(crate) hit: bool,
    pub(crate) budget: bool,
}
impl Lookup {
    pub(crate) fn begin(entries: &Value, fuel: &Value) -> Self {
        let context = ACTIVE.with(|slot| {
            let borrowed = slot.borrow();
            let context = borrowed.as_ref()?.active.last()?;
            let same_globe = identical(entries, &context.globe);
            let same_fuel = identical(fuel, &context.fuel);
            let category = match (same_globe, same_fuel) {
                (true, true) => "exact_globe_shared_fuel",
                (true, false) => "exact_globe_other_fuel",
                (false, true) => "other_entries_shared_fuel",
                (false, false) => "other_entries_other_fuel",
            };
            Some((context.id, category))
        });
        Self { context, nodes: 0, hit: false, budget: false }
    }
    // Called once when the unchanged generated lookup returns its existing Result.
    pub(crate) fn finish(self, result: &Result<Value>) {
        let Some((id, category)) = self.context else { return };
        ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let Some(phase) = borrowed.as_mut() else { return };
            let summary = phase.scopes[id].categories.entry(category).or_default();
            summary.calls += 1; summary.nodes += self.nodes;
            summary.max_nodes = summary.max_nodes.max(self.nodes);
            let bin = match self.nodes {
                0 => "0", 1 => "1", 2..=8 => "2-8", 9..=32 => "9-32",
                33..=128 => "33-128", 129..=512 => "129-512", _ => "over-512",
            };
            *summary.bins.entry(bin).or_default() += 1;
            match result {
                Ok(_) if self.hit => {
                    summary.hits += 1;
                    *summary.hit_positions.entry(self.nodes).or_default() += 1;
                }
                Ok(_) => summary.misses += 1,
                Err(_) if self.budget => summary.budget_errors += 1,
                Err(_) => summary.other_errors += 1,
            }
        });
    }
}
fn summary_json(summary: &Summary) -> String {
    let bins = summary.bins.iter().map(|(key, n)| format!("\"{}\":{}", key, n)).collect::<Vec<_>>().join(",");
    let positions = summary.hit_positions.iter().map(|(key, n)| format!("\"{}\":{}", key, n)).collect::<Vec<_>>().join(",");
    format!("{{\"calls\":{},\"nodes\":{},\"hits\":{},\"misses\":{},\"budget_errors\":{},\"other_errors\":{},\"max_nodes\":{},\"bins\":{{{}}},\"hit_positions\":{{{}}}}}",
        summary.calls, summary.nodes, summary.hits, summary.misses, summary.budget_errors,
        summary.other_errors, summary.max_nodes, bins, positions)
}
pub(crate) fn finish() -> String {
    ACTIVE.with(|slot| match slot.borrow_mut().take() {
        None => "null".into(),
        Some(phase) => {
            let scopes = phase.scopes.iter().enumerate().map(|(id, scope)| {
                let categories = scope.categories.iter().map(|(name, summary)|
                    format!("\"{}\":{}", name, summary_json(summary))).collect::<Vec<_>>().join(",");
                format!("{{\"id\":{},\"outcome\":\"{}\",\"categories\":{{{}}}}}", id, scope.outcome, categories)
            }).collect::<Vec<_>>().join(",");
            format!("{{\"valid\":{},\"open_scopes\":{},\"scopes\":[{}]}}", phase.valid, phase.active.len(), scopes)
        }
    })
}
