//! Disposable coarse wall-interval tracing; no primitive/VM-step clocks.
use std::{cell::RefCell, collections::BTreeMap, time::Instant};

struct Event {
    parent: Option<usize>,
    preparation: usize,
    label: &'static str,
    start_ns: u64,
    end_ns: Option<u64>,
    outcome: &'static str,
}
struct Phase {
    origin: Instant,
    name: &'static str,
    events: Vec<Event>,
    active: Vec<usize>,
    counts: BTreeMap<&'static str, u64>,
    nesting_valid: bool,
}
thread_local! {
    static ACTIVE: RefCell<Option<Phase>> = const { RefCell::new(None) };
    static ENTER: RefCell<u64> = const { RefCell::new(0) };
}

pub(crate) fn begin() {
    let number = ENTER.with(|n| { *n.borrow_mut() += 1; *n.borrow() });
    let name = match number { 2 => "examine_bell", 3 => "leave_crypt", _ => return };
    ACTIVE.with(|slot| *slot.borrow_mut() = Some(Phase {
        origin: Instant::now(), name, events: Vec::new(), active: Vec::new(),
        counts: BTreeMap::new(), nesting_valid: true,
    }));
}

pub(crate) fn count(label: &'static str) {
    ACTIVE.with(|slot| {
        if let Some(phase) = slot.borrow_mut().as_mut() {
            *phase.counts.entry(label).or_default() += 1;
        }
    });
}

pub(crate) struct Span {
    id: Option<usize>,
    outcome: &'static str,
}
impl Span {
    fn start(label: &'static str, preparation: Option<usize>) -> Self {
        let id = ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let phase = borrowed.as_mut()?;
            let id = phase.events.len();
            phase.events.push(Event {
                parent: phase.active.last().copied(), preparation: preparation.unwrap_or(id),
                label, start_ns: phase.origin.elapsed().as_nanos() as u64,
                end_ns: None, outcome: "open",
            });
            phase.active.push(id);
            Some(id)
        });
        Self { id, outcome: "early_return_or_decline" }
    }
    // Attach a substage to the true active preparation root, retaining the
    // currently active stage as temporal parent. Never create a new body root.
    pub(crate) fn current_stage(label: &'static str) -> Self {
        let preparation = ACTIVE.with(|slot| {
            let borrowed = slot.borrow();
            let phase = borrowed.as_ref()?;
            let active = *phase.active.last()?;
            Some(phase.events[active].preparation)
        });
        match preparation {
            Some(root) => Self::start(label, Some(root)),
            None => Self { id: None, outcome: "inactive" },
        }
    }
    pub(crate) fn preparation() -> Self { Self::start("prepare_body", None) }
    pub(crate) fn stage(&self, label: &'static str) -> Self { Self::start(label, self.id) }
    pub(crate) fn finish(mut self, outcome: &'static str) { self.outcome = outcome; }
}
impl Drop for Span {
    fn drop(&mut self) {
        let Some(id) = self.id else { return };
        ACTIVE.with(|slot| {
            let mut borrowed = slot.borrow_mut();
            let Some(phase) = borrowed.as_mut() else { return };
            let end_ns = phase.origin.elapsed().as_nanos() as u64;
            if phase.active.pop() != Some(id) { phase.nesting_valid = false; }
            let event = &mut phase.events[id];
            event.end_ns = Some(end_ns);
            event.outcome = self.outcome;
        });
    }
}

pub(crate) fn finish() -> Option<String> {
    ACTIVE.with(|slot| slot.borrow_mut().take().map(|phase| {
        let end_ns = phase.origin.elapsed().as_nanos() as u64;
        // All labels and outcome keys below are compile-time ASCII identifiers.
        let events = phase.events.iter().enumerate().map(|(id, e)| format!(
            "{{\"id\":{},\"parent\":{},\"preparation\":{},\"label\":\"{}\",\"start_ns\":{},\"end_ns\":{},\"outcome\":\"{}\"}}",
            id, e.parent.map_or_else(|| "null".into(), |v| v.to_string()), e.preparation,
            e.label, e.start_ns, e.end_ns.map_or_else(|| "null".into(), |v| v.to_string()), e.outcome,
        )).collect::<Vec<_>>().join(",");
        let counts = phase.counts.iter().map(|(name, n)| format!("\"{}\":{}", name, n))
            .collect::<Vec<_>>().join(",");
        format!("RBEL_REGION_COLD_SPLIT_V1 {{\"phase\":\"{}\",\"end_ns\":{},\"nesting_valid\":{},\"open_spans\":{},\"counts\":{{{}}},\"events\":[{}]}}",
            phase.name, end_ns, phase.nesting_valid, phase.active.len(), counts, events)
    }))
}
