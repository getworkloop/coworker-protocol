//! The subset of std/json/schema used by the HTTP example.
use super::http::fields;
use rbel_host::RbelValue as Value;
use serde_json::Value as Json;
use std::collections::BTreeMap;

pub enum Schema {
    Any,
    Text,
    Boolean,
    Null,
    Integer,
    List(Box<Schema>),
    Object(BTreeMap<String, Schema>, Vec<String>),
}

impl Schema {
    pub fn read(value: &Value) -> Result<Self, String> {
        if value.as_symbol() == Some("t") {
            return Ok(Self::Any);
        }
        let mut rules = fields(value)?;
        let kind = rules
            .remove("type")
            .ok_or("missing schema type")?
            .as_text()?;
        let schema = match kind.as_str() {
            "string" => Self::Text,
            "boolean" => Self::Boolean,
            "null" => Self::Null,
            "integer" => Self::Integer,
            "array" => Self::List(Box::new(match rules.remove("items") {
                Some(item) => Self::read(&item)?,
                None => Self::Any,
            })),
            "object" => {
                let mut properties = BTreeMap::new();
                if let Some(spec) = rules.remove("properties") {
                    for (name, field) in fields(&spec)? {
                        properties.insert(name, Self::read(&field)?);
                    }
                }
                let mut required = Vec::new();
                if let Some(names) = rules.remove("required") {
                    for name in names.items()? {
                        required.push(name.as_text()?);
                    }
                }
                Self::Object(properties, required)
            }
            _ => return Err(format!("unsupported schema type {kind}")),
        };
        if !rules.is_empty() {
            return Err("unsupported schema rule".into());
        }
        Ok(schema)
    }

    pub fn encode(&self, value: &Value) -> Result<Json, String> {
        Ok(match self {
            Self::Text => Json::String(value.as_text()?),
            Self::Boolean if value.as_symbol() == Some("t") => Json::Bool(true),
            Self::Boolean if value.items()?.is_empty() => Json::Bool(false),
            Self::Null if value.items()?.is_empty() => Json::Null,
            Self::Integer => Json::from(
                value
                    .integer_text()
                    .ok_or("expected integer")?
                    .parse::<i64>()
                    .map_err(|_| "integer out of range")?,
            ),
            Self::List(item) => Json::Array(
                value
                    .items()?
                    .iter()
                    .map(|v| item.encode(v))
                    .collect::<Result<_, _>>()?,
            ),
            Self::Object(properties, required) => {
                let data = fields(value)?;
                if !required.iter().all(|k| data.contains_key(k)) {
                    return Err("missing required property".into());
                }
                let mut result = serde_json::Map::new();
                for (name, field) in data {
                    let spec = properties.get(&name).ok_or("missing property schema")?;
                    result.insert(name, spec.encode(&field)?);
                }
                Json::Object(result)
            }
            _ => return Err("expected a typed request matching its schema".into()),
        })
    }

    pub fn decode(&self, json: &Json) -> Result<Value, String> {
        match (self, json) {
            (Self::Text | Self::Any, Json::String(s)) => Ok(Value::text(s)),
            (Self::Boolean | Self::Any, Json::Bool(true)) => Ok(Value::symbol("t")),
            (Self::Null | Self::Any, Json::Null)
            | (Self::Boolean | Self::Any, Json::Bool(false)) => Ok(Value::list(vec![])),
            (Self::Integer | Self::Any, Json::Number(n)) => {
                if let Some(value) = n.as_i64().and_then(Value::small_integer) {
                    return Ok(value);
                }
                if matches!(self, Self::Any) {
                    return Ok(Value::text(&n.to_string()));
                }
                Err("expected a small integer".into())
            }
            (Self::List(_) | Self::Any, Json::Array(values)) => {
                let item = if let Self::List(spec) = self {
                    spec.as_ref()
                } else {
                    &Self::Any
                };
                values
                    .iter()
                    .map(|v| item.decode(v))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Value::list)
            }
            (Self::Object(..) | Self::Any, Json::Object(data)) => {
                let properties = if let Self::Object(props, required) = self {
                    if !required.iter().all(|k| data.contains_key(k)) {
                        return Err("missing required property".into());
                    }
                    Some(props)
                } else {
                    None
                };
                let mut result = Vec::new();
                for (name, field) in data {
                    let spec = properties.and_then(|p| p.get(name)).unwrap_or(&Self::Any);
                    result.push(Value::list(vec![Value::text(name), spec.decode(field)?]));
                }
                Ok(Value::list(result))
            }
            _ => Err("response did not match schema".into()),
        }
    }
}
