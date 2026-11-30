//! The field template: what a project asks per take, per new setup, per splat and per day.
//!
//! ```text
//! Template -> Field { level, label, kind, order, enabled, carry, required, condition, key }
//! entity.values: FieldId -> Value        (a disabled field keeps its value, LF-43)
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::stamp::Stamp;
use crate::value::Value;

/// The values of one entity, by field.
pub type Values = BTreeMap<FieldId, Value>;

/// Stable id: a short word for a standard field (`iso`), a UUID for a user field.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct FieldId(pub String);

impl FieldId {
    pub fn new(id: &str) -> Self {
        Self(id.to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// User fields have a UUID as id; only they can be removed.
    pub fn is_user(&self) -> bool {
        Uuid::parse_str(&self.0).is_ok()
    }
}

/// What an entity the field belongs to is asked once.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Level {
    /// Once per shooting day.
    Day,
    Take,
    /// Once per setup (picture + setup of a day).
    NewSetup,
    Splat,
}

impl Level {
    pub const ALL: [Level; 4] = [Level::Day, Level::Take, Level::NewSetup, Level::Splat];

    pub fn key(&self) -> &'static str {
        match self {
            Level::Day => "vfx.level.day",
            Level::Take => "vfx.level.take",
            Level::NewSetup => "vfx.level.new_setup",
            Level::Splat => "vfx.level.splat",
        }
    }
}

/// A name: a catalogue key (standard fields) or the user's own text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "value", rename_all = "snake_case")]
pub enum Label {
    Key(String),
    Text(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChoiceOption {
    pub value: String,
    pub label: Label,
}

/// How a field is asked and what it holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Kind {
    Check,
    YesNo,
    Text,
    Number { unit: Option<String> },
    Choice { options: Vec<ChoiceOption> },
    Lens,
    Time,
}

impl Kind {
    pub fn key(&self) -> &'static str {
        match self {
            Kind::Check => "vfx.kind.check",
            Kind::YesNo => "vfx.kind.yes_no",
            Kind::Text => "vfx.kind.text",
            Kind::Number { .. } => "vfx.kind.number",
            Kind::Choice { .. } => "vfx.kind.choice",
            Kind::Lens => "vfx.kind.lens",
            Kind::Time => "vfx.kind.time",
        }
    }

    /// Machine name, the same as the stored `type`.
    pub fn name(&self) -> &'static str {
        match self {
            Kind::Check => "check",
            Kind::YesNo => "yes_no",
            Kind::Text => "text",
            Kind::Number { .. } => "number",
            Kind::Choice { .. } => "choice",
            Kind::Lens => "lens",
            Kind::Time => "time",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub id: FieldId,
    pub level: Level,
    pub label: Label,
    pub kind: Kind,
    pub order: u32,
    pub enabled: bool,
    /// Take level: take the value over from the previous take.
    pub carry: bool,
    pub required: bool,
    /// Shown only while this check field of the same level is true.
    pub condition: Option<FieldId>,
    /// Dotted path in `take.yaml` / `splat.yaml`: `hero.iso` is `hero: {iso: ..}`.
    pub export_key: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Template {
    pub fields: Vec<Field>,
    /// Last edit of the template; `None` for the untouched standard. Decides merges.
    pub changed: Option<Stamp>,
}

impl Template {
    pub fn field(&self, id: &FieldId) -> Option<&Field> {
        self.fields.iter().find(|f| &f.id == id)
    }

    /// Fields of a level in their order, switched off ones included.
    pub fn of_level(&self, level: Level) -> Vec<&Field> {
        let mut out: Vec<&Field> = self.fields.iter().filter(|f| f.level == level).collect();
        out.sort_by_key(|f| f.order);

        out
    }

    /// Enabled fields of a level in order, whose condition holds for `values` (LF-40).
    pub fn visible(&self, level: Level, values: &Values) -> Vec<&Field> {
        let mut out = self.of_level(level);
        out.retain(|f| f.enabled && f.shown(values));

        out
    }
}

impl Field {
    /// The condition (if any) holds for `values`.
    pub fn shown(&self, values: &Values) -> bool {
        let Some(condition) = &self.condition else {
            return true;
        };

        values.get(condition) == Some(&Value::Bool(true))
    }
}
