//! Data-only access to evaluator values. Hosts cannot evaluate a received form
//! or mutate a pair through this interface.
use super::{document_repl::bel_text, eval, RbelHost, Value};
use std::rc::Rc;

#[derive(Clone)]
pub struct RbelValue(pub(super) Value);

impl RbelHost {
    /// Pass values directly to a capability without serializing either side.
    pub fn bind_value<F>(&mut self, name: &str, callback: F)
    where
        F: Fn(RbelValue) -> Result<RbelValue, String> + 'static,
    {
        self.evaluator.capabilities.insert(
            Rc::from(name),
            Rc::new(move |value| callback(RbelValue(value)).map(|v| v.0)),
        );
    }
}

impl RbelValue {
    /// Decode a JSON document at an external boundary using the host codec.
    pub fn from_json(text: &str) -> Result<Self, String> {
        super::json::decode(text).map(Self)
    }
    /// Encode only for callers that explicitly request JSON output.
    pub fn to_json(&self) -> Result<String, String> {
        bel_text(super::json::encode_tagged(&self.0)?)
    }
    pub fn text(text: &str) -> Self {
        Self(eval::text_value(text))
    }
    pub fn symbol(name: &str) -> Self {
        Self(eval::symbol(name))
    }
    pub fn list(items: Vec<Self>) -> Self {
        Self(eval::list(items.into_iter().map(|v| v.0)))
    }
    /// The evaluator represents small integers in unary. Keep the allocation bounded.
    pub fn small_integer(n: i64) -> Option<Self> {
        (n.unsigned_abs() <= 65_535).then(|| Self(eval::integer_value(n)))
    }
    pub fn as_text(&self) -> Result<String, String> {
        bel_text(self.0.clone())
    }
    pub fn as_symbol(&self) -> Option<&str> {
        match &self.0 {
            Value::Symbol(name) => Some(name),
            _ => None,
        }
    }
    pub fn is_text(&self) -> bool {
        match &self.0 {
            Value::Nil => true,
            Value::Pair(cell) => {
                matches!(cell.borrow().0, Value::Character(_) | Value::Surrogate(_))
            }
            _ => false,
        }
    }
    pub fn items(&self) -> Result<Vec<Self>, String> {
        eval::proper_list(self.0.clone()).map(|items| items.into_iter().map(Self).collect())
    }
    pub fn integer_text(&self) -> Option<String> {
        eval::exact_integer_text(&self.0).or_else(|| eval::integer(&self.0).map(|n| n.to_string()))
    }
}
