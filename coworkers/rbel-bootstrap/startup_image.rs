//! Graph format for evaluator state built from the bundled Bel sources.
//! Allocate mutable pairs before linking their fields so aliases and cycles survive a restore.
//! Cached expansions and compiled forms are retained only when their original revisions match.
use super::*;
use super::super::{HostExpansion, ImmediateCall, Pair};
use super::base::Program;
use std::cell::{Cell, OnceCell, RefCell};

const MAGIC: &[u8; 4] = b"RBS7";

#[derive(Eq, Hash, PartialEq)]
enum Key {
    Pair(*const Pair),
    Closure(*const Closure),
    Symbol(Rc<str>),
    Character(char),
    Surrogate(u16),
    Stream(u32),
    Process(*const super::super::subprocess::Process),
    Deadline(std::time::Instant),
    Primitive(u8),
    Nil,
}

#[derive(Default)]
struct Encoder {
    snapshot: bool,
    ids: HashMap<Key, u32>,
    values: Vec<Value>,
    scopes: HashMap<*const Scope, u32>,
    expansion_revision: u64,
    syntax_revision: u64,
}

impl Encoder {
    fn id(&mut self, value: &Value) -> u32 {
        let key = match value {
            Value::Pair(pair) => Key::Pair(Rc::as_ptr(pair)),
            Value::Closure(closure) => Key::Closure(Rc::as_ptr(closure)),
            Value::Symbol(symbol) => Key::Symbol(symbol.clone()),
            Value::Stream(id) => Key::Stream(*id),
            Value::Process(process) => Key::Process(Rc::as_ptr(process)),
            Value::Deadline(deadline) => Key::Deadline(*deadline),
            Value::Character(character) => Key::Character(*character),
            Value::Surrogate(character) => Key::Surrogate(*character),
            Value::Primitive(primitive) => Key::Primitive(*primitive as u8),
            Value::Nil => Key::Nil,
        };
        if let Some(&id) = self.ids.get(&key) { return id; }
        let id = self.values.len() as u32;
        self.ids.insert(key, id);
        self.values.push(value.clone());
        id
    }

    fn binding(&mut self, bytes: &mut Vec<u8>, key: &Rc<str>, value: &Value) {
        word(bytes, self.id(&Value::Symbol(key.clone())));
        word(bytes, self.id(value));
    }

    fn bindings(&mut self, bytes: &mut Vec<u8>, bindings: &Bindings) {
        let mut ordered: Vec<_> = bindings.iter().collect();
        ordered.sort_unstable_by_key(|(key, _)| *key);
        word(bytes, ordered.len() as u32);
        for (key, value) in ordered {
            self.binding(bytes, key, value);
        }
    }

    fn scope(&mut self, bytes: &mut Vec<u8>, scope: &Rc<Scope>) {
        let key = Rc::as_ptr(scope);
        if let Some(&id) = self.scopes.get(&key) {
            word(bytes, id);
            return;
        }
        let id = self.scopes.len() as u32;
        self.scopes.insert(key, id);
        word(bytes, id);
        for binding in &scope.local_pair {
            bytes.push(u8::from(binding.is_some()));
            if let Some((name, value)) = binding {
                self.binding(bytes, name, value);
            }
        }
        self.bindings(bytes, &scope.other_locals);
    }

    fn value(&mut self, bytes: &mut Vec<u8>, value: Value) -> Result<()> {
        match value {
            Value::Nil => bytes.push(0),
            Value::Process(_) => return Err("startup image contains a subprocess handle".into()),
            Value::Deadline(_) => return Err("startup image contains a deadline".into()),
            Value::Stream(id) => {
                if id > super::super::streams::STDERR { return Err("startup image contains an open file handle".into()) }
                bytes.push(6);
                word(bytes, id);
            }
            Value::Symbol(value) => { bytes.push(1); text(bytes, &value); }
            Value::Character(value) => { bytes.push(2); word(bytes, value as u32); }
            Value::Surrogate(value) => { bytes.push(2); word(bytes, value as u32); }
            Value::Primitive(value) => { bytes.push(3); bytes.push(value as u8); }
            Value::Pair(pair) => {
                bytes.push(4);
                let (head, tail) = &*pair.borrow();
                word(bytes, self.id(head));
                word(bytes, self.id(tail));
                bytes.push(pair.compiled_syntax.get() as u8);
                match pair.source.get().map(Rc::as_ref) {
                    Some(SourceSite { file: Some(file), .. }) if self.snapshot && !matches!(file.as_ref(), Source::Bundled(_)) => bytes.push(1),
                    None => bytes.push(0),
                    Some(SourceSite { file: None, .. }) => bytes.push(1),
                    Some(SourceSite { file: Some(file), line }) => {
                        let Source::Bundled(name) = file.as_ref() else {
                            return Err("startup image contains a file source".into());
                        };
                        bytes.push(2);
                        text(bytes, name);
                        word(bytes, line.unwrap_or_default().try_into().map_err(|_| "source line overflow")?);
                    }
                }
                let expansion = pair.host_expansion.borrow();
                let expansion = expansion.as_ref().filter(|cache| cache.revision == self.expansion_revision);
                bytes.push(u8::from(expansion.is_some()));
                if let Some(cache) = expansion {
                    bytes.push(u8::from(pair.stable_expansion_shape.get()));
                    bytes.push(u8::from(cache.immediate_call.is_some()));
                    word(bytes, self.id(&cache.callable));
                    word(bytes, self.id(&cache.form));
                }
            }
            Value::Closure(closure) => {
                bytes.push(5);
                word(bytes, self.id(&closure.parameters));
                word(bytes, self.id(&closure.body));
                self.scope(bytes, &closure.lexical);
                bytes.push(u8::from(closure.program.get().is_some_and(|program|
                    program.revision == self.syntax_revision && program.matches_private_source(&closure.body))));
            }
        }
        Ok(())
    }
}

fn word(bytes: &mut Vec<u8>, value: u32) { bytes.extend(value.to_le_bytes()); }
fn text(bytes: &mut Vec<u8>, value: &str) {
    word(bytes, value.len() as u32);
    bytes.extend(value.as_bytes());
}

type StoredBinding = (u32, u32);

struct StoredScope {
    local_pair: [Option<StoredBinding>; 2],
    other_locals: Vec<StoredBinding>,
}

struct StoredExpansion {
    stable_shape: bool,
    immediate: bool,
    callable: u32,
    form: u32,
}

enum Node {
    Ready(Value),
    Pair(Rc<Pair>, u32, u32, Option<StoredExpansion>),
    Closure { parameters: u32, body: u32, scope: u32, compiled: bool, cached: OnceCell<Rc<Closure>> },
}

// Only the build's library artifact carries this prefix. The ordinary
// graph codec and mutable/reloaded evaluators never consume a saved index.
#[cfg(rbel_startup_images)]
pub(super) fn split_library(bytes: &[u8]) -> Result<(&[u8], Option<DependencyIndex<'_>>)> {
    let Some(rest) = bytes.strip_prefix(b"RBL1") else { return Ok((bytes, None)) };
    let mut input = Input(rest);
    let mut groups = DependencyIndex::default();
    for names in &mut groups {
        for _ in 0..input.word()? { names.push(input.text()?); }
    }
    Ok((input.0, Some(groups)))
}

#[cfg(all(rbel_startup_builder, rbel_compile_builder))]
impl Evaluator {
    pub(in super::super) fn index_library(bytes: &[u8]) -> Result<Vec<u8>> {
        let (image, _) = Self::decode_startup(Document::stdin()?, bytes)?;
        let library = library::Library::prepare(&image.globals);
        let mut out = b"RBL1".to_vec();
        for group in library.dependency_groups() {
            let mut names: Vec<_> = group.keys().collect();
            names.sort_unstable();
            word(&mut out, names.len() as u32);
            for name in names { text(&mut out, name); }
        }
        out.extend_from_slice(bytes);
        Ok(out)
    }
}

struct Input<'a>(&'a [u8]);
impl<'a> Input<'a> {
    fn take(&mut self, length: usize) -> Result<&'a [u8]> {
        if length > self.0.len() { return Err("truncated startup image".into()); }
        let (prefix, rest) = self.0.split_at(length);
        self.0 = rest;
        Ok(prefix)
    }
    fn byte(&mut self) -> Result<u8> { Ok(self.take(1)?[0]) }
    fn word(&mut self) -> Result<u32> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    fn text(&mut self) -> Result<&'a str> {
        let length = self.word()? as usize;
        std::str::from_utf8(self.take(length)?).map_err(|e| e.to_string())
    }
    fn bindings(&mut self) -> Result<Vec<(u32, u32)>> {
        let count = self.word()?;
        if count as usize > self.0.len() / 8 { return Err("truncated startup bindings".into()); }
        (0..count).map(|_| Ok((self.word()?, self.word()?))).collect()
    }
    fn binding(&mut self) -> Result<StoredBinding> {
        Ok((self.word()?, self.word()?))
    }

    fn scope(&mut self, scopes: &mut Vec<StoredScope>) -> Result<u32> {
        let id = self.word()?;
        match (id as usize).cmp(&scopes.len()) {
            std::cmp::Ordering::Less => {}
            std::cmp::Ordering::Equal => {
                let mut local_pair = [None; 2];
                for slot in &mut local_pair {
                    if self.byte()? != 0 { *slot = Some(self.binding()?); }
                }
                let other_locals = self.bindings()?;
                scopes.push(StoredScope { local_pair, other_locals });
            }
            std::cmp::Ordering::Greater => return Err("missing startup scope".into()),
        }
        Ok(id)
    }

    fn node(&mut self, scopes: &mut Vec<StoredScope>) -> Result<Node> {
        let value = match self.byte()? {
            0 => Value::Nil,
            1 => symbol(self.text()?),
            2 => {
                let value = self.word()?;
                if (0xD800..=0xDFFF).contains(&value) { Value::Surrogate(value as u16) }
                else { Value::Character(char::from_u32(value).ok_or("bad character")?) }
            }
            3 => {
                let primitives = [Primitive::Id, Primitive::Type, Primitive::Join,
                    Primitive::Car, Primitive::Cdr, Primitive::Error, Primitive::Load,
                    Primitive::Xdr, Primitive::BindHost, Primitive::ReplHost,
                    Primitive::Xar, Primitive::Sym, Primitive::Nom, Primitive::Wrb, Primitive::Rdb,
                    Primitive::Ops, Primitive::Cls, Primitive::Stat, Primitive::Coin,
                    Primitive::SourceMetadata, Primitive::PrimitiveResult, Primitive::WriteText, Primitive::FastLibrary, Primitive::Sys, Primitive::ReadLine,
                    Primitive::RegionBindPrefix, Primitive::Subprocess, Primitive::Capability, Primitive::Trace, Primitive::CompactEqual, Primitive::CompactIs, Primitive::CompactCandidate, Primitive::CompactMembership, Primitive::DecimalIs, Primitive::ExactIs, Primitive::ExactArithmetic, Primitive::ExactFormat, Primitive::ExactPart, Primitive::ExactCompare, Primitive::ExactMaterialize, Primitive::ExactDecimalText,
                    Primitive::CharFromCodepoint, Primitive::CharCodepoint, Primitive::UnicodeStreamEntry, Primitive::UnicodeCharOrder, Primitive::FileMatches, Primitive::ReplaceFiles, Primitive::Printable, Primitive::Require, Primitive::Loaded, Primitive::Snapshot, Primitive::BindResources, Primitive::ReadResource];
                Value::Primitive(*primitives.get(self.byte()? as usize).ok_or("bad primitive")?)
            }
            4 => {
                let head = self.word()?;
                let tail = self.word()?;
                let compiled = self.byte()? != 0;
                let source = match self.byte()? {
                    0 => None,
                    1 => Some(Rc::new(SourceSite { file: None, line: None })),
                    2 => {
                        let file = Rc::new(Source::bundled(self.text()?)?);
                        let line = self.word()? as usize;
                        Some(Rc::new(SourceSite { file: Some(file), line: (line != 0).then_some(line) }))
                    }
                    _ => return Err("bad startup source location".into()),
                };
                let expansion = if self.byte()? != 0 {
                    Some(StoredExpansion {
                        stable_shape: self.byte()? != 0,
                        immediate: self.byte()? != 0,
                        callable: self.word()?,
                        form: self.word()?,
                    })
                } else {
                    None
                };
                return Ok(Node::Pair(Rc::new(Pair {
                    restored: true,
                    parts: RefCell::new(crate::PairParts::Ready((Value::Nil, Value::Nil))),
                    compiled_syntax: Cell::new(compiled),
                    private_source: Cell::new(false),
                    public_syntax: Cell::new(false),
                    library_binding_fields: Cell::new(0),
                    compact_seen: Cell::new(false), character_watch: Cell::new(0),
                    character_revision: Cell::new(0),
                    host_expansion: RefCell::new(None),
                    stable_expansion_shape: Cell::new(false),
                    source: source.map(OnceCell::from).unwrap_or_default(),
                }), head, tail, expansion));
            }
            5 => {
                let parameters = self.word()?;
                let body = self.word()?;
                let scope = self.scope(scopes)?;
                let compiled = self.byte()? != 0;
                return Ok(Node::Closure { parameters, body, scope, compiled, cached: OnceCell::new() });
            }
            6 => {
                let id = self.word()?;
                if id > super::super::streams::STDERR { return Err("bad startup stream".into()); }
                Value::Stream(id)
            }
            _ => return Err("bad startup image tag".into()),
        };
        Ok(Node::Ready(value))
    }
}

struct Decoder<'a> {
    nodes: &'a [Node],
    scopes: &'a [StoredScope],
    lexical: Vec<Option<Rc<Scope>>>,
}

impl<'a> Decoder<'a> {
    fn new(nodes: &'a [Node], scopes: &'a [StoredScope]) -> Self {
        Self {
            nodes,
            scopes,
            lexical: vec![None; scopes.len()],
        }
    }

    fn value(&mut self, id: u32) -> Result<Value> {
        Ok(match self.nodes.get(id as usize).ok_or("missing startup image node")? {
            Node::Ready(value) => value.clone(),
            Node::Pair(pair, ..) => Value::Pair(pair.clone()),
            Node::Closure { parameters, body, scope, cached, .. } => {
                // Cache only on closure nodes. Each decode owns the entire node table.
                if let Some(value) = cached.get() { return Ok(Value::Closure(value.clone())); }
                let value = Rc::new(Closure {
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    aot: Default::default(),
                    #[cfg(any(rbel_startup_images, rbel_compile_builder))]
                    accumulator: None,
                    parameters: self.value(*parameters)?,
                    body: self.value(*body)?,
                    lexical: self.scope(*scope)?,
                    program: OnceCell::new(),
                });
                cached.set(value.clone()).map_err(|_| "duplicate startup closure")?;
                Value::Closure(value)
            }
        })
    }

    fn binding(&mut self, (key, value): StoredBinding) -> Result<(Rc<str>, Value)> {
        let Value::Symbol(key) = self.value(key)? else { return Err("bad binding".into()); };
        Ok((key, self.value(value)?))
    }

    fn bindings(&mut self, bindings: &[StoredBinding]) -> Result<Bindings> {
        bindings.iter().map(|&binding| self.binding(binding)).collect()
    }

    fn scope(&mut self, id: u32) -> Result<Rc<Scope>> {
        let index = id as usize;
        let stored = self.scopes.get(index).ok_or("missing startup scope")?;
        if let Some(scope) = &self.lexical[index] { return Ok(scope.clone()); }
        let mut local_pair = [None, None];
        for (slot, binding) in local_pair.iter_mut().zip(stored.local_pair) {
            *slot = binding.map(|binding| self.binding(binding)).transpose()?;
        }
        let other_locals = self.bindings(&stored.other_locals)?;
        let overflow_name_lengths = other_locals.keys()
            .fold(0, |bits, name| bits | Scope::name_length_bit(name));
        let scope = Rc::new(Scope {
            local_pair, other_locals, overflow_name_lengths,
            #[cfg(rbel_startup_images)]
            fresh_scope_call: false,
        });
        self.lexical[index] = Some(scope.clone());
        Ok(scope)
    }
}

impl Evaluator {
    pub(in super::super) fn encode_startup(&self, state: &Value) -> Result<Vec<u8>> {
        self.encode_graph(state, false, true)
    }

    pub(super) fn encode_graph(&self, state: &Value, snapshot: bool, globals: bool) -> Result<Vec<u8>> {
        let mut encoder = Encoder {
            snapshot,
            expansion_revision: self.expansion_revision,
            syntax_revision: self.syntax_revision,
            ..Encoder::default()
        };
        let mut bytes = MAGIC.to_vec();
        if !snapshot && (!self.loaded_output.is_empty() || !self.document.chain.is_empty() ||
            self.origin.file.is_some() || self.block_kind.is_some()) {
            return Err("cannot export an evaluator with active document state".into());
        }
        // Only bundled identities are portable across interpreter hosts.
        let names: Vec<_> = self.document.loaded.iter().filter_map(|id| match id {
            super::super::source::DocumentId::Bundled(name) => Some(*name),
            _ => None,
        }).collect();
        word(&mut bytes, names.len() as u32);
        for name in names { text(&mut bytes, name); }
        // In-process startup images stay portable. A CLI worker inherits the
        // writer's root and must not reload definitions during a pinned read.
        if snapshot && globals {
            let files: Vec<_> = self.document.loaded.iter().filter_map(|id| match id {
                crate::source::DocumentId::File(path) => Some(path),
                _ => None,
            }).collect();
            bytes[..4].copy_from_slice(b"RBR1");
            word(&mut bytes, files.len() as u32);
            for file in files {
                text(&mut bytes, file.to_str().ok_or("non-UTF8 module path")?);
            }
        }
        let state = encoder.id(state);
        word(&mut bytes, state);
        if globals { encoder.bindings(&mut bytes, &self.globals); } else { word(&mut bytes, 0); }
        let count_offset = bytes.len();
        word(&mut bytes, 0);
        let mut cursor = 0;
        while cursor < encoder.values.len() {
            let value = encoder.values[cursor].clone();
            encoder.value(&mut bytes, value)?;
            cursor += 1;
        }
        bytes[count_offset..count_offset + 4].copy_from_slice(&(cursor as u32).to_le_bytes());
        Ok(bytes)
    }

    fn decode_values(document: &mut Document, bytes: &[u8]) -> Result<(GlobalBindings, Value)> {
        let mut input = Input(bytes);
        let magic = input.take(MAGIC.len())?;
        if magic != MAGIC && magic != b"RBR1" { return Err("bad startup image magic".into()); }
        for _ in 0..input.word()? {
            document.loaded.insert(Source::bundled(input.text()?)?.identity());
        }
        if magic == b"RBR1" {
            for _ in 0..input.word()? {
                document.loaded.insert(crate::source::DocumentId::File(input.text()?.into()));
            }
        }
        let state = input.word()?;
        let bindings = input.bindings()?;
        let count = input.word()? as usize;
        if count > input.0.len() { return Err("truncated startup nodes".into()); }
        let mut scopes = Vec::new();
        let nodes = (0..count).map(|_| input.node(&mut scopes)).collect::<Result<Vec<_>>>()?;
        if !input.0.is_empty() { return Err("unused startup image data".into()); }
        let mut decoder = Decoder::new(&nodes, &scopes);
        // Value references can point at pairs that occur later in the image.
        // Link every pair before reconstructing plans that inspect syntax.
        for node in &nodes {
            if let Node::Pair(pair, head, tail, _) = node {
                pair.parts.replace(crate::PairParts::Ready((decoder.value(*head)?, decoder.value(*tail)?)));
            }
        }
        for (index, node) in nodes.iter().enumerate() {
            match node {
                Node::Pair(pair, _, _, Some(cache)) => {
                    let form = decoder.value(cache.form)?;
                    let immediate_call = if cache.immediate {
                        Some(ImmediateCall::from_form(&form).ok_or("bad startup immediate call")?)
                    } else {
                        None
                    };
                    pair.stable_expansion_shape.set(cache.stable_shape);
                    pair.host_expansion.replace(Some(Box::new(HostExpansion {
                        revision: 0,
                        callable: decoder.value(cache.callable)?,
                        form,
                        immediate_call,
                    })));
                }
                Node::Closure { compiled: true, .. } => {
                    let Value::Closure(closure) = decoder.value(index as u32)? else { unreachable!() };
                    let program = Program::compile(&closure.body, 0).ok_or("bad startup compiled body")?;
                    closure.program.set(program).map_err(|_| "duplicate startup compiled body")?;
                }
                _ => {}
            }
        }
        let state = decoder.value(state)?;
        let globals = GlobalBindings { values: decoder.bindings(&bindings)?, ..GlobalBindings::default() };
        Ok((globals, state))
    }

    // Decode a data block without constructing another evaluator.
    pub(super) fn decode_data(bytes: &[u8]) -> Result<Value> {
        let (bindings, value) = Self::decode_values(&mut Document::stdin()?, bytes)?;
        if !bindings.values.is_empty() { return Err("unexpected bindings in data block".into()); }
        Ok(value)
    }

    pub(in super::super) fn decode_startup(mut document: Document, bytes: &[u8]) -> Result<(Self, Value)> {
        let (globals, state) = Self::decode_values(&mut document, bytes)?;
        let reference_equality = match globals.get("=") {
            Some(Value::Closure(reference)) => Some(reference.clone()),
            _ => None,
        };
        let reference_example_result = match globals.get("rbel/example-result") {
            Some(Value::Closure(reference)) => Some(reference.clone()),
            _ => None,
        };
        let evaluator = Self {
            #[cfg(rbel_startup_images)]
            image_let: None,
            #[cfg(rbel_startup_images)]
            short_circuit: None,
            #[cfg(rbel_startup_images)]
            fixed_quasiquote: None,
            #[cfg(rbel_startup_images)]
            binding_template: None,
            #[cfg(rbel_startup_images)]
            public_leaf_quote: false,
            #[cfg(rbel_startup_images)]
            public_function_constructor: false,
            #[cfg(rbel_startup_images)]
            direct_scope: false,
            #[cfg(rbel_startup_images)]
            text_entry_index: None,
            #[cfg(rbel_startup_images)]
            private_case: None,
            #[cfg(rbel_startup_images)]
            repl_field_bindings: None,
            #[cfg(all(rbel_startup_images, unix))]
            snapshots: Default::default(),
            trace: None, profile_control: Default::default(), streams: Default::default(), character_guard: None, compiled_character_check: false, character_stream_context: None, capabilities: Default::default(),
            #[cfg(feature = "scheduling")]
            checkpoint: None,
            #[cfg(feature = "scheduling")]
            request_capabilities: Default::default(),
            globals, reference_equality, reference_example_result, materialized_decimals: Default::default(), component_aliases: Default::default(), document, bel_source: false, origin: Default::default(), document_locals: None, document_namespace: Default::default(), exports: Default::default(), block_kind: None, loaded_output: Vec::new(), formatting: false, printer_seen: None,
            expansion_revision: 0, bundled_compiler: None, trusted_bundled_dependencies: None, private_sources: Default::default(), trusted_printer_image: false,
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            compiled_literals: Vec::new(),
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            public_plan: None,
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            public_cells: None,
            #[cfg(any(rbel_startup_images, rbel_compile_builder))]
            library: Default::default(),
            syntax_revision: 0, public_syntax_revision: 0, primitive_resolution: (0, Bindings::new()),
        };
        Ok((evaluator, state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(rbel_startup_images)]
    #[test]
    fn indexed_dependencies_match_live_walk_in_each_fresh_library() {
        let bytes = include_bytes!(concat!(env!("RBEL_STARTUP_IMAGES"), "/library.rbs"));
        let (graph, index) = split_library(bytes).unwrap();
        let index = index.expect("build the library with the compiler enabled");
        assert!(split_library(graph).unwrap().1.is_none());
        assert!(split_library(b"RBL1").is_err());
        for _ in 0..2 {
            let (image, _) = Evaluator::decode_startup(Document::stdin().unwrap(), graph).unwrap();
            let walked = library::Library::prepare(&image.globals);
            let indexed = library::Library::prepare_indexed(&image.globals, Some(&index));
            for ((expected, actual), names) in walked.dependency_groups().into_iter()
                .zip(indexed.dependency_groups()).zip(&index)
            {
                assert_eq!(expected.len(), names.len());
                assert!(names.iter().all(|name| expected.contains_key(*name)));
                assert_eq!(expected.len(), actual.len());
                for (key, value) in expected {
                    assert!(identical(value, &actual[key]), "different dependency {key}");
                }
            }
        }
    }

    #[test]
    fn image_preserves_surrogate_characters() {
        let evaluator = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let state = list([Value::Surrogate(0xD800), Value::Surrogate(0xDFFF), Value::Character('😀')]);
        let image = evaluator.encode_startup(&state).unwrap();
        let (_, restored) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let values = proper_list(restored).unwrap();
        assert!(identical(&values[0], &Value::Surrogate(0xD800)));
        assert!(identical(&values[1], &Value::Surrogate(0xDFFF)));
        assert!(identical(&values[2], &Value::Character('😀')));
    }

    #[cfg(rbel_startup_images)]
    #[test]
    fn restored_library_keeps_setup_and_globals_independent() {
        let mut first = Evaluator::for_stdin_document().unwrap();
        let mut second = Evaluator::for_stdin_document().unwrap();
        let lookup = Reader::new("(record/get '((state ready)) 'state)").read_one().unwrap();
        crate::assert_value(&first.evaluate_bel(lookup.clone()).unwrap(), "ready");
        let replace = Reader::new("(rbel/set-unsafe record/get (fn args 'changed))").read_one().unwrap();
        first.evaluate_bel(replace).unwrap();
        crate::assert_value(&first.evaluate_bel(lookup.clone()).unwrap(), "changed");
        crate::assert_value(&second.evaluate_bel(lookup).unwrap(), "ready");
    }
    use super::super::super::Reader;

    #[test]
    fn image_preserves_shared_syntax_and_invalidates_compiled_closures_on_write() {
        let mut evaluator = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let body = Reader::new("(rbel-branch t (lit . before) (lit . after))").read_one().unwrap();
        let closure = evaluator.runtime_form(list([
            symbol("rbel-closure"), Value::Nil, body.clone(),
        ])).unwrap();
        evaluator.globals.insert("probe".into(), closure.clone());
        let image = evaluator.encode_startup(&list([closure, body])).unwrap();
        let (mut restored, state) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let state = proper_list(state).unwrap();
        let Value::Closure(closure) = &state[0] else { panic!("expected restored closure") };
        assert!(identical(&closure.body, &state[1]));
        assert!(identical(&restored.globals["probe"], &state[0]));
        assert!(closure.program.get().is_some());
        crate::assert_value(&restored.runtime_call("probe", vec![]).unwrap(), "(lit . before)");

        let operands = Reader::new("(nil (lit . before) (lit . after))").read_one().unwrap();
        restored.runtime_call("xdr", vec![state[1].clone(), operands]).unwrap();
        crate::assert_value(&restored.runtime_call("probe", vec![]).unwrap(), "(lit . after)");
    }

    #[test]
    fn image_rebuilds_templates_and_keeps_captured_scopes_shared_and_fresh() {
        let mut evaluator = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let shared = parse("(shared)");
        let mut scope = Scope::default();
        scope.insert("first".into(), shared.clone());
        scope.insert("second".into(), Value::Nil);
        scope.insert("third".into(), symbol("overflow"));
        let pair = evaluator.eval(parse(
            "(join (rbel-closure nil ((lit prim join) first ((lit prim join) third nil)))
                   (rbel-closure nil third))",
        ), &scope, 0).unwrap();
        let Value::Pair(pair) = &pair else { panic!("expected closures") };
        let (first, second) = pair.borrow().clone();
        let Value::Closure(template) = &first else { panic!("expected template closure") };
        assert!(template.program.get().is_some());
        let image = evaluator.encode_startup(&list([
            first.clone(), second, template.body.clone(), shared,
        ])).unwrap();

        let (mut restored, state) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let (mut fresh, separate) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let values = proper_list(state).unwrap();
        let separate = proper_list(separate).unwrap();
        let (Value::Closure(first), Value::Closure(second)) = (&values[0], &values[1])
            else { panic!("expected restored closures") };
        assert!(Rc::ptr_eq(&first.lexical, &second.lexical));
        assert_eq!(first.lexical.local_pair[0].as_ref().unwrap().0.as_ref(), "first");
        assert!(identical(&first.lexical.local_pair[0].as_ref().unwrap().1, &values[3]));
        assert!(identical(&first.lexical.other_locals["third"], &symbol("overflow")));
        assert!(identical(&first.body, &values[2]));
        assert!(first.program.get().is_some());

        let call = |evaluator: &mut Evaluator, closure: &Value| {
            evaluator.call(closure.clone(), vec![], &Scope::default(), 0).unwrap()
        };
        crate::assert_value(&call(&mut restored, &values[0]), "((shared) overflow)");
        crate::assert_value(&call(&mut restored, &values[1]), "overflow");
        restored.runtime_call("xdr", vec![values[2].clone(), parse("(third nil)")]).unwrap();
        crate::assert_value(&call(&mut restored, &values[0]), "(overflow)");
        crate::assert_value(&call(&mut fresh, &separate[0]), "((shared) overflow)");
    }

    #[test]
    fn image_restores_prepared_static_expansion_and_uses_live_registry() {
        let mut evaluator = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let transformer = evaluator.runtime_form(parse(
            "(fn ignored '((lit prim prepared-probe) (lit . original)))",
        )).unwrap();
        evaluator.globals.insert("static-probe".into(), list([
            symbol("lit"), symbol("static-mac"), transformer,
        ]));
        let registry = Value::list(
            [entry(symbol("prepared-probe"), Value::Primitive(Primitive::Cdr))].into_iter(),
            evaluator.globals["bootstrap-primitives"].clone(),
        );
        evaluator.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        let form = parse("(static-probe)");
        crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "original");

        let image = evaluator.encode_startup(&form).unwrap();
        let (mut restored, form) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let Value::Pair(pair) = &form else { panic!("expected restored syntax") };
        assert!(pair.stable_expansion_shape.get());
        {
            let cached = pair.host_expansion.borrow();
            let cached = cached.as_ref().unwrap();
            assert!(identical(&cached.callable, &restored.globals["static-probe"]));
            assert!(cached.immediate_call.as_ref().unwrap().target.get().is_none());
        }
        assert!(restored.primitive_resolution.1.is_empty());
        assert!(restored.globals.cache.borrow().iter().all(Option::is_none));
        crate::assert_value(&restored.runtime_form(form.clone()).unwrap(), "original");

        let registry = Value::list(
            [entry(symbol("prepared-probe"), Value::Primitive(Primitive::Car))].into_iter(),
            restored.globals["bootstrap-primitives"].clone(),
        );
        restored.runtime_call("rbel-bind", vec![symbol("bootstrap-primitives"), registry]).unwrap();
        crate::assert_value(&restored.runtime_form(form).unwrap(), "lit");
    }

    #[test]
    fn image_does_not_use_early_cache_for_changed_operand_shape() {
        let mut evaluator = Evaluator::bootstrap_core(Document::stdin().unwrap()).unwrap();
        let parse = |source| Reader::new(source).read_one().unwrap();
        let form = parse("(static-probe t)");
        evaluator.globals.insert("probe-body".into(), form.clone());
        let transformer = evaluator.runtime_form(parse(
            "(fn ignored (let changed (xdr probe-body 'dotted) '(quote first)))",
        )).unwrap();
        evaluator.globals.insert("static-probe".into(), list([
            symbol("lit"), symbol("static-mac"), transformer,
        ]));
        crate::assert_value(&evaluator.runtime_form(form.clone()).unwrap(), "first");
        let image = evaluator.encode_startup(&form).unwrap();
        let (mut restored, form) = Evaluator::decode_startup(Document::stdin().unwrap(), &image).unwrap();
        let Value::Pair(pair) = &form else { panic!("expected restored syntax") };
        assert!(pair.host_expansion.borrow().is_some());
        assert!(!pair.stable_expansion_shape.get());
        assert_eq!(restored.runtime_form(form).err().unwrap(), "expected a proper list");
    }
}
