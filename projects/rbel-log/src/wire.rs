//! Line-oriented RBel data for host pipes. The evaluator's capability ABI
//! supplies tagged data through JSON, but neither pipe carries JSON.
use serde_json::Value;
use std::fmt::Write;

pub fn render(input: &str) -> Result<String, String> {
    let value = serde_json::from_str(input).map_err(|e| e.to_string())?;
    let mut line = String::new();
    write(&value, &mut line);
    Ok(line)
}

pub fn bind(host: &mut rbel_host::RbelHost) {
    host.bind("write-rbel", |input| Ok(Value::String(render(input)?).to_string()));
    host.bind("read-rbel", |input| {
        let text: String = serde_json::from_str(input).map_err(|e| e.to_string())?;
        let mut parser = Reader(&text);
        let value = parser.value(0)?;
        if !parser.0.trim().is_empty() {
            return Err("extra RBel data".into());
        }
        Ok(value.to_string())
    });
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

fn write(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "t" } else { "false" }),
        Value::Number(n) => write!(out, "(number \"{n}\")").unwrap(),
        Value::String(s) => string(s, out),
        Value::Array(items) => {
            out.push_str("(array");
            for item in items {
                out.push(' ');
                write(item, out);
            }
            out.push(')');
        }
        Value::Object(fields) => {
            out.push_str("(object");
            for (key, item) in fields {
                out.push_str(" (");
                string(key, out);
                out.push(' ');
                write(item, out);
                out.push(')');
            }
            out.push(')');
        }
    }
}

struct Reader<'a>(&'a str);

impl<'a> Reader<'a> {
    fn eat(&mut self, prefix: &str) -> bool {
        if let Some(rest) = self.0.trim_start().strip_prefix(prefix) {
            self.0 = rest;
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
        let mut chars = self.0.chars();
        let mut result = String::new();
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    self.0 = chars.as_str();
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
        if self.eat("(array") {
            let mut values = vec![];
            while !self.eat(")") {
                values.push(self.value(depth + 1)?);
            }
            return Ok(Value::Array(values));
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
