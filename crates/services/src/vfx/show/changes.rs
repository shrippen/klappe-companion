//! What a take changed against the previous one: the count of the take page and one line for
//! the list of takes (LF-12).

use klappe_datenblatt::{Distance, Field, FieldId, FilterUse, Kind, Reach, Value as CoreValue};
use uuid::Uuid;

use super::day::splat_name;
use super::{NO_SPLAT_KEY, SPLAT_LABEL_KEY, UNIT_FIRST_END};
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

/// What a take changed against the one before: the count the take page shows and the text
/// of the list of takes, from one pass.
pub(super) struct TakeChanges {
    pub(super) count: usize,
    pub(super) text: String,
}

impl Session {
    /// The changed fields of a take the take page shows, with their new values, in template
    /// order, then a new scan; empty for the first take of a day or when nothing changed. A
    /// pair (focus from, to) counts once.
    pub(super) fn take_changes(&self, take: Uuid) -> Result<TakeChanges, ServiceError> {
        let sheet = self.sheet();
        let record = sheet.take(take)?;
        let values = &record.values;
        let mut parts = Vec::new();
        let mut groups: Vec<FieldId> = Vec::new();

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
            let group = self.pair_start(field).unwrap_or(id);
            if !groups.contains(&group) {
                groups.push(group);
            }
        }

        let mut count = groups.len();
        if sheet.splat_changed(take)? {
            let held = sheet
                .take_splat(record)
                .map_or_else(|| self.text(NO_SPLAT_KEY).to_string(), splat_name);
            let name = self.text(SPLAT_LABEL_KEY);

            parts.push(format!("{name}{NAME_SEPARATOR}{held}"));
            count += 1;
        }

        Ok(TakeChanges {
            count,
            text: parts.join(FIELD_SEPARATOR),
        })
    }

    /// The first half of the pair a field is the second half of.
    fn pair_start(&self, end: &Field) -> Option<FieldId> {
        let template = &self.sheet().template;

        template
            .active(end.level)
            .into_iter()
            .find(|f| template.pair_of(f).is_some_and(|e| e.id == end.id))
            .map(|f| f.id.clone())
    }

    fn short_or_label(&self, field: &Field) -> String {
        self.short_text(&field.label)
            .unwrap_or_else(|| self.label_text(&field.label))
    }

    /// A value as a short text in the language: `4`, `f/4`, `3 m`, `Ja`, `21:30`, `ND 0.9`.
    pub(in crate::vfx) fn value_text(&self, field: &Field, value: Option<&CoreValue>) -> String {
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
        list.iter()
            .map(|used| self.filter_text(used))
            .collect::<Vec<_>>()
            .join(LIST_SEPARATOR)
    }

    /// One filter with its strength: "ND 0.9", "Pol".
    pub(super) fn filter_text(&self, used: &FilterUse) -> String {
        let name = self
            .sheet()
            .filter_any(used.filter)
            .map_or(EMPTY_SIGN, |f| f.spec.v.name.as_str());

        match &used.strength {
            Some(strength) => format!("{name} {strength}"),
            None => name.to_string(),
        }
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
