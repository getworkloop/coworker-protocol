//! Only the public CLI formats need container tags. A graph reply is a
//! nonempty symbol-keyed record or a roster of those records. A file
//! returns a list of replies, so a roster stays nested in its own slot.
use super::{wire, Value};

pub fn render(reply: &Value, rbel: bool) -> Result<String, String> {
    let public = public_value(reply, 0)?;
    if rbel {
        wire::render(&public)
    } else {
        public.to_json()
    }
}

fn public_value(value: &Value, depth: usize) -> Result<Value, String> {
    // A batch can contain rosters of records with nested integrations.
    if depth > 3 {
        return Err("unexpected graph reply nesting".into());
    }
    let items = value.items()?;
    let mut fields = Vec::with_capacity(items.len() + 1);
    let first = items
        .first()
        .map(Value::items)
        .transpose()?
        .unwrap_or_default();
    if first.first().and_then(Value::as_symbol).is_none() {
        fields.push(Value::symbol("array"));
        for item in items {
            fields.push(public_value(&item, depth + 1)?);
        }
    } else {
        fields.push(Value::symbol("object"));
        for field in items {
            let pair = field.items()?;
            let [key, item] = pair.as_slice() else {
                return Err("expected a graph reply field".into());
            };
            let name = key.as_symbol().ok_or("expected a graph field name")?;
            let output = match name {
                "actions" => {
                    let mut actions = vec![Value::symbol("array")];
                    actions.extend(item.items()?);
                    Value::list(actions)
                }
                "integrations" => public_value(item, depth + 1)?,
                // A provider declaration can supply a non-text model. Only
                // nil (also empty text in RBel) denotes a missing setting.
                "instructions" | "model" if item.as_text().is_ok_and(|s| s.is_empty()) => {
                    Value::symbol("null")
                }
                _ => item.clone(),
            };
            fields.push(Value::list(vec![Value::text(name), output]));
        }
    }
    Ok(Value::list(fields))
}
