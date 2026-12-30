//! Private calls and nested values use ordinary RBel lists. Public clients
//! keep their tagged format. No received name is evaluated.
use crate::RbelValue as Value;
use std::{collections::BTreeMap, fmt::Write};

pub fn render(value: &Value) -> Result<String, String> {
    render_data(value, false)
}

fn render_data(value: &Value, private: bool) -> Result<String, String> {
    let mut line = String::new();
    write(value, &mut line, private, 0)?;
    Ok(line)
}

pub fn bind(host: &mut crate::RbelHost) {
    host.bind_value("write-rbel", |value| Ok(Value::text(&render(&value)?)));
    host.bind_value("read-rbel", |input| parse(&input.as_text()?, Input::Tagged));
    host.bind_value("read-frame", read_frame);
    bind_private(host);
}

// Public Desktop frames may arrive as JSON or RBel. Keep wire markers
// inside the reader and distinguish empty containers from empty text.
fn read_frame(input: Value) -> Result<Value, String> {
    let text = input.as_text()?;
    let frame = if text.trim_start().starts_with('(') {
        parse(&text, Input::Tagged)?
    } else {
        Value(crate::json::decode_tagged(&input.0)?)
    };
    if frame.is_text() {
        return Err("expected a Desktop frame".into());
    }
    let fields = frame.items()?;
    if fields.first().and_then(Value::as_symbol) != Some("array") {
        return Err("expected a Desktop frame".into());
    }
    frame_list(&fields[1..])
}

fn frame_list(items: &[Value]) -> Result<Value, String> {
    if items.is_empty() {
        return Ok(Value::symbol("empty-list"));
    }
    items
        .iter()
        .map(frame_value)
        .collect::<Result<Vec<_>, _>>()
        .map(Value::list)
}

fn frame_value(value: &Value) -> Result<Value, String> {
    if value.is_text() || value.as_symbol().is_some() {
        return Ok(value.clone());
    }
    let fields = value.items()?;
    let Some((tag, items)) = fields.split_first() else {
        return Err("invalid frame value".into());
    };
    match tag.as_symbol() {
        Some("array") => frame_list(items),
        Some("number") => number(&items[0].as_text()?, true),
        Some("object") if items.is_empty() => Ok(Value::symbol("empty-object")),
        Some("object") => items
            .iter()
            .map(|field| {
                let pair = field.items()?;
                Ok(Value::list(vec![pair[0].clone(), frame_value(&pair[1])?]))
            })
            .collect::<Result<Vec<_>, _>>()
            .map(Value::list),
        _ => Ok(value.clone()), // ordinary integer
    }
}

pub(crate) fn bind_datums(host: &mut crate::RbelHost) {
    host.bind_value("write-datum", |value| {
        let mut text = String::new();
        write_datum(&value, &mut text, 0)?;
        Ok(Value::text(&text))
    });
    host.bind_value("read-datum", |input| read_datum(&input.as_text()?));
}

pub(crate) fn bind_private(host: &mut crate::RbelHost) {
    bind_datums(host);
    host.bind_value("write-value", |value| {
        Ok(Value::text(&render_data(&value, true)?))
    });
    host.bind_value("read-value", |input| parse(&input.as_text()?, Input::Value));
    host.bind_value("read-call", |input| parse(&input.as_text()?, Input::Call));
    host.bind_value("write-call", |input| call(input, false));
    host.bind_value("write-fields", |input| call(input, true));
}

// Saved data can contain symbols, including names reserved by the private
// call protocol. No word here names an operation. Only lists, text, symbols
// and exact integers are accepted, and no input is evaluated.
pub(crate) fn write_datum(value: &Value, out: &mut String, depth: usize) -> Result<(), String> {
    if depth > 120 {
        return Err("nested RBel data too deep".into());
    }
    if matches!(value.0, crate::Value::Nil) {
        out.push_str("()");
    } else if value.is_text() {
        quote(&value.as_text()?, out);
    } else if let Some(name) = value.as_symbol() {
        if plain_symbol(name) {
            out.push_str(name);
        } else {
            delimited(name, out, '¦');
        }
    } else if let Some(n) = value.integer_text() {
        out.push_str(&n);
    } else {
        let items = value.items()?;
        if items.first().and_then(Value::as_symbol) == Some("lit") {
            return Err("expected an integer or ordinary data".into());
        }
        out.push('(');
        for (i, item) in items.iter().enumerate() {
            if i != 0 {
                out.push(' ');
            }
            write_datum(item, out, depth + 1)?;
        }
        out.push(')');
    }
    Ok(())
}

pub(crate) fn read_datum(text: &str) -> Result<Value, String> {
    parse(text, Input::Datum)
}

fn plain_symbol(name: &str) -> bool {
    name != "nil"
        && name.starts_with(|c: char| c.is_ascii_alphabetic())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-/".contains(&b))
}

enum Input {
    Datum,
    Tagged,
    Value,
    Call,
}

fn parse(text: &str, format: Input) -> Result<Value, String> {
    let mut parser = Reader {
        rest: text,
        private: !matches!(format, Input::Tagged),
    };
    let value = match format {
        Input::Call => parser.call()?,
        Input::Datum => parser.datum(0)?,
        _ => parser.value(0)?,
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
    delimited(s, out, '"');
}

fn delimited(s: &str, out: &mut String, delimiter: char) {
    out.push(delimiter);
    for c in s.chars() {
        if c == delimiter || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push(delimiter);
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

fn number(text: &str, private: bool) -> Result<Value, String> {
    decimal(text)?;
    // Small wire integers have editable unary numerators. Keep that behavior
    // and use compact integers only where the old reader returned a tag.
    if let Some(value) = text.parse().ok().and_then(Value::small_integer) {
        return Ok(value);
    }
    if private {
        if text.contains(['.', 'e', 'E']) {
            return crate::eval::json_number(text, false).map(Value);
        }
        return Ok(Value(crate::eval::integer_from_digits(text)));
    }
    Ok(Value::list(vec![
        Value::symbol("number"),
        Value::text(text),
    ]))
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
        Some("lit") if private => {
            let text = match value.integer_text() {
                Some(integer) => integer,
                None => crate::eval::json_number_text(&value.0)?,
            };
            out.push_str(decimal(&text)?);
        }
        Some("number") if private => return Err("expected a private numeric value".into()),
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
            write!(out, "(number \"{text}\")").unwrap();
        }
        Some("object" | "array") if private => {
            return Err("expected ordinary private lists or records".into())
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

fn entries(fields: BTreeMap<String, Value>) -> impl Iterator<Item = Value> {
    fields
        .into_iter()
        .map(|(k, v)| Value::list(vec![Value::text(&k), v]))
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
            args.push(Value::list(entries(fields).collect()));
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
    fn datum(&mut self, depth: usize) -> Result<Value, String> {
        if depth > 120 {
            return Err("nested RBel data too deep".into());
        }
        self.rest = self.rest.trim_start();
        if self.eat("(") {
            let mut items = Vec::new();
            while !self.eat(")") {
                items.push(self.datum(depth + 1)?);
            }
            return Ok(Value::list(items));
        }
        if self.rest.starts_with('"') {
            return Ok(Value::text(&self.quoted()?));
        }
        if self.rest.starts_with('¦') {
            return Ok(Value::symbol(&self.delimited('¦')?));
        }
        let word = self.word();
        if plain_symbol(word) {
            return Ok(Value::symbol(word));
        }
        let digits = word.strip_prefix('-').unwrap_or(word);
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            return Err("expected saved RBel data".into());
        }
        if digits.starts_with('0') && word != "0" {
            return Err("expected canonical decimal digits".into());
        }
        Ok(Value(crate::eval::integer_from_digits(word)))
    }

    fn quoted(&mut self) -> Result<String, String> {
        self.delimited('"')
    }
    fn delimited(&mut self, delimiter: char) -> Result<String, String> {
        self.expect(&delimiter.to_string())?;
        let mut chars = self.rest.chars();
        let mut result = String::new();
        while let Some(c) = chars.next() {
            match c {
                c if c == delimiter => {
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
        if !self.private && self.eat("(object") {
            let mut fields = BTreeMap::new();
            while !self.eat(")") {
                self.expect("(")?;
                let key = self.string()?;
                if fields.insert(key, self.value(depth + 1)?).is_some() {
                    return Err("repeated field".into());
                }
                self.expect(")")?;
            }
            return Ok(Value::list(
                std::iter::once(Value::symbol("object"))
                    .chain(entries(fields))
                    .collect(),
            ));
        }
        if !self.private && self.eat("(number ") {
            let text = self.quoted()?;
            self.expect(")")?;
            return number(&text, self.private);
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
                word => number(word, true),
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
    fn desktop_frames_keep_distinct_empty_values_and_exact_ids() {
        for text in [
            r#"["ok",[],{},"",false,null,9007199254740993,{"n":[1]}]"#,
            r#"(array "ok" (array) (object) "" false null (number "9007199254740993") (object ("n" (array (number "1")))))"#,
        ] {
            let row = read_frame(Value::text(text)).unwrap().items().unwrap();
            assert_eq!(row[0].as_text().unwrap(), "ok");
            assert_eq!(row[1].as_symbol(), Some("empty-list"));
            assert_eq!(row[2].as_symbol(), Some("empty-object"));
            assert_eq!(row[3].as_text().unwrap(), "");
            assert_eq!(row[4].as_symbol(), Some("false"));
            assert_eq!(row[5].as_symbol(), Some("null"));
            assert_eq!(row[6].integer_text().as_deref(), Some("9007199254740993"));
            assert_eq!(render_data(&row[7], true).unwrap(), r#"(("n" (1)))"#);
        }
        for invalid in ["null", "{}", "(object)", "[] []", "(array) trailing"] {
            assert!(read_frame(Value::text(invalid)).is_err());
        }
    }

    #[test]
    fn saved_values_keep_text_symbols_and_lists_distinct() {
        for text in [
            r#"((score -3) (reason "Good choice."))"#,
            r#"(array object text null t false "t" "array" () (()))"#,
            r#"(¦two words¦ ¦123¦ ¦a\¦b¦ ¦x\\y¦ "a \"quote\" and a \\")"#,
            r#"(0 999 -1000 4087 123456789012345678901234567890)"#,
            "(error \"never run this\")",
        ] {
            let value = parse(text, Input::Datum).unwrap();
            let mut saved = String::new();
            write_datum(&value, &mut saved, 0).unwrap();
            assert_eq!(saved, text);
        }
        for bad in ["(", "1 2", "1.5", "-0", "00", "¦missing", "[x]", "(a . b)"] {
            assert!(parse(bad, Input::Datum).is_err(), "{bad}");
        }
    }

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
    fn private_integers_survive_both_sides_of_the_unary_limit() {
        for text in [
            "999",
            "1000",
            "65535",
            "65536",
            "-65535",
            "-65536",
            "1797552000123",
            "9007199254740993",
            "18446744073709551616",
        ] {
            let value = parse(text, Input::Value).unwrap();
            assert_eq!(value.integer_text().as_deref(), Some(text));
            assert_eq!(render_data(&value, true).unwrap(), text);
            let call = parse(&format!("(send {text})"), Input::Call).unwrap();
            assert_eq!(
                call.items().unwrap()[1].integer_text().as_deref(),
                Some(text)
            );
        }
        let tagged = r#"(number "65536")"#;
        assert!(parse(tagged, Input::Value).is_err());
        assert_eq!(
            render(&parse(tagged, Input::Tagged).unwrap()).unwrap(),
            tagged
        );
        assert!(parse(r#""65536""#, Input::Value)
            .unwrap()
            .integer_text()
            .is_none());
    }

    #[test]
    fn private_decimals_are_exact_values() {
        for (text, expected) in [
            ("65536.50", "65536.5"),
            ("1e3", "1000"),
            ("-1.25E-2", "-0.0125"),
            ("0.1234567890123456789", "0.1234567890123456789"),
        ] {
            let value = parse(text, Input::Value).unwrap();
            assert_eq!(crate::eval::json_number_text(&value.0).unwrap(), expected);
            assert_eq!(render_data(&value, true).unwrap(), expected);
        }
        for text in ["1e", "1.", "01.2", "1e999", r#"(number "0.5")"#] {
            assert!(parse(text, Input::Value).is_err());
        }
        let public = r#"(number "1.50")"#;
        let value = parse(public, Input::Tagged).unwrap();
        assert_eq!(render(&value).unwrap(), public);
        assert!(render_data(&value, true).is_err());
    }

    #[test]
    fn private_calls_preserve_nested_values() {
        for line in [
            "(ready)",
            "(messages)",
            r#"(send ("" () null false 1797552000123))"#,
            r#"(result (("key" (text "x" lf "y"))) -0.125 -65536)"#,
        ] {
            let args = parse(line, Input::Call).unwrap();
            assert_eq!(call(args, false).unwrap().as_text().unwrap(), line);
        }
    }

    #[test]
    fn only_public_data_accepts_collection_tags() {
        let text = r#"(object ("key" "value"))"#;
        let public = parse(text, Input::Tagged).unwrap();
        assert_eq!(render(&public).unwrap(), text);
        assert!(parse(text, Input::Value).is_err());
        assert!(render_data(&public, true).is_err());
        let array = parse(r#"(array "ready")"#, Input::Tagged).unwrap();
        assert!(render_data(&array, true).is_err());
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
        let fields = |line| {
            render_data(&parse(line, Input::Call).unwrap().items().unwrap()[1], true).unwrap()
        };
        assert_eq!(
            fields(line),
            r#"(("conversation" 2) ("member" "dan") ("message" 9))"#
        );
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
            r#"(send (object ("key" 1)))"#,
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
