//! What a take changed against the previous one, as one line for the list of takes (LF-12).

use klappe_datenblatt::{Distance, Field, FilterUse, Kind, Reach, Value as CoreValue};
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
/// Where the clock of an ISO time starts and ends: `2026-12-03T21:30:00+01:00`.
const CLOCK_FROM: usize = 11;
const CLOCK_TO: usize = 16;
const YES_KEY: &str = "ui.yes";
const NO_KEY: &str = "ui.no";
const NO_FILTERS_KEY: &str = "ui.filter.no_filters";
const LIST_SEPARATOR: &str = ", ";

impl Session {
    /// The changed fields of a take the take page shows, with their new values, in template
    /// order; empty for the first take of a day or when nothing changed.
    pub(super) fn changes_text(&self, take: Uuid) -> Result<String, ServiceError> {
        let sheet = self.sheet();
        let values = &sheet.take(take)?.values;
        let mut parts = Vec::new();

        for id in sheet.changed_fields(take)? {
            let Some(field) = sheet.template.field(&id) else {
                continue;
            };
            // A field hidden on the take page (height without tripod) is left out here too.
            if !sheet.template.shown(field, values) {
                continue;
            }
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

    /// A value as a short text in the language: `4`, `f/4`, `3 m`, `Ja`, `21:30`, `ND 0.9`.
    fn value_text(&self, field: &Field, value: Option<&CoreValue>) -> String {
        // An unset check box shows as not ticked on the take page (○), so "Nein" here too.
        let Some(value) = value else {
            if field.kind == Kind::Check {
                return self.text(NO_KEY).to_string();
            }
            return EMPTY_SIGN.to_string();
        };

        match (&field.kind, value) {
            (_, CoreValue::Bool(yes)) => self.text(if *yes { YES_KEY } else { NO_KEY }).to_string(),
            (Kind::Number { unit }, CoreValue::Number(n)) => {
                with_unit(&self.number_text(*n), unit.as_deref())
            }
            (Kind::Choice { options }, CoreValue::Choice(chosen)) => options
                .iter()
                .find(|o| &o.value == chosen)
                .map_or_else(|| chosen.clone(), |o| self.label_text(&o.label)),
            (_, CoreValue::Text(text)) => self.decimal(field, text),
            (_, CoreValue::Time(_)) => {
                let stamp = value.to_json();
                let stamp = stamp.as_str().unwrap_or_default();
                stamp.get(CLOCK_FROM..CLOCK_TO).unwrap_or(stamp).to_string()
            }
            (_, CoreValue::Lens(id)) => self
                .sheet()
                .lens(*id)
                .map_or_else(|_| EMPTY_SIGN.to_string(), |l| l.spec.v.name.clone()),
            (_, CoreValue::Filters(list)) => self.filters_text(list),
            (_, CoreValue::Distance(distance)) => self.distance_text(distance),
            _ => EMPTY_SIGN.to_string(),
        }
    }

    /// "ND 0.9, Pol" as on the take page; "Keine Filter" for none.
    fn filters_text(&self, list: &[FilterUse]) -> String {
        if list.is_empty() {
            return self.text(NO_FILTERS_KEY).to_string();
        }
        let named = |used: &FilterUse| {
            let name = self
                .sheet()
                .filter_any(used.filter)
                .map_or(EMPTY_SIGN, |f| f.spec.v.name.as_str());
            match &used.strength {
                Some(strength) => format!("{name} {strength}"),
                None => name.to_string(),
            }
        };

        list.iter()
            .map(named)
            .collect::<Vec<_>>()
            .join(LIST_SEPARATOR)
    }

    /// `3 m`, `2,4 ft` or `∞`, the unit as the take page names it.
    fn distance_text(&self, distance: &Distance) -> String {
        match distance.reach {
            Reach::Finite(n) => {
                format!("{} {}", self.number_text(n), self.unit_text(distance.unit))
            }
            Reach::Infinite => INFINITE_SIGN.to_string(),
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
