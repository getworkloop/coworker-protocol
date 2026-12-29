//! The SQLite log predates the private wire format. Keep its exact JSON
//! spelling at the host boundary, including character and symbol records.
use super::{
    document_repl::bel_text,
    eval::{integer_from_digits, list, proper_list, symbol, text_value},
    json::{decode_tagged, write_string},
    RbelValue, Value,
};
use std::{collections::HashSet, rc::Rc};

// Validate mutable input before converting text or examining the internals
// of a numeric literal. A repeated tail on one spine is a cycle. Sharing
// between separate fields is fine.
fn validate(value: &Value, depth: usize) -> Result<(), String> {
    // A compact number has a few more levels than its saved digits.
    if depth > super::json::MAX_DEPTH + 8 {
        return Err("log entry too deep".into());
    }
    // A still deferred number cannot contain a cycle or improper tail.
    // Near the depth bound walk its ordinary shape to preserve error order.
    if depth < super::json::MAX_DEPTH && deferred_number(value).is_some() {
        return Ok(());
    }
    let mut seen = HashSet::new();
    let mut cursor = value.clone();
    while let Value::Pair(cell) = cursor {
        if !seen.insert(Rc::as_ptr(&cell)) {
            return Err("cyclic log entry".into());
        }
        let (item, tail) = cell.borrow().clone();
        if matches!(item, Value::Pair(_)) {
            validate(&item, depth + 1)?;
        }
        cursor = tail;
    }
    if !matches!(cursor, Value::Nil) && !seen.is_empty() {
        return Err("expected a proper list".into());
    }
    Ok(())
}

pub(super) fn encode(value: &Value) -> Result<Value, String> {
    validate(value, 0)?;
    let mut out = String::new();
    write(value, &mut out, 0)?;
    Ok(text_value(&out))
}

fn deferred_number(value: &Value) -> Option<i16> {
    let Value::Pair(cell) = value else { return None };
    match &*cell.parts.borrow() {
        super::PairParts::Small(n) => Some(*n),
        _ => None,
    }
}

fn write(value: &Value, out: &mut String, depth: usize) -> Result<(), String> {
    if depth >= super::json::MAX_DEPTH {
        return Err("log entry too deep".into());
    }
    if matches!(value, Value::Nil) {
        out.push_str("null");
        return Ok(());
    }
    // Appending a reference re-encodes earlier IDs. Encoding alone should
    // never force their unary spines. Any alias edit has already forced one.
    if let Some(n) = deferred_number(value) {
        if depth + 1 >= super::json::MAX_DEPTH {
            return Err("log entry too deep".into());
        }
        out.push_str(r#"["integer","#);
        write_string(&n.to_string(), out);
        out.push(']');
        return Ok(());
    }
    if let Value::Pair(cell) = value {
        if matches!(cell.borrow().0, Value::Character(_)) {
            if let Ok(text) = bel_text(value.clone()) {
                write_string(&text, out);
                return Ok(());
            }
        }
    }
    // Every other value includes at least the tag inside a JSON array.
    if depth + 1 >= super::json::MAX_DEPTH {
        return Err("log entry too deep".into());
    }
    match value {
        Value::Symbol(name) => {
            out.push_str(r#"["symbol","#);
            write_string(name, out);
            out.push(']');
        }
        Value::Character(ch) => {
            out.push_str(r#"["char","#);
            write_string(&ch.to_string(), out);
            out.push(']');
        }
        Value::Pair(_) => {
            if let Some(digits) = RbelValue(value.clone()).integer_text() {
                out.push_str(r#"["integer","#);
                write_string(&digits, out);
                out.push(']');
            } else {
                out.push_str(r#"["list""#);
                for item in proper_list(value.clone())? {
                    out.push(',');
                    write(&item, out, depth + 1)?;
                }
                out.push(']');
            }
        }
        _ => return Err("unsupported-log-value".into()),
    }
    Ok(())
}

pub(super) fn decode(text: &Value) -> Result<Value, String> {
    validate(text, 0)?;
    unpack(decode_tagged(text)?).map_err(|_| "invalid-log-record".into())
}

// A saved list of (symbol symbol integer) references is often the preceding
// checkpoint plus a suffix. Keep immutable ID chunks, never mutable Bel pairs.
// Each checkpoint owns its chunk directory and exact length. Only the last
// directory is a reuse candidate, and this weak hint cannot pin a graph.
type Chunks = Rc<[Rc<[i64]>]>;
thread_local! {
    static PREVIOUS: std::cell::RefCell<Option<std::rc::Weak<[Rc<[i64]>]>>> =
        const { std::cell::RefCell::new(None) };
}

pub(super) struct SavedRefs {
    prefix: [String; 2],
    ids: Chunks,
}

impl SavedRefs {
    pub(super) fn expand(&self) -> Value {
        list(self.ids.iter().flat_map(|chunk| chunk.iter()).map(|id| {
            list([
                symbol(&self.prefix[0]),
                symbol(&self.prefix[1]),
                saved_integer(&id.to_string()),
            ])
        }))
    }

    fn pack(values: &[Value]) -> Option<Value> {
        // Recognize only validated tagged log data. Any different shape goes
        // through unpack, including malformed fields and unbounded integers.
        if values.len() < 8 {
            return None;
        }
        let (prefix, first) = reference(&values[0])?;
        let mut ids = Vec::with_capacity(values.len());
        ids.push(first);
        for value in &values[1..] {
            let (other, id) = reference(value)?;
            if other != prefix {
                return None;
            }
            ids.push(id);
        }
        let chunks = PREVIOUS.with(|slot| {
            let previous = slot.borrow().as_ref().and_then(std::rc::Weak::upgrade);
            let chunks: Chunks = ids
                .chunks(32)
                .enumerate()
                .map(|(i, chunk)| {
                    previous
                        .as_ref()
                        .and_then(|old| old.get(i))
                        .filter(|old| old.as_ref() == chunk)
                        .cloned()
                        .unwrap_or_else(|| Rc::from(chunk))
                })
                .collect();
            slot.replace(Some(Rc::downgrade(&chunks)));
            chunks
        });
        Some(Value::from_parts(
            super::PairParts::Refs(Box::new(Self {
                prefix,
                ids: chunks,
            })),
            None,
        ))
    }
}

fn reference(value: &Value) -> Option<([String; 2], i64)> {
    fn field(v: &Value, tag: &str) -> Option<String> {
        let parts = proper_list(v.clone()).ok()?;
        let [Value::Symbol(array), kind, text] = parts.as_slice() else {
            return None;
        };
        if array.as_ref() != "array" || bel_text(kind.clone()).ok()? != tag {
            return None;
        }
        bel_text(text.clone()).ok()
    }
    let parts = proper_list(value.clone()).ok()?;
    let [Value::Symbol(array), kind, a, b, id] = parts.as_slice() else {
        return None;
    };
    if array.as_ref() != "array" || bel_text(kind.clone()).ok()? != "list" {
        return None;
    }
    let prefix = [field(a, "symbol")?, field(b, "symbol")?];
    if prefix.iter().any(|s| s == "nil") {
        return None;
    }
    let digits = field(id, "integer")?;
    let n = digits.parse::<i64>().ok()?;
    (n.to_string() == digits).then_some((prefix, n))
}

fn saved_integer(digits: &str) -> Value {
    if let Ok(n @ -999..=999) = digits.parse::<i16>() {
        return Value::from_parts(super::PairParts::Small(n), None);
    }
    integer_from_digits(digits)
}

fn unpack(value: Value) -> Result<Value, String> {
    if matches!(&value, Value::Symbol(name) if name.as_ref() == "null") {
        return Ok(Value::Nil);
    }
    if RbelValue(value.clone()).is_text() {
        return Ok(value);
    }
    let items = proper_list(value)?;
    let [Value::Symbol(array), kind, fields @ ..] = items.as_slice() else {
        return Err("invalid log record".into());
    };
    if array.as_ref() != "array" {
        return Err("invalid log record".into());
    }
    match (bel_text(kind.clone())?.as_str(), fields) {
        ("list", values) => {
            if let Some(packed) = SavedRefs::pack(values) {
                return Ok(packed);
            }
            Ok(list(
                values
                    .iter()
                    .cloned()
                    .map(unpack)
                    .collect::<Result<Vec<_>, _>>()?,
            ))
        }
        ("symbol", [name]) => {
            let name = bel_text(name.clone())?;
            Ok(if name == "nil" {
                Value::Nil
            } else {
                symbol(&name)
            })
        }
        ("char", [text]) => {
            let text = bel_text(text.clone())?;
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(c), None) => Ok(Value::Character(c)),
                _ => Err("invalid log character".into()),
            }
        }
        ("integer", [text]) => {
            let digits = bel_text(text.clone())?;
            let magnitude = digits.strip_prefix('-').unwrap_or(&digits);
            if magnitude.is_empty()
                || !magnitude.bytes().all(|c| c.is_ascii_digit())
                || (magnitude.starts_with('0') && digits != "0")
            {
                return Err("invalid log integer".into());
            }
            Ok(saved_integer(&digits))
        }
        _ => Err("invalid log record".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn deferred_numbers_preserve_identity_and_mutation() {
        use super::super::{eval::identical, PairParts};
        for n in [-999, -1, 0, 1, 999] {
            let raw = format!(r#"["integer","{n}"]"#);
            let a = decode(&text_value(&raw)).unwrap();
            let b = decode(&text_value(&raw)).unwrap();
            let alias = a.clone();
            assert!(identical(&a, &alias));
            assert!(!identical(&a, &b));
            let Value::Pair(cell) = &a else {
                unreachable!()
            };
            assert!(matches!(*cell.parts.borrow(), PairParts::Small(_)));
            cell.borrow_mut().0 = symbol("changed");
            assert_eq!(
                RbelValue(alias).items().unwrap()[0].as_symbol(),
                Some("changed")
            );
            assert_eq!(bel_text(encode(&b).unwrap()).unwrap(), raw);
        }
    }

    #[test]
    fn encoding_reused_numbers_keeps_them_deferred_until_a_real_access() {
        let raw = r#"["integer","999"]"#;
        let number = decode(&text_value(raw)).unwrap();
        let row = list([symbol("ref"), number.clone()]);
        let original = bel_text(encode(&row).unwrap()).unwrap();
        let Value::Pair(cell) = &number else { unreachable!() };
        assert_eq!(deferred_number(&number), Some(999));
        cell.borrow_mut().0 = symbol("changed");
        assert_eq!(deferred_number(&number), None);
        assert_ne!(bel_text(encode(&row).unwrap()).unwrap(), original);
    }

    fn references(n: usize) -> String {
        let items = (1..=n)
            .map(|id| {
                format!(
                    r#",["list",["symbol","sample"],["symbol","resource"],["integer","{}"]]"#,
                    id * 31
                )
            })
            .collect::<String>();
        format!(r#"["list"{items}]"#)
    }

    #[test]
    fn checkpoints_share_only_immutable_chunks() {
        use super::super::PairParts;
        let chunks = |v: &Value| {
            let Value::Pair(p) = v else { panic!() };
            let parts = p.parts.borrow();
            let PairParts::Refs(view) = &*parts else {
                panic!()
            };
            view.ids.clone()
        };
        let before = decode(&text_value(&references(33))).unwrap();
        let after = decode(&text_value(&references(34))).unwrap();
        let (a, b) = (chunks(&before), chunks(&after));
        assert!(Rc::ptr_eq(&a[0], &b[0]));
        assert_eq!(&*a[1], &[1023]);
        assert_eq!(&*b[1], &[1023, 1054]);
        let changed = references(34).replacen(r#""31""#, r#""32""#, 1);
        let fork = decode(&text_value(&changed)).unwrap();
        assert!(!Rc::ptr_eq(&b[0], &chunks(&fork)[0]));
        let Value::Pair(head) = &before else { panic!() };
        let Value::Pair(first) = head.borrow().0.clone() else {
            panic!()
        };
        first.borrow_mut().0 = symbol("edited");
        assert_ne!(bel_text(encode(&before).unwrap()).unwrap(), references(33));
        assert_eq!(bel_text(encode(&after).unwrap()).unwrap(), references(34));
        assert_eq!(bel_text(encode(&fork).unwrap()).unwrap(), changed);
    }

    #[test]
    fn packed_root_can_be_mutated_before_read_and_bad_ids_still_fail() {
        let data = references(8);
        let value = decode(&text_value(&data)).unwrap();
        let Value::Pair(cell) = &value else { panic!() };
        cell.borrow_mut().1 = Value::Nil;
        assert_eq!(bel_text(encode(&value).unwrap()).unwrap(), references(1));
        assert!(decode(&text_value(&data.replace(r#""248""#, r#""0248""#))).is_err());
        let mixed = data.replacen("resource", "other", 1);
        let decoded = decode(&text_value(&mixed)).unwrap();
        assert_eq!(bel_text(encode(&decoded).unwrap()).unwrap(), mixed);
    }

    #[test]
    fn existing_entries_round_trip_byte_for_byte() {
        for entry in [
            r#"null"#,
            r#""hello\nworld""#,
            r#"["symbol","t"]"#,
            r#"["char","🚀"]"#,
            r#"["integer","-9007199254740993"]"#,
            r#"["list",["symbol","number"],"1797552000123"]"#,
            r#"["list",["symbol","cwr-log-v1"],["symbol","launch"],"launch-v3"]"#,
            r#"["list",["char","a"],["integer","1"],null,["list","list","hello"]]"#,
        ] {
            let value = decode(&text_value(entry)).unwrap();
            assert_eq!(bel_text(encode(&value).unwrap()).unwrap(), entry);
        }
    }
    #[test]
    fn depth_includes_the_saved_tag() {
        let mut value = symbol("t");
        for _ in 0..126 {
            value = list([value]);
        }
        decode(&encode(&value).unwrap()).unwrap();
        assert!(encode(&list([value])).is_err());
    }

    #[test]
    fn cyclic_input_is_rejected_before_text_or_number_conversion() {
        let cycle = list([Value::Character('x')]);
        let Value::Pair(cell) = &cycle else {
            unreachable!()
        };
        cell.borrow_mut().1 = cycle.clone();
        assert!(decode(&cycle).is_err());
        assert!(encode(&cycle).is_err());
        assert!(encode(&list([
            symbol("lit"),
            symbol("num"),
            Value::Nil,
            cycle.clone()
        ]))
        .is_err());
        cell.borrow_mut().1 = Value::Nil;
    }

    #[test]
    fn bad_entries_do_not_become_data() {
        for entry in [
            r#"{}"#,
            r#"["integer","01"]"#,
            r#"["integer","1.0"]"#,
            r#"["char","ab"]"#,
            r#"["list",true]"#,
            r#"["symbol","x","y"]"#,
        ] {
            assert!(decode(&text_value(entry)).is_err(), "{entry}");
        }
    }
}
