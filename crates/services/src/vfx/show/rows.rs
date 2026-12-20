//! The field rows of a page: labels, values and kinds as shown.

use klappe_datenblatt::Value as CoreValue;
use klappe_datenblatt::{Date, Field, FieldId, Gap, Kind, Label, Level, Slate, Values};
use serde_json::{json, Value};

use super::super::kinds;
use super::super::views::{FieldRow, KindView, LensItem, OptionView, SlateView, SuggestionView};
use super::{stored_name, SLATE_KEY, UNIT_FIRST_END};
use crate::i18n::fill;
use crate::session::Session;

/// Appended to a label key for its short name.
const SHORT_SUFFIX: &str = ".short";
/// Written in stored values.
const POINT: char = '.';

fn gap_on(gaps: &[Gap], field: &FieldId) -> bool {
    gaps.iter().any(|g| g.field.as_ref() == Some(field))
}

impl Session {
    /// A slate as the pages, the trash and the open points name a take: `12/4 T3` in the
    /// catalogue's form of the language.
    pub(crate) fn slate_text(&self, slate: &Slate) -> String {
        let take = slate.take.to_string();

        fill(self.text(SLATE_KEY), &[&slate.picture, &slate.setup, &take])
    }

    pub(super) fn slate_view(&self, slate: &Slate) -> SlateView {
        SlateView {
            picture: slate.picture.clone(),
            setup: slate.setup.clone(),
            take: slate.take,
            label: self.slate_text(slate),
        }
    }

    pub(in crate::vfx) fn label_text(&self, label: &Label) -> String {
        match label {
            Label::Key(key) => self.text(key).to_string(),
            Label::Text(text) => text.clone(),
        }
    }

    /// The short name of a standard field: its catalogue key plus `.short`.
    pub(super) fn short_text(&self, label: &Label) -> Option<String> {
        let Label::Key(key) = label else {
            return None;
        };

        self.find_text(&format!("{key}{SHORT_SUFFIX}"))
            .map(str::to_string)
    }

    pub(super) fn kind_view(&self, kind: &Kind) -> KindView {
        let mut view = KindView {
            name: kind.name(),
            text: self.text(kind.key()).to_string(),
            unit: None,
            unit_text: None,
            unit_first: false,
            group: kinds::group(kind),
            whole_row: kinds::whole_row(kind),
            takes_suggestions: kind.takes_suggestions(),
            takes_unit: kinds::takes_unit(kind),
            takes_choices: kinds::takes_choices(kind),
            options: Vec::new(),
            lenses: Vec::new(),
            filters: Vec::new(),
        };

        match kind {
            Kind::Number { unit } => {
                view.unit = unit.clone();
                view.unit_first = unit.as_ref().is_some_and(|u| u.ends_with(UNIT_FIRST_END));
            }
            Kind::Choice { options } => {
                view.options = options
                    .iter()
                    .map(|o| OptionView {
                        value: o.value.clone(),
                        text: self.label_text(&o.label),
                    })
                    .collect();
            }
            Kind::Lens => {
                view.lenses = self
                    .sheet()
                    .live_lenses()
                    .into_iter()
                    .map(|l| LensItem {
                        id: l.id,
                        name: l.spec.v.name.clone(),
                    })
                    .collect();
            }
            Kind::Filter => view.filters = self.filter_list(),
            // The unit of new input; a value shows its own.
            Kind::Distance => {
                let unit = self.sheet().settings.v.focus_unit;
                view.unit = Some(stored_name(unit));
                view.unit_text = Some(self.unit_text(unit));
            }
            _ => {}
        }

        view
    }

    /// A value for a page; filters also carry their names, which the page only shows: a
    /// filter deleted since is still named (LF-63).
    fn value_json(&self, value: &CoreValue) -> Value {
        if let CoreValue::Distance(distance) = value {
            let mut json = value.to_json();
            json["unit_text"] = json!(self.unit_text(distance.unit));

            return json;
        }
        let CoreValue::Filters(list) = value else {
            return value.to_json();
        };
        let named = |used: &klappe_datenblatt::FilterUse| {
            let name = self
                .sheet()
                .filter_any(used.filter)
                .map(|f| f.spec.v.name.as_str());
            let text = self.filter_text(used);

            json!({"filter": used.filter, "strength": used.strength, "name": name, "text": text})
        };

        list.iter().map(named).collect()
    }

    /// A number as the pages show it, in the decimal sign of the language: `2,8` in German,
    /// `2.8` in English, `35` for a whole number (NF-07).
    pub fn number_text(&self, number: f64) -> String {
        number.to_string().replace(POINT, self.decimal_sign())
    }

    /// A number or shutter text in the decimal sign of the language.
    pub(super) fn decimal(&self, field: &Field, text: &str) -> String {
        if !field.has_decimals() {
            return text.to_string();
        }

        text.replace(POINT, self.decimal_sign())
    }

    /// The presets of a field as chips; only a number or text field offers them.
    pub(super) fn suggestion_views(&self, field: &Field) -> Vec<SuggestionView> {
        if !field.kind.takes_suggestions() {
            return Vec::new();
        }

        let value = |s: &String| match field.kind {
            Kind::Number { .. } => s.parse::<f64>().map_or(Value::Null, Value::from),
            _ => Value::String(s.clone()),
        };

        field
            .suggestions
            .iter()
            .map(|s| SuggestionView {
                value: value(s),
                text: self.decimal(field, s),
            })
            .collect()
    }

    pub(super) fn row(
        &self,
        field: &Field,
        values: &Values,
        marks: (&[FieldId], &[Gap]),
        date: Date,
    ) -> FieldRow {
        let (changed, gaps) = marks;
        let mut kind = self.kind_view(&field.kind);
        // A shutter is a short number with its sign, also as the text it is kept as: it takes
        // the little room of a number.
        if field.has_decimals() {
            kind.group = kinds::Group::Numbers;
        }

        FieldRow {
            id: field.id.0.clone(),
            label: self.label_text(&field.label),
            short: self.short_text(&field.label),
            kind,
            value: self.sheet().read(field, values).map(|v| self.value_json(v)),
            default_date: (field.kind == Kind::Time).then(|| date.to_string()),
            changed: changed.contains(&field.id),
            gap: gap_on(gaps, &field.id),
            required: field.required,
            suggestions: self.suggestion_views(field),
            shown: self.shown_text(field, values),
            carried: false,
            pair: None,
        }
    }

    /// The text of a shutter or a time as written in the language; `None` for any other field
    /// and for a time not set.
    fn shown_text(&self, field: &Field, values: &Values) -> Option<String> {
        let value = self.sheet().read(field, values)?;

        match (&field.kind, value) {
            (Kind::Time, _) => Some(self.value_text(field, Some(value))),
            (Kind::Text, CoreValue::Text(t)) if field.has_decimals() => {
                Some(self.decimal(field, t))
            }
            _ => None,
        }
    }

    /// The visible fields of a level as rows, in template order.
    pub(super) fn rows(
        &self,
        level: Level,
        values: &Values,
        marks: (&[FieldId], &[Gap]),
        date: Date,
    ) -> Vec<FieldRow> {
        let template = &self.sheet().template;
        let visible = template.visible(level, values);
        let pairs: Vec<(&Field, &Field)> = visible
            .iter()
            .filter_map(|f| template.pair_of(f).map(|end| (*f, end)))
            .filter(|(_, end)| visible.iter().any(|v| v.id == end.id))
            .collect();

        // The second half of a pair is shown inside the first.
        visible
            .iter()
            .filter(|f| !pairs.iter().any(|(_, end)| end.id == f.id))
            .map(|f| {
                let mut row = self.row(f, values, marks, date);
                let end = pairs.iter().find(|(start, _)| start.id == f.id);
                row.pair = end.map(|(_, end)| Box::new(self.row(end, values, marks, date)));

                row
            })
            .collect()
    }
}
