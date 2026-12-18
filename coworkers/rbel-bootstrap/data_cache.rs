//! Private, versioned data-only cache. Never decode executable evaluator images.
//! The host authenticates the bytes before they reach this codec.
use super::{document_repl, eval, RbelHost, Value};
use std::rc::Rc;

const MAX_DEPTH: usize = 160;
const MAX_BYTES: usize = 128 << 20;

fn put(value: &Value, out: &mut Vec<u8>, depth: usize) -> Option<()> {
    if depth > MAX_DEPTH || out.len() >= MAX_BYTES {
        return None;
    }
    match value {
        Value::Nil => out.push(0),
        Value::Symbol(s) if s.as_ref() == "t" => out.push(1),
        Value::Symbol(s) => {
            out.push(2);
            out.extend(u32::try_from(s.len()).ok()?.to_le_bytes());
            out.extend(s.as_bytes());
        }
        Value::Character(c) => {
            out.push(3);
            out.extend((*c as u32).to_le_bytes());
        }
        Value::Surrogate(n) => {
            out.push(4);
            out.extend(n.to_le_bytes());
        }
        Value::Pair(_) => {
            // Encode the spine iteratively, including long message histories.
            let mut xs = value.clone();
            out.push(5);
            while let Value::Pair(p) = xs {
                let pair = p.borrow();
                put(&pair.0, out, depth + 1)?;
                xs = pair.1.clone();
            }
            if !matches!(xs, Value::Nil) {
                return None;
            }
            out.push(6);
        }
        _ => return None,
    }
    Some(())
}

fn take<const N: usize>(bytes: &mut &[u8]) -> Option<[u8; N]> {
    let (head, tail) = bytes.split_at_checked(N)?;
    *bytes = tail;
    head.try_into().ok()
}

fn get(bytes: &mut &[u8], depth: usize) -> Option<Value> {
    if depth > MAX_DEPTH {
        return None;
    }
    Some(match take::<1>(bytes)?[0] {
        0 => Value::Nil,
        1 => Value::truth(true),
        2 => {
            let len = u32::from_le_bytes(take(bytes)?) as usize;
            let (name, tail) = bytes.split_at_checked(len)?;
            *bytes = tail;
            Value::Symbol(Rc::from(std::str::from_utf8(name).ok()?))
        }
        3 => Value::Character(char::from_u32(u32::from_le_bytes(take(bytes)?))?),
        4 => Value::Surrogate(u16::from_le_bytes(take(bytes)?)),
        5 => {
            let mut items = Vec::new();
            while *bytes.first()? != 6 {
                items.push(get(bytes, depth + 1)?);
            }
            *bytes = &bytes[1..];
            eval::list(items)
        }
        _ => return None,
    })
}

impl RbelHost {
    /// A deliberate opt-in for a trusted project. The load callback must
    /// authenticate the cache and bind it to a verified log prefix.
    pub fn bind_data_cache(
        &mut self,
        load: impl Fn(&[u8]) -> Option<(i64, Vec<u8>)> + 'static,
        save: impl Fn(&[u8], i64, &[u8]) + 'static,
    ) {
        self.evaluator.capabilities.insert(
            Rc::from("graph-cache"),
            Rc::new(move |args| {
                let fields = eval::proper_list(args)?;
                let Some((binding, rest)) = fields.split_first() else {
                    return Ok(Value::Nil);
                };
                let mut key = Vec::new();
                if put(binding, &mut key, 0).is_none() {
                    return Ok(Value::Nil);
                }
                match rest {
                    [] => {
                        if let Some((pos, data)) = load(&key) {
                            let mut bytes = data.as_slice();
                            if let Some(state) = get(&mut bytes, 0) {
                                if bytes.is_empty() {
                                    return Ok(eval::list([
                                        eval::text_value(&pos.to_string()),
                                        state,
                                    ]));
                                }
                            }
                        }
                    }
                    [pos, state] => {
                        let mut data = Vec::new();
                        if let Ok(n) = document_repl::bel_text(pos.clone())?.parse() {
                            if put(state, &mut data, 0).is_some() && data.len() <= MAX_BYTES {
                                save(&key, n, &data);
                            }
                        }
                    }
                    _ => {}
                }
                Ok(Value::Nil)
            }),
        );
    }
}
