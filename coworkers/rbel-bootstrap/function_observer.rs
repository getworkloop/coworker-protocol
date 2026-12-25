use super::*;
use std::{
    cell::{Cell, RefCell},
    collections::{BTreeMap, HashMap},
    fs::{File, OpenOptions},
    io::Write as _,
    rc::Weak,
    time::Instant,
};

const MAX_EVALUATIONS: u64 = 65_536;
const MAX_FRAMES: usize = 4_096;

#[derive(Default)]
struct Stat {
    starts: u64,
    ends: u64,
    inclusive: u128,
    exclusive: u128,
}
struct Frame {
    name: String,
    stack: Option<Weak<Pair>>,
    results: Option<Weak<Pair>>,
    start: Instant,
    children: u128,
}
struct Named {
    name: String,
    value: Weak<Pair>,
}
struct Profile {
    id: u64,
    applyf: usize,
    mev: usize,
    names: HashMap<usize, Named>,
    frames: Vec<Frame>,
    stats: BTreeMap<String, Stat>,
    crossings: u64,
    truncated: bool,
    began: Instant,
    incomplete: u64,
}
struct Sink {
    file: File,
    evaluations: u64,
}
#[derive(Default)]
pub(crate) struct ProfileControl {
    depth: usize,
    session: Option<Interactive>,
}
struct Interactive { profile: Profile, file: Option<File>, enabled: bool }
thread_local! {
    static CURRENT: RefCell<Option<Rc<RefCell<ProfileControl>>>> = const { RefCell::new(None) };
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static STATE: RefCell<Option<Box<Profile>>> = const { RefCell::new(None) };
    static SINK: RefCell<Option<Sink>> = const { RefCell::new(None) };
}
pub(crate) fn active() -> bool {
    CURRENT.with_borrow(|current| current.as_ref().is_some_and(|control|
        control.borrow().session.as_ref().is_some_and(|session| session.enabled))) || ACTIVE.get()
}
fn with_active_profile<T>(f: impl FnOnce(&mut Profile) -> T) -> Option<T> {
    let control = CURRENT.with_borrow(|current| current.clone());
    if let Some(control) = control {
        let mut control = control.borrow_mut();
        if let Some(session) = control.session.as_mut() {
            if session.enabled { return Some(f(&mut session.profile)); }
            return None;
        }
    }
    STATE.with_borrow_mut(|state| state.as_deref_mut().map(f))
}
pub(crate) fn selected(value: &Value) -> bool {
    if !active() { return false; }
    with_active_profile(|profile| named(profile, value).is_some()).unwrap_or(false)
}
fn address(v: &Value) -> usize {
    match v {
        Value::Pair(p) => Rc::as_ptr(p) as usize,
        Value::Closure(c) => Rc::as_ptr(c) as usize,
        _ => 0,
    }
}
fn named<'a>(profile: &'a Profile, value: &Value) -> Option<&'a str> {
    let Value::Pair(actual) = value else {
        return None;
    };
    let entry = profile.names.get(&(Rc::as_ptr(actual) as usize))?;
    let original = entry.value.upgrade()?;
    Rc::ptr_eq(actual, &original).then_some(entry.name.as_str())
}
fn stack_key(value: &Value) -> Option<Option<Weak<Pair>>> {
    match value {
        Value::Nil => Some(None),
        Value::Pair(pair) => Some(Some(Rc::downgrade(pair))),
        _ => None,
    }
}
fn same_stack(left: &Option<Weak<Pair>>, right: &Option<Weak<Pair>>) -> bool {
    match (left, right) {
        (None, None) => true,
        (Some(a), Some(b)) => Weak::ptr_eq(a, b),
        _ => false,
    }
}
pub(crate) fn start(e: &Evaluator) -> Result<bool> {
    // Building startup images can itself evaluate Bel; never consume the
    // user's output path in the image builder.
    if cfg!(rbel_startup_builder) {
        return Ok(false);
    }
    let Some(path) = std::env::var_os("RBEL_FUNCTION_PROFILE") else {
        return Ok(false);
    };
    if active() || e.profile_control.borrow().session.is_some() {
        return Ok(false);
    }
    let (Some(applyf), Some(mev), Some(globe)) = (
        e.globals.get("applyf"),
        e.globals.get("mev"),
        e.globals.get("globe"),
    ) else {
        return Ok(false);
    };
    let mut names = HashMap::new();
    let selected = std::env::var("RBEL_PROFILE_NAMES")
        .map_err(|_| "RBEL_PROFILE_NAMES is required for function profiling".to_owned())?;
    let requested: Vec<_> = selected
        .split(',')
        .filter(|name| !name.is_empty())
        .collect();
    if requested.is_empty() || requested.len() > 32
        || requested.iter().any(|name| {
            name.len() > 96
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "_-/?!*+<>=.".contains(c))
        })
    {
        return Err("function profile names must be at most 32 short symbols".into());
    }
    for name in requested {
        let Some(descriptor @ Value::Pair(_)) = value_for(&symbol(name), globe.clone()) else {
            continue;
        };
        let Ok(fields) = proper_list(descriptor.clone()) else {
            continue;
        };
        if fields.len() != 5
            || !identical(&fields[0], &symbol("lit"))
            || !identical(&fields[1], &symbol("clo"))
        {
            continue;
        }
        let Value::Pair(pair) = &descriptor else {
            unreachable!()
        };
        names.entry(address(&descriptor)).or_insert_with(|| Named {
            name: name.to_owned(),
            value: Rc::downgrade(pair),
        });
    }
    if names.is_empty() {
        return Ok(false);
    }
    let mut resolved: Vec<_> = names.values().map(|n| n.name.as_str()).collect();
    resolved.sort();
    let id = SINK.with_borrow_mut(|sink| -> Result<Option<u64>> {
        if sink.is_none() {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            let file = options
                .open(&path)
                .map_err(|error| format!("function profile output: {error}"))?;
            *sink = Some(Sink {
                file,
                evaluations: 0,
            });
        }
        let sink = sink.as_mut().unwrap();
        if sink.evaluations == MAX_EVALUATIONS {
            writeln!(sink.file, "truncated\tevaluation-limit")
                .map_err(|error| format!("function profile output: {error}"))?;
            sink.evaluations += 1;
            return Ok(None);
        }
        if sink.evaluations > MAX_EVALUATIONS {
            return Ok(None);
        }
        sink.evaluations += 1;
        writeln!(
            sink.file,
            "evaluation\t{}\tbegin\t{}",
            sink.evaluations,
            resolved.join(",")
        )
        .map_err(|error| format!("function profile output: {error}"))?;
        Ok(Some(sink.evaluations))
    })?;
    let Some(id) = id else { return Ok(false) };
    STATE.with_borrow_mut(|p| {
        *p = Some(Box::new(Profile {
            id,
            applyf: address(applyf),
            mev: address(mev),
            names,
            frames: Vec::new(),
            stats: BTreeMap::new(),
            crossings: 0,
            truncated: false,
            began: Instant::now(),
            incomplete: 0,
        }))
    });
    ACTIVE.set(true);
    Ok(true)
}
// A load can evaluate more forms inside an already-profiled evaluation.
// Keep observation active until the outermost evaluation has returned.
pub(crate) struct EvaluationScope {
    control: Rc<RefCell<ProfileControl>>,
    previous: Option<Rc<RefCell<ProfileControl>>>,
    suspended: bool,
}
impl EvaluationScope {
    pub(crate) fn enter(control: &Rc<RefCell<ProfileControl>>) -> Self {
        control.borrow_mut().depth += 1;
        let previous = CURRENT.with_borrow_mut(|current| current.replace(control.clone()));
        Self { control: control.clone(), previous, suspended: false }
    }
    #[cfg(feature = "scheduling")]
    pub(super) fn suspend(mut self) {
        self.suspended = true;
    }
}
impl Drop for EvaluationScope {
    fn drop(&mut self) {
        let mut control = self.control.borrow_mut();
        control.depth -= 1;
        if control.depth == 0 && !self.suspended {
            if let Some(session) = control.session.as_mut() {
                session.enabled = false;
                session.profile.incomplete += session.profile.frames.len() as u64;
                session.profile.frames.clear();
            }
        }
        drop(control);
        CURRENT.with_borrow_mut(|current| *current = self.previous.take());
    }
}
// Interactive sessions keep their counters across top-level evaluations. Names
// are refreshed at each boundary so definitions made at the REPL are visible.
pub(crate) fn interactive_start(e: &Evaluator, path: Value) -> Result<()> {
    if active() || e.profile_control.borrow().session.is_some() { return Err("a profile is already running".into()); }
    let applyf = e.globals.get("applyf").ok_or("missing applyf")?;
    let mev = e.globals.get("mev").ok_or("missing mev")?;
    let file = if matches!(path, Value::Nil) { None } else {
        let path = super::super::super::document_repl::bel_text(path)?;
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)] { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        Some(options.open(path).map_err(|e| format!("function profile output: {e}"))?)
    };
    let profile = Profile {
        id: 0, applyf: address(applyf), mev: address(mev), names: HashMap::new(),
        frames: Vec::new(), stats: BTreeMap::new(), crossings: 0, truncated: false,
        began: Instant::now(), incomplete: 0,
    };
    e.profile_control.borrow_mut().session = Some(Interactive { profile, file, enabled: false });
    Ok(())
}
pub(crate) fn refresh(e: &Evaluator) {
    let Some(mut entries) = e.globals.get("globe").cloned() else { return };
    {
        let mut control = e.profile_control.borrow_mut();
        let Some(session) = control.session.as_mut() else { return };
        session.enabled = true;
        let profile = &mut session.profile;
        profile.names.clear();
        let mut seen = std::collections::HashSet::new();
        while let Value::Pair(link) = entries {
            if !seen.insert(Rc::as_ptr(&link) as usize) { break; }
            let (entry, next) = link.borrow().clone();
            entries = next;
            let Value::Pair(binding) = entry else { continue };
            let (name, descriptor) = binding.borrow().clone();
            let Value::Symbol(name) = name else { continue };
            if name.starts_with("std/profile/") { continue; }
            let Value::Pair(pair) = &descriptor else { continue };
            // Check the five-cell closure shape without traversing arbitrary,
            // possibly cyclic, user values in the global environment.
            let mut tail = descriptor.clone();
            let mut fields = Vec::new();
            for _ in 0..5 {
                let Value::Pair(cell) = tail else { break };
                let (head, next) = cell.borrow().clone();
                fields.push(head);
                tail = next;
            }
            if fields.len() != 5 || !matches!(tail, Value::Nil) || !identical(&fields[0], &symbol("lit")) || !identical(&fields[1], &symbol("clo")) { continue; }
            profile.names.entry(address(&descriptor)).or_insert_with(|| Named {
                name: name.chars().take(96).flat_map(char::escape_default).collect(), value: Rc::downgrade(pair),
            });
        }
    }
}
pub(crate) fn interactive_stop(e: &Evaluator) -> Result<String> {
    let Interactive { profile, mut file, .. } = e.profile_control.borrow_mut().session.take().ok_or("no profile is running")?;
    use std::fmt::Write;
    let pending = profile.incomplete + profile.frames.len() as u64;
    let mut output = format!("profile\telapsed_ns={}\tpending={}\tcrossings={}\ttruncated={}\nfunction\tname\tstarts\tcompletions\tinclusive_ns\texclusive_ns\n", profile.began.elapsed().as_nanos(), pending, profile.crossings, profile.truncated);
    for (name, stat) in profile.stats {
        writeln!(output, "function\t{name}\t{}\t{}\t{}\t{}", stat.starts, stat.ends, stat.inclusive, stat.exclusive).unwrap();
    }
    if let Some(file) = &mut file {
        file.write_all(output.as_bytes()).map_err(|e| format!("function profile output: {e}"))?;
        Ok(String::new())
    } else { Ok(output) }
}
pub(super) fn step(closure: &Rc<Closure>, args: &[Value]) {
    if !active() { return; }
    with_active_profile(|p| {
        let call = Rc::as_ptr(closure) as usize;
        if call == p.applyf && args.len() >= 5 {
            if p.truncated {
                return;
            }
            let Some(name) = named(p, &args[0]).map(str::to_owned) else {
                return;
            };
            if p.frames.len() == MAX_FRAMES {
                p.truncated = true;
                return;
            }
            let Some(stack) = stack_key(&args[3]) else {
                return;
            };
            let Some(results) = stack_key(&args[4]) else {
                return;
            };
            p.stats.entry(name.clone()).or_default().starts += 1;
            p.frames.push(Frame {
                name,
                stack,
                results,
                start: Instant::now(),
                children: 0,
            });
        } else if call == p.mev && !args.is_empty() && !p.truncated {
            let Some(stack) = stack_key(&args[0]) else {
                return;
            };
            let Some(result_tail) = args
                .get(1)
                .and_then(|r| pair_field(r, false).ok())
                .and_then(|r| stack_key(&r))
            else {
                return;
            };
            loop {
                let Some(index) = p.frames.iter().rposition(|f| {
                    same_stack(&f.results, &result_tail) && same_stack(&f.stack, &stack)
                }) else {
                    break;
                };
                if index + 1 != p.frames.len() {
                    p.crossings += 1;
                    break;
                }
                let frame = p.frames.pop().unwrap();
                let elapsed = frame.start.elapsed().as_nanos();
                let stat = p.stats.entry(frame.name).or_default();
                stat.ends += 1;
                stat.inclusive += elapsed;
                stat.exclusive += elapsed.saturating_sub(frame.children);
                if let Some(parent) = p.frames.last_mut() {
                    parent.children += elapsed;
                }
            }
        }
    });
}
pub(crate) fn finish() -> Result<()> {
    if !ACTIVE.replace(false) {
        return Ok(());
    }
    let profile = STATE.with_borrow_mut(|state| state.take());
    let Some(p) = profile else { return Ok(()) };
    write_profile(*p)
}
fn write_profile(p: Profile) -> Result<()> {
    use std::fmt::Write;
    let elapsed = p.began.elapsed().as_nanos();
    let exclusive = p
        .stats
        .values()
        .fold(0u128, |sum, stat| sum.saturating_add(stat.exclusive));
    let inconsistent =
        !p.frames.is_empty() || p.crossings != 0 || p.truncated || exclusive > elapsed;
    let mut text = format!("evaluation\t{}\tend\ttotal_ns={}\tpending={}\tcrossings={}\ttruncated={}\tinconsistent={}\n", p.id, elapsed, p.frames.len(), p.crossings, p.truncated, inconsistent);
    for (name, s) in p.stats {
        writeln!(
            text,
            "function\t{}\t{name}\t{}\t{}\t{}\t{}",
            p.id, s.starts, s.ends, s.inclusive, s.exclusive
        )
        .unwrap();
    }
    SINK.with_borrow_mut(|sink| {
        sink.as_mut()
            .unwrap()
            .file
            .write_all(text.as_bytes())
            .map_err(|error| format!("function profile output: {error}"))
    })
}

// Only the running host may occupy the thread-local observer slots. Preserve
// any enclosing evaluation when a host callback runs a turn on another host.
#[cfg(feature = "scheduling")]
#[derive(Default)]
pub(super) struct TurnProfile {
    saved: Option<Box<Profile>>,
    paused: Option<Instant>,
}

#[cfg(feature = "scheduling")]
impl TurnProfile {
    pub(super) fn attach<'a>(&'a mut self, control: &Rc<RefCell<ProfileControl>>) -> Attached<'a> {
        if let Some(paused) = self.paused.take() {
            let wait = paused.elapsed();
            let adjust = |p: &mut Profile| {
                p.began += wait;
                for frame in &mut p.frames { frame.start += wait; }
            };
            if let Some(p) = self.saved.as_mut() { adjust(p); }
            if let Some(session) = control.borrow_mut().session.as_mut() { adjust(&mut session.profile); }
        }
        ACTIVE.set(self.saved.is_some());
        let outer = STATE.replace(self.saved.take());
        Attached { profile: self, outer, control: control.clone() }
    }
}

#[cfg(feature = "scheduling")]
pub(super) struct Attached<'a> {
    profile: &'a mut TurnProfile,
    outer: Option<Box<Profile>>,
    control: Rc<RefCell<ProfileControl>>,
}

#[cfg(feature = "scheduling")]
impl Drop for Attached<'_> {
    fn drop(&mut self) {
        ACTIVE.set(self.outer.is_some());
        self.profile.saved = STATE.replace(self.outer.take());
        if self.profile.saved.is_some() || self.control.borrow().session.is_some() {
            self.profile.paused = Some(Instant::now());
        }
    }
}

#[cfg(feature = "scheduling")]
impl Drop for TurnProfile {
    fn drop(&mut self) {
        // Cancellation cannot report I/O errors to the caller.
        if let Some(mut p) = self.saved.take() {
            if let Some(paused) = self.paused { p.began += paused.elapsed(); }
            p.truncated = true;
            let _ = write_profile(*p);
        }
    }
}
