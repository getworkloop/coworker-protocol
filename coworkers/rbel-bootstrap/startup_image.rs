//! Graph format for evaluator state built from the bundled Bel sources.
//! Allocate mutable pairs before linking their fields so aliases and cycles survive a restore.
//! Cached expansions and compiled forms are retained only when their original revisions match.
use super::*;
use super::super::Pair;
use super::base::{ControlForm, Program};
use std::cell::{Cell, RefCell};

#[cfg(any(rbel_startup_builder, test))]
#[derive(Eq, Hash, PartialEq)]
enum Key {
    Pair(*const Pair),
    Closure(*const Closure),
    Symbol(Rc<str>),
    Character(char),
    Primitive(u8),
    Nil,
}

#[cfg(any(rbel_startup_builder, test))]
#[derive(Default)]
struct Encoder {
    ids: HashMap<Key, u32>,
    values: Vec<Value>,
    expansion_revision: u64,
    syntax_revision: u64,
}

#[cfg(any(rbel_startup_builder, test))]
impl Encoder {
    fn id(&mut self, value: &Value) -> u32 {
        let key = match value {
            Value::Pair(pair) => Key::Pair(Rc::as_ptr(pair)),
            Value::Closure(closure) => Key::Closure(Rc::as_ptr(closure)),
            Value::Symbol(symbol) => Key::Symbol(symbol.clone()),
            Value::Character(character) => Key::Character(*character),
            Value::Primitive(primitive) => Key::Primitive(*primitive as u8),
            Value::Nil => Key::Nil,
        };
        if let Some(&id) = self.ids.get(&key) { return id; }
        let id = self.values.len() as u32;
        self.ids.insert(key, id);
        self.values.push(value.clone());
        id
    }

    fn bindings(&mut self, bytes: &mut Vec<u8>, bindings: &Bindings) {
        let mut ordered: Vec<_> = bindings.iter().collect();
        ordered.sort_unstable_by_key(|(key, _)| *key);
        word(bytes, ordered.len() as u32);
        for (key, value) in ordered {
            word(bytes, self.id(&Value::Symbol(key.clone())));
            word(bytes, self.id(value));
        }
    }

    fn value(&mut self, bytes: &mut Vec<u8>, value: Value) -> Result<()> {
        match value {
            Value::Nil => bytes.push(0),
            Value::Symbol(value) => { bytes.push(1); text(bytes, &value); }
            Value::Character(value) => { bytes.push(2); word(bytes, value as u32); }
            Value::Primitive(value) => { bytes.push(3); bytes.push(value as u8); }
            Value::Pair(pair) => {
                bytes.push(4);
                let (head, tail) = &*pair.borrow();
                word(bytes, self.id(head));
                word(bytes, self.id(tail));
                bytes.push(pair.compiled_syntax.get() as u8);
                match pair.source.as_deref() {
                    None => text(bytes, ""),
                    Some(Source::Bundled(name)) => text(bytes, name),
                    Some(Source::File(_)) => return Err("startup image contains a file source".into()),
                }
                let expansion = pair.host_expansion.borrow();
                if let Some((_, callable, expanded)) = expansion.as_ref().filter(|(revision, _, _)| *revision == self.expansion_revision) {
                    bytes.push(1);
                    word(bytes, self.id(callable));
                    word(bytes, self.id(expanded));
                } else {
                    bytes.push(0);
                }
            }
            Value::Closure(closure) => {
                bytes.push(5);
                word(bytes, self.id(&closure.parameters));
                word(bytes, self.id(&closure.body));
                self.bindings(bytes, &closure.lexical.locals);
                match closure.program.as_ref().filter(|program| program.revision == self.syntax_revision).map(|program| &program.form) {
                    Some(ControlForm::HostCall { function, arguments }) => {
                        bytes.push(1);
                        word(bytes, self.id(function));
                        word(bytes, self.id(arguments));
                    }
                    Some(ControlForm::Branch { test, yes, no }) => {
                        bytes.push(2);
                        word(bytes, self.id(test));
                        word(bytes, self.id(yes));
                        word(bytes, self.id(no));
                    }
                    None => bytes.push(0),
                }
            }
        }
        Ok(())
    }
}

#[cfg(any(rbel_startup_builder, test))]
fn word(bytes: &mut Vec<u8>, value: u32) { bytes.extend(value.to_le_bytes()); }
#[cfg(any(rbel_startup_builder, test))]
fn text(bytes: &mut Vec<u8>, value: &str) {
    word(bytes, value.len() as u32);
    bytes.extend(value.as_bytes());
}

enum StoredProgram {
    HostCall(u32, u32),
    Branch(u32, u32, u32),
}
enum Node {
    Ready(Value),
    Pair(Rc<Pair>, u32, u32, Option<(u32, u32)>),
    Closure(u32, u32, Vec<(u32, u32)>, Option<StoredProgram>),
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
    fn node(&mut self) -> Result<Node> {
        let value = match self.byte()? {
            0 => Value::Nil,
            1 => symbol(self.text()?),
            2 => Value::Character(char::from_u32(self.word()?).ok_or("bad character")?),
            3 => {
                let primitives = [Primitive::Id, Primitive::Type, Primitive::Join,
                    Primitive::Car, Primitive::Cdr, Primitive::Error, Primitive::Load,
                    Primitive::Xdr, Primitive::BindHost, Primitive::ReplHost];
                Value::Primitive(*primitives.get(self.byte()? as usize).ok_or("bad primitive")?)
            }
            4 => {
                let head = self.word()?;
                let tail = self.word()?;
                let compiled = self.byte()? != 0;
                let source = match self.text()? {
                    "" => None,
                    name => Some(Rc::new(Source::bundled(name)?)),
                };
                let expansion = if self.byte()? != 0 { Some((self.word()?, self.word()?)) } else { None };
                return Ok(Node::Pair(Rc::new(Pair {
                    parts: RefCell::new((Value::Nil, Value::Nil)),
                    compiled_syntax: Cell::new(compiled),
                    host_expansion: RefCell::new(None),
                    source,
                }), head, tail, expansion));
            }
            5 => {
                let parameters = self.word()?;
                let body = self.word()?;
                let bindings = self.bindings()?;
                let program = match self.byte()? {
                    0 => None,
                    1 => Some(StoredProgram::HostCall(self.word()?, self.word()?)),
                    2 => Some(StoredProgram::Branch(self.word()?, self.word()?, self.word()?)),
                    _ => return Err("bad startup image program".into()),
                };
                return Ok(Node::Closure(parameters, body, bindings, program));
            }
            _ => return Err("bad startup image tag".into()),
        };
        Ok(Node::Ready(value))
    }
}

fn decode(id: u32, nodes: &[Node], closures: &mut [Option<Value>]) -> Result<Value> {
    Ok(match nodes.get(id as usize).ok_or("missing startup image node")? {
        Node::Ready(value) => value.clone(),
        Node::Pair(pair, ..) => Value::Pair(pair.clone()),
        Node::Closure(parameters, body, bindings, program) => {
            if let Some(value) = &closures[id as usize] { return Ok(value.clone()); }
            let value = Value::Closure(Rc::new(Closure {
                parameters: decode(*parameters, nodes, closures)?,
                body: decode(*body, nodes, closures)?,
                lexical: Scope { locals: decode_bindings(bindings, nodes, closures)? },
                program: match program {
                    Some(StoredProgram::HostCall(function, arguments)) => Some(Program {
                        revision: 0,
                        form: ControlForm::HostCall {
                            function: decode(*function, nodes, closures)?,
                            arguments: decode(*arguments, nodes, closures)?,
                        },
                    }),
                    Some(StoredProgram::Branch(test, yes, no)) => Some(Program {
                        revision: 0,
                        form: ControlForm::Branch {
                            test: decode(*test, nodes, closures)?,
                            yes: decode(*yes, nodes, closures)?,
                            no: decode(*no, nodes, closures)?,
                        },
                    }),
                    None => None,
                },
            }));
            closures[id as usize] = Some(value.clone());
            value
        }
    })
}

fn decode_bindings(bindings: &[(u32, u32)], nodes: &[Node], closures: &mut [Option<Value>]) -> Result<Bindings> {
    bindings.iter().map(|&(key, value)| {
        let Value::Symbol(key) = decode(key, nodes, closures)? else { return Err("bad binding".into()); };
        Ok((key, decode(value, nodes, closures)?))
    }).collect()
}

impl Evaluator {
    #[cfg(any(rbel_startup_builder, test))]
    pub(in super::super) fn encode_startup(&self, state: &Value) -> Result<Vec<u8>> {
        let mut encoder = Encoder {
            expansion_revision: self.expansion_revision,
            syntax_revision: self.syntax_revision,
            ..Encoder::default()
        };
        let mut bytes = b"RBS2".to_vec();
        if !self.loaded_output.is_empty() || !self.document.chain.is_empty() ||
            self.origin.is_some() || self.block_kind.is_some() {
            return Err("cannot export an evaluator with active document state".into());
        }
        let state = encoder.id(state);
        word(&mut bytes, state);
        encoder.bindings(&mut bytes, &self.globals);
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

    pub(in super::super) fn decode_startup(document: Document, bytes: &[u8]) -> Result<(Self, Value)> {
        let mut input = Input(bytes);
        if input.take(4)? != b"RBS2" { return Err("bad startup image magic".into()); }
        let state = input.word()?;
        let bindings = input.bindings()?;
        let count = input.word()? as usize;
        if count > input.0.len() { return Err("truncated startup nodes".into()); }
        let nodes = (0..count).map(|_| input.node()).collect::<Result<Vec<_>>>()?;
        if !input.0.is_empty() { return Err("unused startup image data".into()); }
        let mut closures = vec![None; count];
        for node in &nodes {
            if let Node::Pair(pair, head, tail, expansion) = node {
                pair.parts.replace((decode(*head, &nodes, &mut closures)?, decode(*tail, &nodes, &mut closures)?));
                if let Some((callable, value)) = expansion {
                    pair.host_expansion.replace(Some((0, decode(*callable, &nodes, &mut closures)?, decode(*value, &nodes, &mut closures)?)));
                }
            }
        }
        let state = decode(state, &nodes, &mut closures)?;
        let globals = decode_bindings(&bindings, &nodes, &mut closures)?;
        Ok((Self {
            globals, document, origin: None, block_kind: None, loaded_output: Vec::new(),
            expansion_revision: 0, syntax_revision: 0,
        }, state))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
        assert!(closure.program.is_some());
        assert_eq!(restored.runtime_call("probe", vec![]).unwrap().to_string(), "(lit . before)");

        let operands = Reader::new("(nil (lit . before) (lit . after))").read_one().unwrap();
        restored.runtime_call("xdr", vec![state[1].clone(), operands]).unwrap();
        assert_eq!(restored.runtime_call("probe", vec![]).unwrap().to_string(), "(lit . after)");
    }
}
