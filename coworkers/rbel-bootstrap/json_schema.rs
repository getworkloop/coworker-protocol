//! The same schema and ordinary RBel values cross the language and HTTP boundaries.
use super::super::{
    eval::{json_number, json_number_text},
    RbelValue,
};
use super::{bel_text, list, parse, proper_list, text_value, write_string, Value, MAX_DEPTH};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct JsonSchema {
    kind: Option<String>,
    nullable_string: bool,
    items: Option<Box<Self>>,
    properties: HashMap<String, Self>,
    required: HashSet<String>,
}

const TYPES: &[&str] = &[
    "object", "array", "string", "integer", "number", "boolean", "null",
];

fn field(pair: Value) -> Result<(String, Value), String> {
    let fields = proper_list(pair)?;
    let [name, value] = fields.as_slice() else {
        return Err("expected a JSON field".into());
    };
    Ok((bel_text(name.clone())?, value.clone()))
}

impl JsonSchema {
    pub fn read(schema: &RbelValue) -> Result<Self, String> {
        Self::compile(schema.0.clone(), 0)
    }

    fn compile(schema: Value, depth: usize) -> Result<Self, String> {
        if depth >= MAX_DEPTH {
            return Err("JSON schema nesting is too deep".into());
        }
        let mut result = Self::default();
        if let Value::Symbol(ref name) = schema {
            match name.as_ref() {
                "t" => return Ok(result),
                "false" => {
                    result.kind = Some("false".into());
                    return Ok(result);
                }
                _ => return Err("invalid JSON schema".into()),
            }
        }
        let mut seen = HashSet::new();
        for entry in proper_list(schema)? {
            let (key, value) = field(entry)?;
            if !seen.insert(key.clone()) {
                return Err("duplicate JSON schema keyword".into());
            }
            match key.as_str() {
                "type" => {
                    let kind = match bel_text(value.clone()) {
                        Ok(kind) => kind,
                        Err(_) => {
                            let types = proper_list(value)?
                                .into_iter()
                                .map(bel_text)
                                .collect::<Result<Vec<_>, _>>()?;
                            if types != ["string", "null"] && types != ["null", "string"] {
                                return Err("unsupported JSON schema type".into());
                            }
                            result.nullable_string = true;
                            "string".into()
                        }
                    };
                    if !TYPES.contains(&kind.as_str()) {
                        return Err("unsupported JSON schema type".into());
                    }
                    result.kind = Some(kind);
                }
                "items" => result.items = Some(Box::new(Self::compile(value, depth + 1)?)),
                "required" => {
                    for name in proper_list(value)? {
                        if !result.required.insert(bel_text(name)?) {
                            return Err("duplicate required name".into());
                        }
                    }
                }
                "properties" => {
                    for pair in proper_list(value)? {
                        let (name, spec) = field(pair)?;
                        if result
                            .properties
                            .insert(name, Self::compile(spec, depth + 1)?)
                            .is_some()
                        {
                            return Err("duplicate property schema".into());
                        }
                    }
                }
                _ => return Err(format!("unsupported JSON schema keyword: {key}")),
            }
        }
        Ok(result)
    }

    pub fn encode(&self, value: &RbelValue) -> Result<String, String> {
        let mut text = String::new();
        self.write(&value.0, &mut text)?;
        Ok(text)
    }

    fn write(&self, value: &Value, out: &mut String) -> Result<(), String> {
        match self.kind.as_deref() {
            Some("string") if self.nullable_string && matches!(value, Value::Nil) => {
                out.push_str("null")
            }
            Some("string") => write_string(&bel_text(value.clone())?, out),
            Some("null") if matches!(value, Value::Nil) => out.push_str("null"),
            Some("boolean") => out.push_str(match value {
                Value::Nil => "false",
                Value::Symbol(s) if s.as_ref() == "t" => "true",
                _ => return Err("expected a boolean".into()),
            }),
            Some(kind @ ("integer" | "number")) => {
                let text = json_number_text(value)?;
                if kind == "integer" && text.contains('.') {
                    return Err("expected an integer".into());
                }
                out.push_str(&text);
            }
            Some("array") => {
                out.push('[');
                for (i, item) in proper_list(value.clone())?.iter().enumerate() {
                    if i != 0 {
                        out.push(',');
                    }
                    self.items
                        .as_ref()
                        .ok_or("missing item schema")?
                        .write(item, out)?;
                }
                out.push(']');
            }
            Some("object") => {
                out.push('{');
                let mut seen = HashSet::new();
                for pair in proper_list(value.clone())? {
                    let (name, item) = field(pair)?;
                    if !seen.is_empty() {
                        out.push(',');
                    }
                    if !seen.insert(name.clone()) {
                        return Err("duplicate JSON property".into());
                    }
                    write_string(&name, out);
                    out.push(':');
                    self.properties
                        .get(&name)
                        .ok_or("missing property schema")?
                        .write(&item, out)?;
                }
                if !self.required.is_subset(&seen) {
                    return Err("missing required property".into());
                }
                out.push('}');
            }
            _ => return Err("expected a typed value matching the JSON schema".into()),
        }
        Ok(())
    }

    pub fn decode(&self, text: &str) -> Result<RbelValue, String> {
        let node =
            parse(text, super::Representation::Schema).map_err(|e| format!("invalid JSON: {e}"))?;
        self.read_node(node).map(RbelValue)
    }

    // Keep the parser's type information until validation. Only then may
    // empty strings, arrays, objects, false and null all become nil.
    fn read_node(&self, node: Value) -> Result<Value, String> {
        let (kind, value) = match &node {
            Value::Symbol(name) => match name.as_ref() {
                "null" => ("null", Value::Nil),
                "false" => ("boolean", Value::Nil),
                _ => ("boolean", node),
            },
            Value::Pair(pair) if matches!(pair.borrow().0, Value::Symbol(_)) => {
                let (head, tail) = pair.borrow().clone();
                let Value::Symbol(tag) = head else {
                    unreachable!()
                };
                let any = Self::default();
                match tag.as_ref() {
                    "number" => {
                        let parts = proper_list(tail)?;
                        let text = bel_text(parts[0].clone())?;
                        if self.kind.as_deref() == Some("integer") {
                            return json_number(&text, true);
                        }
                        ("number", json_number(&text, false)?)
                    }
                    "array" => {
                        let item = self.items.as_deref().unwrap_or(&any);
                        let items = proper_list(tail)?
                            .into_iter()
                            .map(|item_value| item.read_node(item_value))
                            .collect::<Result<Vec<_>, _>>()?;
                        ("array", list(items))
                    }
                    "object" => {
                        // A repeated key keeps its first position and its last value.
                        let mut order = Vec::new();
                        let mut entries = HashMap::new();
                        for pair in proper_list(tail)? {
                            let (name, v) = field(pair)?;
                            if entries.insert(name.clone(), v).is_none() {
                                order.push(name);
                            }
                        }
                        if !self.required.iter().all(|n| entries.contains_key(n)) {
                            return Err("missing required property".into());
                        }
                        let mut fields = Vec::new();
                        for name in order {
                            let spec = self.properties.get(&name).unwrap_or(&any);
                            let value = spec.read_node(entries.remove(&name).unwrap())?;
                            fields.push(list([text_value(&name), value]));
                        }
                        ("object", list(fields))
                    }
                    _ => unreachable!(),
                }
            }
            _ => ("string", node),
        };
        if self
            .kind
            .as_deref()
            .is_some_and(|expected| expected != kind && !(self.nullable_string && kind == "null"))
        {
            return Err("response did not match schema".into());
        }
        Ok(value)
    }
}

pub(crate) fn call(name: &str, args: &Value) -> Result<Value, String> {
    let args = proper_list(args.clone())?;
    let [value, schema] = args.as_slice() else {
        return Err("expected a value and schema".into());
    };
    let schema = JsonSchema::compile(schema.clone(), 0)?;
    match name {
        "json/encode" => Ok(text_value(&schema.encode(&RbelValue(value.clone()))?)),
        "json/decode" => Ok(schema.decode(&bel_text(value.clone())?)?.0),
        _ => unreachable!(),
    }
}
