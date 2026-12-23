//! The SQLite log predates the private wire format. Keep its exact JSON
//! spelling at the host boundary, including character and symbol records.
use super::{
    document_repl::bel_text,
    eval::{integer_from_digits, list, proper_list, symbol, text_value},
    json::{decode_tagged, write_string},
    RbelValue, Value,
};
use std::rc::Rc;

pub(super) fn encode(value: &Value) -> Result<Value, String> {
    let mut out = String::new();
    write(value, &mut out, 0)?;
    Ok(text_value(&out))
}

fn write(value: &Value, out: &mut String, depth: usize) -> Result<(), String> {
    if depth >= 128 {
        return Err("log entry too deep".into());
    }
    match value {
        Value::Nil => out.push_str("null"),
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
            // A mutable list can point back into its own tail. Check the
            // spine before treating it as text, a number or ordinary data.
            let mut slow = value.clone();
            let mut fast = value.clone();
            let mut text = true;
            let mut advance = false;
            while let Value::Pair(cell) = fast {
                let (item, tail) = cell.borrow().clone();
                text &= matches!(item, Value::Character(_));
                fast = tail;
                if advance {
                    let Value::Pair(ref pair) = slow else {
                        unreachable!()
                    };
                    let next = pair.borrow().1.clone();
                    slow = next;
                }
                advance = !advance;
                if let (Value::Pair(a), Value::Pair(b)) = (&slow, &fast) {
                    if Rc::ptr_eq(a, b) {
                        return Err("cyclic log entry".into());
                    }
                }
            }
            if !matches!(fast, Value::Nil) {
                return Err("expected a proper list".into());
            }
            if text {
                write_string(&bel_text(value.clone())?, out);
            } else if let Some(digits) = RbelValue(value.clone()).integer_text() {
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
        _ => return Err("unsupported log value".into()),
    }
    Ok(())
}

pub(super) fn decode(text: &Value) -> Result<Value, String> {
    unpack(decode_tagged(text)?)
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
        ("list", values) => Ok(list(
            values
                .iter()
                .cloned()
                .map(unpack)
                .collect::<Result<Vec<_>, _>>()?,
        )),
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
            Ok(integer_from_digits(&digits))
        }
        _ => Err("invalid log record".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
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
