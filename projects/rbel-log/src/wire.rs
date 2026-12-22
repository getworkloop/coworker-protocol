//! Line-oriented RBel data for host pipes. The evaluator's capability ABI
//! supplies tagged data through JSON, but neither pipe carries JSON.
use serde_json::Value;
use std::fmt::Write;

pub fn render(input: &str) -> Result<String, String> {
    let value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let mut line = String::new();
    write(&value, &mut line, false);
    Ok(line)
}

pub fn bind(host: &mut rbel_host::RbelHost) {
    host.bind("write-rbel", |input| {
        Ok(Value::String(render(input)?).to_string())
    });
    host.bind("read-rbel", |input| parse(input, Input::Tagged));
    host.bind("read-value", |input| parse(input, Input::Value));
    host.bind("read-call", |input| parse(input, Input::Call));
    host.bind("write-call", |input| call(input, false));
    host.bind("write-fields", |input| call(input, true));
}

// The public data format keeps its tags. On private pipes a command starts
// with a name and nested lists use parentheses alone. Never evaluate a name.
enum Input {
    Tagged,
    Value,
    Call,
}

fn parse(input: &str, format: Input) -> Result<String, String> {
    let text: String = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let mut parser = Reader {
        rest: &text,
        private: !matches!(format, Input::Tagged),
    };
    let value = if matches!(format, Input::Call) {
        parser.call()?
    } else {
        parser.value(0)?
    };
    if !parser.rest.trim().is_empty() {
        return Err("extra RBel data".into());
    }
    Ok(value.to_string())
}

fn name(word: &str) -> Result<&str, String> {
    if !word.starts_with(|c: char| c.is_ascii_alphabetic())
        || !word.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        || matches!(
            word,
            "array" | "object" | "number" | "text" | "t" | "false" | "null"
        )
    {
        return Err("invalid call name".into());
    }
    Ok(word)
}

fn call(input: &str, named_fields: bool) -> Result<String, String> {
    let args: Vec<Value> = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let Some((Value::String(operation), values)) = args.split_first() else {
        return Err("missing operation".into());
    };
    let mut line = format!("({}", name(operation)?);
    if named_fields {
        for pair in values.chunks(2) {
            let [Value::String(key), value] = pair else {
                return Err("expected field and value".into());
            };
            write!(line, " ({} ", name(key)?).unwrap();
            write(value, &mut line, true);
            line.push(')');
        }
    } else {
        for value in values {
            line.push(' ');
            write(value, &mut line, true);
        }
    }
    line.push(')');
    Ok(Value::String(line).to_string())
}

fn quote(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        if matches!(c, '"' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
}

fn string(s: &str, out: &mut String) {
    if !s.contains(['\r', '\n']) {
        return quote(s, out);
    }
    out.push_str("(text ");
    let mut start = 0;
    for (i, c) in s.match_indices(['\r', '\n']) {
        quote(&s[start..i], out);
        out.push_str(if c == "\n" { " lf " } else { " cr " });
        start = i + 1;
    }
    quote(&s[start..], out);
    out.push(')');
}

fn write(value: &Value, out: &mut String, private: bool) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "t" } else { "false" }),
        Value::Number(n) if private && !n.is_f64() => write!(out, "{n}").unwrap(),
        Value::Number(n) => write!(out, "(number \"{n}\")").unwrap(),
        Value::String(s) => string(s, out),
        Value::Array(items) => {
            out.push_str(if private { "(" } else { "(array" });
            for (i, item) in items.iter().enumerate() {
                if !private || i > 0 {
                    out.push(' ');
                }
                write(item, out, private);
            }
            out.push(')');
        }
        Value::Object(fields) => {
            out.push_str("(object");
            for (key, item) in fields {
                out.push_str(" (");
                string(key, out);
                out.push(' ');
                write(item, out, private);
                out.push(')');
            }
            out.push(')');
        }
    }
}

#[derive(Clone, Copy)]
struct Reader<'a> {
    rest: &'a str,
    private: bool,
}

impl<'a> Reader<'a> {
    fn word(&mut self) -> &'a str {
        let text = self.rest.trim_start();
        let end = text
            .find(|c: char| c.is_whitespace() || c == '(' || c == ')')
            .unwrap_or(text.len());
        self.rest = &text[end..];
        &text[..end]
    }

    fn call(&mut self) -> Result<Value, String> {
        self.expect("(")?;
        let mut args = vec![Value::String(name(self.word())?.into())];
        let mut fields = serde_json::Map::new();
        while !self.eat(")") {
            let mut look = *self;
            if look.eat("(") && name(look.word()).is_ok() {
                self.expect("(")?;
                let key = name(self.word())?;
                if args.len() != 1 || fields.insert(key.into(), self.value(1)?).is_some() {
                    return Err("repeated or mixed fields".into());
                }
                self.expect(")")?;
            } else {
                if !fields.is_empty() {
                    return Err("mixed fields".into());
                }
                args.push(self.value(1)?);
            }
        }
        if !fields.is_empty() {
            args.push(Value::Object(fields));
        }
        Ok(Value::Array(args))
    }

    fn eat(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.rest.trim_start().strip_prefix(prefix) {
            self.rest = rest;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, prefix: &str) -> Result<(), String> {
        self.eat(prefix)
            .then_some(())
            .ok_or_else(|| format!("expected {prefix}"))
    }
    fn quoted(&mut self) -> Result<String, String> {
        self.expect("\"")?;
        let mut chars = self.rest.chars();
        let mut result = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    self.rest = chars.as_str();
                    return Ok(result);
                }
                '\\' => result.push(chars.next().ok_or("missing escaped character")?),
                _ => result.push(c),
            }
        }
        Err("missing end quote".into())
    }
    fn string(&mut self) -> Result<String, String> {
        if !self.eat("(text ") {
            return self.quoted();
        }
        let mut text = self.quoted()?;
        while !self.eat(")") {
            if self.eat("lf ") {
                text.push('\n');
            } else {
                self.expect("cr ")?;
                text.push('\r');
            }
            text.push_str(&self.quoted()?);
        }
        Ok(text)
    }
    fn value(&mut self, depth: usize) -> Result<Value, String> {
        if depth > 120 {
            return Err("nested RBel data too deep".into());
        }
        if self.eat("(object") {
            let mut fields = serde_json::Map::new();
            while !self.eat(")") {
                self.expect("(")?;
                let key = self.string()?;
                if fields.insert(key, self.value(depth + 1)?).is_some() {
                    return Err("repeated field".into());
                }
                self.expect(")")?;
            }
            return Ok(Value::Object(fields));
        }
        if self.eat("(number ") {
            let number = self.quoted()?.parse().map_err(|_| "invalid number")?;
            self.expect(")")?;
            return Ok(Value::Number(number));
        }
        if self.rest.trim_start().starts_with("(text ") {
            return self.string().map(Value::String);
        }
        if self.eat(if self.private { "(" } else { "(array" }) {
            let mut items = vec![];
            while !self.eat(")") {
                items.push(self.value(depth + 1)?);
            }
            return Ok(Value::Array(items));
        }
        if self.private && !self.rest.trim_start().starts_with('"') {
            return match self.word() {
                "null" => Ok(Value::Null),
                "false" => Ok(Value::Bool(false)),
                "t" => Ok(Value::Bool(true)),
                word => word
                    .parse()
                    .map(Value::Number)
                    .map_err(|_| "invalid data".into()),
            };
        }
        if self.eat("null") {
            return Ok(Value::Null);
        }
        if self.eat("false") {
            return Ok(Value::Bool(false));
        }
        if self.eat("t") {
            return Ok(Value::Bool(true));
        }
        self.string().map(Value::String)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn read(line: &str) -> Result<Value, String> {
        let data = parse(&json!(line).to_string(), Input::Call)?;
        Ok(serde_json::from_str(&data).unwrap())
    }

    #[test]
    fn private_calls_name_operations_and_preserve_empty_values() {
        for (args, expected) in [
            (json!(["ready"]), "(ready)"),
            (json!(["messages"]), "(messages)"),
            (
                json!(["send", ["", [], null, false, 1797552000123_i64]]),
                r#"(send ("" () null false 1797552000123))"#,
            ),
        ] {
            assert_eq!(
                call(&args.to_string(), false).unwrap(),
                json!(expected).to_string()
            );
            assert_eq!(read(expected).unwrap(), args);
        }
    }

    #[test]
    fn named_fields_are_data() {
        let fields = json!([
            "read-through",
            "member",
            "dan",
            "conversation",
            2,
            "message",
            9
        ]);
        let line = r#"(read-through (member "dan") (conversation 2) (message 9))"#;
        assert_eq!(
            call(&fields.to_string(), true).unwrap(),
            json!(line).to_string()
        );
        assert_eq!(
            read(line).unwrap(),
            read(r#"(read-through (message 9) (member "dan") (conversation 2))"#).unwrap()
        );
        for invalid in [
            r#"(array "ready")"#,
            r#"("ready")"#,
            "(ready) (jobs)",
            "(read-through (message 1) (message 2))",
            "(read-through (message 1) 2)",
            "(read-through 2 (message 1))",
            "(read-through (message (run 1)))",
        ] {
            assert!(read(invalid).is_err(), "{invalid}");
        }
    }
}
