//! What a page sends, turned into the module's types: names of kinds and levels, and the
//! JSON of a lens or field edit.

use super::transfer::ImportMode;
use companion_vfx::{
    ChoiceOption, EntityKind, Field, FieldEdit, FieldId, FilterEdit, Kind, Label, LensEdit, Level,
    Optics, Step, TrashKind,
};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value};

use crate::error::ServiceError;

fn named<T: DeserializeOwned>(what: &'static str, name: &str) -> Result<T, ServiceError> {
    serde_json::from_value(Value::String(name.to_string())).map_err(|_| ServiceError::Unknown {
        what,
        name: name.to_string(),
    })
}

/// `day`, `take`, `setup`, `splat`, `lens`, `filter`.
pub fn entity_kind(name: &str) -> Result<EntityKind, ServiceError> {
    named("kind", name)
}

/// `project`, `day`, `take`, `splat`, `lens`, `filter`, `field`.
pub fn trash_kind(name: &str) -> Result<TrashKind, ServiceError> {
    named("kind", name)
}

/// `day`, `take`, `new_setup`, `splat`.
pub fn level(name: &str) -> Result<Level, ServiceError> {
    named("level", name)
}

/// `up`, `down`.
pub fn step(name: &str) -> Result<Step, ServiceError> {
    match name {
        "up" => Ok(Step::Up),
        "down" => Ok(Step::Down),
        other => Err(ServiceError::Unknown {
            what: "step",
            name: other.to_string(),
        }),
    }
}

/// `replace`, `merge`.
pub fn import_mode(name: &str) -> Result<ImportMode, ServiceError> {
    match name {
        "replace" => Ok(ImportMode::Replace),
        "merge" => Ok(ImportMode::Merge),
        other => Err(ServiceError::Unknown {
            what: "import mode",
            name: other.to_string(),
        }),
    }
}

/// The kind of a new field by name (`check`, `yes_no`, `text`, `number`, `choice`, `lens`,
/// `filter`, `time`); a number has no unit and a choice no values until the field is edited.
pub fn field_kind(name: &str) -> Result<Kind, ServiceError> {
    kind_named(name, None, Vec::new())
}

fn bad(part: &str) -> ServiceError {
    ServiceError::BadEdit(part.to_string())
}

fn edit_object(json: &Value, known: &[&str]) -> Result<Map<String, Value>, ServiceError> {
    let map = json.as_object().ok_or_else(|| bad("not an object"))?;
    if let Some(key) = map.keys().find(|k| !known.contains(&k.as_str())) {
        return Err(bad(key));
    }

    Ok(map.clone())
}

fn text(map: &Map<String, Value>, key: &str) -> Result<Option<String>, ServiceError> {
    let Some(value) = map.get(key) else {
        return Ok(None);
    };

    value
        .as_str()
        .map(|s| Some(s.to_string()))
        .ok_or_else(|| bad(key))
}

fn flag(map: &Map<String, Value>, key: &str) -> Result<Option<bool>, ServiceError> {
    let Some(value) = map.get(key) else {
        return Ok(None);
    };

    value.as_bool().map(Some).ok_or_else(|| bad(key))
}

/// A number, or null for "none"; `None` when the part is not sent.
fn number(map: &Map<String, Value>, key: &str) -> Result<Option<Option<f64>>, ServiceError> {
    let Some(value) = map.get(key) else {
        return Ok(None);
    };
    if value.is_null() {
        return Ok(Some(None));
    }

    value
        .as_f64()
        .filter(|n| n.is_finite())
        .map(|n| Some(Some(n)))
        .ok_or_else(|| bad(key))
}

/// A lens edit: `name`, `focal_mm`, `optics` (`spherical`, `anamorphic133`, `anamorphic2`,
/// `custom_squeeze`), `squeeze`. Parts not sent stay.
pub(super) fn lens_edit(json: &Value) -> Result<LensEdit, ServiceError> {
    let map = edit_object(json, &["name", "focal_mm", "optics", "squeeze"])?;
    let optics = match text(&map, "optics")? {
        Some(name) => Some(named::<Optics>("optics", &name)?),
        None => None,
    };

    Ok(LensEdit {
        name: text(&map, "name")?,
        focal_mm: number(&map, "focal_mm")?,
        optics,
        squeeze: number(&map, "squeeze")?,
    })
}

/// A filter edit: `name`, `strengths` (a list of texts). Parts not sent stay.
pub(super) fn filter_edit(json: &Value) -> Result<FilterEdit, ServiceError> {
    let map = edit_object(json, &["name", "strengths"])?;
    let strengths = match map.get("strengths") {
        None => None,
        Some(list) => Some(
            list.as_array()
                .ok_or_else(|| bad("strengths"))?
                .iter()
                .map(|s| {
                    s.as_str()
                        .map(str::to_string)
                        .ok_or_else(|| bad("strengths"))
                })
                .collect::<Result<_, _>>()?,
        ),
    };

    Ok(FilterEdit {
        name: text(&map, "name")?,
        strengths,
    })
}

fn kind_named(
    name: &str,
    unit: Option<String>,
    choices: Vec<String>,
) -> Result<Kind, ServiceError> {
    let kind = match name {
        "check" => Kind::Check,
        "yes_no" => Kind::YesNo,
        "text" => Kind::Text,
        "number" => Kind::Number {
            unit: unit.filter(|u| !u.trim().is_empty()),
        },
        "choice" => Kind::Choice {
            options: choices
                .into_iter()
                .map(|c| ChoiceOption {
                    value: c.clone(),
                    label: Label::Text(c),
                })
                .collect(),
        },
        "lens" => Kind::Lens,
        "filter" => Kind::Filter,
        "time" => Kind::Time,
        other => {
            return Err(ServiceError::Unknown {
                what: "field kind",
                name: other.to_string(),
            })
        }
    };

    Ok(kind)
}

/// The kind a field edit asks for: `kind` (a name), `unit` and `choices` (a list of
/// texts). Parts not sent come from the field as it is; `None` when none is sent.
fn kind_of(map: &Map<String, Value>, current: &Field) -> Result<Option<Kind>, ServiceError> {
    let sent = ["kind", "unit", "choices"]
        .iter()
        .any(|k| map.contains_key(*k));
    if !sent {
        return Ok(None);
    }

    let name = text(map, "kind")?.unwrap_or_else(|| current.kind.name().to_string());
    let unit = match (map.get("unit"), &current.kind) {
        (Some(_), _) => text(map, "unit")?,
        (None, Kind::Number { unit }) => unit.clone(),
        _ => None,
    };
    let choices = match (map.get("choices"), &current.kind) {
        (Some(list), _) => list
            .as_array()
            .ok_or_else(|| bad("choices"))?
            .iter()
            .map(|c| c.as_str().map(str::to_string).ok_or_else(|| bad("choices")))
            .collect::<Result<_, _>>()?,
        (None, Kind::Choice { options }) => options.iter().map(|o| o.value.clone()).collect(),
        _ => Vec::new(),
    };

    Ok(Some(kind_named(&name, unit, choices)?))
}

/// A field id, or null for "no condition"; `None` when the part is not sent.
fn condition(map: &Map<String, Value>) -> Result<Option<Option<FieldId>>, ServiceError> {
    match map.get("condition") {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(id)) => Ok(Some(Some(FieldId::new(id)))),
        Some(_) => Err(bad("condition")),
    }
}

/// A whole number of 0 or more.
fn order(map: &Map<String, Value>) -> Result<Option<u32>, ServiceError> {
    match number(map, "order")? {
        Some(Some(n)) if n >= 0.0 && n.fract() == 0.0 && n <= f64::from(u32::MAX) => {
            Ok(Some(n as u32))
        }
        Some(_) => Err(bad("order")),
        None => Ok(None),
    }
}

/// The preset values as a list of texts; `None` when the part is not sent.
fn suggestions(map: &Map<String, Value>) -> Result<Option<Vec<String>>, ServiceError> {
    let Some(list) = map.get("suggestions") else {
        return Ok(None);
    };

    let list = list.as_array().ok_or_else(|| bad("suggestions"))?;
    list.iter()
        .map(|s| {
            s.as_str()
                .map(str::to_string)
                .ok_or_else(|| bad("suggestions"))
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// A field edit: `label`, `kind`, `unit`, `choices`, `enabled`, `required`, `carry`,
/// `condition` (a field id or null), `export_key`, `order`, `suggestions` (a list of texts). Parts not sent stay.
pub(super) fn field_edit(json: &Value, current: &Field) -> Result<FieldEdit, ServiceError> {
    let known = [
        "label",
        "kind",
        "unit",
        "choices",
        "enabled",
        "required",
        "carry",
        "condition",
        "export_key",
        "order",
        "suggestions",
    ];
    let map = edit_object(json, &known)?;
    Ok(FieldEdit {
        label: text(&map, "label")?,
        kind: kind_of(&map, current)?,
        enabled: flag(&map, "enabled")?,
        required: flag(&map, "required")?,
        carry: flag(&map, "carry")?,
        condition: condition(&map)?,
        export_key: text(&map, "export_key")?,
        order: order(&map)?,
        suggestions: suggestions(&map)?,
    })
}
