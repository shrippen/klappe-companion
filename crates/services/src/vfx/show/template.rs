//! The views of the template: fields, lenses, filters and settings.

use klappe_datenblatt::{Field, FieldId, Kind, DAY_PRESETS};

use super::super::parse;
use super::super::views::{
    FieldDetail, FilterItem, LensRow, OptionView, SettingsView, TemplateRow, TemplateView,
};
use super::{stored_name, ONLY_WITH_KEY};
use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

const TIME_FORMAT: &str = "%H:%M";

impl Session {
    /// Every kind a field of one's own may have, as a choice: `check` with "Haken", ...
    fn kind_choices(&self) -> Vec<OptionView> {
        Kind::ALL
            .iter()
            .filter(|k| k.for_own_fields())
            .map(|k| OptionView {
                value: k.name().to_string(),
                text: self.text(k.key()).to_string(),
            })
            .collect()
    }

    /// The names of the fields with these ids, for a message.
    pub(crate) fn field_labels(&self, ids: &[String]) -> Vec<String> {
        let template = &self.sheet().template;

        ids.iter()
            .filter_map(|id| template.field(&FieldId::new(id)))
            .map(|f| self.label_text(&f.label))
            .collect()
    }

    /// `level` by name, see `parse::level`.
    pub fn template_view(&self, level: &str) -> Result<TemplateView, ServiceError> {
        let level = parse::level(level)?;
        let template = &self.sheet().template;
        let clashing = template.effective_off();
        let fields = template
            .of_level(level)
            .into_iter()
            .map(|f| TemplateRow {
                id: f.id.0.clone(),
                label: self.label_text(&f.label),
                kind: f.kind.name(),
                kind_text: self.text(f.kind.key()).to_string(),
                enabled: f.enabled,
                required: f.required,
                carry: f.carry,
                user: f.id.is_user(),
                key_clash: clashing.contains(&f.id),
                shown_with: self.shown_with(f),
            })
            .collect();

        Ok(TemplateView {
            level,
            title: self.text(level.key()).to_string(),
            levels: self.level_options(),
            fields,
        })
    }

    /// "nur mit Stativ" for a field shown only while that check box is set (QA Q3-06).
    fn shown_with(&self, field: &Field) -> String {
        let check = field
            .condition
            .as_ref()
            .and_then(|id| self.sheet().template.field(id));

        match check {
            Some(c) => fill(self.text(ONLY_WITH_KEY), &[&self.label_text(&c.label)]),
            None => String::new(),
        }
    }

    pub fn field_view(&self, id: &str) -> Result<FieldDetail, ServiceError> {
        let template = &self.sheet().template;
        let id = FieldId::new(id);
        let field = template
            .field(&id)
            .ok_or_else(|| klappe_datenblatt::VfxError::UnknownField(id.0.clone()))?;

        let siblings = template.of_level(field.level);
        let first = siblings.first().is_some_and(|f| f.id == field.id);
        let last = siblings.last().is_some_and(|f| f.id == field.id);

        let condition_choices = siblings
            .into_iter()
            .filter(|f| f.kind == Kind::Check && f.id != field.id)
            .map(|f| OptionView {
                value: f.id.0.clone(),
                text: self.label_text(&f.label),
            })
            .collect();

        Ok(FieldDetail {
            id: id.0.clone(),
            level: field.level,
            label: self.label_text(&field.label),
            user: id.is_user(),
            kind: self.kind_view(&field.kind),
            order: field.order,
            first,
            last,
            enabled: field.enabled,
            carry: field.carry,
            required: field.required,
            condition: template.condition_of(field).map(|c| c.0.clone()),
            condition_choices,
            kinds: self.kind_choices(),
            export_key: field.export_key.clone(),
            suggestions: self.suggestion_views(field),
        })
    }

    pub fn lens_list(&self) -> Vec<LensRow> {
        self.sheet()
            .live_lenses()
            .into_iter()
            .map(|l| LensRow {
                id: l.id,
                name: l.spec.v.name.clone(),
                focal_mm: l.spec.v.focal_mm,
                optics: serde_json::to_value(l.spec.v.optics)
                    .ok()
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_default(),
                optics_text: self.text(l.spec.v.optics.key()).to_string(),
                squeeze: l.spec.v.squeeze,
            })
            .collect()
    }

    pub fn filter_list(&self) -> Vec<FilterItem> {
        self.sheet()
            .live_filters()
            .into_iter()
            .map(|f| FilterItem {
                id: f.id,
                name: f.spec.v.name.clone(),
                strengths: f.spec.v.strengths.clone(),
            })
            .collect()
    }

    pub fn settings_view(&self) -> SettingsView {
        let sheet = self.sheet();

        SettingsView {
            project: sheet.project.v.clone(),
            scan_gap_h: sheet.settings.v.scan_gap_h,
            day_start: sheet.settings.v.day_start.strftime(TIME_FORMAT).to_string(),
            day_end: sheet.settings.v.day_end.strftime(TIME_FORMAT).to_string(),
            focus_unit: stored_name(sheet.settings.v.focus_unit),
            first_day: sheet.settings.v.first_day.clone(),
            day_presets: DAY_PRESETS.iter().map(|p| p.to_string()).collect(),
            languages: self.language_options(),
        }
    }
}
