//! Values of fields and their check against the field's kind.

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use uuid::Uuid;

use crate::error::VfxError;
use crate::stamp::Stamp;
use crate::template::{Field, Kind};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Value {
    Bool(bool),
    Text(String),
    Number(f64),
    Choice(String),
    Lens(Uuid),
    Time(Stamp),
}

impl Value {
    /// Empty text counts as no value.
    pub fn is_filled(&self) -> bool {
        match self {
            Value::Text(t) => !t.trim().is_empty(),
            _ => true,
        }
    }

    /// Plain JSON for pages: bool, text, number, choice value, lens id, ISO time.
    pub fn to_json(&self) -> Json {
        match self {
            Value::Bool(b) => Json::Bool(*b),
            Value::Text(t) | Value::Choice(t) => Json::String(t.clone()),
            Value::Number(n) => serde_json::Number::from_f64(*n).map_or(Json::Null, Json::Number),
            Value::Lens(id) => Json::String(id.to_string()),
            Value::Time(t) => Json::String(t.to_string()),
        }
    }
}

impl Field {
    /// Reads a page's JSON as a value of this field's kind. `None` clears the value (JSON
    /// null or empty text). A wrong type is `BadValue`. Whether a lens exists is the
    /// sheet's business.
    pub fn parse(&self, json: &Json) -> Result<Option<Value>, VfxError> {
        let bad = || VfxError::BadValue(self.id.0.clone());
        if json.is_null() {
            return Ok(None);
        }

        let value = match (&self.kind, json) {
            (Kind::Check | Kind::YesNo, Json::Bool(b)) => Value::Bool(*b),
            (Kind::Text, Json::String(s)) => Value::Text(s.clone()),
            (Kind::Number { .. }, Json::Number(n)) => {
                let n = n.as_f64().filter(|n| n.is_finite()).ok_or_else(bad)?;
                Value::Number(n)
            }
            (Kind::Choice { options }, Json::String(s)) => {
                if !options.iter().any(|o| &o.value == s) {
                    return Err(bad());
                }
                Value::Choice(s.clone())
            }
            (Kind::Lens, Json::String(s)) => Value::Lens(s.parse().map_err(|_| bad())?),
            (Kind::Time, Json::String(s)) => Value::Time(s.parse().map_err(|_| bad())?),
            _ => return Err(bad()),
        };

        Ok(Some(value).filter(Value::is_filled))
    }
}
