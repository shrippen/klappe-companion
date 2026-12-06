//! What a take changed against the previous one, as one line for the list of takes (LF-12).

use klappe_datenblatt::{Field, Kind, Value as CoreValue};
use serde_json::Value;
use uuid::Uuid;

use super::UNIT_FIRST_END;
use crate::error::ServiceError;
use crate::session::Session;

/// Between two changed fields: "Blende 4 · Fokus von 3 m".
const FIELD_SEPARATOR: &str = " · ";
/// Between a field's name and its value.
const NAME_SEPARATOR: &str = " ";
/// A changed field that is empty now.
const EMPTY_SIGN: &str = "–";
const INFINITE_SIGN: &str = "∞";
const INFINITE_JSON: &str = "inf";
/// Where the clock of an ISO time starts and ends: `2026-12-03T21:30:00+01:00`.
const CLOCK_FROM: usize = 11;
const CLOCK_TO: usize = 16;
const YES_KEY: &str = "ui.yes";
const NO_KEY: &str = "ui.no";
const LIST_SEPARATOR: &str = ", ";

impl Session {
    /// The changed fields of a take with their new values, in template order; empty for the
    /// first take of a day or when nothing changed.
    pub(super) fn changes_text(&self, take: Uuid) -> Result<String, ServiceError> {
        let sheet = self.sheet();
        let values = &sheet.take(take)?.values;
        let mut parts = Vec::new();

        for id in sheet.changed_fields(take)? {
            let Some(field) = sheet.template.field(&id) else {
                continue;
            };
            let name = self.short_or_label(field);
            let value = self.value_text(field, sheet.read(field, values));

            parts.push(format!("{name}{NAME_SEPARATOR}{value}"));
        }

        Ok(parts.join(FIELD_SEPARATOR))
    }

    fn short_or_label(&self, field: &Field) -> String {
        self.short_text(&field.label)
            .unwrap_or_else(|| self.label_text(&field.label))
    }

    /// A value as a short text in the language: `4`, `f/4`, `3 m`, `Ja`, `21:30`.
    fn value_text(&self, field: &Field, value: Option<&CoreValue>) -> String {
        let Some(value) = value else {
            return EMPTY_SIGN.to_string();
        };
        let json = self.value_json(value);

        match (&field.kind, &json) {
            (Kind::Check | Kind::YesNo, Value::Bool(yes)) => {
                self.text(if *yes { YES_KEY } else { NO_KEY }).to_string()
            }
            (Kind::Number { unit }, Value::Number(n)) => {
                let number = self.number_text(n.as_f64().unwrap_or_default());
                with_unit(&number, unit.as_deref())
            }
            (Kind::Choice { options }, Value::String(chosen)) => options
                .iter()
                .find(|o| &o.value == chosen)
                .map_or_else(|| chosen.clone(), |o| self.label_text(&o.label)),
            (Kind::Text, Value::String(text)) => self.decimal(field, text),
            (Kind::Time, Value::String(stamp)) => {
                stamp.get(CLOCK_FROM..CLOCK_TO).unwrap_or(stamp).to_string()
            }
            (Kind::Lens, Value::String(id)) => self.lens_name(id),
            (Kind::Filter, Value::Array(list)) => filter_names(list),
            (Kind::Distance, Value::Object(distance)) => self.distance_text(distance),
            _ => EMPTY_SIGN.to_string(),
        }
    }

    /// The name of the lens, also one deleted since; the id when it is gone.
    fn lens_name(&self, id: &str) -> String {
        let found = id
            .parse::<Uuid>()
            .ok()
            .and_then(|id| self.sheet().lens(id).ok());

        found.map_or_else(|| id.to_string(), |l| l.spec.v.name.clone())
    }

    /// `3 m`, `2,4 ft` or `∞` of `{reach, unit}`.
    fn distance_text(&self, distance: &serde_json::Map<String, Value>) -> String {
        let unit = distance.get("unit").and_then(Value::as_str);

        match distance.get("reach") {
            Some(Value::Number(n)) => {
                let number = self.number_text(n.as_f64().unwrap_or_default());
                with_unit(&number, unit)
            }
            Some(Value::String(s)) if s == INFINITE_JSON => INFINITE_SIGN.to_string(),
            _ => EMPTY_SIGN.to_string(),
        }
    }
}

/// `3 m`; a unit like `f/` stands before the number: `f/4`.
fn with_unit(number: &str, unit: Option<&str>) -> String {
    let Some(unit) = unit.filter(|u| !u.is_empty()) else {
        return number.to_string();
    };
    if unit.ends_with(UNIT_FIRST_END) {
        return format!("{unit}{number}");
    }

    format!("{number} {unit}")
}

/// The names the show carries, "ND 0.9, Pol".
fn filter_names(list: &[Value]) -> String {
    let names: Vec<&str> = list
        .iter()
        .filter_map(|f| f.get("name").and_then(Value::as_str))
        .collect();

    names.join(LIST_SEPARATOR)
}
