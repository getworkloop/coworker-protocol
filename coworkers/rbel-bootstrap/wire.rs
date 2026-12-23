//! Private calls and nested values use ordinary RBel lists. Public clients
//! keep their tagged format. No received name is evaluated.
use crate::RbelValue as Value;
use std::{collections::BTreeMap, fmt::Write};

pub fn render(value: &Value) -> Result<String, String> {
    let mut line = String::new();
    write(value, &mut line, false, 0)?;
    Ok(line)
}

pub fn bind(host: &mut crate::RbelHost) {
    host.bind_value("write-rbel", |value| Ok(Value::text(&render(&value)?)));
    host.bind_value("read-rbel", |input| parse(&input.as_text()?, Input::Tagged));
    bind_private(host);
}

pub(crate) fn bind_private(host: &mut crate::RbelHost) {
    host.bind_value("read-value", |input| parse(&input.as_text()?, Input::Value));
    host.bind_value("read-call", |input| parse(&input.as_text()?, Input::Call));
    host.bind_value("write-call", |input| call(input, false));
    host.bind_value("write-fields", |input| call(input, true));
}

enum Input {
    Tagged,
    Value,
    Call,
}

fn parse(text: &str, format: Input) -> Result<Value, String> {
    let mut parser = Reader {
        rest: text,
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
    Ok(value)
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

fn call(input: Value, named_fields: bool) -> Result<Value, String> {
    let args = input.items()?;
    let (operation, values) = args.split_first().ok_or("missing operation")?;
    let mut line = format!("({}", name(&operation.as_text()?)?);
    if named_fields {
        let mut seen = std::collections::BTreeSet::new();
        for pair in values.chunks(2) {
            let [key, value] = pair else {
                return Err("expected field and value".into());
            };
            let key = key.as_text()?;
            if !seen.insert(key.clone()) {
                return Err("repeated field".into());
            }
            write!(line, " ({} ", name(&key)?).unwrap();
            write(value, &mut line, true, 1)?;
            line.push(')');
        }
    } else {
        for value in values {
            line.push(' ');
            write(value, &mut line, true, 1)?;
        }
    }
    line.push(')');
    Ok(Value::text(&line))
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

// Preserve decimal spelling for timestamps and fractions. Never splice
// unchecked text from a number field into the surrounding form.
fn decimal(text: &str) -> Result<&str, String> {
    let mut tail = text.strip_prefix('-').unwrap_or(text);
    let digits = |s: &str| {
        s.as_bytes()
            .iter()
            .take_while(|c| c.is_ascii_digit())
            .count()
    };
    let n = digits(tail);
    if n == 0 || (n > 1 && tail.starts_with('0')) {
        return Err("invalid number".into());
    }
    tail = &tail[n..];
    if let Some(fraction) = tail.strip_prefix('.') {
        let n = digits(fraction);
        if n == 0 {
            return Err("invalid fraction".into());
        }
        tail = &fraction[n..];
    }
    if let Some(exponent) = tail.strip_prefix(['e', 'E']) {
        let exponent = exponent.strip_prefix(['+', '-']).unwrap_or(exponent);
        let n = digits(exponent);
        if n == 0 {
            return Err("invalid exponent".into());
        }
        tail = &exponent[n..];
    }
    if !tail.is_empty() || !text.parse::<f64>().is_ok_and(f64::is_finite) {
        return Err("invalid number".into());
    }
    Ok(text)
}

fn number(text: &str) -> Result<Value, String> {
    decimal(text)?;
    Ok(text
        .parse()
        .ok()
        .and_then(Value::small_integer)
        .unwrap_or_else(|| Value::list(vec![Value::symbol("number"), Value::text(text)])))
}

fn write(value: &Value, out: &mut String, private: bool, depth: usize) -> Result<(), String> {
    if depth > 120 {
        return Err("nested RBel data too deep".into());
    }
    // RBel strings are character lists. An empty string and nil coincide.
    if value.is_text() {
        string(&value.as_text()?, out);
        return Ok(());
    }
    if let Some(symbol) = value.as_symbol() {
        match symbol {
            "null" | "false" | "t" => out.push_str(symbol),
            "empty-list" if private => out.push_str("()"),
            _ => return Err("unexpected data symbol".into()),
        }
        return Ok(());
    }
    let items = value.items()?;
    let tag = items.first().and_then(Value::as_symbol);
    match tag {
        Some("lit" | "number") => {
            let text = if tag == Some("lit") {
                value.integer_text().ok_or("expected an integer")?
            } else {
                let [_, text] = items.as_slice() else {
                    return Err("expected decimal text".into());
                };
                text.as_text()?
            };
            decimal(&text)?;
            if private && !text.contains(['.', 'e', 'E']) {
                out.push_str(&text);
            } else {
                write!(out, "(number \"{text}\")").unwrap();
            }
        }
        Some("object") => {
            // Keep the same key order as the reader and existing client fixtures.
            let mut fields = BTreeMap::new();
            for field in &items[1..] {
                let pair = field.items()?;
                let [key, item] = pair.as_slice() else {
                    return Err("expected field".into());
                };
                if fields.insert(key.as_text()?, item.clone()).is_some() {
                    return Err("repeated field".into());
                }
            }
            out.push_str("(object");
            for (key, item) in fields {
                out.push_str(" (");
                string(&key, out);
                out.push(' ');
                write(&item, out, private, depth + 1)?;
                out.push(')');
            }
            out.push(')');
        }
        _ => {
            let values = if tag == Some("array") {
                &items[1..]
            } else if private {
                &items[..]
            } else {
                return Err("expected tagged public data".into());
            };
            out.push_str(if private { "(" } else { "(array" });
            for (i, item) in values.iter().enumerate() {
                if !private || i > 0 {
                    out.push(' ');
                }
                write(item, out, private, depth + 1)?;
            }
            out.push(')');
        }
    }
    Ok(())
}

fn record(fields: BTreeMap<String, Value>) -> Value {
    let mut items = vec![Value::symbol("object")];
    items.extend(
        fields
            .into_iter()
            .map(|(k, v)| Value::list(vec![Value::text(&k), v])),
    );
    Value::list(items)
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
        let mut args = vec![Value::text(name(self.word())?)];
        let mut fields = BTreeMap::new();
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
            args.push(record(fields));
        }
        Ok(Value::list(args))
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
            let mut fields = BTreeMap::new();
            while !self.eat(")") {
                self.expect("(")?;
                let key = self.string()?;
                if fields.insert(key, self.value(depth + 1)?).is_some() {
                    return Err("repeated field".into());
                }
                self.expect(")")?;
            }
            return Ok(record(fields));
        }
        if self.eat("(number ") {
            let text = self.quoted()?;
            self.expect(")")?;
            return number(&text);
        }
        if self.rest.trim_start().starts_with("(text ") {
            return self.string().map(|s| Value::text(&s));
        }
        if self.eat(if self.private { "(" } else { "(array" }) {
            let mut items = Vec::new();
            if !self.private {
                items.push(Value::symbol("array"));
            }
            while !self.eat(")") {
                items.push(self.value(depth + 1)?);
            }
            // Nil already represents empty text in RBel.
            if items.is_empty() {
                return Ok(Value::symbol("empty-list"));
            }
            return Ok(Value::list(items));
        }
        if self.private && !self.rest.trim_start().starts_with('"') {
            return match self.word() {
                word @ ("null" | "false" | "t") => Ok(Value::symbol(word)),
                word => number(word),
            };
        }
        if self.eat("null") {
            return Ok(Value::symbol("null"));
        }
        if self.eat("false") {
            return Ok(Value::symbol("false"));
        }
        if self.eat("t") {
            return Ok(Value::symbol("t"));
        }
        self.string().map(|s| Value::text(&s))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RbelHost;

    #[test]
    fn native_calls_and_deno_replies() {
        std::thread::Builder::new()
            .stack_size(32 << 20)
            .spawn(check_native_exchange)
            .unwrap()
            .join()
            .unwrap();
    }

    fn check_native_exchange() {
        let mut host = RbelHost::new().unwrap();
        bind(&mut host);
        for operation in ["ready", "catalog-read", "conversations"] {
            let expr = format!(r#"'("{operation}")"#);
            // This input cannot pass through the JSON capability bridge.
            assert!(host.eval_value(&expr).unwrap().to_json().is_err());
            let line = host
                .eval_value(&format!(r#"(rbel/capability "write-call" {expr})"#))
                .unwrap();
            assert_eq!(line.as_text().unwrap(), format!("({operation})"));
            let reply = host
                .eval_text_value(
                    r#"(fn (line) (rbel/capability "read-call" line))"#,
                    &line.as_text().unwrap(),
                )
                .unwrap();
            let items = reply.items().unwrap();
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].as_text().unwrap(), operation);
        }
        let object = host.eval_value(r#"'(object ("z" 2) ("a" 1))"#).unwrap();
        assert_eq!(
            render(&object).unwrap(),
            r#"(object ("a" (number "1")) ("z" (number "2")))"#
        );
        let named = host
            .eval_value(
                r#"(rbel/capability "write-fields" '("history" "member" "dan" "conversation" 1))"#,
            )
            .unwrap();
        assert_eq!(
            named.as_text().unwrap(),
            r#"(history (member "dan") (conversation 1))"#
        );
        let line = host.eval_value(r#"(rbel/capability "write-call" (list "send" (list "" 'empty-list 'null 'false)))"#).unwrap();
        assert_eq!(line.as_text().unwrap(), r#"(send ("" () null false))"#);
        let reply = host
            .eval_text_value(
                r#"(fn (line) (rbel/capability "read-value" line))"#,
                r#"("" () null false 1797552000123)"#,
            )
            .unwrap();
        assert_eq!(
            call(Value::list(vec![Value::text("send"), reply]), false)
                .unwrap()
                .as_text()
                .unwrap(),
            r#"(send ("" () null false 1797552000123))"#
        );
    }

    #[test]
    fn private_lists_have_no_marker_and_public_lists_keep_theirs() {
        for value in [
            parse(r#"("first" ("" () null))"#, Input::Value).unwrap(),
            parse(r#"(send ("first" ("" () null)))"#, Input::Call)
                .unwrap()
                .items()
                .unwrap()[1]
                .clone(),
        ] {
            let row = value.items().unwrap();
            assert_eq!(row.len(), 2);
            assert_eq!(row[0].as_text().unwrap(), "first");
            let fields = row[1].items().unwrap();
            assert_eq!(fields.len(), 3);
            assert_eq!(fields[0].as_text().unwrap(), "");
            assert_eq!(fields[1].as_symbol(), Some("empty-list"));
            assert_eq!(fields[2].as_symbol(), Some("null"));
        }
        let public = r#"(array "first" (array "" (array) null))"#;
        assert_eq!(
            render(&parse(public, Input::Tagged).unwrap()).unwrap(),
            public
        );
    }

    #[test]
    fn private_calls_preserve_nested_values() {
        for line in [
            "(ready)",
            "(messages)",
            r#"(send ("" () null false 1797552000123))"#,
            r#"(result (object ("key" (text "x" lf "y"))) (number "-0.125") -65536)"#,
        ] {
            let args = parse(line, Input::Call).unwrap();
            assert_eq!(call(args, false).unwrap().as_text().unwrap(), line);
        }
    }

    #[test]
    fn named_fields_are_data() {
        let fields = parse(
            r#"(read-through "member" "dan" "conversation" 2 "message" 9)"#,
            Input::Call,
        )
        .unwrap();
        let line = r#"(read-through (member "dan") (conversation 2) (message 9))"#;
        assert_eq!(call(fields, true).unwrap().as_text().unwrap(), line);
        let fields = |line| render(&parse(line, Input::Call).unwrap().items().unwrap()[1]).unwrap();
        assert_eq!(
            fields(line),
            fields(r#"(read-through (message 9) (member "dan") (conversation 2))"#)
        );
        for invalid in [
            r#"(array "ready")"#,
            r#"("ready")"#,
            "(ready) (jobs)",
            "(read-through (message 1) (message 2))",
            "(read-through (message 1) 2)",
            "(read-through 2 (message 1))",
            "(read-through (message (run 1)))",
            "(send 01)",
            "(send NaN)",
            "(send 1.)",
            "(send 1e)",
            r#"(send (number "0) (jobs"))"#,
        ] {
            assert!(parse(invalid, Input::Call).is_err(), "{invalid}");
        }
    }
}
