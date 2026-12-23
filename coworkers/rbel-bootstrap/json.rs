//! One JSON parser for the ordinary schema interface and legacy tagged interchange.
#[path = "json_schema.rs"]
pub(crate) mod schema;
use super::{
    document_repl::bel_text,
    eval::{integer, integer_value, list, proper_list, symbol, text_value},
    Value,
};
use std::{fmt::Write, iter::Peekable, str::Chars};

pub(super) const MAX_DEPTH: usize = 128;
// Keep wire numbers that would allocate long unary lists in their decimal form.
const MAX_BEL_INTEGER: u64 = 65_535;

pub(super) fn request(request: &Value) -> Result<Value, String> {
    let fields = proper_list(request.clone())?;
    match fields.as_slice() {
        [Value::Symbol(op), value] if op.as_ref() == "decode" => decode_tagged(value),
        [Value::Symbol(op), value] if op.as_ref() == "encode" => encode_tagged(value),
        _ => Err("expected (decode text) or (encode value)".into()),
    }
}

pub(super) fn decode_tagged(value: &Value) -> Result<Value, String> {
    decode(&bel_text(value.clone())?)
}

pub(super) fn encode_tagged(value: &Value) -> Result<Value, String> {
    let mut text = String::new();
    encode(value, &mut text, 0)?;
    Ok(text_value(&text))
}

fn decode(text: &str) -> Result<Value, String> {
    parse(text, Representation::Tagged)
}

#[derive(Clone, Copy, PartialEq)]
enum Representation {
    // Existing consumers expect sorted fields and tagged wire numbers.
    Tagged,
    // Preserve field order and numeric spellings until schema validation.
    Schema,
}

fn parse(text: &str, representation: Representation) -> Result<Value, String> {
    let mut reader = Parser(text.chars().peekable(), representation);
    let value = reader.value(0)?;
    if reader.peek().is_some() {
        return Err("unexpected text after JSON value".into());
    }
    Ok(value)
}

struct Parser<'a>(Peekable<Chars<'a>>, Representation);

impl Parser<'_> {
    fn peek(&mut self) -> Option<char> {
        while matches!(self.0.peek(), Some(' ' | '\t' | '\r' | '\n')) {
            self.0.next();
        }
        self.0.peek().copied()
    }

    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth >= MAX_DEPTH {
            return Err("JSON nesting is too deep".into());
        }
        match self.peek() {
            Some('{') => self.collection("object", '}', depth),
            Some('[') => self.collection("array", ']', depth),
            Some('"') => self.string().map(|text| text_value(&text)),
            Some('n') => self.literal("null", "null"),
            Some('t') => self.literal("true", "t"),
            Some('f') => self.literal("false", "false"),
            Some('-' | '0'..='9') => {
                let text = self.number()?;
                if self.1 == Representation::Schema {
                    return Ok(list([symbol("number"), text_value(&text)]));
                }
                if let Ok(n) = text.parse::<i64>() {
                    if n.unsigned_abs() <= MAX_BEL_INTEGER {
                        return Ok(integer_value(n));
                    }
                }
                Ok(list([symbol("number"), text_value(&text)]))
            }
            _ => Err("expected a JSON value".into()),
        }
    }

    fn literal(&mut self, keyword: &str, tag: &str) -> Result<Value, String> {
        if keyword.chars().all(|ch| self.0.next() == Some(ch)) {
            Ok(symbol(tag))
        } else {
            Err("invalid JSON literal".into())
        }
    }

    fn collection(&mut self, tag: &str, end: char, depth: usize) -> Result<Value, String> {
        self.0.next();
        let object = end == '}';
        let mut entries = Vec::new();
        if self.peek() != Some(end) {
            loop {
                let key = if object {
                    let key = self.string()?;
                    if self.peek() != Some(':') {
                        return Err("expected ':' after JSON object key".into());
                    }
                    self.0.next();
                    key
                } else {
                    String::new()
                };
                entries.push((key, self.value(depth + 1)?));
                match self.peek() {
                    Some(ch) if ch == end => break,
                    Some(',') => {
                        self.0.next();
                        self.peek();
                    }
                    _ => return Err("expected ',' or closing JSON delimiter".into()),
                }
            }
        }
        self.0.next();
        if object && self.1 == Representation::Tagged {
            // JSON object member order carries no meaning. Keep duplicate keys
            // so a contract can reject them, with their order preserved.
            entries.sort_by(|left, right| left.0.cmp(&right.0));
        }
        Ok(list(std::iter::once(symbol(tag)).chain(
            entries.into_iter().map(|(key, value)| {
                if object { list([text_value(&key), value]) } else { value }
            }),
        )))
    }

    fn string(&mut self) -> Result<String, String> {
        if self.0.next() != Some('"') {
            return Err("expected a JSON string".into());
        }
        let mut text = String::new();
        while let Some(ch) = self.0.next() {
            match ch {
                '"' => return Ok(text),
                '\\' => text.push(self.escape()?),
                '\0'..='\u{1f}' => return Err("unescaped control character in JSON string".into()),
                ch => text.push(ch),
            }
        }
        Err("unterminated JSON string".into())
    }

    fn escape(&mut self) -> Result<char, String> {
        match self.0.next() {
            Some(ch @ ('"' | '\\' | '/')) => Ok(ch),
            Some('b') => Ok('\u{8}'),
            Some('f') => Ok('\u{c}'),
            Some('n') => Ok('\n'),
            Some('r') => Ok('\r'),
            Some('t') => Ok('\t'),
            Some('u') => {
                let first = self.hex_quad()?;
                let codepoint = if (0xd800..=0xdbff).contains(&first) {
                    if self.0.next() != Some('\\') || self.0.next() != Some('u') {
                        return Err("missing low surrogate in JSON string".into());
                    }
                    let last = self.hex_quad()?;
                    if !(0xdc00..=0xdfff).contains(&last) {
                        return Err("invalid low surrogate in JSON string".into());
                    }
                    0x10000 + ((first - 0xd800) << 10) + (last - 0xdc00)
                } else {
                    first
                };
                char::from_u32(codepoint)
                    .ok_or_else(|| "invalid Unicode scalar in JSON string".into())
            }
            _ => Err("invalid escape in JSON string".into()),
        }
    }

    fn hex_quad(&mut self) -> Result<u32, String> {
        (0..4).try_fold(0, |value, _| {
            self.0
                .next()
                .and_then(|ch| ch.to_digit(16))
                .map(|digit| value * 16 + digit)
                .ok_or_else(|| "invalid Unicode escape in JSON string".into())
        })
    }

    fn number(&mut self) -> Result<String, String> {
        let mut text = String::new();
        if self.0.peek() == Some(&'-') {
            text.push(self.0.next().unwrap());
        }
        match self.0.peek() {
            Some('0') => text.push(self.0.next().unwrap()),
            Some('1'..='9') => self.digits(&mut text)?,
            _ => return Err("invalid JSON number".into()),
        }
        if self.0.peek() == Some(&'.') {
            text.push(self.0.next().unwrap());
            self.digits(&mut text)?;
        }
        if matches!(self.0.peek(), Some('e' | 'E')) {
            text.push(self.0.next().unwrap());
            if matches!(self.0.peek(), Some('-' | '+')) {
                text.push(self.0.next().unwrap());
            }
            self.digits(&mut text)?;
        }
        Ok(text)
    }

    fn digits(&mut self, text: &mut String) -> Result<(), String> {
        let start = text.len();
        while matches!(self.0.peek(), Some('0'..='9')) {
            text.push(self.0.next().unwrap());
        }
        if start == text.len() {
            Err("expected digits in JSON number".into())
        } else {
            Ok(())
        }
    }
}

fn encode(value: &Value, output: &mut String, depth: usize) -> Result<(), String> {
    if depth >= MAX_DEPTH {
        return Err("JSON nesting is too deep".into());
    }
    if let Value::Symbol(symbol) = value {
        output.push_str(match symbol.as_ref() {
            "t" => "true",
            "false" => "false",
            "null" => "null",
            _ => return Err("symbol has no JSON representation".into()),
        });
        return Ok(());
    }
    if let Value::Pair(cell) = value {
        let tag = match &cell.borrow().0 {
            Value::Symbol(tag) => Some(tag.clone()),
            _ => None,
        };
        if let Some(tag) = tag {
            if tag.as_ref() == "lit" {
                if let Some(text) = super::eval::exact_integer_text(value) {
                    output.push_str(&text);
                    return Ok(());
                }
                let integer = integer(value).ok_or("expected an integer for JSON encoding")?;
                write!(output, "{integer}").unwrap();
                return Ok(());
            }
            let fields = proper_list(value.clone())?;
            return match tag.as_ref() {
                "object" => collection(&fields[1..], output, depth, true),
                "array" => collection(&fields[1..], output, depth, false),
                "number" => {
                    let [_, text] = fields.as_slice() else {
                        return Err("expected (number text)".into());
                    };
                    let text = bel_text(text.clone())?;
                    let mut reader = Parser(text.chars().peekable(), Representation::Tagged);
                    let number = reader.number()?;
                    if reader.0.next().is_some() {
                        return Err("invalid JSON number".into());
                    }
                    output.push_str(&number);
                    Ok(())
                }
                _ => Err("unknown tagged JSON value".into()),
            };
        }
    }
    write_string(&bel_text(value.clone())?, output);
    Ok(())
}

fn collection(
    fields: &[Value],
    output: &mut String,
    depth: usize,
    object: bool,
) -> Result<(), String> {
    output.push(if object { '{' } else { '[' });
    for (index, value) in fields.iter().enumerate() {
        if index != 0 {
            output.push(',');
        }
        if object {
            let field = proper_list(value.clone())?;
            let [key, value] = field.as_slice() else {
                return Err("expected a (key value) JSON field".into());
            };
            write_string(&bel_text(key.clone())?, output);
            output.push(':');
            encode(value, output, depth + 1)?;
        } else {
            encode(value, output, depth + 1)?;
        }
    }
    output.push(if object { '}' } else { ']' });
    Ok(())
}

pub(super) fn write_string(text: &str, output: &mut String) {
    output.push('"');
    for ch in text.chars() {
        match ch {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{8}' => output.push_str("\\b"),
            '\u{c}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\0'..='\u{1f}' => write!(output, "\\u{:04x}", ch as u32).unwrap(),
            ch => output.push(ch),
        }
    }
    output.push('"');
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_unicode_literals_integers_and_raw_numbers() {
        let source = r#"{"message":"\ud83d\udc7e\n\u0000","empty":"","array":[],"obj":{},"flags":[true,false,null],"numbers":[0,-3,12,1e10,4503599627370496]}"#;
        let value = decode(source).unwrap();
        let mut output = String::new();
        encode(&value, &mut output, 0).unwrap();
        assert_eq!(output, r#"{"array":[],"empty":"","flags":[true,false,null],"message":"👾\n\u0000","numbers":[0,-3,12,1e10,4503599627370496],"obj":{}}"#);
    }

    #[test]
    fn preserves_large_integer_digits_in_nested_json() {
        let source = r#"[9007199254740993,-9007199254740993,18446744073709551616000000000000000000]"#;
        let value = decode(source).unwrap();
        let mut output = String::new();
        encode(&value, &mut output, 0).unwrap();
        assert_eq!(output, source);
    }

    #[test]
    fn rejects_incomplete_values_and_invalid_number_or_string_syntax() {
        for text in [
            r#"["\ud800"]"#,
            r#""\x""#,
            "1x",
            "1.",
            "1E",
            "[01]",
            "[1,]",
            "{\"a\":}",
            "{\"a\":1,}",
            "true false",
        ] {
            assert!(decode(text).is_err(), "accepted {text:?}");
        }
    }
}
