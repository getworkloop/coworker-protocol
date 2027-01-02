#[cfg(feature = "scheduling")]
#[path = "scheduling/processes.rs"]
pub mod processes;
#[cfg(feature = "scheduling")]
#[path = "scheduling/queue.rs"]
mod queue;
#[cfg(feature = "scheduling")]
pub use queue::{Event, HostScheduler, ReplyToken, Request, RequestId};
#[cfg(feature = "scheduling")]
pub use eval::{Cleanup, Evaluation, SymbolRead, SymbolTurn, Turn};
mod data_cache;
mod native;
#[cfg(all(rbel_startup_images, unix))]
extern crate self as host;
#[cfg(all(rbel_startup_images, unix))]
#[path = "scheduling/store.rs"]
mod block_store;
pub mod wire;
pub use native::RbelValue;
pub use json::schema::JsonSchema;
/// An embedded RBel evaluator with host-supplied capabilities.
/// Each host owns its evaluator and registrations; callbacks are not stored in startup images.
pub struct RbelHost {
    evaluator: eval::Evaluator,
}

impl RbelHost {
    /// Report aggregate counters on drop when RBEL_PLANNER_STATS is enabled.
    /// Install once per process, outside individual evaluations.
    #[cfg(rbel_startup_images)]
    pub fn planner_report() -> impl Drop {
        eval::planner_stats::Report
    }

    /// Run the same checked benchmark document used by the standalone CLI.
    pub fn benchmark(path: &str) -> Result<(), String> {
        benchmark::run(path)
    }

    /// Create a fresh RBel evaluator with no host capabilities bound.
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            evaluator: eval::Evaluator::for_stdin_document()?,
        })
    }

    /// Bind one named capability. Requests and responses use JSON text.
    pub fn bind<F>(&mut self, name: &str, callback: F)
    where F: Fn(&str) -> Result<String, String> + 'static {
        self.evaluator.capabilities.insert(Rc::from(name), Rc::new(move |value| {
            let request = json::request(&eval::list([eval::symbol("encode"), value]))?;
            let request = document_repl::bel_text(request)?;
            let response = callback(&request)?;
            json::request(&eval::list([eval::symbol("decode"), eval::text_value(&response)]))
                .map_err(|error| format!("invalid capability response: {error}"))
        }));
    }

    /// Bind a host directory by its read-source capability. The host owns access
    /// to the backing store. A missing key never falls back to the local disk.
    pub fn use_source_capability(&mut self) -> Result<(), String> {
        let callback = self.evaluator.capabilities.get("read-source").cloned();
        #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
        if callback.is_none() && wasm_host::text_sources_enabled() {
            self.evaluator.document.bindings.hosted = Some(wasm_host::resolve_resource);
            self.evaluator.document.reader = Some(Rc::new(wasm_host::read_source));
            return Ok(());
        }
        #[cfg(not(all(target_os = "wasi", rbel_wasm_embed)))]
        if callback.is_none() { return Err("missing host capability: read-source".into()); }
        self.evaluator.document.reader = Some(Rc::new(move |key| {
            let request = eval::text_value(key);
            let result = match &callback {
                Some(read) => read(request)?,
                #[cfg(all(target_os = "wasi", rbel_wasm_embed))]
                None => wasm_host::call("read-source", request)?,
                #[cfg(not(all(target_os = "wasi", rbel_wasm_embed)))]
                None => return Err("missing read-source".into()),
            };
            // JSON null denotes a directory. Empty file contents are valid text.
            if matches!(&result, Value::Symbol(name) if name.as_ref() == "null") {
                return Ok(None);
            }
            document_repl::bel_text(result).map(Some)
        }));
        Ok(())
    }

    /// Load trusted local startup documents with the native CLI's resource
    /// flags. Keep each file's identity for delayed document-local reads.
    pub fn load_local_documents(&mut self, args: &[String]) -> Result<(), String> {
        let (bindings, paths) = source::LocalBindings::parse(args)?;
        if paths.is_empty() { return Err("expected a local document".into()); }
        self.evaluator.document.bindings = bindings;
        for path in paths {
            let file = std::fs::canonicalize(path).map_err(|e| format!("{path}: {e}"))?;
            self.evaluator.evaluate_source(source::Source::File(file))?;
        }
        Ok(())
    }

    /// Load active code blocks from an RBel document into this evaluator.
    pub fn load_document(&mut self, path: &std::path::Path) -> Result<(), String> {
        if self.evaluator.document.reader.is_some() {
            let name = path.to_str().ok_or("invalid source path")?;
            // Start at the host root. Keep the last successful entry as a
            // relative path origin, separate from the active load stack.
            let previous = self.evaluator.document.entry.take();
            let loaded = self.evaluator.document.resolve(name, None).and_then(|entry| {
                self.evaluator.evaluate_source(entry.clone())?;
                Ok(entry)
            });
            match loaded {
                Ok(entry) => self.evaluator.document.entry = Some(entry),
                Err(error) => {
                    self.evaluator.document.entry = previous;
                    return Err(error);
                }
            }
            return Ok(());
        }
        let source = std::fs::read_to_string(path).map_err(|error| error.to_string())?;
        self.load_document_source(path, &source)
    }

    /// Load a document supplied by an embedding host using RBel's document semantics.
    pub fn load_document_source(&mut self, path: &std::path::Path, source: &str) -> Result<(), String> {
        document::run_source(&mut self.evaluator, path, source, |_, _| Ok(())).map(|_| ())
    }

    /// Configure a native REPL after the standard editor has initialized.
    #[cfg(not(target_os = "wasi"))]
    pub fn run_repl(setup: impl FnOnce(&mut Self) -> Result<(), String>) -> Result<(), String> {
        let (evaluator, state, text) = document_repl::start("repl-start.rbel.md")?;
        let mut host = Self { evaluator };
        setup(&mut host)?;
        document_repl::run_prepared(host.evaluator, state, &text)
    }

    /// Evaluate one form and render its result using the REPL printer.
    pub fn eval_printed(&mut self, expression: &str) -> Result<String, String> {
        let form = document_repl::read_one(&mut self.evaluator, expression)?;
        let value = self.evaluator.evaluate_bel(form)?;
        self.evaluator.format_value(value)
    }

    /// Evaluate a host-supplied expression and keep its native result.
    pub fn eval_value(&mut self, expression: &str) -> Result<RbelValue, String> {
        let form = document_repl::read_one(&mut self.evaluator, expression)?;
        self.evaluator.evaluate_bel(form).map(RbelValue)
    }

    /// Evaluate one RBel expression and return a JSON-encoded result.
    pub fn eval_json(&mut self, expression: &str) -> Result<String, String> {
        self.eval_value(expression)?.to_json()
    }

    /// Call a Bel receiver with text supplied as data and return its JSON result.
    pub fn eval_text_json(&mut self, receiver: &str, text: &str) -> Result<String, String> {
        self.eval_text_value(receiver, text)?.to_json()
    }

    /// Supply text as data and keep the native result.
    pub fn eval_text_value(&mut self, receiver: &str, text: &str) -> Result<RbelValue, String> {
        self.eval_text_arguments(receiver, &[text])
    }

    /// Call a receiver with separate text arguments supplied as data.
    pub fn eval_text_arguments(&mut self, receiver: &str, texts: &[&str]) -> Result<RbelValue, String> {
        let receiver = document_repl::read_one(&mut self.evaluator, receiver)?;
        // Construct quoted arguments directly, without putting any text in source.
        let arguments = texts.iter().map(|text| eval::list([eval::symbol("quote"), eval::text_value(text)]));
        let call = eval::list(std::iter::once(receiver).chain(arguments));
        self.evaluator.evaluate_bel(call).map(RbelValue)
    }


}

#[cfg(all(target_os = "wasi", rbel_wasm_embed))]
mod wasm_host;
mod observe;
mod benchmark;
#[cfg(not(rbel_startup_builder))]
mod test_runner;
mod document;
mod document_repl;
mod eval;
mod json;
mod log_entry;
mod source;
mod streams;
mod subprocess;
mod trace;
pub mod timing;
#[cfg(test)]
mod loader_tests;

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::io::{self, IsTerminal, Read, Write};
use std::process::ExitCode;
use std::rc::Rc;
use std::str::Chars;

#[derive(Clone)]
enum Value {
    Nil,
    Symbol(Rc<str>),
    Character(char),
    // Surrogate code points are retained for interchange but are not Rust chars.
    Surrogate(u16),
    Stream(u32),
    Process(Rc<subprocess::Process>),
    Deadline(std::time::Instant),
    Closure(Rc<eval::Closure>),
    Primitive(eval::Primitive),
    Pair(Rc<Pair>),
}

struct HostExpansion {
    revision: u64,
    callable: Value,
    form: Value,
    immediate_call: Option<Box<ImmediateCall>>,
}

struct ImmediateCall {
    name: Rc<str>,
    operand: Value,
    target: Cell<Option<eval::Primitive>>,
}

// The low four watch bits belong to character and globe dependencies.
// Watch either field of any cell contributing to a cached unary length.
const UNARY_WATCH: u8 = 1 << 4;
#[cfg(all(feature = "scheduling", rbel_startup_images))]
const MAP_WATCH: u8 = 1 << 5;

// The syntax of a closure and the static expansions reachable from it
// may be shared by multiple evaluators on this thread.
#[cfg(rbel_startup_images)]
thread_local! {
    #[cfg(feature = "scheduling")]
    static MAP_WRITES: Cell<u64> = const { Cell::new(0) };
    static UNARY_WRITES: Cell<u64> = const { Cell::new(0) };
    static SYNTAX_WRITES: Cell<u64> = const { Cell::new(0) };
}

#[cfg(rbel_startup_images)]
fn note_syntax_write() {
    SYNTAX_WRITES.set(SYNTAX_WRITES.get().saturating_add(1));
}

// A peer can edit a VM instruction without changing the compiling
// evaluator's syntax revision. Receipt of a write only requires checking
// the decoded fields, not invalidating an unrelated closure or library.
thread_local! {
    static PROGRAM_WRITES: Cell<u64> = const { Cell::new(0) };
}

// Keep a fresh identity even for a number that has never been inspected.
// No remembered numeric value survives the first observation of either field.
enum PairParts {
    Ready((Value, Value)),
    // Nonempty UTF-8. No alias to a tail can exist until materialized.
    Text(Rc<str>),
    Small(i16),
    Refs(Box<log_entry::SavedRefs>),
}

impl PairParts {
    fn take_tail(&mut self) -> Value {
        match self {
            Self::Ready(parts) => std::mem::replace(&mut parts.1, Value::Nil),
            _ => Value::Nil,
        }
    }
}

struct Pair {
    restored: bool,
    parts: RefCell<PairParts>,
    compiled_syntax: Cell<bool>,
    private_source: Cell<bool>,
    public_syntax: Cell<bool>,
    library_binding_fields: Cell<u8>,
    compact_seen: Cell<bool>,
    character_watch: Cell<u8>,
    character_revision: Cell<u64>,
    // Cached lowering of trusted bootstrap instructions.
    host_expansion: RefCell<Option<Box<HostExpansion>>>,
    stable_expansion_shape: Cell<bool>,
    // A missing site distinguishes generated syntax from syntax read without a file.
    source: std::cell::OnceCell<Rc<source::SourceSite>>,
}

impl Drop for Pair {
    fn drop(&mut self) {
        // Release a uniquely owned list spine without recursing once per cell.
        let mut tail = self.parts.get_mut().take_tail();
        while let Value::Pair(pair) = tail {
            let Ok(mut pair) = Rc::try_unwrap(pair) else { break };
            tail = pair.parts.get_mut().take_tail();
        }
    }
}

impl Pair {
    #[cold]
    fn materialize(&self) {
        let value = match &*self.parts.borrow() {
            // Build exactly the original character list on first inspection
            // or mutation. The outer Rc retains its identity and watch state.
            PairParts::Text(text) => Value::list(text.chars().map(Value::Character), Value::Nil),
            PairParts::Small(n) => eval::integer_value(i64::from(*n)),
            PairParts::Refs(refs) => refs.expand(),
            PairParts::Ready(_) => return,
        };
        let Value::Pair(root) = value else { unreachable!() };
        self.parts.replace(PairParts::Ready(root.borrow().clone()));
    }

    #[inline]
    fn borrow(&self) -> std::cell::Ref<'_, (Value, Value)> {
        if !matches!(*self.parts.borrow(), PairParts::Ready(_)) {
            self.materialize();
        }
        std::cell::Ref::map(self.parts.borrow(), |parts| match parts {
            PairParts::Ready(pair) => pair,
            _ => unreachable!(),
        })
    }

    // All live pair edits, including writes through aliases and other
    // evaluators, invalidate the thread's last stack inspection.
    fn borrow_mut(&self) -> std::cell::RefMut<'_, (Value, Value)> {
        #[cfg(rbel_startup_images)]
        note_syntax_write();
        #[cfg(rbel_startup_images)]
        if self.character_watch.get() & UNARY_WATCH != 0 {
            UNARY_WRITES.set(UNARY_WRITES.get().saturating_add(1));
        }
        #[cfg(all(feature = "scheduling", rbel_startup_images))]
        if self.character_watch.get() & MAP_WATCH != 0 {
            MAP_WRITES.set(MAP_WRITES.get().saturating_add(1));
        }
        if self.compiled_syntax.get() {
            PROGRAM_WRITES.set(PROGRAM_WRITES.get().saturating_add(1));
        }
        if self.private_source.get() {
            eval::note_private_source_write(self);
        }
        eval::stack::invalidate();
        if !matches!(*self.parts.borrow(), PairParts::Ready(_)) {
            self.materialize();
        }
        std::cell::RefMut::map(self.parts.borrow_mut(), |parts| match parts {
            PairParts::Ready(pair) => pair,
            _ => unreachable!(),
        })
    }

    #[cfg(test)]
    fn replace(&self, parts: (Value, Value)) -> (Value, Value) {
        std::mem::replace(&mut *self.borrow_mut(), parts)
    }
}

#[derive(Clone, Copy)]
enum ValueType {
    Symbol,
    Character,
    Stream,
    Process,
    Deadline,
    Pair,
}

const TYPE_NAMES: [&str; 6] = ["symbol", "char", "stream", "subprocess", "deadline", "pair"];

impl Value {
    fn value_type(&self) -> ValueType {
        match self {
            Self::Nil | Self::Symbol(_) => ValueType::Symbol,
            Self::Character(_) | Self::Surrogate(_) => ValueType::Character,
            Self::Stream(_) => ValueType::Stream,
            Self::Process(_) => ValueType::Process,
            Self::Deadline(_) => ValueType::Deadline,
            Self::Pair(_) | Self::Closure(_) | Self::Primitive(_) => ValueType::Pair,
        }
    }

    fn type_name(&self) -> &'static str {
        TYPE_NAMES[self.value_type() as usize]
    }

    fn truth(value: bool) -> Self {
        thread_local! {
            static TRUE: Rc<str> = Rc::from("t");
        }
        if value { Self::Symbol(TRUE.with(Rc::clone)) } else { Self::Nil }
    }

    fn type_symbol(&self) -> Self {
        thread_local! {
            static TYPES: [Rc<str>; TYPE_NAMES.len()] = TYPE_NAMES.map(Rc::<str>::from);
        }
        Self::Symbol(TYPES.with(|types| types[self.value_type() as usize].clone()))
    }

    // A fresh borrow of the entire string or a decline. No cache survives
    // the first observation of either field, including through an alias.
    fn unforced_text(&self) -> Option<Rc<str>> {
        if let Self::Pair(cell) = self {
            if let PairParts::Text(text) = &*cell.parts.borrow() {
                return Some(Rc::clone(text));
            }
        }
        None
    }

    fn pair(car: Self, cdr: Self) -> Self {
        Self::pair_at(car, cdr, None)
    }

    fn pair_at(car: Self, cdr: Self, source: Option<Rc<source::SourceSite>>) -> Self {
        Self::from_parts(PairParts::Ready((car, cdr)), source)
    }

    fn from_parts(parts: PairParts, source: Option<Rc<source::SourceSite>>) -> Self {
        Self::Pair(Rc::new(Pair { restored: false, parts: RefCell::new(parts), compiled_syntax: Cell::new(false), private_source: Cell::new(false), public_syntax: Cell::new(false), library_binding_fields: Cell::new(0), compact_seen: Cell::new(false), character_watch: Cell::new(0), character_revision: Cell::new(0), host_expansion: RefCell::new(None), stable_expansion_shape: Cell::new(false), source: source.map(std::cell::OnceCell::from).unwrap_or_default() }))
    }

    fn list(items: impl DoubleEndedIterator<Item = Self>, tail: Self) -> Self {
        items.rev().fold(tail, |cdr, car| Self::pair(car, cdr))
    }

    fn with_source(self, source: Rc<source::SourceSite>) -> Self {
        let Self::Pair(pair) = self else { return self };
        let (car, cdr) = pair.borrow().clone();
        Self::pair_at(car, cdr, Some(source))
    }

    fn source_site(&self) -> Option<&Rc<source::SourceSite>> {
        match self {
            Self::Pair(pair) => pair.source.get(),
            _ => None,
        }
    }
}

const NAMED_CHARACTERS: [(&str, char); 5] =
    [("bel", '\x07'), ("tab", '\t'), ("lf", '\n'), ("cr", '\r'), ("sp", ' ')];

#[derive(Clone)]
struct Input<'a>(Chars<'a>, usize);

impl<'a> Input<'a> {
    fn rest(&self) -> &'a str { self.0.as_str() }

    fn peek(&self) -> Option<char> { self.0.clone().next() }

    fn next_if(&mut self, predicate: impl FnOnce(char) -> bool) -> Option<char> {
        self.peek().filter(|c| predicate(*c))?;
        self.next()
    }
}

impl Iterator for Input<'_> {
    type Item = char;
    fn next(&mut self) -> Option<char> {
        let next = self.0.next()?;
        self.1 += usize::from(next == '\n');
        Some(next)
    }
}

const READER_NESTING_LIMIT: usize = 128;

struct Reader<'a> {
    input: Input<'a>,
    symbols: HashSet<Rc<str>>,
    source: Option<Rc<source::Source>>,
}

impl<'a> Reader<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            input: Input(source.chars(), 1),
            symbols: HashSet::new(),
            source: None,
        }
    }

    fn symbol(&mut self, name: &str) -> Value {
        if name == "nil" {
            return Value::Nil;
        }
        if let Some(symbol) = self.symbols.get(name) {
            return Value::Symbol(symbol.clone());
        }
        let symbol: Rc<str> = Rc::from(name);
        self.symbols.insert(symbol.clone());
        Value::Symbol(symbol)
    }

    fn skip_trivia(&mut self) {
        loop {
            match self.input.peek() {
                Some(c) if c.is_whitespace() => {
                    self.input.next();
                }
                Some(';') => {
                    self.input.by_ref().find(|c| *c == '\n');
                }
                _ => return,
            }
        }
    }

    fn is_break(c: char) -> bool {
        c.is_whitespace() || r#"()'\";[]`,¦#"#.contains(c)
    }

    fn word(&mut self, first: char) -> String {
        let mut word = String::from(first);
        while let Some(c) = self.input.next_if(|c| !Self::is_break(c)) {
            word.push(c);
        }
        word
    }

    fn read_character(&mut self) -> Result<Value, &'static str> {
        let first = self.input.next().ok_or("expected a character after backslash")?;
        if Self::is_break(first) {
            return Ok(Value::Character(first));
        }
        let name = self.word(first);
        if name.len() == first.len_utf8() {
            return Ok(Value::Character(first));
        }
        NAMED_CHARACTERS
            .iter()
            .find(|(label, _)| *label == name)
            .map(|(_, character)| Value::Character(*character))
            .ok_or("unknown named character")
    }

    fn read_string(&mut self) -> Result<Value, &'static str> {
        let mut characters = Vec::new();
        while let Some(c) = self.input.next() {
            match c {
                '"' => return Ok(Value::list(characters.into_iter(), Value::Nil)),
                '\\' => characters.push(Value::Character(
                    self.input.next().ok_or("unterminated string escape")?,
                )),
                _ => characters.push(Value::Character(c)),
            }
        }
        Err("unterminated string")
    }

    fn read_list(
        &mut self, depth: usize, end: char, plain: bool,
        resolve: &mut impl FnMut(&mut Self, &str) -> Result<Value, &'static str>,
    ) -> Result<Value, &'static str> {
        let mut items = Vec::new();
        loop {
            self.skip_trivia();
            match self.input.peek() {
                Some(c) if c == end => {
                    self.input.next();
                    return Ok(Value::list(items.into_iter(), Value::Nil));
                }
                Some('.') if self.input.clone().nth(1).is_none_or(Self::is_break) => {
                    if plain { return Err("dotted tail requires the Bel reader"); }
                    self.input.next();
                    if items.is_empty() {
                        return Err("expected an element before dot");
                    }
                    let tail = self.read_form_with(depth, plain, resolve)?;
                    self.skip_trivia();
                    if self.input.next() != Some(end) {
                        return Err("expected closing parenthesis after dotted tail");
                    }
                    return Ok(Value::list(items.into_iter(), tail));
                }
                None => return Err("unterminated list"),
                _ => items.push(self.read_form_with(depth, plain, resolve)?),
            }
        }
    }

    fn read_form(&mut self, depth: usize) -> Result<Value, &'static str> {
        self.read_form_with(depth, false, &mut |reader, name| Ok(reader.symbol(name)))
    }

    fn read_form_with(
        &mut self, depth: usize, plain: bool,
        resolve: &mut impl FnMut(&mut Self, &str) -> Result<Value, &'static str>,
    ) -> Result<Value, &'static str> {
        if depth >= READER_NESTING_LIMIT || (plain && depth >= 32) {
            return Err("expression nesting exceeds the bootstrap reader limit");
        }
        self.skip_trivia();
        let line = self.input.1;
        let form = match self.input.next() {
            Some('(') => self.read_list(depth + 1, ')', plain, resolve),
            Some('[') if !plain => {
                let body = self.read_list(depth + 1, ']', plain, resolve)?;
                let parameter = self.symbol("_");
                let parameters = Value::list([parameter].into_iter(), Value::Nil);
                let function = self.symbol("fn");
                Ok(Value::list([function, parameters, body].into_iter(), Value::Nil))
            },
            Some(')') => Err("unexpected closing parenthesis"),
            Some(prefix @ ('\'' | '`' | ',')) if !plain || prefix == '\'' => {
                let expression = self.read_form_with(depth + 1, plain, resolve)?;
                let name = match prefix {
                    '\'' => "quote",
                    '`' => "quasiquote",
                    _ => "unquote",
                };
                Ok(Value::list([self.symbol(name), expression].into_iter(), Value::Nil))
            }
            Some('\\') if !plain => self.read_character(),
            Some('"') => self.read_string(),
            Some(c) if Self::is_break(c) => Err("syntax is outside the bootstrap reader subset"),
            Some(c) => {
                let name = self.word(c);
                if name == "." {
                    return Err("unexpected dot");
                }
                resolve(self, &name)
            }
            None => Err("expected a Bel expression"),
        }?;
        if let Value::Pair(pair) = &form {
            pair.source.get_or_init(|| Rc::new(source::SourceSite {
                file: self.source.clone(),
                line: self.source.as_ref().map(|_| line),
            }));
        }
        Ok(form)
    }

    fn read_one(&mut self) -> Result<Value, &'static str> {
        let expression = self.read_form(0)?;
        self.finish(expression)
    }

    fn read_plain(
        &mut self, resolve_word: impl FnMut(&str) -> Result<Value, &'static str>,
    ) -> Result<Value, &'static str> {
        let mut resolve_word = resolve_word;
        let expression = self.read_form_with(0, true, &mut |reader, word| {
            if word.as_bytes().first().is_some_and(u8::is_ascii_alphabetic)
                && word.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_/-".contains(&byte))
            {
                Ok(reader.symbol(word))
            } else {
                resolve_word(word)
            }
        })?;
        self.finish(expression)
    }

    fn finish(&mut self, expression: Value) -> Result<Value, &'static str> {
        self.skip_trivia();
        if self.input.peek().is_some() {
            return Err("expected exactly one Bel expression");
        }
        Ok(expression)
    }
}

#[cfg(not(rbel_startup_images))]
fn cli_runtime() -> Result<eval::Evaluator, String> {
    let mut evaluator = eval::Evaluator::bootstrap_core(source::Document::stdin()?)?;
    document::read_forms(include_str!("../../areas/rbel/base.bel"), None, |form| {
        evaluator.runtime_form(form).map(Some)
    })?;
    document::install_runtime_blocks(&mut evaluator, "cli.rbel.md")?;
    Ok(evaluator)
}

fn cli_action(args: &[String], terminal: bool) -> Result<Value, String> {
    #[cfg(not(rbel_startup_images))]
    let mut evaluator = cli_runtime()?;
    #[cfg(rbel_startup_images)]
    let mut evaluator = eval::Evaluator::decode_startup(source::Document::stdin()?,
        include_bytes!(concat!(env!("RBEL_STARTUP_IMAGES"), "/router.rbs")))?.0;
    let args = Value::list(args.iter().map(|arg| eval::text_value(arg)), Value::Nil);
    let terminal = if terminal { eval::symbol("t") } else { Value::Nil };
    evaluator.runtime_call("rbel/cli-action", vec![args, terminal])
}

#[cfg(not(rbel_startup_builder))]
fn cli_evaluator() -> Result<eval::Evaluator, String> {
    #[cfg(not(rbel_startup_images))]
    return eval::Evaluator::bundled_document("scratch.rbel.md");
    #[cfg(rbel_startup_images)]
    {
        eval::Evaluator::restore_embedded(source::Document::stdin()?, eval::EmbeddedImage::Eval)
            .map(|(evaluator, _)| evaluator)
    }
}

#[cfg(rbel_startup_builder)]
fn main() -> Result<(), String> {
    let directory = std::env::args_os().nth(1).ok_or("missing image output directory")?;
    let directory = std::path::Path::new(&directory);
    let write = |name: &str, image: &[u8]| {
        std::fs::write(directory.join(name), image)
            .map_err(|error| format!("{name}: {error}"))
    };
    write("router.rbs", &cli_runtime()?.encode_startup(&Value::Nil)?)?;
    let library = eval::Evaluator::for_stdin_document()?.encode_startup(&Value::Nil)?;
    #[cfg(rbel_compile_builder)]
    write("library.rbs", &eval::Evaluator::index_library(&library)?)?;
    #[cfg(not(rbel_compile_builder))]
    write("library.rbs", &library)?;
    let restore_library = || eval::Evaluator::restore_library(source::Document::stdin()?, &library);

    let mut scratch = restore_library()?;
    scratch.evaluate_source(source::Source::bundled("scratch.rbel.md")?)?;
    write("eval.rbs", &scratch.encode_startup(&Value::Nil)?)?;

    let startup = source::Source::bundled("repl-start.rbel.md")?;
    let text = startup.read()?;
    let (evaluator, state) = document_repl::prepare(restore_library()?, startup, &text)?;
    write("repl.rbs", &evaluator.encode_startup(&state)?)
}

#[cfg(not(rbel_startup_builder))]
fn main() -> ExitCode {
    #[cfg(all(rbel_startup_images, unix))]
    if std::env::args().nth(1).as_deref() == Some("--snapshot-worker") {
        return match eval::snapshot::worker() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => { eprintln!("snapshot worker: {e}"); ExitCode::FAILURE }
        };
    }
    #[cfg(all(rbel_startup_images, unix))]
    eval::snapshot::CLI.store(true, std::sync::atomic::Ordering::Relaxed);
    #[cfg(rbel_startup_images)]
    let _planner_report = eval::planner_stats::Report;
    #[cfg(unix)]
    let _observer = match observe::start() {
        Ok(server) => server,
        Err(error) => { eprintln!("rbel: observer unavailable: {error}"); None }
    };
    let args: Vec<_> = std::env::args().skip(1).collect();
    let (bindings, args) = match source::LocalBindings::parse(&args) {
        Ok(parsed) => parsed,
        Err(error) => { eprintln!("rbel: {error}"); return ExitCode::FAILURE; }
    };
    let action = match cli_action(args, io::stdin().is_terminal()) {
        Ok(action) => action,
        Err(error) => {
            eprintln!("rbel: {error}");
            return ExitCode::FAILURE;
        }
    };
    let action = if let Value::Pair(_) = action {
        let startup = eval::proper_list(action).and_then(|fields| match fields.as_slice() {
            [Value::Symbol(tag), source] if tag.as_ref() == "repl" => document_repl::bel_text(source.clone()),
            _ => Err("CLI router returned an invalid REPL action".into()),
        });
        return match startup.and_then(|source| document_repl::run(&source)) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("rbel: {error}");
                ExitCode::FAILURE
            }
        };
    } else if let Value::Symbol(action) = action {
        action
    } else {
        eprintln!("rbel: CLI router returned an invalid action");
        return ExitCode::FAILURE;
    };
    let result = match (action.as_ref(), args) {
        ("test", [_, rest @ ..]) => test_runner::run(rest, &bindings),
        ("stdin", []) => run_stdin(),
        ("read", [_, source]) => cli_evaluator().and_then(|mut evaluator| {
            let value = document_repl::read_one(&mut evaluator, source)?;
            print_result(&mut evaluator, value)
        }),
        ("eval", [_, sources @ ..]) => cli_evaluator().and_then(|evaluator| print_evaluations(evaluator, sources)),
        ("eval-with", [_, path, sources @ ..]) => {
            load_document(path, &[], &bindings, |_, _| Ok(())).and_then(|evaluator| print_evaluations(evaluator, sources))
        }
        ("benchmark", [_, path]) => benchmark::run_with_bindings(path, &bindings),
        ("file", [path, rest @ ..]) => load_document(path, rest, &bindings, print_result).map(|_| ()),
        ("usage", _) => {
            eprintln!("usage: rbel [--resource ID FILE]... [--override CONSUMER ~NAME FILE]... [<file> [args ...]] | --read '<expression>' | --eval '<expression>' ... | --eval-with <file> '<expression>' ... | --benchmark <file> | test [--dir DIR] [NAME|~@/FILE#ID ... | --list | --catalog | --register-native]");
            return ExitCode::from(2);
        }
        _ => Err(format!("CLI router returned an invalid action for these arguments: {action}")),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("rbel: {error}");
            ExitCode::FAILURE
        }
    }
}

fn load_document(path: &str, args: &[String], bindings: &source::LocalBindings, report: impl FnMut(&mut eval::Evaluator, Value) -> Result<(), String>) -> Result<eval::Evaluator, String> {
    let document = std::fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))?;
    let mut evaluator = eval::Evaluator::for_document(std::path::Path::new(path))?;
    evaluator.document.bindings = bindings.clone();
    // Set invocation-specific values after loading the startup image.
    if let Some(executable) = std::env::args().next() {
        let cell = evaluator.evaluate_bel(Reader::new("(get 'rbel/executable globe identical?)").read_one()?)?;
        evaluator.runtime_call("xdr", vec![cell, eval::text_value(&executable)])?;
    }
    if !args.is_empty() {
        let cell = evaluator.evaluate_bel(Reader::new("(get 'rbel/args globe identical?)").read_one()?)?;
        let values = eval::list(args.iter().map(|arg| eval::text_value(arg)));
        evaluator.runtime_call("xdr", vec![cell, values])?;
    }
    evaluate_document(path, &document, evaluator, report)
}

fn evaluate_document(
    label: &str,
    document: &str,
    evaluator: eval::Evaluator,
    report: impl FnMut(&mut eval::Evaluator, Value) -> Result<(), String>,
) -> Result<eval::Evaluator, String> {
    let mut host = RbelHost { evaluator };
    wire::bind_private(&mut host);
    #[cfg(all(rbel_startup_images, unix))]
    eval::snapshot::bind_writer(&mut host);
    document::run_source(&mut host.evaluator, std::path::Path::new(label), document, report)?;
    Ok(host.evaluator)
}

fn run_stdin() -> Result<(), String> {
    let stdin = io::stdin();
    let mut document = String::new();
    stdin.lock().read_to_string(&mut document)
        .map_err(|error| format!("stdin: {error}"))?;
    evaluate_document("stdin", &document, eval::Evaluator::for_stdin_document()?, print_result).map(|_| ())
}

fn print_result(evaluator: &mut eval::Evaluator, value: Value) -> Result<(), String> {
    let text = evaluator.format_value(value)?;
    writeln!(io::stdout().lock(), "{text}").map_err(|error| error.to_string())
}

fn print_evaluations(mut evaluator: eval::Evaluator, sources: &[String]) -> Result<(), String> {
    for source in sources {
        let form = document_repl::read_one(&mut evaluator, source)?;
        let value = evaluator.evaluate_bel(form)?;
        print_result(&mut evaluator, value)?;
    }
    Ok(())
}

#[cfg(test)]
#[track_caller]
fn assert_value(actual: &Value, expected: &str) {
    let parsed = Reader::new(expected).read_one().unwrap();
    assert!(eval::structurally_equal(actual, &parsed), "expected {expected}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_hosts_keep_profile_sessions_independent() {
        fn run(host: &mut RbelHost, source: &str) -> Value {
            let form = document_repl::read_one(&mut host.evaluator, source).unwrap();
            host.evaluator.evaluate_bel(form).unwrap()
        }
        let mut a = RbelHost::new().unwrap();
        let mut b = RbelHost::new().unwrap();
        run(&mut a, "(std/profile/start)");
        run(&mut b, "(std/profile/start)");
        run(&mut a, "(def profile-test/a () 'a)");
        run(&mut b, "(def profile-test/b () 'b)");
        run(&mut a, "(profile-test/a)");
        run(&mut b, "(profile-test/b)");
        let b_result = document_repl::bel_text(run(&mut b, "(std/profile/stop)")).unwrap();
        assert!(b_result.contains("profile-test/b"));
        assert!(!b_result.contains("profile-test/a"));
        let a_result = document_repl::bel_text(run(&mut a, "(std/profile/stop)")).unwrap();
        assert!(a_result.contains("profile-test/a"));
        assert!(!a_result.contains("profile-test/b"));
        run(&mut a, "(std/profile/start)");
        drop(a);
        let mut c = RbelHost::new().unwrap();
        run(&mut c, "(std/profile/start)");
        run(&mut c, "(std/profile/stop)");
    }

    #[test]
    fn bootstrap_router_handles_terminal_and_command_operands() {
        let cases: &[(&[&str], bool, &str)] = &[
            (&[], true, r#"(repl "repl-start.rbel.md")"#),
            (&[], false, "stdin"),
            (&["file.rbel.md"], false, "file"),
            (&["file.rbel.md", "--check", "", "two words"], false, "file"),
            (&["test"], false, "test"),
            (&["test", "--list"], true, "test"),
            (&["--unknown"], false, "usage"),
            (&["--eval", "t", "nil"], true, "eval"),
            (&["--eval-with", "file.rbel.md", "t"], false, "eval-with"),
            (&["--eval-with", "file.rbel.md"], false, "usage"),
            (&["--read", "(a b)"], false, "read"),
            (&["--read", "t", "nil"], false, "usage"),
            (&["--benchmark", "bench.rbel.md"], false, "benchmark"),
            (&["--readable", "(a b)"], false, "usage"),
        ];
        for &(args, terminal, expected) in cases {
            let strings = args.iter().map(|arg| (*arg).to_owned()).collect::<Vec<_>>();
            let action = cli_action(&strings, terminal).unwrap();
            let expected = Reader::new(expected).read_one().unwrap();
            assert!(eval::structurally_equal(&action, &expected), "{args:?}, terminal={terminal}");
        }
    }

    #[test]
    fn stdin_document_matches_file_with_relative_loads() {
        let path = "README.md";
        let source = "```rbel code\n(require \"rbel.rbel.md\")\n(require \"./areas/cwp/cwp.rbel.md\")\n'loaded\n```\n";
        let mut file_values = Vec::new();
        let evaluator = eval::Evaluator::for_document(std::path::Path::new(path)).unwrap();
        evaluate_document(path, source, evaluator, |_, value| {
            file_values.push(value);
            Ok(())
        }).unwrap();

        let mut stdin_values = Vec::new();
        let evaluator = eval::Evaluator::for_stdin_document().unwrap();
        evaluate_document("stdin", source, evaluator, |_, value| {
            stdin_values.push(value);
            Ok(())
        }).unwrap();
        assert!(!file_values.is_empty());
        assert!(eval::structurally_equal(&eval::list(stdin_values), &eval::list(file_values)));
    }

    #[test]
    fn host_printing_uses_the_initialized_bel_printer() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        let rebind = document_repl::read_one(&mut evaluator,
            "(set print (fn args (bel/err 'unexpected-printer)))").unwrap();
        evaluator.evaluate_bel(rebind).unwrap();
        let text = "a \"quoted\" word and a \\ path";
        let expected = r#""a \"quoted\" word and a \\ path""#;
        assert_eq!(evaluator.format_value(eval::text_value(text)).unwrap(), expected);
        assert_eq!(evaluator.format_value(Value::Character('a')).unwrap(), "\\a");
        for (value, expected) in [(eval::symbol("record/get"), "record/get"), (eval::symbol("/"), "/"), (Value::Nil, "nil")] {
            assert_eq!(evaluator.format_value(value).unwrap(), expected);
        }

        let expression = r#"(bel/eif payload (bel/err '(rbel/problem "message")) payload 'unexpected)"#;
        let form = document_repl::read_one(&mut evaluator, expression).unwrap();
        assert_value(&evaluator.evaluate_bel(form).unwrap(), r#"(rbel/problem "message")"#);
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn fresh_printer_text_observes_sharing_dynamic_output_and_rebinding() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        let shared = eval::list([eval::symbol("a")]);
        let tree = eval::list([shared.clone(), shared.clone()]);
        assert_eq!(evaluator.format_value(tree).unwrap(), "(#1=(a) #1)");
        if let Value::Pair(pair) = &shared { pair.borrow_mut().1 = shared.clone(); }
        assert_eq!(evaluator.format_value(shared.clone()).unwrap(), "#1=(a . #1)");
        if let Value::Pair(pair) = shared { pair.borrow_mut().1 = Value::Nil; }
        assert_eq!(evaluator.format_value(Value::pair(Value::Character('a'), eval::symbol("tail"))).unwrap(), "(\\a . tail)");
        for (source, expected) in [
            ("(bel/record (bel/pr 'before) (bel/prs '(a b)) (bel/pr 'after))", r#""beforeafter""#),
            ("(let n nil (list (bel/prs (do (set n (bel/cons 'once n)) '(a b))) n))", r#"("(a b)" (once))"#),
            ("(do (set bel/prsymbol (fn (x s) (bel/prc \\X s))) (bel/prs '(old)))", r#""(X)""#),
        ] {
            let form = document_repl::read_one(&mut evaluator, source).unwrap();
            let value = evaluator.evaluate_bel(form).unwrap();
            assert_value(&value, expected);
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn fresh_printer_nested_text_preserves_identity_and_reference_spelling() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        if !evaluator.stable_embedded_printer_spelling() { return; }
        let fresh = |evaluator: &mut eval::Evaluator, value: Value|
            evaluator.runtime_call("rbel/readable-tree-text", vec![value, eval::symbol("t")]).unwrap();
        let reference = |evaluator: &mut eval::Evaluator, value: Value| {
            let printer = Reader::new("(fn (value queue) (do (print value queue) (bel/car queue)))")
                .read_one().unwrap();
            let quoted = eval::list([eval::symbol("quote"), value]);
            let queue = eval::list([eval::symbol("newq")]);
            let form = eval::list([printer, quoted, queue]);
            document_repl::bel_text(evaluator.runtime_call("rbel/evaluate-printing", vec![form]).unwrap()).unwrap()
        };

        let distinct = eval::list([eval::text_value("a\"b\\c\n中"), eval::list([eval::text_value("café")])]);
        let rendered = document_repl::bel_text(fresh(&mut evaluator, distinct.clone())).unwrap();
        assert_eq!(rendered, reference(&mut evaluator, distinct.clone()));
        assert_eq!(evaluator.format_value(distinct).unwrap(), rendered);
        let suffix = eval::text_value("tail");
        let shared_suffix = eval::list([
            Value::pair(Value::Character('x'), suffix.clone()),
            Value::pair(Value::Character('y'), suffix.clone()),
        ]);
        let shared = eval::list([suffix.clone(), suffix]);
        let dotted = eval::list([Value::pair(Value::Character('x'), eval::symbol("tail"))]);
        let char_tail = eval::list([Value::pair(eval::symbol("head"), eval::text_value("tail"))]);
        for value in [shared_suffix, shared, dotted, char_tail] {
            assert!(matches!(fresh(&mut evaluator, value.clone()), Value::Nil));
            assert_eq!(evaluator.format_value(value.clone()).unwrap(), reference(&mut evaluator, value));
        }
        let cycle = Value::pair(Value::Character('x'), Value::Nil);
        let Value::Pair(cell) = &cycle else { unreachable!() };
        cell.borrow_mut().1 = cycle.clone();
        assert!(matches!(fresh(&mut evaluator, eval::list([cycle.clone()])), Value::Nil));
        cell.borrow_mut().1 = Value::Nil;

        let at_limit = "x".repeat(1_023);
        let value = eval::list([eval::text_value(&at_limit)]);
        assert_eq!(document_repl::bel_text(fresh(&mut evaluator, value)).unwrap(),
            format!(r#"("{at_limit}")"#));
        let over_limit = eval::list([eval::text_value(&"x".repeat(1_024))]);
        assert!(matches!(fresh(&mut evaluator, over_limit), Value::Nil));
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn prs_tree_matches_reference_for_nested_text_and_shared_values() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        for source in [
            r#"(let v '("a\"b\\c" "café") (= (bel/prs v) (bel/record (bel/pr v))))"#,
            r#"(let s "shared" (let v (list s s) (= (bel/prs v) (bel/record (bel/pr v)))))"#,
            r#"(let s "tail" (let v (list (bel/cons \x s) (bel/cons \y s)) (= (bel/prs v) (bel/record (bel/pr v)))))"#,
            r#"(let v (list (bel/cons 'head "tail") (bel/cons \x 'tail)) (= (bel/prs v) (bel/record (bel/pr v))))"#,
            r#"(let v (bel/map bel/sym '("a_b" "a__" "a_1" "a_b-c" "a_b/c")) (= (bel/prs v) (bel/record (bel/pr v))))"#,
            r#"(let s "abc" (let text (bel/prs (list s)) (do (bel/xar (bel/cdr text) \Z) (= s "abc"))))"#,
            r#"(bel/record (bel/pr 'before) (bel/prs (list "abc")) (bel/pr 'after))"#,
        ] {
            let form = document_repl::read_one(&mut evaluator, source).unwrap();
            let value = evaluator.evaluate_bel(form).unwrap();
            let expected = if source.starts_with("(bel/record ") { r#""beforeafter""# } else { "t" };
            assert_value(&value, expected);
        }
        for source in [
            r#"(do (set bel/prsymbol (fn (x s) (bel/prc \X s))) (bel/prs (list 'hello_world "abc")))"#,
            r#"(do (set bel/presc (fn (cs esc s) (bel/prc \X s))) (bel/prs (list "abc")))"#,
        ] {
            // Each redefinition must be observed, so compare with the ordinary printer.
            let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
            let form = document_repl::read_one(&mut evaluator, source).unwrap();
            let result = evaluator.evaluate_bel(form).unwrap();
            let expected = if source.contains("prsymbol") { r#""(X \"abc\")""# } else { r#""(\"X\")""# };
            assert_value(&result, expected);
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn wide_number_formatter_matches_public_printer_at_budget_boundaries() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        // This helper is private to the bootstrap. An ordinary direct call declines
        // five-field numbers at every fuel boundary, even when their digits fit.
        for digits in ["999", "1000", "-1000", "-0"] {
            let compact = eval::list([
                eval::symbol("lit"), eval::symbol("num"), eval::symbol("foreign"),
                eval::symbol("integer"),
                eval::list([eval::symbol("foreign-integer"), eval::text_value(digits)]),
            ]);
            for budget in [0, digits.len() - 1, digits.len(), digits.len() + 1, 128, 1024] {
                let fuel = eval::list(std::iter::repeat_n(Value::Nil, budget));
                let result = evaluator.runtime_call("rbel/real-number-text", vec![compact.clone(), fuel]).unwrap();
                assert!(matches!(result, Value::Nil), "{digits} with {budget} fuel");
            }
        }
        for count in [0, 1, 127, 128, 129, 999, 1024, 1025] {
            let numerator = eval::list((0..count).map(|_| eval::symbol("t")));
            let one = eval::list([eval::symbol("t")]);
            let real = eval::list([eval::symbol("+"), numerator, one.clone()]);
            let imaginary = eval::list([eval::symbol("+"), Value::Nil, one]);
            let value = eval::list([eval::symbol("lit"), eval::symbol("num"), real, imaginary]);
            let fuel = eval::list(std::iter::repeat_n(Value::Nil, 1024));
            let text = evaluator.runtime_call("rbel/real-number-text", vec![value.clone(), fuel]).unwrap();
            if count > 1024 {
                assert!(matches!(text, Value::Nil));
                let define = eval::list([eval::symbol("set"), eval::symbol("formatter-boundary-value"),
                    eval::list([eval::symbol("quote"), value])]);
                evaluator.evaluate_bel(define).unwrap();
                let compare = document_repl::read_one(&mut evaluator,
                    "(= (bel/prs formatter-boundary-value) (bel/record (bel/pr formatter-boundary-value)))").unwrap();
                assert_value(&evaluator.evaluate_bel(compare).unwrap(), "t");
            } else {
                assert_eq!(document_repl::bel_text(text).unwrap(), count.to_string());
                assert_eq!(evaluator.format_value(value.clone()).unwrap(), count.to_string());
                let result = evaluator.runtime_call("rbel/prs-tree-certified", vec![value]).unwrap();
                let fields = eval::proper_list(result).unwrap();
                assert_eq!(fields.len(), 1);
                assert_eq!(document_repl::bel_text(fields[0].clone()).unwrap(), count.to_string());
            }
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn prs_tree_admits_nested_text_and_declines_cycles() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        let value = Reader::new(r#"("abc" a_b)"#).read_one().unwrap();
        let result = evaluator.runtime_call("rbel/prs-tree-certified", vec![value]).unwrap();
        assert_value(&result, r#"("(\"abc\" a_b)")"#);
        let cycle = Value::pair(eval::symbol("a"), Value::Nil);
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = cycle.clone(); }
        let result = evaluator.runtime_call("rbel/prs-tree-certified", vec![cycle.clone()]).unwrap();
        if let Value::Pair(pair) = &cycle { pair.borrow_mut().1 = Value::Nil; }
        assert!(matches!(result, Value::Nil));
        let text_cycle = Value::pair(Value::Character('x'), Value::Nil);
        if let Value::Pair(pair) = &text_cycle { pair.borrow_mut().1 = text_cycle.clone(); }
        let result = evaluator.runtime_call("rbel/prs-tree-certified", vec![eval::list([text_cycle.clone()])]).unwrap();
        if let Value::Pair(pair) = &text_cycle { pair.borrow_mut().1 = Value::Nil; }
        assert!(matches!(result, Value::Nil));
        let first = Value::pair(Value::Character('x'), Value::Nil);
        let second = Value::pair(Value::Character('y'), first.clone());
        if let Value::Pair(pair) = &first { pair.borrow_mut().1 = second.clone(); }
        let result = evaluator.runtime_call("rbel/prs-tree-certified", vec![eval::list([first.clone()])]).unwrap();
        if let Value::Pair(pair) = &first { pair.borrow_mut().1 = Value::Nil; }
        assert!(matches!(result, Value::Nil));
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn prs_tree_respects_alternate_initial_printer() {
        let mut seed = eval::Evaluator::for_stdin_document().unwrap();
        let form = document_repl::read_one(&mut seed,
            r#"(set bel/presc (fn (cs esc s) (bel/prc \X s)))"#).unwrap();
        seed.evaluate_bel(form).unwrap();
        seed.runtime_call("rbel/install-printer-bindings", vec![]).unwrap();
        let image = seed.encode_startup(&Value::Nil).unwrap();
        let mut alternate = eval::Evaluator::restore_library(
            source::Document::stdin().unwrap(), &image).unwrap();
        alternate.seal_trusted_bundled_dependencies();
        let value = eval::list([eval::text_value("abc")]);
        assert!(matches!(alternate.runtime_call("rbel/readable-tree-text",
            vec![value.clone(), eval::symbol("t")]).unwrap(), Value::Nil));
        assert_eq!(alternate.format_value(value).unwrap(), r#"("X")"#);
        let form = document_repl::read_one(&mut alternate,
            r#"(let v (list "abc") (= (bel/prs v) (bel/record (bel/pr v))))"#).unwrap();
        let result = alternate.evaluate_bel(form).unwrap();
        assert_value(&result, "t");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn real_number_spelling_matches_the_reference_and_observes_printer_mutation() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        for (source, expected) in [
            ("(lit num (+ nil (t)) (+ nil (t)))", "0"),
            ("(lit num (- (t) (t)) (+ nil (t)))", "-1"),
            ("(lit num (+ (t t t) (t t)) (+ nil (t)))", "3/2"),
            ("(lit num (+ (t t t t t t t t t t t t) (t)) (+ nil (t)))", "12"),
            ("(lit num (+ (t) (t)) (+ (t t) (t)))", "1+2i"),
        ] {
            let value = Reader::new(source).read_one().unwrap();
            assert_eq!(evaluator.format_value(value).unwrap(), expected);
        }

        let mutation = Reader::new(
            r#"(xdr (get 'print rbel/printer-globe id) '(lit clo nil (value queue)
                ((lit prim xar) queue "X")))"#,
        ).read_one().unwrap();
        evaluator.runtime_form(mutation).unwrap();
        let one = Reader::new("(lit num (+ (t) (t)) (+ nil (t)))").read_one().unwrap();
        assert_eq!(evaluator.format_value(one).unwrap(), "X");
        assert!(!evaluator.stable_embedded_printer_spelling());
        assert_eq!(evaluator.format_value(eval::text_value("line\nbreak")).unwrap(), "X");
        assert_eq!(evaluator.format_value(eval::list([eval::symbol("a")])).unwrap(), "X");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn decimal_input_preserves_reference_spelling_and_live_parser_bindings() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        for (source, expected) in [
            ("1.5", "(lit num (+ (t t t) (t t)) (+ nil (t)))"),
            ("-.5", "(lit num (- (t) (t t)) (+ nil (t)))"),
            ("2.", "(lit num (+ (t t) (t)) (+ nil (t)))"),
            ("-0.0", "(lit num (+ nil (t)) (+ nil (t)))"),
            ("1/2", "(lit num (+ (t) (t t)) (+ nil (t)))"),
            ("-0/2", "(lit num (+ nil (t)) (+ nil (t)))"),
            ("+6/4", "(lit num (+ (t t t) (t t)) (+ nil (t)))"),
            ("1+2i", "(lit num (+ (t) (t)) (+ (t t) (t)))"),
        ] {
            let value = document_repl::read_one(&mut evaluator, source).unwrap();
            assert_value(&value, expected);
        }

        let form = document_repl::read_one(&mut evaluator,
            "(set bel/parsenum (fn (word base) 'custom-number))").unwrap();
        evaluator.evaluate_bel(form).unwrap();
        let value = document_repl::read_one(&mut evaluator, "1.5").unwrap();
        assert_value(&value, "custom-number");
        let value = document_repl::read_one(&mut evaluator, "6/4").unwrap();
        assert_value(&value, "custom-number");
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn changing_stream_lookahead_preserves_compiled_syntax() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        for (source, expected) in [
            (r"(bel/xdr (get nil bel/cbuf identical?) \a)", r"\a"),
            ("(bel/peek)", r"\a"),
            ("(bel/peek rbel/stdin)", r"\a"),
            ("(bel/rdc)", r"\a"),
            ("(bel/cdr (get nil bel/cbuf identical?))", "nil"),
        ] {
            let form = Reader::new(source).read_one().unwrap();
            assert_value(&evaluator.evaluate_bel(form).unwrap(), expected);
            assert!(evaluator.stable_printer_spelling(), "{source}");
        }
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn bare_symbol_spelling_declines_after_a_snapshot_value_is_mutated() {
        if std::env::var_os("RBEL_AOT_DISABLE").is_some() { return; }
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        let spelling = Reader::new("(rbel/plain-symbol-name 'a)").read_one().unwrap();
        assert_value(&evaluator.runtime_form(spelling.clone()).unwrap(), "\"a\"");
        let mutation = Reader::new(
            "(xdr (cdr (get 'i10 rbel/printer-globe id)) (cdr (cdr (get 'i16 rbel/printer-globe id))))",
        ).read_one().unwrap();
        evaluator.runtime_form(mutation).unwrap();
        evaluator.activate_bundled_compiler(false);
        assert_value(&evaluator.runtime_form(spelling).unwrap(), "nil");
    }

    #[test]
    fn bel_language_examples() {
        let source = include_str!("../../areas/rbel/tests.rbel.md");
        for (mode, mut evaluator) in [
            ("plain", eval::Evaluator::for_stdin_document().unwrap()),
            ("library", eval::Evaluator::bundled_document("scratch.rbel.md").unwrap()),
        ] {
            // Runtime assertions deliberately replace private primitives.
            // Each is self-contained; public setup and examples remain shared.
            document::check_examples_with_runtime_factory(&mut evaluator, source, || {
                if mode == "plain" { eval::Evaluator::for_stdin_document() }
                else { eval::Evaluator::bundled_document("scratch.rbel.md") }
            })
                .unwrap_or_else(|error| panic!("tests.rbel.md ({mode}):{error}"));
        }
    }

    #[test]
    fn scoped_mock_examples() {
        let source = include_str!("../../areas/rbel/mocks.rbel.md");
        for (mode, mut evaluator) in [
            ("plain", eval::Evaluator::for_stdin_document().unwrap()),
            ("library", eval::Evaluator::bundled_document("scratch.rbel.md").unwrap()),
        ] {
            document::check_examples_with_runtime_factory(&mut evaluator, source, || {
                if mode == "plain" { eval::Evaluator::for_stdin_document() }
                else { eval::Evaluator::bundled_document("scratch.rbel.md") }
            }).unwrap_or_else(|error| panic!("mocks.rbel.md ({mode}):{error}"));
        }
    }

    // Check uncaught diagnostics across host entry points. test-language.rbel.md
    // checks the error values that a Bel program can catch.
    #[test]
    fn bel_reports_call_and_syntax_errors() {
        for (mode, mut evaluator) in [
            ("plain", eval::Evaluator::for_stdin_document().unwrap()),
            ("library", eval::Evaluator::bundled_document("scratch.rbel.md").unwrap()),
        ] {
            for (source, expected) in [
                ("(unknown nil)", "(unboundb unknown)"),
                ("(bel/no)", "underargs"),
                ("(quote a b)", "bad-form"),
            ] {
                let form = Reader::new(source).read_one().unwrap();
                let error = evaluator.evaluate_bel(form).err().expect("expected a Bel error");
                let matches = if expected == "bad-form" {
                    error.contains(expected)
                } else {
                    error.ends_with(expected)
                };
                assert!(matches, "{mode}: {source}: {error}");
            }
        }
    }

    #[test]
    fn fu_preserves_the_frame_marker_and_lexical_capture() {
        let mut evaluator = eval::Evaluator::bundled_document("scratch.rbel.md").unwrap();
        let form = Reader::new(
            "(let captured 'outer
               (let frame (fu (argument) (join captured argument))
                 (let entry (car frame)
                   (list (id (car entry) smark) (cadr entry)
                         ((caddr entry) 'inner) (cadr frame)))))",
        ).read_one().unwrap();
        assert_value(&evaluator.runtime_form(form).unwrap(), "(t fut (outer . inner) nil)");
    }

    #[test]
    fn bootstrap_set_runs_assignments_in_order_and_rejects_odd_arity_before_writing() {
        let mut evaluator = eval::Evaluator::for_stdin_document().unwrap();
        let form = Reader::new("(set host-first 'value host-second host-first)").read_one().unwrap();
        assert_value(&evaluator.runtime_form(form).unwrap(), "value");
        // Only private data names changed. Revalidate the unchanged helpers;
        // this assertion concerns assignment order, not printer deoptimization.
        evaluator.activate_bundled_compiler(false);
        let form = Reader::new("(set host-first 'wrong unmatched)").read_one().unwrap();
        assert!(evaluator.runtime_form(form).err().unwrap().contains("invalid-set-form"));
        let form = Reader::new("host-first").read_one().unwrap();
        assert_value(&evaluator.runtime_form(form).unwrap(), "value");
    }

    #[test]
    fn pairs_preserve_identity_and_share_mutations() {
        let mut reader = Reader::new("(a)");
        let Value::Pair(pair) = reader.read_one().unwrap() else {
            panic!("expected a pair");
        };
        let alias = pair.clone();
        let Value::Pair(other) = Reader::new("(a)").read_one().unwrap() else {
            panic!("expected a pair");
        };
        assert!(!Rc::ptr_eq(&pair, &other));

        pair.borrow_mut().0 = reader.symbol("b");
        assert_value(&Value::Pair(alias), "(b)");
        assert_value(&Value::Pair(other), "(a)");
    }
}

#[cfg(test)]
mod deferred_text_checks {
    use super::*;
    use crate::{document_repl::bel_text, eval::text_value};

    fn encoded(value: Value) -> Result<Value, String> {
        let schema = eval::list([eval::list([text_value("type"), text_value("string")])]);
        crate::json::schema::call("json/encode", &eval::list([value, schema]))
    }

    #[test]
    fn deferred_text_schema_round_trip_before_and_after_alias_edit() {
        let source = "🙂\u{301}日\t\n\"\\\0".repeat(1024);
        let text = text_value(&source);
        let alias = text.clone();
        let encoded_before = encoded(text.clone()).unwrap();
        let mut want = String::new();
        crate::json::write_string(&source, &mut want);
        assert_eq!(bel_text(encoded_before.clone()).unwrap(), want);
        assert!(encoded_before.unforced_text().is_some());
        assert!(text.unforced_text().is_some());
        let Value::Pair(cell) = alias else { panic!() };
        cell.borrow_mut().0 = Value::Character('Ω');
        let edited = source.replacen('🙂', "Ω", 1);
        let encoded_after = encoded(text.clone()).unwrap();
        let mut changed = String::new();
        crate::json::write_string(&edited, &mut changed);
        assert_eq!(bel_text(encoded_after).unwrap(), changed);
        assert_eq!(bel_text(encoded_before).unwrap(), want);
        cell.borrow_mut().1 = Value::Symbol(Rc::from("bad-tail"));
        assert!(encoded(text).is_err());
    }

    #[test]
    fn deferred_text_preserves_mutable_bel_aliases() {
        assert!(matches!(text_value(""), Value::Nil));
        let original = "é𐐀\0\n".repeat(512);
        let a = text_value(&original);
        let b = text_value(&original);
        let alias = a.clone();
        assert!(a.unforced_text().is_some());
        let (Value::Pair(root), Value::Pair(other)) = (&a, &b) else {
            panic!()
        };
        assert!(!Rc::ptr_eq(root, other));
        let Value::Pair(tail) = root.borrow().1.clone() else {
            panic!()
        };
        assert!(alias.unforced_text().is_none());
        assert!(b.unforced_text().is_some());
        assert!(matches!(tail.borrow().0, Value::Character('𐐀')));
        tail.borrow_mut().0 = Value::Character('α');
        let expected = original.replacen('𐐀', "α", 1);
        assert_eq!(bel_text(alias.clone()).unwrap(), expected);
        assert_eq!(bel_text(b.clone()).unwrap(), original);
        root.borrow_mut().1 = Value::Symbol(Rc::from("bad-tail"));
        assert!(bel_text(alias).is_err());
        let c = text_value(&original);
        let Value::Pair(cell) = c.clone() else {
            panic!()
        };
        cell.borrow_mut().0 = Value::Character('X');
        assert_eq!(bel_text(c).unwrap(), original.replacen('é', "X", 1));
    }
}
