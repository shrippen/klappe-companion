//! Values of fields and their check against the field's kind.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Reg};
use crate::stamp::Stamp;
use crate::template::{ChoiceOption, Field, FieldId, Kind};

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

/// One filter on a take, with the strength chosen from its list; none for a filter without
/// strengths. The same filter may be used twice (stacked ND).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct FilterUse {
    pub filter: Uuid,
    pub strength: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Value {
    Bool(bool),
    Text(String),
    Number(f64),
    Choice(String),
    Lens(Uuid),
    /// The filters of a take; empty is "no filters", which is not the same as no value.
    Filters(Vec<FilterUse>),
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

    /// The same value as a page's change would mean it: for filters the collection, whatever
    /// its order (LF-48); any other value as it is.
    pub fn same(&self, other: &Value) -> bool {
        let (Value::Filters(mine), Value::Filters(theirs)) = (self, other) else {
            return self == other;
        };
        let (mut mine, mut theirs) = (mine.clone(), theirs.clone());
        mine.sort();
        theirs.sort();

        mine == theirs
    }

    /// Plain JSON for pages: bool, text, number, choice value, lens id, filters as a list of
    /// `{filter, strength}`, ISO time.
    pub fn to_json(&self) -> Json {
        match self {
            Value::Bool(b) => Json::Bool(*b),
            Value::Text(t) | Value::Choice(t) => Json::String(t.clone()),
            Value::Number(n) => serde_json::Number::from_f64(*n).map_or(Json::Null, Json::Number),
            Value::Lens(id) => Json::String(id.to_string()),
            Value::Filters(list) => Json::Array(list.iter().map(FilterUse::to_json).collect()),
            Value::Time(t) => Json::String(t.to_string()),
        }
    }
}

impl FilterUse {
    fn to_json(&self) -> Json {
        serde_json::json!({"filter": self.filter.to_string(), "strength": self.strength})
    }

    /// `{filter: <id>, strength: <text or null>}`; other keys (a name for show) are ignored.
    fn parse(json: &Json) -> Option<Self> {
        let filter = json.get("filter")?.as_str()?.parse().ok()?;
        let strength = match json.get("strength") {
            None | Some(Json::Null) => None,
            Some(Json::String(s)) => Some(s.clone()),
            Some(_) => return None,
        };

        Some(Self { filter, strength })
    }
}

/// The choice when it is one of the options.
fn choice_value(options: &[ChoiceOption], chosen: &str) -> Option<Value> {
    let found = options.iter().any(|o| o.value == chosen);

    found.then(|| Value::Choice(chosen.to_string()))
}

fn filter_list(items: &[Json]) -> Option<Value> {
    let list = items.iter().map(FilterUse::parse).collect::<Option<_>>();

    list.map(Value::Filters)
}

impl Field {
    /// Reads a page's JSON as a value of this field's kind. `None` clears the value (JSON
    /// null or empty text). A wrong type is `BadValue`. Whether a lens exists is the
    /// sheet's business.
    pub fn parse(&self, json: &Json) -> Result<Option<Value>, VfxError> {
        if json.is_null() {
            return Ok(None);
        }

        let value = self.typed(json)?;

        Ok(Some(value).filter(Value::is_filled))
    }

    /// The JSON as a value of this field's kind.
    fn typed(&self, json: &Json) -> Result<Value, VfxError> {
        let bad = || VfxError::BadValue(self.id.0.clone());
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
                choice_value(options, s).ok_or_else(bad)?
            }
            (Kind::Lens, Json::String(s)) => Value::Lens(s.parse().map_err(|_| bad())?),
            (Kind::Filter, Json::Array(items)) => filter_list(items).ok_or_else(bad)?,
            (Kind::Time, Json::String(s)) => Value::Time(s.parse().map_err(|_| bad())?),
            _ => return Err(bad()),
        };

        Ok(value)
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

    pub(crate) fn marks(&self) -> impl Iterator<Item = Mark> + '_ {
        self.0.values().map(|r| r.at)
    }
}
