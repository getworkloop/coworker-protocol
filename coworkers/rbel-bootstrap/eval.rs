#[cfg(any(rbel_startup_builder, rbel_startup_images))]
#[path = "startup_image.rs"]
mod startup_image;
#[path = "base.rs"]
mod base;
#[cfg(any(rbel_startup_images, rbel_compile_builder))]
#[path = "library.rs"]
mod library;

use super::{source::{Document, Source, SourceSite}, Value};
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

type Bindings = HashMap<Rc<str>, Value>;
type Result<T> = std::result::Result<T, String>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum ExecutionMode {
    #[default]
    Auto,
    Optimized,
    Reference,
}

impl ExecutionMode {
    pub(super) fn parse(value: &str) -> Result<Self> {
        match value {
            "auto" => Ok(Self::Auto),
            "optimized" => Ok(Self::Optimized),
            "reference" => Ok(Self::Reference),
            _ => Err(format!("invalid RBel execution mode {value:?}; expected auto, optimized, or reference")),
        }
    }

    pub(super) fn from_environment() -> Result<Self> {
        let mode = match std::env::var("RBEL_EXECUTION_MODE") {
            Ok(value) => Self::parse(&value)?,
            Err(std::env::VarError::NotPresent) => Self::Auto,
            Err(std::env::VarError::NotUnicode(_)) => return Err("RBEL_EXECUTION_MODE must be UTF-8".into()),
        };
        if mode == Self::Optimized && std::env::var_os("RBEL_AOT_DISABLE").is_some() {
            return Err("optimized mode cannot be combined with RBEL_AOT_DISABLE".into());
        }
        Ok(mode)
    }
}

const GLOBAL_CACHE_SLOTS: usize = 512;

#[cfg(test)]
thread_local! {
    pub(super) static WORKLOAD_EVALUATIONS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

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
    overflow_name_lengths: u64,
}

impl Scope {
    fn name_length_bit(name: &str) -> u64 {
        1 << (name.len() % u64::BITS as usize)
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

pub(super) struct Closure {
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    aot: std::cell::Cell<Option<base::aot::Plan>>,
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    aot_candidate: std::cell::Cell<Option<(&'static str, (usize, usize))>>,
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
    RegionBindPrefix, Subprocess, Json, Capability, Trace, CompactEqual, CompactIs, CompactCandidate, CompactMembership, DecimalIs,
}

struct BundledCompiler {
    repl: bool,
    expansion: u64,
    dependencies: Option<(u64, u64)>,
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
    pub(super) execution_mode: ExecutionMode,
    pub(super) execution_policy_active: bool,
    // Distinguishes policy diagnostics from ordinary speculative errors at
    // boundaries that otherwise decline and retry through the reference path.
    optimization_diagnostic_pending: std::cell::Cell<bool>,
    program_error_formatted: std::cell::Cell<bool>,
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) spike_applyprim: Option<Rc<Closure>>,
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) spike_suspended: Option<(String, Value, Value, Value)>,
    #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
    pub(super) spike_request_id: u64,

    globals: GlobalBindings,
    pub(super) trace: Option<super::trace::Trace>,
    pub(super) streams: super::streams::Streams,
    pub(super) capabilities: std::collections::HashMap<Rc<str>, Rc<dyn Fn(Value) -> Result<Value>>>,
    document: Document,
    origin: Option<Rc<Source>>,
    pub(super) block_kind: Option<&'static str>,
    pub(super) loaded_output: Vec<Value>,
    formatting: bool,
    printer_seen: Option<(std::collections::HashSet<*const super::Pair>, Value, Value)>,
    expansion_revision: u64,
    bundled_compiler: Option<BundledCompiler>,
    trusted_bundled_dependencies: Option<(u64, u64)>,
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

impl Evaluator {
    pub(super) fn set_execution_mode(&mut self, mode: ExecutionMode) {
        self.execution_mode = mode;
    }

    pub(super) fn configure_execution_mode(&mut self) -> Result<()> {
        self.set_execution_mode(ExecutionMode::from_environment()?);
        Ok(())
    }

    pub(super) fn call_workload(&mut self, callable: Value, args: Vec<Value>, scope: &Scope, depth: usize) -> Result<Value> {
        let was_active = std::mem::replace(&mut self.execution_policy_active, true);
        if !was_active { self.optimization_diagnostic_pending.set(false); }
        let result = self.call(callable, args, scope, depth);
        self.execution_policy_active = was_active;
        if !was_active { self.optimization_diagnostic_pending.set(false); }
        result
    }

    #[cfg(any(test, all(target_os = "wasi", rbel_wasm_embed)))]
    pub(super) fn resume_workload(&mut self, name: &str, arguments: Vec<Value>) -> Result<Value> {
        let was_active = std::mem::replace(&mut self.execution_policy_active, true);
        if !was_active { self.optimization_diagnostic_pending.set(false); }
        let result = self.runtime_call(name, arguments);
        self.execution_policy_active = was_active;
        if !was_active { self.optimization_diagnostic_pending.set(false); }
        result
    }

    fn active_execution_mode(&self) -> ExecutionMode {
        if self.execution_policy_active && !self.formatting { self.execution_mode } else { ExecutionMode::Auto }
    }

    fn optimization_unavailable(&self, name: &str, reason: &str) -> Result<()> {
        self.optimization_unavailable_in(self.active_execution_mode(), name, reason)
    }

    fn optimization_unavailable_in(&self, mode: ExecutionMode, name: &str, reason: &str) -> Result<()> {
        if mode == ExecutionMode::Optimized {
            if self.execution_policy_active { self.optimization_diagnostic_pending.set(true); }
            Err(format!("RBel optimization {name} unavailable: {reason}"))
        } else {
            Ok(())
        }
    }
}

pub(super) fn optimization_inventory() -> String {
    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    { return base::aot::optimization_inventory(); }
    #[cfg(not(any(rbel_startup_images, rbel_compile_builder)))]
    { "This build has no compiled optimization inventory.\n".into() }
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
                !matches!(evaluator.runtime_call("rbel/run-example-p", vec![symbol(kind)])?, Value::Nil)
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
        if trusted_setup && result.is_ok() && self.syntax_revision == previous_syntax {
            self.activate_bundled_compiler(active_repl);
        }
        result
    }

    pub(super) fn source(&self) -> Option<Rc<Source>> {
        self.origin.clone().or_else(|| self.document.chain.last().cloned().map(Rc::new))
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

    pub(super) fn evaluate_in_block(&mut self, kind: &'static str, form: Value) -> Result<Value> {
        let previous = self.block_kind.replace(kind);
        let result = self.evaluate_bel(form);
        self.block_kind = previous;
        result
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

    fn compiler_dependencies(&self) -> (u64, u64) {
        (self.syntax_revision, self.globals.revision)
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
                base::aot::install_public_case_selection(self);
                self.private_case = base::aot::PrivateCase::certify(self);
            }
        }
    }

    fn trusted_bundled_dependencies_current(&self) -> bool {
        self.trusted_bundled_dependencies == Some(self.compiler_dependencies())
    }

    pub(super) fn protect_bundled_compiler(&mut self) {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if self.bundled_compiler.as_ref().is_some_and(|state| state.dependencies.is_none())
            && self.has_bundled_compiler() && base::aot::protect_dependencies(self)
        {
            let dependencies = self.compiler_dependencies();
            self.bundled_compiler.as_mut().unwrap().dependencies = Some(dependencies);
        }
    }

    pub(super) fn activate_bundled_compiler(&mut self, _include_repl: bool) {
        #[cfg(rbel_startup_images)]
        { self.repl_field_bindings = None; }
        self.bundled_compiler = Some(BundledCompiler {
            repl: false,
            expansion: self.expansion_revision,
            dependencies: None,
        });
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        let full = base::aot::attach(self, _include_repl);
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if full || (_include_repl && base::aot::attach(self, false)) {
            self.bundled_compiler.as_mut().unwrap().repl = full && _include_repl;
            self.library = library::Library::prepare(&self.globals);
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

    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
    fn public_quote_applicable(&self, form: &Value) -> bool {
        if !self.bundled_compiler.as_ref().and_then(|state| state.dependencies)
            .is_some_and(|(syntax, _)| syntax == self.syntax_revision)
            || !self.globals.get("globe").is_some_and(|globe| self.library.certified_initial_forms(globe)) {
            return false;
        }
        let Value::Pair(call) = form else { return false; };
        let call = call.borrow();
        if !matches!(&call.0, Value::Symbol(name) if name.as_ref() == "quote") { return false; }
        let Value::Pair(operand) = &call.1 else { return false; };
        let proper = matches!(operand.borrow().1, Value::Nil);
        proper
    }

    pub(super) fn evaluate_bel(&mut self, form: Value) -> Result<Value> {
        #[cfg(test)]
        WORKLOAD_EVALUATIONS.with(|count| count.set(count.get() + 1));
        let was_active = std::mem::replace(&mut self.execution_policy_active, true);
        if !was_active { self.optimization_diagnostic_pending.set(false); }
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
        let span = self.trace.as_ref().and_then(|trace| {
            if let Value::Pair(pair) = &form {
                if let Value::Symbol(name) = &pair.borrow().0 {
                    return trace.begin(name);
                }
            }
            trace.begin("rbel/evaluate")
        });
        let result = self.evaluate_bel_inner(form);
        self.execution_policy_active = was_active;
        if !was_active { self.optimization_diagnostic_pending.set(false); }
        super::trace::finish(span, if result.is_ok() { "ok" } else { "error" });
        result
    }

    fn evaluate_bel_inner(&mut self, form: Value) -> Result<Value> {
        #[cfg(any(rbel_startup_images, rbel_compile_builder))]
        if self.execution_mode != ExecutionMode::Reference {
          if let Some(plan) = self.public_plan(&form) {
            let span = self.trace.as_ref().and_then(|trace| trace.begin("rbel/compiled-entry"));
            self.program_error_formatted.set(false);
            let result = self.eval(plan, &Scope::default(), 0);
            super::trace::finish(span, if result.is_ok() { "ok" } else { "error" });
            return match result {
                Ok(value) => Ok(value),
                Err(error) if self.optimization_diagnostic_pending.get() || self.program_error_formatted.get() =>
                    Err(format!("Bel evaluator: {error}")),
                Err(error) => {
                    let active = std::mem::replace(&mut self.execution_policy_active, false);
                    let rendered = self.error_text(symbol(&error));
                    self.execution_policy_active = active;
                    Err(format!("Bel evaluator: {rendered}"))
                }
            };
          } else if self.active_execution_mode() == ExecutionMode::Optimized && self.public_quote_applicable(&form) {
            self.optimization_unavailable("public planner quote", "planner declined or its dependencies changed")?;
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
        self.formatting = true;
        if self.stable_embedded_printer_spelling() {
            self.printer_seen = Some((std::collections::HashSet::new(), Value::Nil, Value::Nil));
        }
        let result = self.runtime_call("rbel/print-text", vec![value]);
        self.printer_seen = None;
        self.formatting = false;
        super::document_repl::bel_text(result?)
    }

    pub(super) fn error_text(&mut self, value: Value) -> String {
        self.program_error_formatted.set(true);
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
            index.revision == self.expansion_revision && identical(&index.root, entries));
        if !fresh {
            let mut cells = HashMap::new();
            let mut cursor = entries.clone();
            let mut seen = std::collections::HashSet::new();
            let mut extent = 0usize;
            let mut all_pair_entries = true;
            while let Value::Pair(link) = cursor {
                if !seen.insert(Rc::as_ptr(&link)) { return None }
                extent += 1;
                let (cell, rest) = link.borrow().clone();
                match &cell {
                    Value::Pair(pair) => {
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
                revision: self.expansion_revision, root: entries.clone(),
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
        if index.revision != self.expansion_revision || !identical(&index.root, entries) {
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
            return self.call(equality, vec![actual, expected], &Scope::default(), 0)
                .map(|value| !matches!(value, Value::Nil));
        }
        Ok(structurally_equal(&actual, &expected))
    }
}

pub(super) fn unsigned_value(n: u32) -> Value {
    integer_value(i64::from(n))
}

pub(super) fn integer_value(n: i64) -> Value {
    let truth = Value::truth(true);
    let numerator = Value::list((0..n.unsigned_abs()).map(|_| truth.clone()), Value::Nil);
    let denominator = list([truth]);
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

#[cfg(all(test, rbel_startup_images))]
#[test]
fn committed_public_plan_error_is_traced_as_error() {
    if !base::aot::has_generated_native_entries() || std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
    let mut evaluator = Evaluator::for_stdin_document().unwrap();
    let form = super::Reader::new("(car 'x)").read_one().unwrap();
    assert!(evaluator.public_plan(&form).is_some(), "expected a committed plan");
    let nonce = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let path = std::env::temp_dir().join(format!("rbel-plan-error-{}-{nonce}.tsv", std::process::id()));
    evaluator.trace = Some(super::trace::Trace::start(&path).unwrap());
    assert!(evaluator.evaluate_bel(form).is_err());
    evaluator.trace = None;
    let rows = std::fs::read_to_string(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(rows.lines().any(|row| row.contains("\tend\t") && row.contains("\trbel/compiled-entry\terror\t")), "{rows}");
    assert!(!rows.lines().any(|row| row.contains("\trbel/compiled-entry\tfallback\t")), "{rows}");
}
