//! Scratch-only admission counts. No clocks and no admission changes.
use std::{cell::RefCell, collections::{BTreeMap, BTreeSet, HashMap}, rc::Rc};
use super::{eval::identical, Value};

struct Context { id: usize, globe: Value, fuel: Value }
struct ContextData { outcome: &'static str, decisions: BTreeMap<&'static str, u64> }
struct Decision {
    context: usize, epoch: u64, reason: &'static str,
    input_root: Option<usize>, current_root: Option<usize>, cached_root: Option<usize>,
    cached_epoch: Option<u64>, cached_extent: Option<usize>, actual_extent: Option<usize>,
    hit_position: Option<usize>,
}
struct Build { epoch: u64, root: Option<usize>, context: Option<usize>, extent: Option<usize>, success: bool }
struct Phase {
    name: &'static str, valid: bool, active: Vec<Context>, contexts: Vec<ContextData>,
    actual_fuels: Vec<Value>, roots: Vec<Value>, root_ids: HashMap<usize, usize>, epochs: BTreeSet<u64>,
    decisions: Vec<Decision>, builds: Vec<Build>, other_entry_calls: u64, other_fuel_calls: u64,
}
thread_local! {
    static ACTIVE: RefCell<Option<Phase>> = const { RefCell::new(None) };
    static ENTER: RefCell<u64> = const { RefCell::new(0) };
}
fn root_id(phase: &mut Phase, root: &Value) -> Option<usize> {
    let Value::Pair(pair) = root else { return None };
    let address = Rc::as_ptr(pair) as usize;
    if let Some(id) = phase.root_ids.get(&address) { return Some(*id); }
    let id = phase.roots.len();
    phase.roots.push(root.clone()); // Prevent address reuse until the report.
    phase.root_ids.insert(address, id);
    Some(id)
}
pub(crate) fn begin() {
    let number = ENTER.with(|n| { *n.borrow_mut() += 1; *n.borrow() });
    let name = match number { 2 => "examine_bell", 3 => "leave_crypt", _ => return };
    ACTIVE.with(|slot| *slot.borrow_mut() = Some(Phase {
        name, valid: true, active: Vec::new(), contexts: Vec::new(), actual_fuels: Vec::new(), roots: Vec::new(),
        root_ids: HashMap::new(), epochs: BTreeSet::new(), decisions: Vec::new(),
        builds: Vec::new(), other_entry_calls: 0, other_fuel_calls: 0,
    }));
}
pub(crate) struct RegionScope { id: Option<usize> }
impl RegionScope {
    pub(crate) fn enter(globe: Value, fuel: Value) -> Self {
        let id = ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let phase = borrowed.as_mut()?;
            let id = phase.contexts.len();
            phase.contexts.push(ContextData { outcome: "open", decisions: BTreeMap::new() });
            phase.active.push(Context { id, globe, fuel });
            Some(id)
        });
        Self { id }
    }
    pub(crate) fn finish(&self, result: &std::result::Result<Value, String>) {
        let Some(id) = self.id else { return };
        ACTIVE.with(|slot| if let Some(phase) = slot.borrow_mut().as_mut() {
            phase.contexts[id].outcome = match result {
                Ok(Value::Pair(_)) => "lowered", Ok(Value::Nil) => "nil",
                Ok(_) => "other_value", Err(_) => "error",
            };
        });
    }
}
impl Drop for RegionScope {
    fn drop(&mut self) {
        let Some(id) = self.id else { return };
        ACTIVE.with(|slot| if let Some(phase) = slot.borrow_mut().as_mut() {
            if phase.active.pop().map(|c| c.id) != Some(id) { phase.valid = false; }
        });
    }
}
pub(crate) struct FuelScope { active: bool }
impl FuelScope {
    pub(crate) fn enter(fuel: &Value) -> Self {
        let active = ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let Some(phase) = borrowed.as_mut() else { return false };
            if phase.active.is_empty() { return false; }
            phase.actual_fuels.push(fuel.clone());
            true
        });
        Self { active }
    }
}
impl Drop for FuelScope {
    fn drop(&mut self) {
        if !self.active { return; }
        ACTIVE.with(|slot| if let Some(phase) = slot.borrow_mut().as_mut() {
            if phase.actual_fuels.pop().is_none() { phase.valid = false; }
        });
    }
}

// Called only by the original optional prelude after its shared-fuel identity
// guard. Context fuel is retained from that same PUBLIC_LOOKUP_FUEL object.
pub(crate) fn decision(reason: &'static str, epoch: u64, entries: &Value,
    current: Option<&Value>, cached: Option<(u64, &Value, usize)>,
    position: Option<usize>, actual_extent_known: bool) {
    ACTIVE.with(|slot| {
        let mut borrowed = slot.borrow_mut();
        let Some(phase) = borrowed.as_mut() else { return };
        let Some(context) = phase.active.last() else { return };
        if phase.actual_fuels.last().is_none_or(|fuel| !identical(fuel, &context.fuel)) {
            phase.other_fuel_calls += 1;
            return;
        }
        if !identical(entries, &context.globe) {
            phase.other_entry_calls += 1;
            return;
        }
        let context = context.id;
        phase.epochs.insert(epoch);
        let input_root = root_id(phase, entries);
        let current_root = current.and_then(|root| root_id(phase, root));
        let cached_root = cached.and_then(|(_, root, _)| root_id(phase, root));
        *phase.contexts[context].decisions.entry(reason).or_default() += 1;
        phase.decisions.push(Decision {
            context, epoch, reason, input_root, current_root, cached_root,
            cached_epoch: cached.map(|(epoch, _, _)| epoch),
            cached_extent: cached.map(|(_, _, extent)| extent),
            actual_extent: actual_extent_known.then(|| cached.unwrap().2), hit_position: position,
        });
    });
}
pub(crate) struct IndexBuild { event: Option<Build> }
impl IndexBuild {
    pub(crate) fn start(root: &Value, epoch: u64) -> Self {
        let event = ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let phase = borrowed.as_mut()?;
            phase.epochs.insert(epoch);
            let root = root_id(phase, root);
            Some(Build { epoch, root, context: phase.active.last().map(|c| c.id), extent: None, success: false })
        });
        Self { event }
    }
    pub(crate) fn finish(mut self, extent: usize) {
        if let Some(event) = &mut self.event { event.success = true; event.extent = Some(extent); }
    }
}
impl Drop for IndexBuild {
    fn drop(&mut self) {
        let Some(event) = self.event.take() else { return };
        ACTIVE.with(|slot| if let Some(phase) = slot.borrow_mut().as_mut() { phase.builds.push(event); });
    }
}
fn optional<T: std::fmt::Display>(value: Option<T>) -> String { value.map_or_else(|| "null".into(), |n| n.to_string()) }
pub(crate) fn finish() -> Option<String> {
    ACTIVE.with(|slot| slot.borrow_mut().take().map(|phase| {
        let contexts = phase.contexts.iter().enumerate().map(|(id, c)| {
            let counts = c.decisions.iter().map(|(reason, n)| format!("\"{}\":{}", reason, n)).collect::<Vec<_>>().join(",");
            format!("{{\"id\":{},\"outcome\":\"{}\",\"decisions\":{{{}}}}}", id, c.outcome, counts)
        }).collect::<Vec<_>>().join(",");
        let decisions = phase.decisions.iter().map(|d| format!("{{\"context\":{},\"epoch\":{},\"reason\":\"{}\",\"input_root\":{},\"current_root\":{},\"cached_root\":{},\"cached_epoch\":{},\"cached_extent\":{},\"actual_extent\":{},\"hit_position\":{}}}",
            d.context, d.epoch, d.reason, optional(d.input_root), optional(d.current_root), optional(d.cached_root), optional(d.cached_epoch), optional(d.cached_extent), optional(d.actual_extent), optional(d.hit_position))).collect::<Vec<_>>().join(",");
        let builds = phase.builds.iter().map(|b| format!("{{\"epoch\":{},\"root\":{},\"context\":{},\"validated_extent\":{},\"success\":{}}}", b.epoch, optional(b.root), optional(b.context), optional(b.extent), b.success)).collect::<Vec<_>>().join(",");
        let epochs = phase.epochs.iter().map(u64::to_string).collect::<Vec<_>>().join(",");
        format!("RBEL_INDEX_ADMISSION_V1 {{\"phase\":\"{}\",\"nesting_valid\":{},\"open_spans\":{},\"root_count\":{},\"open_fuel_scopes\":{},\"relevant_epochs\":[{}],\"other_entries_shared_fuel_calls\":{},\"guarded_call_context_fuel_mismatches\":{},\"contexts\":[{}],\"decisions\":[{}],\"ordinary_builds\":[{}]}}",
            phase.name, phase.valid, phase.active.len(), phase.roots.len(), phase.actual_fuels.len(), epochs, phase.other_entry_calls, phase.other_fuel_calls, contexts, decisions, builds)
    }))
}
