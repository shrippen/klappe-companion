//! Values of fields and their check against the field's kind.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Reg};
use crate::stamp::Stamp;
use crate::template::{Field, FieldId, Kind};

/// The standard field whose text is an angle or a time (LF-14).
const SHUTTER_ID: &str = "shutter";
const DEGREE: char = '°';

/// A shutter as stored: a plain number is an angle and gets its sign (`180` is `180°`), the
/// decimal sign is a point (`172,8` is `172.8°`); a time like `1/50` stays as it is.
fn shutter_text(text: &str) -> String {
    let text = text.trim();
    let number = text.strip_suffix(DEGREE).unwrap_or(text).replace(',', ".");
    let plain = number.chars().all(|c| c.is_ascii_digit() || c == '.');
    if !number.is_empty() && plain && number.parse::<f64>().is_ok() {
        return format!("{number}{DEGREE}");
    }

    text.to_string()
}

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
            (Kind::Text, Json::String(s)) if self.id.as_str() == SHUTTER_ID => {
                Value::Text(shutter_text(s))
            }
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

/// The values of one entity, by field. Each is a register, so a cleared value (`None`) is a
/// change too and a merge does not bring the old one back.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Values(BTreeMap<FieldId, Reg<Option<Value>>>);

impl Values {
    pub fn new() -> Self {
        Self::default()
    }

    /// The value, `None` when cleared or never set.
    pub fn get(&self, id: &FieldId) -> Option<&Value> {
        self.0.get(id)?.v.as_ref()
    }

    pub fn contains_key(&self, id: &FieldId) -> bool {
        self.get(id).is_some()
    }

    /// Fields with a value.
    pub fn len(&self) -> usize {
        self.iter().count()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter(&self) -> impl Iterator<Item = (&FieldId, &Value)> {
        self.0
            .iter()
            .filter_map(|(id, reg)| reg.v.as_ref().map(|v| (id, v)))
    }

    pub fn values(&self) -> impl Iterator<Item = &Value> {
        self.iter().map(|(_, v)| v)
    }

    /// Sets the value of a field, or clears it with `None`.
    pub fn set(&mut self, id: FieldId, value: Option<Value>, at: Mark) {
        self.0.insert(id, Reg::new(value, at));
    }

    /// Clears every value for which `drop(field, value)` holds.
    pub(crate) fn clear_where(&mut self, at: Mark, drop: impl Fn(&FieldId, &Value) -> bool) {
        for (id, reg) in &mut self.0 {
            if reg.v.as_ref().is_some_and(|v| drop(id, v)) {
                *reg = Reg::new(None, at);
            }
        }
    }

    /// Per field the later change.
    pub(crate) fn join(&self, other: &Values) -> Values {
        let mut out = self.0.clone();
        for (id, reg) in &other.0 {
            let joined = match out.get(id) {
                Some(mine) => mine.join(reg),
                None => reg.clone(),
            };
            out.insert(id.clone(), joined);
        }

        Values(out)
    }

    /// The same values under other ids: `field` names the id a field's value goes under,
    /// `lens` the lens a lens value names. Values landing on one id join, the later change
    /// wins.
    pub(crate) fn remap(
        &self,
        field: impl Fn(&FieldId) -> FieldId,
        lens: impl Fn(Uuid) -> Uuid,
    ) -> Values {
        let mut out: BTreeMap<FieldId, Reg<Option<Value>>> = BTreeMap::new();
        for (id, reg) in &self.0 {
            let value = reg.v.as_ref().map(|v| match v {
                Value::Lens(l) => Value::Lens(lens(*l)),
                other => other.clone(),
            });
            let moved = Reg::new(value, reg.at);
            let id = field(id);
            let joined = match out.get(&id) {
                Some(mine) => mine.join(&moved),
                None => moved,
            };
            out.insert(id, joined);
        }

        Values(out)
    }

    pub(crate) fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.0.values().map(|r| r.at)
    }
}
