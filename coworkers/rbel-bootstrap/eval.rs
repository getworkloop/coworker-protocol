#[cfg(any(rbel_startup_builder, rbel_startup_images))]
#[path = "startup_image.rs"]
mod startup_image;
#[path = "base.rs"]
mod base;
pub(super) use base::{exact_integer_text, json_number, json_number_text};
#[path = "report_text.rs"]
mod report_text;
#[path = "stack.rs"]
pub(super) mod stack;
use stack::StackWalk;
#[path = "character_guard.rs"]
mod character_guard;
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
#[path = "library.rs"]
mod library;
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
#[path = "planner/mod.rs"]
mod planner;
#[cfg(rbel_startup_images)]
#[path = "planner_stats.rs"]
pub(crate) mod planner_stats;

use super::{source::{Document, Source, SourceSite}, Value};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

// Outside a load (including the REPL), ordinary definitions are global.
#[derive(Default)]
enum Namespace {
    #[default]
    Interactive,
    Start,
    Private,
    Named(Rc<str>),
    Global,
}

// Bel stores the key and value together in a pair. Keep the differently
// named cells linked on xdr, including cells retained by older closures.
type ExportGroup = Rc<std::cell::RefCell<Vec<std::rc::Weak<super::Pair>>>>;

type Bindings = HashMap<Rc<str>, Value>;
type Result<T> = std::result::Result<T, String>;

// Private closures can share source across evaluators on this thread.
// Keep a weak list of attachment groups and check identity only on writes.
// Escaped plans keep their group alive without retaining any source pairs.
type CompilerDependencies = (u64, u64, u64);
#[derive(Default)]
struct PrivateSources {
    // Image-only handlers can retain their original group after a clean
    // reattachment. The evaluator's identity remains the same.
    owner: Rc<PrivateControls>,
    revision: std::cell::Cell<u64>,
    cells: Vec<std::rc::Weak<crate::Pair>>,
}

thread_local! {
    static PRIVATE_SOURCES: std::cell::RefCell<Vec<std::rc::Weak<PrivateSources>>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

// A peer may copy a static operator and resolve it through a different
// primitive registry. Even a fill at a future expansion revision can
// matter once a fused operation writes. Keep this fact across reattachment.
#[derive(Default)]
struct PrivateControls {
    foreign: std::cell::Cell<bool>,
    #[cfg(rbel_startup_images)]
    displaced: std::cell::RefCell<Vec<std::rc::Weak<crate::Pair>>>,
    #[cfg(rbel_startup_images)]
    list_current: std::cell::Cell<Option<bool>>,
    indexed: std::cell::Cell<bool>,
    // Weak identities do not retain closure bodies. An allocation cannot
    // be recycled under a live Weak, including after a helper is replaced.
    sites: std::cell::RefCell<Vec<std::rc::Weak<crate::Pair>>>,
}

impl PrivateControls {
    fn protect(&self, mut sites: Vec<std::rc::Weak<crate::Pair>>) {
        #[cfg(rbel_startup_images)]
        self.list_current.set(None);
        let mut known = self.sites.borrow_mut();
        // The first traversal already visited each cell once. Avoid
        // indexing an image that may never share private controls.
        if !known.is_empty() {
            known.retain(|site| site.strong_count() != 0);
            sites.append(&mut known);
            sites.sort_unstable_by_key(std::rc::Weak::as_ptr);
            sites.dedup_by_key(|site| site.as_ptr());
            self.indexed.set(true);
        } else {
            self.indexed.set(false);
        }
        sites.shrink_to_fit();
        *known = sites;
    }

    #[cfg(rbel_startup_images)]
    fn note_foreign_fill(&self, site: &crate::Pair) {
        if !self.indexed.get() {
            self.sites.borrow_mut().sort_unstable_by_key(std::rc::Weak::as_ptr);
            self.indexed.set(true);
        }
        let sites = self.sites.borrow();
        if let Ok(i) = sites.binary_search_by_key(&std::ptr::from_ref(site), std::rc::Weak::as_ptr) {
            self.foreign.set(true);
            let mut changed = self.displaced.borrow_mut();
            if !changed.iter().any(|known| known.ptr_eq(&sites[i])) {
                changed.push(sites[i].clone());
                self.list_current.set(None);
            }
        }
    }
}

impl PrivateSources {
    fn register(self) -> Rc<Self> {
        let sources = Rc::new(self);
        PRIVATE_SOURCES.with_borrow_mut(|groups| {
            groups.retain(|group| group.strong_count() != 0);
            groups.push(Rc::downgrade(&sources));
        });
        sources
    }
}

pub(super) fn note_private_source_write(pair: &crate::Pair) {
    PRIVATE_SOURCES.with_borrow(|groups| {
        for group in groups.iter().filter_map(std::rc::Weak::upgrade) {
            if group.cells.iter().any(|cell| std::ptr::eq(cell.as_ptr(), pair)) {
                group.revision.set(group.revision.get().wrapping_add(1));
            }
        }
    });
}

const GLOBAL_CACHE_SLOTS: usize = 512;

struct GlobalCacheEntry {
    revision: u64,
    name: Rc<str>,
    value: Value,
}

struct GlobalBindings {
    values: Bindings,
    revision: u64,
    cache: std::cell::RefCell<Box<[Option<GlobalCacheEntry>; GLOBAL_CACHE_SLOTS]>>,
}

impl Default for GlobalBindings {
    fn default() -> Self {
        Self {
            values: Bindings::new(),
            revision: 0,
            cache: std::cell::RefCell::new(Box::new(std::array::from_fn(|_| None))),
        }
    }
}

impl std::ops::Deref for GlobalBindings {
    type Target = Bindings;

    fn deref(&self) -> &Self::Target { &self.values }
}

impl GlobalBindings {
    fn insert(&mut self, name: Rc<str>, value: Value) {
        self.values.insert(name, value);
        self.revision += 1;
    }

    fn lookup(&self, name: &Rc<str>) -> Option<Value> {
        let address = Rc::as_ptr(name) as *const () as usize;
        let mut cache = self.cache.borrow_mut();
        let slot = &mut cache[(address >> 4) & (GLOBAL_CACHE_SLOTS - 1)];
        if let Some(hit) = slot.as_ref().filter(|item|
            item.revision == self.revision && Rc::ptr_eq(&item.name, name))
        {
            return Some(hit.value.clone());
        }
        let value = self.values.get(name)?.clone();
        *slot = Some(GlobalCacheEntry { revision: self.revision, name: name.clone(), value: value.clone() });
        Some(value)
    }
}


#[derive(Clone, Default)]
pub(super) struct Scope {
    local_pair: [Option<(Rc<str>, Value)>; 2],
    other_locals: Bindings,
    // Leave room for call provenance without growing every scope. A set
    // bit only allows a lookup. The map still compares the entire name.
    overflow_name_lengths: u32,
    // Private provenance on a single argument future, never a Bel binding.
    #[cfg(rbel_startup_images)]
    fresh_scope_call: bool,
}

impl Scope {
    fn name_length_bit(name: &str) -> u32 {
        1 << (name.len() % u32::BITS as usize)
    }

    fn get(&self, name: &str) -> Option<&Value> {
        self.local_pair.iter().flatten()
            .find(|(key, _)| key.as_ref() == name)
            .map(|(_, value)| value)
            .or_else(|| {
                if self.overflow_name_lengths & Self::name_length_bit(name) == 0 {
                    return None;
                }
                self.other_locals.get(name)
            })
    }

    fn insert(&mut self, name: Rc<str>, value: Value) {
        for slot in &mut self.local_pair {
            if slot.as_ref().is_none_or(|(key, _)| key == &name) {
                *slot = Some((name, value));
                return;
            }
        }
        self.overflow_name_lengths |= Self::name_length_bit(&name);
        self.other_locals.insert(name, value);
    }
}

#[cfg(all(test, rbel_startup_images))]
#[test]
fn captured_scope_length_collisions_leave_call_provenance_private() {
    use std::mem::size_of;
    type PreviousScope = ([Option<(Rc<str>, Value)>; 2], Bindings, u64);
    assert!(size_of::<Scope>() <= size_of::<PreviousScope>());
    let mut scope = Scope::default();
    for name in ["first", "second"] {
        scope.insert(Rc::from(name), Value::Nil);
    }
    let short = "x";
    let long = "x".repeat(33);
    let absent = "x".repeat(65);
    assert_eq!(Scope::name_length_bit(short), Scope::name_length_bit(&long));
    for (name, value) in [(short, 'a'), (long.as_str(), 'b'), (short, 'c')] {
        scope.insert(Rc::from(name), Value::Character(value));
    }
    assert!(!scope.fresh_scope_call);
    scope.fresh_scope_call = true;
    let copy = scope.clone();
    assert!(matches!(copy.get(short), Some(Value::Character('c'))));
    assert!(matches!(copy.get(&long), Some(Value::Character('b'))));
    assert!(copy.get(&absent).is_none());
    assert!(copy.fresh_scope_call);
}

pub(super) struct Closure {
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    aot: base::aot::AttachedPlan,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    accumulator: Option<Rc<base::aot::AccumulatorLoop>>,
    parameters: Value,
    body: Value,
    program: std::cell::OnceCell<base::Program>,
    lexical: Rc<Scope>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Primitive {
    Id,
    Type,
    Join,
    Car,
    Cdr,
    Error,
    Load,
    Xdr,
    BindHost,
    ReplHost,
    Xar, Sym, Nom, Wrb, Rdb, Ops, Cls, Stat, Coin,
    SourceMetadata, PrimitiveResult, WriteText, FastLibrary, Sys, ReadLine,
    RegionBindPrefix, Subprocess, JsonEncode, JsonDecode, Capability, Trace, CompactEqual, CompactIs, CompactCandidate, CompactMembership, DecimalIs, ExactIs, ExactArithmetic, ExactFormat, ExactPart, ExactCompare, ExactMaterialize, ExactDecimalText,
    CharFromCodepoint, CharCodepoint, UnicodeStreamEntry, UnicodeCharOrder, FileMatches, ReplaceFiles, Printable, Require, Loaded,
}

struct BundledCompiler {
    repl: bool,
    expansion: u64,
    dependencies: Option<CompilerDependencies>,
}

#[cfg(any(rbel_startup_images, rbel_compile_builder))]
struct PublicCellIndex {
    revision: u64,
    root: Value,
    cells: HashMap<Rc<str>, (Value, usize)>,
    extent: usize,
    all_pair_entries: bool,
}

pub(super) struct Evaluator {
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) spike_applyprim: Option<Rc<Closure>>,
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) spike_suspended: Option<(String, Value, Value, Value)>,
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) spike_request_id: u64,

    globals: GlobalBindings,
    reference_equality: Option<Rc<Closure>>,
    reference_example_result: Option<Rc<Closure>>,
    materialized_decimals: std::collections::HashMap<usize, (std::rc::Weak<super::Pair>, String, base::exact_arithmetic::Complex)>,
    component_aliases: Vec<(std::rc::Weak<super::Pair>, std::rc::Weak<super::Pair>, base::ComponentSharing)>,
    pub(super) trace: Option<super::trace::Trace>,
    pub(super) profile_control: Rc<std::cell::RefCell<base::function_observer::ProfileControl>>,
    pub(super) streams: super::streams::Streams,
    character_guard: Option<character_guard::CharacterGuard>,
    compiled_character_check: bool,
    character_stream_context: Option<(Value, Value)>,
    pub(super) capabilities: std::collections::HashMap<Rc<str>, Rc<dyn Fn(Value) -> Result<Value>>>,
    pub(super) document: Document,
    origin: Option<Rc<Source>>,
    document_locals: Option<Value>,
    document_namespace: Namespace,
    exports: HashMap<*const super::Pair, ExportGroup>,
    pub(super) block_kind: Option<&'static str>,
    pub(super) loaded_output: Vec<Value>,
    formatting: bool,
    printer_seen: Option<(std::collections::HashSet<*const super::Pair>, Value, Value)>,
    expansion_revision: u64,
    bundled_compiler: Option<BundledCompiler>,
    trusted_bundled_dependencies: Option<CompilerDependencies>,
    private_sources: Rc<PrivateSources>,
    // This provenance is intentionally not serialized into startup images.
    trusted_printer_image: bool,
    #[cfg(rbel_startup_images)]
    image_let: Option<base::ImageLetMacros>,
    #[cfg(rbel_startup_images)]
    short_circuit: Option<base::aot::ShortCircuitMacros>,
    #[cfg(rbel_startup_images)]
    fixed_quasiquote: Option<base::aot::FixedQuasiquote>,
    #[cfg(rbel_startup_images)]
    binding_template: Option<base::aot::BindingTemplate>,
    #[cfg(rbel_startup_images)]
    public_leaf_quote: bool,
    #[cfg(rbel_startup_images)]
    public_function_constructor: bool,
    #[cfg(rbel_startup_images)]
    direct_scope: bool,
    #[cfg(rbel_startup_images)]
    text_entry_index: Option<base::aot::TextEntryIndex>,
    #[cfg(rbel_startup_images)]
    private_case: Option<base::aot::PrivateCase>,
    #[cfg(rbel_startup_images)]
    repl_field_bindings: Option<base::aot::ReplFieldBindings>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    compiled_literals: Vec<Value>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    public_plan: Option<(Value, Option<Value>, u64)>,
    syntax_revision: u64,
    public_syntax_revision: u64,
    primitive_resolution: (u64, Bindings),
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    public_cells: Option<PublicCellIndex>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    library: library::Library,
}

pub(super) fn symbol(name: &str) -> Value { Value::Symbol(Rc::from(name)) }

pub(super) fn list(items: impl IntoIterator<Item = Value, IntoIter: DoubleEndedIterator>) -> Value {
    Value::list(items.into_iter(), Value::Nil)
}

fn entry(key: Value, value: Value) -> Value {
    Value::list([key].into_iter(), value)
}

fn association(key: &Value, mut entries: Value) -> Option<Value> {
    while let Value::Pair(link) = entries {
        let (cell, next) = link.borrow().clone();
        if let Value::Pair(pair) = &cell {
            if identical(key, &pair.borrow().0) { return Some(cell); }
        }
        entries = next;
    }
    None
}

fn value_for(key: &Value, entries: Value) -> Option<Value> {
    let Value::Pair(cell) = association(key, entries)? else { return None };
    let value = cell.borrow().1.clone();
    Some(value)
}

pub(super) fn proper_list(value: Value) -> Result<Vec<Value>> {
    let mut items = Vec::new();
    read_list_into(value, &mut items)?;
    Ok(items)
}

fn read_list_into(mut value: Value, items: &mut Vec<Value>) -> Result<()> {
    while let Value::Pair(pair) = value {
        let (head, tail) = &*pair.borrow();
        items.push(head.clone());
        value = tail.clone();
    }
    if !matches!(value, Value::Nil) {
        return Err("expected a proper list".into());
    }
    Ok(())
}

pub(super) fn identical(left: &Value, right: &Value) -> bool {
    match (left, right) {
        (Value::Nil, Value::Nil) => true,
        (Value::Symbol(a), Value::Symbol(b)) => a == b,
        (Value::Stream(a), Value::Stream(b)) => a == b,
        (Value::Process(a), Value::Process(b)) => Rc::ptr_eq(a, b),
        (Value::Deadline(a), Value::Deadline(b)) => a == b,
        (Value::Character(a), Value::Character(b)) => a == b,
        (Value::Surrogate(a), Value::Surrogate(b)) => a == b,
        (Value::Pair(a), Value::Pair(b)) => Rc::ptr_eq(a, b),
        (Value::Closure(a), Value::Closure(b)) => Rc::ptr_eq(a, b),
        (Value::Primitive(a), Value::Primitive(b)) => a == b,
        _ => false,
    }
}

pub(super) fn structurally_equal(left: &Value, right: &Value) -> bool {
    if identical(left, right) { return true }
    if let (Value::Pair(a), Value::Pair(b)) = (left, right) {
        let (a, b) = (a.borrow(), b.borrow());
        return structurally_equal(&a.0, &b.0) && structurally_equal(&a.1, &b.1);
    }
    false
}

#[cfg(rbel_startup_images)]
pub(super) enum EmbeddedImage { Library, Eval, Repl }

impl Evaluator {
    pub(super) fn repl_output(&mut self, finish: bool) -> Result<()> {
        let chunks = self.streams.repl_chunks(finish);
        for (stream, text) in chunks {
            let rendered = self.runtime_call("rbel/repl-output-write", vec![
                symbol(if stream == super::streams::STDERR { "stderr" } else { "stdout" }),
                text_value(&super::document_repl::visible(text.as_bytes())),
            ])?;
            self.repl_terminal_write(rendered)?;
        }
        Ok(())
    }

    pub(super) fn repl_set_progress(&mut self, text: Option<&str>) -> Result<()> {
        if text.is_none() && !self.streams.repl_progress { return Ok(()) }
        if self.streams.repl_live {
            use std::io::Write;
            let mut out = std::io::stdout().lock();
            if self.streams.repl_progress {
                out.write_all(b"\r\x1b[2K").map_err(|error| error.to_string())?;
            }
            if let Some(text) = text {
                out.write_all(text.as_bytes()).map_err(|error| error.to_string())?;
            }
            out.flush().map_err(|error| error.to_string())?;
            self.streams.repl_progress = text.is_some();
        }
        Ok(())
    }

    pub(super) fn repl_terminal_write(&mut self, text: Value) -> Result<()> {
        if self.streams.repl_live {
            use std::io::Write;
            let text = super::document_repl::bel_text(text)?;
            if text.is_empty() { return Ok(()) }
            self.repl_set_progress(None)?;
            let mut out = std::io::stdout().lock();
            out.write_all(text.as_bytes()).and_then(|_| out.flush()).map_err(|error| error.to_string())?;
        }
        Ok(())
    }

    #[cfg(any(test, not(rbel_startup_images)))]
    pub(super) fn bundled_document(name: &'static str) -> Result<Self> {
        let mut evaluator = Self::for_stdin_document()?;
        evaluator.evaluate_source(Source::Bundled(name))?;
        Ok(evaluator)
    }

    fn prepare_character_guard(&mut self) {
        self.character_guard = self.globals.get("globe").cloned().zip(self.globals.get("smark").cloned())
            .and_then(|(globe, marker)| character_guard::CharacterGuard::capture(
                globe, marker, self.globals.get("rbel/source-mark").cloned()));
    }

    pub(super) fn for_document(path: &Path) -> Result<Self> {
        Self::for_execution(Document::file(path)?)
    }

    pub(super) fn for_stdin_document() -> Result<Self> {
        Self::for_execution(Document::stdin()?)
    }

    fn for_execution(document: Document) -> Result<Self> {
        #[cfg(rbel_startup_images)]
        {
            return Self::restore_embedded(document, EmbeddedImage::Library).map(|(evaluator, _)| evaluator);
        }
        #[cfg(not(rbel_startup_images))]
        {
            let mut evaluator = Self::bootstrap(document)?;
            evaluator.evaluate_source(Source::Bundled("rbel.rbel.md"))?;
            evaluator.reference_example_result = match evaluator.globals.get("rbel/example-result") {
                Some(Value::Closure(reference)) => Some(reference.clone()),
                _ => None,
            };
            evaluator.prepare_character_guard();
            Ok(evaluator)
        }
    }

    #[cfg(rbel_startup_images)]
    pub(super) fn restore_embedded(document: Document, image: EmbeddedImage) -> Result<(Self, Value)> {
        let (bytes, repl): (&[u8], bool) = match image {
            EmbeddedImage::Library => (include_bytes!(concat!(env!("RBEL_STARTUP_IMAGES"), "/library.rbs")), false),
            EmbeddedImage::Eval => (include_bytes!(concat!(env!("RBEL_STARTUP_IMAGES"), "/eval.rbs")), false),
            EmbeddedImage::Repl => (include_bytes!(concat!(env!("RBEL_STARTUP_IMAGES"), "/repl.rbs")), true),
        };
        let (mut evaluator, state) = Self::decode_startup(document, bytes)?;
        evaluator.activate_bundled_compiler(repl);
        evaluator.seal_trusted_bundled_dependencies();
        // Source certification fails closed when a bundled printer-image input changes.
        evaluator.trusted_printer_image = base::aot::has_canonical_prs_sources();
        evaluator.prepare_character_guard();
        Ok((evaluator, state))
    }

    #[cfg(any(rbel_startup_builder, rbel_startup_images))]
    pub(super) fn restore_library(document: Document, image: &[u8]) -> Result<Self> {
        let (mut evaluator, _) = Self::decode_startup(document, image)?;
        evaluator.activate_bundled_compiler(false);
        Ok(evaluator)
    }

    fn start_bel(&mut self) -> Result<()> {
        let source = Source::Bundled("bel.rbel.md");
        let contents = source.read()?;
        self.at_source(Some(Rc::new(source)), |evaluator| {
            super::document::start_bel(evaluator, &contents)
        }).map_err(|error| format!("bel.rbel.md:{error}"))
    }

    pub(super) fn evaluate_source(&mut self, source: Source) -> Result<Option<Value>> {
        let id = source.identity();
        let result = self.run_document_source(source)?;
        self.document.loaded.insert(id);
        Ok(result)
    }

    fn run_document_source(&mut self, source: Source) -> Result<Option<Value>> {
        if source == Source::Bundled("bel.rbel.md") {
            // The bundled Bel runtime is installed before any document runs.
            return Ok(None);
        }
        let contents = source.read()?;
        if source.matches_bundle("bel.rbel.md", &contents) && self.origin.as_ref()
            .filter(|origin| origin.path().file_name().is_some_and(|name| name == "rbel.rbel.md"))
            .is_some_and(|origin| origin.read().is_ok_and(|setup| origin.matches_bundle("rbel.rbel.md", &setup)))
        {
            // The unmodified RBel setup refers to the reference already installed.
            return Ok(None);
        }
        // Loading the bundled RBel setup reinstalls its host closures. Verify
        // and attach the compiler to those fresh closures once setup finishes.
        let previous_syntax = self.syntax_revision;
        let active_repl = self.bundled_compiler.as_ref().is_some_and(|compiler|
            compiler.repl && compiler.dependencies == Some(self.compiler_dependencies()));
        let trusted_setup = source.matches_bundle("rbel.rbel.md", &contents)
            && self.has_bundled_compiler()
            && ["bel.rbel.md", "stdlib.rbel.md", "subprocess.rbel.md"].iter().all(|name|
                self.document.resolve(name, Some(&source)).is_ok_and(|child|
                    child.read().is_ok_and(|contents| child.matches_bundle(name, &contents))));
        let mut output = Vec::new();
        let result = self.in_document(source.clone(), |evaluator| {
            let examples = if let Some(kind) = evaluator.block_kind {
                !matches!(evaluator.runtime_call("rbel/run-example?", vec![symbol(kind)])?, Value::Nil)
            } else {
                false
            };
            if examples {
                super::document::load_example_document(evaluator, source.path(), &contents, |_, value| { output.push(value); Ok(()) })
            } else {
                super::document::run_source(evaluator, source.path(), &contents, |_, _| Ok(()))
            }
        });
        self.loaded_output.extend(output);
        if result.is_ok() && source.matches_bundle("rbel.rbel.md", &contents) {
            super::document::finish_vocabulary(self)?;
        }
        if trusted_setup && result.is_ok() && self.syntax_revision == previous_syntax {
            self.activate_bundled_compiler(active_repl);
        }
        result
    }

    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.origin.clone().or_else(|| self.document.current().cloned().map(Rc::new))
    }

    pub(super) fn at_source<T>(&mut self, origin: Option<Rc<Source>>, evaluate: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let Some(origin) = origin else { return evaluate(self) };
        let previous = self.origin.replace(origin);
        let result = evaluate(self);
        self.origin = previous;
        result
    }

    pub(super) fn in_document<T>(&mut self, source: Source, evaluate: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.document.chain.push(source.clone());
        let result = self.at_source(Some(Rc::new(source)), evaluate);
        self.document.chain.pop();
        result
    }

    pub(super) fn runtime_call(&mut self, name: &str, arguments: Vec<Value>) -> Result<Value> {
        let function = self.globals.get(name).cloned()
            .ok_or_else(|| format!("missing runtime function: {name}"))?;
        self.call(function, arguments, &Scope::default(), 0)
    }

    pub(super) fn has_printer_bindings(&self) -> bool {
        matches!(self.globals.get("rbel/printer-globe"), Some(Value::Pair(_)))
    }

    pub(super) fn stable_embedded_printer_spelling(&self) -> bool {
        self.trusted_printer_image && self.trusted_bundled_dependencies_current()
            && self.stable_printer_spelling()
    }

    pub(super) fn stable_printer_spelling(&self) -> bool {
        // Attached compiler dependencies mark the snapshot's shared pair values.
        // A write to a marked value invalidates bare spelling for this evaluator.
        self.syntax_revision == 0 && self.bundled_compiler.as_ref().is_some_and(|compiler| {
            compiler.dependencies == Some(self.compiler_dependencies())
        })
    }

    pub(super) fn install_reader(&mut self) -> Result<()> {
        self.globals.insert(Rc::from("rbel/repl-host"), Value::Primitive(Primitive::ReplHost));
        self.evaluate_source(Source::Bundled("repl-reader.rbel.md")).map(|_| ())
    }

    pub(super) fn canonical_plain_reader(&mut self) -> bool {
        #[cfg(rbel_startup_images)]
        {
            if !base::aot::has_canonical_prs_sources() || !self.trusted_bundled_dependencies_current() {
                return false;
            }
            let globe = self.globals["globe"].clone();
            self.library.matches(&globe)
        }
        #[cfg(not(rbel_startup_images))]
        false
    }

    pub(super) fn has_bel_reader(&self) -> bool {
        self.globals.contains_key("rbel/reader-form")
    }

    pub(super) fn has_block_evaluator(&self) -> bool {
        self.globals.contains_key("rbel/evaluate-form")
    }

    pub(super) fn with_document_locals<T>(&mut self, run: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        let caller = self.document_locals.take();
        let namespace = std::mem::replace(&mut self.document_namespace, Namespace::Start);
        let result = run(self);
        self.document_locals = caller;
        self.document_namespace = namespace;
        result
    }

    pub(super) fn evaluate_in_block(&mut self, kind: &'static str, form: Value) -> Result<Value> {
        let previous = self.block_kind.replace(kind);
        let result = self.evaluate_document_expression(form);
        self.block_kind = previous;
        result
    }

    pub(super) fn evaluate_document_expression(&mut self, form: Value) -> Result<Value> {
        let op = match &form {
            Value::Pair(pair) => match &pair.borrow().0 {
                Value::Symbol(op) => Some(op.clone()),
                _ => None,
            },
            _ => None,
        };
        if op.as_deref() == Some("namespace") {
            if !matches!(self.document_namespace, Namespace::Start) {
                return Err("namespace must be the first form in a file".into());
            }
            self.document_namespace = match proper_list(form)?.as_slice() {
                [_, Value::Nil] => Namespace::Global,
                [_, Value::Symbol(name)] if name.split('/').all(|part| !part.is_empty()) =>
                    Namespace::Named(name.clone()),
                _ => return Err("expected (namespace name) or (namespace nil)".into()),
            };
            return Ok(Value::Nil);
        }
        if matches!(self.document_namespace, Namespace::Start) {
            self.document_namespace = Namespace::Private;
        }
        if op.as_deref() == Some("export") {
            return self.export_binding(form);
        }
        if matches!(self.document_namespace, Namespace::Interactive | Namespace::Global) {
            return self.evaluate_bel(form);
        }
        let multiple = match op.as_deref() {
            Some("set" | "rbel/set-unsafe") => true,
            Some("def" | "mac" | "define-function" | "define-macro") => false,
            _ => return self.evaluate_bel(form),
        };
        let parts = proper_list(form.clone())?;
        // A grouped set is sequential. Later targets must not shadow
        // names used by earlier initializers or their captured closures.
        if multiple && parts.len() > 3 {
            let mut last = Value::Nil;
            for assignment in parts[1..].chunks(2) {
                let write = list(std::iter::once(parts[0].clone()).chain(assignment.iter().cloned()));
                if let (Value::Pair(call), Value::Pair(original)) = (&write, &form) {
                    if let Some(site) = original.source.get() { let _ = call.source.set(site.clone()); }
                }
                last = self.evaluate_document_expression(write)?;
            }
            return Ok(last);
        }
        let Some(target @ Value::Symbol(name)) = parts.get(1) else {
            return self.evaluate_bel(form);
        };
        if matches!(name.as_ref(), "t" | "o" | "apply") {
            return Err("invalid document-local name".into());
        }
        let prior = self.document_locals.clone();
        let env = prior.clone().unwrap_or(Value::Nil);
        // Recursive definitions capture their own cell.
        if association(target, env.clone()).is_none() {
            self.document_locals = Some(Value::pair(entry(target.clone(), Value::Nil), env));
        }
        let result = self.evaluate_bel(form);
        if result.is_err() { self.document_locals = prior; }
        result
    }

    fn export_binding(&mut self, form: Value) -> Result<Value> {
        let Namespace::Named(prefix) = &self.document_namespace else {
            return Err("export requires a named namespace".into());
        };
        let parts = proper_list(form.clone())?;
        let [_, Value::Symbol(name)] = parts.as_slice() else {
            return Err("expected (export name)".into());
        };
        let key = symbol(&format!("{prefix}/{name}"));
        let Some(Value::Pair(local)) = association(&parts[1], self.document_locals.clone().unwrap_or(Value::Nil)) else {
            return Err(format!("undefined local export: {name}"));
        };
        // Use ordinary global assignment for ownership, warnings and reloads.
        let write = list([symbol("set"), key.clone(), list([symbol("quote"), local.borrow().1.clone()])]);
        if let (Value::Pair(call), Value::Pair(site)) = (&write, form) {
            if let Some(source) = site.source.get() { let _ = call.source.set(source.clone()); }
        }
        let locals = self.document_locals.take();
        let result = self.evaluate_bel(write);
        self.document_locals = locals;
        result?;
        let Some(Value::Pair(global)) = association(&key, self.globals["globe"].clone()) else {
            return Err(format!("unable to publish {name}"));
        };
        let group = self.exports.entry(Rc::as_ptr(&global)).or_insert_with(||
            Rc::new(std::cell::RefCell::new(vec![Rc::downgrade(&global)]))).clone();
        if self.exports.insert(Rc::as_ptr(&local), group.clone()).is_none() {
            group.borrow_mut().push(Rc::downgrade(&local));
        }
        Ok(Value::Nil)
    }

    pub(super) fn load_repl(&mut self) -> Result<()> {
        let trusted = self.has_bundled_compiler();
        self.evaluate_source(Source::Bundled("repl.rbel.md"))?;
        if trusted {
            self.activate_bundled_compiler(true);
        }
        Ok(())
    }

    fn has_bundled_compiler(&self) -> bool {
        self.bundled_compiler.as_ref().is_some_and(|initial| {
            initial.expansion == self.expansion_revision
                || initial.dependencies == Some(self.compiler_dependencies())
        })
    }

    fn compiler_dependencies(&self) -> CompilerDependencies {
        (self.syntax_revision, self.globals.revision, self.private_sources.revision.get())
    }

    // Only call immediately after attaching an authentic bundled embedded image.
    // Generic image restoration and later compiler attachment never renew this seal.
    pub(super) fn seal_trusted_bundled_dependencies(&mut self) {
        if self.trusted_bundled_dependencies.is_none()
            && self.bundled_compiler.as_ref().is_some_and(|state|
                state.dependencies == Some(self.compiler_dependencies()))
        {
            self.trusted_bundled_dependencies = Some(self.compiler_dependencies());
            #[cfg(rbel_startup_images)]
            {
                self.image_let = base::ImageLetMacros::certify(self);
                self.short_circuit = base::aot::ShortCircuitMacros::certify(self);
                self.fixed_quasiquote = base::aot::FixedQuasiquote::certify(self);
                self.binding_template = base::aot::BindingTemplate::certify(self);
                self.public_leaf_quote = base::aot::canonical_public_leaf_quote(self);
                base::aot::install_public_branch(self);
                self.public_function_constructor = base::aot::canonical_immediate_public_function(self);
                base::aot::install_function_macro_route(self);
                base::aot::install_public_function_constructor(self);
                self.direct_scope = base::aot::certify_direct_scope(self);
                if let Some(quote) = base::aot::projection_sources_protected(self) {
                    self.library.seal_projection_sources(quote);
                }
                base::aot::install_public_case_selection(self);
                self.private_case = base::aot::PrivateCase::certify(self);
                self.library.insertions = base::aot::RightInsertion::compile(self);
            }
        }
    }

    #[cfg(rbel_startup_images)]
    fn private_controls_current(&self) -> bool {
        !self.private_sources.owner.foreign.get()
    }

    // Only the constructor call graph depends on these particular sites.
    // Keep unrelated generated callers on their original installed plans.
    #[cfg(rbel_startup_images)]
    #[inline]
    fn list_controls_current(&self) -> bool {
        self.private_controls_current() || self.check_list_controls()
    }

    #[cfg(rbel_startup_images)]
    #[cold]
    fn check_list_controls(&self) -> bool {
        let owner = &self.private_sources.owner;
        if let Some(result) = owner.list_current.get() { return result; }
        fn clear(source: &Value, sites: &[std::rc::Weak<crate::Pair>], fuel: &mut usize) -> bool {
            let Value::Pair(pair) = source else { return true };
            if *fuel == 0 || sites.iter().any(|other| other.as_ptr() == Rc::as_ptr(pair)) {
                return false;
            }
            *fuel -= 1;
            let fields = pair.borrow();
            clear(&fields.0, sites, fuel) && clear(&fields.1, sites, fuel)
        }
        let sites = owner.displaced.borrow();
        // Append recursively uses apply, while cons delegates to reduce.
        // Inspect their actual syntax, including static application templates.
        let current = ["list", "append", "cons", "reduce", "bootstrap-apply-arguments",
            "bootstrap-apply-join-form", "bootstrap-apply-form"].iter().all(|name|
            matches!(self.globals.get(*name), Some(Value::Closure(helper))
                if clear(&helper.body, &sites, &mut 128)));
        owner.list_current.set(Some(current));
        current
    }

    // In a single machine no membership lookup is needed. Independent
    // evaluators invalidate each other only on shared private syntax.
    #[cfg(rbel_startup_images)]
    fn note_private_control_fill(&self, pair: &crate::Pair) {
        if !pair.compiled_syntax.get() { return; }
        PRIVATE_SOURCES.with_borrow(|groups| {
            for group in groups {
                if group.as_ptr() == Rc::as_ptr(&self.private_sources) { continue; }
                let Some(group) = group.upgrade() else { continue };
                let owner = &group.owner;
                if Rc::ptr_eq(owner, &self.private_sources.owner) { continue; }
                owner.note_foreign_fill(pair);
            }
        });
    }

    fn trusted_bundled_dependencies_current(&self) -> bool {
        self.trusted_bundled_dependencies == Some(self.compiler_dependencies())
    }

    pub(super) fn protect_bundled_compiler(&mut self) {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if self.bundled_compiler.as_ref().is_some_and(|state| state.dependencies.is_none())
            && self.has_bundled_compiler() && base::aot::protect_dependencies(self, None)
        {
            let dependencies = self.compiler_dependencies();
            self.bundled_compiler.as_mut().unwrap().dependencies = Some(dependencies);
        }
    }

    pub(super) fn activate_bundled_compiler(&mut self, _include_repl: bool) {
        self.activate_bundled_compiler_with_data(_include_repl, None);
    }

    // Test recorders hold host-owned output data outside the document. They
    // can identify that one root when attaching the compiler to their hooks.
    #[cfg(test)]
    pub(super) fn activate_bundled_compiler_for_test_data(&mut self, name: &str) {
        let data = self.globals.get(name).expect("test data binding").clone();
        self.activate_bundled_compiler_with_data(false, Some((name, &data)));
    }

    fn activate_bundled_compiler_with_data(&mut self, _include_repl: bool, _data_root: Option<(&str, &Value)>) {
        // Reattaching after a shared syntax edit must expire the same
        // trusted image plans as an edit made through this evaluator.
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if self.trusted_bundled_dependencies.is_some_and(|(local, globals, _)|
            local == self.syntax_revision && globals == self.globals.revision)
            && !self.library_definitions_current()
        {
            self.syntax_revision += 1;
        }
        #[cfg(rbel_startup_images)]
        { self.repl_field_bindings = None; }
        self.bundled_compiler = Some(BundledCompiler {
            repl: false,
            expansion: self.expansion_revision,
            dependencies: None,
        });
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        let full = base::aot::attach(self, _include_repl, _data_root);
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if full || (_include_repl && base::aot::attach(self, false, _data_root)) {
            self.bundled_compiler.as_mut().unwrap().repl = full && _include_repl;
            let mut library = library::Library::prepare(&self.globals);
            library.preserve_comparison_registry(&self.library);
            self.library = library;
            let dependencies = self.compiler_dependencies();
            self.bundled_compiler.as_mut().unwrap().dependencies = Some(dependencies);
            #[cfg(rbel_startup_images)]
            if full && _include_repl {
                self.repl_field_bindings = base::aot::ReplFieldBindings::certify(self);
            }
        }
    }

    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) fn enable_spike_async(&mut self) -> Result<()> {
        let Some(Value::Closure(closure)) = self.globals.get("applyprim") else {
            return Err("bundled primitive dispatcher was not installed".into());
        };
        self.spike_applyprim = Some(closure.clone());
        Ok(())
    }

    pub(super) fn runtime_form(&mut self, form: Value) -> Result<Value> {
        self.eval(form, &Scope::default(), 0)
    }

    pub(super) fn document_output(&mut self, form: Value) -> Result<bool> {
        let predicate = self.globals.get("document-output-p").cloned()
            .ok_or("bundled Bel output policy was not installed")?;
        self.call(predicate, vec![form], &Scope::default(), 0)
            .map(|value| !matches!(value, Value::Nil))
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn public_plan(&mut self, form: &Value) -> Option<Value> {
        let Value::Pair(pair) = form else { return None };
        // The top-level planner handles literal forms, strings and applications
        // with named operators. A computed operator goes through ordinary evaluation.
        if matches!(pair.borrow().0, Value::Pair(_))
            || self.bundled_compiler.as_ref()?.dependencies != Some(self.compiler_dependencies())
        {
            return None;
        }
        if let Some((source, plan, revision)) = &self.public_plan {
            if *revision == self.expansion_revision && identical(source, form) {
                return plan.clone();
            }
        }
        // A cache hit already checked forms at the same mutation revision.
        if !self.library.initial_forms(self.globals.get("globe")?) {
            return None;
        }
        let plan = base::aot::make_public_plan(self, form.clone());
        self.public_plan = Some((form.clone(), plan.clone(), self.expansion_revision));
        plan
    }

    pub(super) fn evaluate_bel(&mut self, form: Value) -> Result<Value> {
        let _profile_scope = base::function_observer::EvaluationScope::enter(&self.profile_control);
        let _observation = if super::observe::enabled() {
            let label = match &form {
                Value::Pair(pair) => match &pair.borrow().0 {
                    Value::Symbol(name) if name.len() <= 80 && name.chars().all(|c|
                        c.is_ascii_alphanumeric() || "_-/?!*+<>=.".contains(c)) =>
                        format!("evaluating {name} (execution or uninstrumented wait)"),
                    _ => "evaluating RBel form (execution or uninstrumented wait)".to_owned(),
                },
                _ => "evaluating RBel form (execution or uninstrumented wait)".to_owned(),
            };
            Some(super::observe::enter(&label))
        } else { None };
        // The stop command is control-plane work, not part of the trace.
        let trace_control = match &form {
            Value::Pair(pair) => matches!(&pair.borrow().0, Value::Symbol(name) if name.as_ref() == "std/trace/stop"),
            _ => false,
        };
        let paused_trace = if trace_control { self.trace.clone() } else { None };
        if let Some(trace) = &paused_trace { trace.pause(true); }
        let span = self.trace.as_ref().and_then(|trace| {
            if let Value::Pair(pair) = &form {
                if let Value::Symbol(name) = &pair.borrow().0 {
                    return trace.begin(name);
                }
            }
            trace.begin("rbel/evaluate")
        });
        base::function_observer::refresh(self);
        let profiling = base::function_observer::start(self)?;
        let result = self.evaluate_bel_inner(form);
        let profile_result = if profiling { base::function_observer::finish() } else { Ok(()) };
        if let Some(guard) = self.character_guard.as_mut() { guard.sweep_pending(); }
        super::trace::finish(span, if result.is_ok() { "ok" } else { "error" });
        if let Some(trace) = &paused_trace { trace.pause(false); }
        profile_result?;
        result
    }

    fn evaluate_bel_inner(&mut self, form: Value) -> Result<Value> {
        // Global-only compiled plans cannot resolve lexical shadowing.
        if let Some(env) = &self.document_locals {
            let stack = list([list([form, env.clone()])]);
            let machine = list([Value::Nil, self.globals["globe"].clone()]);
            return self.runtime_call("ev", vec![stack, Value::Nil, machine])
                .map_err(|error| format!("Bel evaluator: {error}"));
        }
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if !base::function_observer::active() {
            if let Some(plan) = self.public_plan(&form) {
                // Public plans are effect-free and may be retried in Bel. A
                // character-table lookup declines at the actual host call, where
                // its arguments are known, because that call lacks the Bel stack.
                let span = self.trace.as_ref().and_then(|trace| trace.begin("rbel/compiled-entry"));
                let previous = std::mem::replace(&mut self.compiled_character_check, true);
                let result = self.eval_public_plan(plan);
                self.compiled_character_check = previous;
                super::trace::finish(span, if result.is_ok() { "ok" } else { "fallback" });
                if let Ok(value) = result { return Ok(value); }
            }
        }
        let evaluator = self.globals.get("bootstrap-evaluator").cloned()
            .ok_or("bundled Bel evaluator was not installed")?;
        let span = self.trace.as_ref().and_then(|trace| trace.begin("rbel/reference-entry"));
        let result = self.call(evaluator, vec![form], &Scope::default(), 0)
            .map_err(|error| format!("Bel evaluator: {error}"));
        super::trace::finish(span, if result.is_ok() { "ok" } else { "error" });
        result
    }

    fn printer_tree_seen(&mut self, cell: &Value, seen: &Value) -> Option<bool> {
        let Some((identities, previous, previous_seen)) = self.printer_seen.as_mut() else { return None };
        let valid = match (seen, &*previous) {
            (Value::Nil, Value::Nil) => true,
            (Value::Pair(head), Value::Pair(_)) => {
                let fields = head.borrow();
                identical(&fields.0, previous) && identical(&fields.1, previous_seen)
            },
            _ => false,
        };
        let Value::Pair(pair) = cell else {
            self.printer_seen = None;
            return None;
        };
        if !valid {
            self.printer_seen = None;
            return None;
        }
        let repeated = !identities.insert(Rc::as_ptr(pair));
        *previous = cell.clone();
        *previous_seen = seen.clone();
        Some(repeated)
    }

    pub(super) fn format_value(&mut self, value: Value) -> Result<String> {
        if self.formatting {
            return Err("Bel printer is already running".into());
        }
        if !self.has_printer_bindings() {
            return Err("Bel printer was not initialized".into());
        }
        if self.stable_embedded_printer_spelling() {
            if let Some(report) = report_text::render(&value) { return Ok(report); }
            self.printer_seen = Some((std::collections::HashSet::new(), Value::Nil, Value::Nil));
        }
        self.formatting = true;
        let result = self.runtime_call("rbel/print-text", vec![value]);
        self.printer_seen = None;
        self.formatting = false;
        super::document_repl::bel_text(result?)
    }

    pub(super) fn error_text(&mut self, value: Value) -> String {
        if !self.formatting && self.has_printer_bindings() {
            match self.format_value(value.clone()) {
                Ok(text) => return text,
                // Error tags remain useful when the evaluator itself cannot
                // call its printer. Other values need the Bel formatter.
                Err(error) => return match value {
                    Value::Symbol(name) => name.to_string(),
                    _ => format!("could not print Bel error: {error}"),
                },
            }
        }
        match value {
            Value::Symbol(name) => name.to_string(),
            _ => "Bel raised an error before its printer was available".into(),
        }
    }

    // Share one live-cell index between ordinary and bounded compiler lookup.
    // Positions count every spine cell, including nil entries ordinary lookup
    // has always ignored. Compiler admission reuses only a complete live index.
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn public_cell(&mut self, key: &Value, entries: &Value) -> Option<Value> {
        let Value::Symbol(key) = key else { return None };
        if !identical(entries, self.globals.get("globe")?) { return None }
        let fresh = self.public_cells.as_ref().is_some_and(|index|
            index.revision == character_guard::globe_revision() && identical(&index.root, entries));
        if !fresh {
            let mut cells = HashMap::new();
            let mut cursor = entries.clone();
            let mut seen = std::collections::HashSet::new();
            let mut extent = 0usize;
            let mut all_pair_entries = true;
            while let Value::Pair(link) = cursor {
                if !seen.insert(Rc::as_ptr(&link)) { return None }
                link.character_watch.set(link.character_watch.get() | 12);
                extent += 1;
                let (cell, rest) = link.borrow().clone();
                match &cell {
                    Value::Pair(pair) => {
                        pair.character_watch.set(pair.character_watch.get() | 12);
                        if let Value::Symbol(name) = &pair.borrow().0 {
                            cells.entry(name.clone()).or_insert_with(|| (cell.clone(), extent));
                        }
                    }
                    Value::Nil => all_pair_entries = false,
                    _ => return None,
                }
                cursor = rest;
            }
            if !matches!(cursor, Value::Nil) { return None }
            self.public_cells = Some(PublicCellIndex {
                revision: character_guard::globe_revision(), root: entries.clone(),
                cells, extent, all_pair_entries,
            });
        }
        Some(self.public_cells.as_ref()?.cells.get(key)
            .map_or(Value::Nil, |(cell, _)| cell.clone()))
    }

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn compiler_public_cell(&self, key: &Value, entries: &Value, limit: usize) -> Option<Value> {
        let Value::Symbol(key) = key else { return None };
        // Never add a speculative scan before the original bounded walk. A
        // cold/stale index declines in O(1); ordinary lookup alone rebuilds it.
        if !identical(entries, self.globals.get("globe")?) { return None }
        let index = self.public_cells.as_ref()?;
        if index.revision != character_guard::globe_revision() || !identical(&index.root, entries) {
            return None;
        }
        match index.cells.get(key) {
            Some((cell, position)) if *position <= limit => Some(cell.clone()),
            Some(_) => None,
            None if index.extent <= limit => Some(Value::Nil),
            None => None,
        }
    }

    pub(super) fn values_equal(&mut self, actual: Value, expected: Value) -> Result<bool> {
        if let Some(equality) = self.globals.get("=").cloned() {
            if matches!((&equality, &self.reference_equality),
                (Value::Closure(current), Some(reference)) if Rc::ptr_eq(current, reference)) {
                return Primitive::CompactEqual.call(self, &[actual, expected])
                    .map(|value| !matches!(value, Value::Nil));
            }
            return self.call(equality, vec![actual, expected], &Scope::default(), 0)
                .map(|value| !matches!(value, Value::Nil));
        }
        Ok(structurally_equal(&actual, &expected))
    }
}

pub(super) fn unsigned_value(n: u32) -> Value {
    integer_value(i64::from(n))
}

// Callers supply canonical signed decimal digits. Saved data and JSON
// use the same compact representation beyond three digits.
pub(super) fn integer_from_digits(signed: &str) -> Value {
    if let Ok(n @ -999..=999) = signed.parse::<i64>() {
        return integer_value(n);
    }
    list([symbol("lit"), symbol("num"), symbol("foreign"), symbol("integer"),
        list([symbol("foreign-integer"), text_value(signed)])])
}

pub(super) fn integer_value(n: i64) -> Value {
    let truth = Value::truth(true);
    let numerator = Value::list((0..n.unsigned_abs()).map(|_| truth.clone()), Value::Nil);
    integer_parts(n, numerator)
}

pub(super) fn deferred_integer(n: i64) -> Option<Value> {
    #[cfg(rbel_startup_images)]
    if let Ok(count @ 2..) = u16::try_from(n.unsigned_abs()) {
        if planner::defer_units(count) {
            let numerator = Value::pair(Value::truth(true), Value::Nil);
            if let Value::Pair(root) = &numerator {
                root.pending_units.set(count - 1);
            }
            return Some(integer_parts(n, numerator));
        }
    }
    None
}

fn integer_parts(n: i64, numerator: Value) -> Value {
    let denominator = list([Value::truth(true)]);
    list([symbol("lit"), symbol("num"),
        list([symbol(if n < 0 { "-" } else { "+" }), numerator, denominator.clone()]),
        list([symbol("+"), Value::Nil, denominator])])
}

pub(super) fn integer(value: &Value) -> Option<i64> {
    let fields = proper_list(value.clone()).ok()?;
    let [Value::Symbol(lit), Value::Symbol(num), real, imaginary] = fields.as_slice() else { return None };
    if lit.as_ref() != "lit" || num.as_ref() != "num" { return None; }
    fn component(value: &Value) -> Option<i64> {
        let fields = proper_list(value.clone()).ok()?;
        let [Value::Symbol(sign), numerator, denominator] = fields.as_slice() else { return None };
        let unit = |value: &Value| matches!(value, Value::Symbol(digit) if digit.as_ref() == "t");
        let denominator = proper_list(denominator.clone()).ok()?;
        if denominator.len() != 1 || !unit(&denominator[0]) { return None; }
        if let Value::Pair(root) = numerator {
            if let Some(length) = root.pending_length() {
                return match sign.as_ref() {
                    "+" => Some(length as i64), "-" => Some(-(length as i64)), _ => None,
                };
            }
        }
        let digits = proper_list(numerator.clone()).ok()?;
        if !digits.iter().all(unit) { return None; }
        let magnitude = i64::try_from(digits.len()).ok()?;
        match sign.as_ref() { "+" => Some(magnitude), "-" => Some(-magnitude), _ => None }
    }
    if component(imaginary)? != 0 { return None; }
    component(real)
}

pub(super) fn text_value(text: &str) -> Value {
    list(text.chars().map(Value::Character).collect::<Vec<_>>())
}

pub(super) fn source_text(text: &str, file: Option<Rc<Source>>, first_line: usize) -> Value {
    let Some(file) = file else { return text_value(text) };
    let mut line = first_line + text.bytes().filter(|&byte| byte == b'\n').count();
    let mut site = Rc::new(SourceSite { file: Some(file.clone()), line: Some(line) });
    let mut tail = Value::Nil;
    for character in text.chars().rev() {
        if character == '\n' {
            line -= 1;
            site = Rc::new(SourceSite { file: Some(file.clone()), line: Some(line) });
        }
        tail = Value::pair_at(Value::Character(character), tail, Some(site.clone()));
    }
    tail
}

pub(super) fn fence_words(line: &str) -> Value {
    list(line.split_whitespace().map(text_value).collect::<Vec<_>>())
}

#[cfg(test)]
#[test]
fn evaluator_foundation_and_future_frames_return_reference_values() {
    let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
    let mut failures = Vec::new();
    for (source, expected) in [
        ("(all (fn (x) (id x 'a)) '(a a))", "t"),
        ("(all (fn (x) (id x 'a)) '(a b))", "nil"),
        ("(some (fn (x) (id x 'b)) '(a b c))", "(b c)"),
        ("(reduce append '((a) (b) (c)))", "(a b c)"),
        ("(cons 'a '(b c))", "(a b c)"),
        ("(append '(a) '(b c))", "(a b c)"),
        ("(snoc '(a b) 'c)", "(a b c)"),
        ("(list 'a 'b)", "(a b)"),
        ("(map (fn (x) (join x nil)) '(a b))", "((a) (b))"),
        ("(= '(a b) '(a b))", "t"),
        ("(= '(a b) '(a c))", "nil"),
        ("(if (literal 't) t nil)", "t"),
        ("(literal 'a)", "nil"),
        ("(variable 'a)", "t"),
        ("(variable 't)", "nil"),
        ("(if (okenv '((x . value))) t nil)", "t"),
        ("(okenv '((x . value) invalid))", "nil"),
        ("(if (okstack '((expression nil))) t nil)", "t"),
        ("(okstack '((expression)))", "nil"),
        ("(if (oktoparm '(o x)) t nil)", "t"),
        ("(oktoparm '(o x fallback extra))", "nil"),
        ("(let cell (join 'x 'dynamic) (let stack (list (list (list smark 'bind cell) nil)) (id (binding 'x stack) cell)))", "t"),
        ("(let dynamic (join 'x 'dynamic) (let lexical (join 'x 'lexical) (let global (join 'x 'global) (let stack (list (list (list smark 'bind dynamic) nil)) (id (lookup 'x (list lexical) stack (list global)) dynamic)))))", "t"),
        ("(= (inwhere (list (list (list smark 'loc t) nil))) '(t))", "t"),
        ("(let frame (future-frame (fn (s r m) 'hit)) (and (id (car (car frame)) smark) (id ((caddr (car frame)) nil nil nil) 'hit)))", "t"),
        ("(evmark (list 'fut (fn (s r m) 'hit)) nil nil nil (list nil globe))", "hit"),
        ("(evmark '(bind) nil nil '(hit) (list nil globe))", "hit"),
        ("(let x 'value `(literal ,x))", "(literal value)"),
        ("(let saved forms (let added (form audit-signal (args a s r m) (mev s (cons 'hit r) m)) (let result (bel '(audit-signal)) (let restored (rbel-bind 'forms saved) result))))", "hit"),
    ] {
        let form = super::Reader::new(source).read_one().unwrap();
        match evaluator.runtime_form(form) {
            Ok(result) if structurally_equal(&result, &super::Reader::new(expected).read_one().unwrap()) => (),
            Ok(_) => failures.push(format!("{source}: expected {expected}")),
            Err(error) => failures.push(format!("{source}: {error}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(test)]
#[test]
fn evaluator_helpers_are_reached_with_checked_results() {
    // Rebind one private evaluator helper at a time to a forwarding wrapper.
    // A passing case must both hit that live binding and produce the expected
    // Bel result; the wrapper deliberately prevents a stale shortcut.
    let cases = [
        ("literal", "(bel/id 'a 'a)", "t"),
        ("variable", "(bel/id 'a 'a)", "t"),
        ("ev", "(bel/id 'a 'a)", "t"),
        ("vref", "((fn (x) x) 'hit)", "hit"),
        ("lookup", "((fn (x) x) 'hit)", "hit"),
        ("binding", "(dyn x 'hit x)", "hit"),
        ("inwhere", "((fn (x) x) 'hit)", "hit"),
        ("if2", "(if nil 'miss 'hit)", "hit"),
        ("dyn2", "(dyn x 'hit x)", "hit"),
        ("evcall", "(bel/id 'a 'a)", "t"),
        ("evcall2", "(bel/id 'a 'a)", "t"),
        ("applyf", "(bel/id 'a 'a)", "t"),
        ("applylit", "(bel/id 'a 'a)", "t"),
        ("applyprim", "(bel/id 'a 'a)", "t"),
        ("okenv", "((fn (x) x) 'hit)", "hit"),
        ("okparms", "((fn (x) x) 'hit)", "hit"),
        ("applyclo", "((fn (x) x) 'hit)", "hit"),
        ("pass", "((fn (x) x) 'hit)", "hit"),
        ("destructure", "((fn ((x y)) y) '(a hit))", "hit"),
        ("typecheck", "((fn ((t x bel/symbol)) x) 'hit)", "hit"),
        ("applycont", "(ccc (fn (k) (k 'hit)))", "hit"),
        ("applycont", "(bel/eif problem (ccc (fn (k) (k))) problem nil)", "wrong-no-args"),
        ("okstack", "(ccc (fn (k) (k 'hit)))", "hit"),
        ("protected", "(bel/catch (after (throw 'hit) 'cleanup))", "hit"),
        ("sigerr", "(bel/eif e ((fn (x) x)) e nil)", "underargs"),
        ("applym", "((bel/macro (x) x) 'hit)", "hit"),
        ("mev", "(bel/id 'a 'a)", "t"),
        ("sched", "(thread 'hit)", "hit"),
        ("oktoparm", "((fn (x (o y x)) y) 'hit)", "hit"),
        ("destructure", "(bel/eif problem ((fn ((x y)) y) 'atom) problem nil)", "atom-arg"),
        ("typecheck", "(bel/eif problem ((fn ((t x bel/symbol)) x) '(not-a-symbol)) problem nil)", "mistype"),
    ];
    let mut failures = Vec::new();
    for (name, expression, expected) in cases {
        let mut evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
        let source = format!("(let original {name}\n\
            (let seen (list nil)\n\
              (let wrapper (fn args (let changed (xar seen t) (apply original args)))\n\
                (let installed (rbel-bind '{name} wrapper)\n\
                  (let reset (xar seen nil)\n\
                    (let result (bel '{expression})\n\
                      (let restored (rbel-bind '{name} original)\n\
                        (if (and (car seen) (= result '{expected})) t (err 'not-reached-or-wrong-result)))))))))");
        let result = super::Reader::new(&source).read_one()
            .map_err(|error| error.to_string())
            .and_then(|form| evaluator.runtime_form(form));
        match result {
            Ok(value) if identical(&value, &symbol("t")) => eprintln!("PASS {name}"),
            Ok(_) => failures.push(format!("{name}: returned a non-true result")),
            Err(error) => failures.push(format!("{name}: {error}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(test)]
#[test]
fn restored_image_has_reference_evaluator_bindings() {
    let evaluator = Evaluator::bundled_document("scratch.rbel.md").unwrap();
    for name in [
        "all", "some", "reduce", "cons", "append", "snoc", "list", "map", "=",
        "bel", "mev", "sched", "ev", "vref", "inwhere", "lookup", "binding",
        "future-frame", "fu", "evmark", "form", "if2", "dyn2", "evcall", "evcall2",
        "applym", "applyf", "applylit", "okenv", "okstack", "okparms", "oktoparm",
        "applyclo", "pass", "typecheck", "destructure", "applyprim", "sigerr",
        "applycont", "protected", "bquote",
    ] {
        assert!(evaluator.globals.contains_key(name), "missing evaluator binding {name}");
    }
    let forms = evaluator.globals.get("forms").expect("missing evaluator form registry");
    for name in ["quote", "if", "where", "dyn", "after", "ccc", "thread"] {
        assert!(value_for(&symbol(name), forms.clone()).is_some(), "missing evaluator form {name}");
    }
}

#[cfg(test)]
#[test]
fn cloned_scope_preserves_and_shadows_local_bindings() {
    let mut captured = Scope::default();
    for name in ["first", "second", "third"] {
        captured.insert(Rc::from(name), symbol("old"));
    }
    let mut child = captured.clone();
    for name in ["first", "second", "third"] {
        child.insert(Rc::from(name), symbol("new"));
        assert!(identical(captured.get(name).unwrap(), &symbol("old")));
        assert!(identical(child.get(name).unwrap(), &symbol("new")));
    }
    assert!(child.get("missing").is_none());
}
