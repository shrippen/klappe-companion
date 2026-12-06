//! Views: the sheet turned into data ready to show, texts resolved.

mod changes;

use klappe_datenblatt::Value as CoreValue;
use klappe_datenblatt::{
    default_date, Date, EntityKind, Field, FieldId, Gap, GapKind, Kind, Label, Level, Slate, Splat,
    Stamp, Target, Values,
};
use serde_json::{json, Value};
use uuid::Uuid;

use super::kinds;
use super::klappe::{as_stored, SHOT_FIELD};
use super::names::{OPEN_DAY_KEY, OPEN_SPLAT_KEY, OPEN_TAKE_KEY};
use super::parse;
use super::views::{
    DayItem, DayView, FieldDetail, FieldRow, FilterItem, KindView, LensItem, LensRow, NewSetupView,
    OpenItem, OpenView, OptionView, SettingsView, SlateView, SplatRow, SplatView, SuggestionView,
    TakeRow, TakeView, TemplateRow, TemplateView,
};
use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

/// Appended to a label key for its short name.
const SHORT_SUFFIX: &str = ".short";
const TIME_FORMAT: &str = "%H:%M";
/// Written in stored values.
const POINT: char = '.';
/// A unit ending like this stands before the number.
const UNIT_FIRST_END: char = '/';
/// The setup number offered for the first take of a day.
const FIRST_SETUP: &str = "1";
/// "nur mit %1" of a field shown only while a check box is set.
pub(crate) const ONLY_WITH_KEY: &str = "ui.field.only_with";
/// The catalogue's form of a slate: `%1/%2 T%3` (picture, setup, take).
pub(crate) const SLATE_KEY: &str = "ui.slate";
/// The name offered for the first day of a project.
pub(crate) const FIRST_DAY_KEY: &str = "ui.day.first";
/// The catalogue's name of the shot row.
pub(crate) const SHOT_LABEL_KEY: &str = "ui.shot";
pub(crate) const SPLAT_LABEL_KEY: &str = "ui.take.splat";
/// Between a splat's number and its room: "S1 · Küche".
const ROOM_SEPARATOR: &str = " · ";
pub(crate) const NO_SPLAT_KEY: &str = "ui.take.no_splat";
/// The id of the splat row.
const SPLAT_FIELD: &str = "splat";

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

    fn slate_view(&self, slate: &Slate) -> SlateView {
        SlateView {
            picture: slate.picture.clone(),
            setup: slate.setup.clone(),
            take: slate.take,
            label: self.slate_text(slate),
        }
    }

    fn label_text(&self, label: &Label) -> String {
        match label {
            Label::Key(key) => self.text(key).to_string(),
            Label::Text(text) => text.clone(),
        }
    }

    /// The short name of a standard field: its catalogue key plus `.short`.
    fn short_text(&self, label: &Label) -> Option<String> {
        let Label::Key(key) = label else {
            return None;
        };

        self.find_text(&format!("{key}{SHORT_SUFFIX}"))
            .map(str::to_string)
    }

    fn kind_view(&self, kind: &Kind) -> KindView {
        let mut view = KindView {
            name: kind.name(),
            text: self.text(kind.key()).to_string(),
            unit: None,
            unit_text: None,
            unit_first: false,
            group: kinds::group(kind),
            whole_row: kinds::whole_row(kind),
            takes_suggestions: kinds::takes_suggestions(kind),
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

            json!({"filter": used.filter, "strength": used.strength, "name": name})
        };

        list.iter().map(named).collect()
    }

    /// A number as the pages show it, in the decimal sign of the language: `2,8` in German,
    /// `2.8` in English, `35` for a whole number (NF-07).
    pub fn number_text(&self, number: f64) -> String {
        number.to_string().replace(POINT, self.decimal_sign())
    }

    /// A number or shutter text in the decimal sign of the language.
    fn decimal(&self, field: &Field, text: &str) -> String {
        if !field.has_decimals() {
            return text.to_string();
        }

        text.replace(POINT, self.decimal_sign())
    }

    /// The presets of a field as chips; only a number or text field offers them.
    fn suggestion_views(&self, field: &Field) -> Vec<SuggestionView> {
        if !matches!(field.kind, Kind::Number { .. } | Kind::Text) {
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

    fn row(
        &self,
        field: &Field,
        values: &Values,
        marks: (&[FieldId], &[Gap]),
        date: Date,
    ) -> FieldRow {
        let (changed, gaps) = marks;

        FieldRow {
            id: field.id.0.clone(),
            label: self.label_text(&field.label),
            short: self.short_text(&field.label),
            kind: self.kind_view(&field.kind),
            value: self.sheet().read(field, values).map(|v| self.value_json(v)),
            default_date: (field.kind == Kind::Time).then(|| date.to_string()),
            changed: changed.contains(&field.id),
            gap: gap_on(gaps, &field.id),
            required: field.required,
            suggestions: self.suggestion_views(field),
            shown: self.shown_text(field, values),
            pair: None,
        }
    }

    /// The text of a shutter as written in the language; `None` for any other field.
    fn shown_text(&self, field: &Field, values: &Values) -> Option<String> {
        if field.kind != Kind::Text || !field.has_decimals() {
            return None;
        }

        match self.sheet().read(field, values) {
            Some(CoreValue::Text(t)) => Some(self.decimal(field, t)),
            _ => None,
        }
    }

    /// The visible fields of a level as rows, in template order.
    fn rows(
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

    pub fn day_list(&self) -> Vec<DayItem> {
        self.sheet()
            .live_days()
            .into_iter()
            .map(|d| DayItem {
                id: d.id,
                name: d.name.v.clone(),
                date: d.date.v.to_string(),
            })
            .collect()
    }

    pub fn day_view(&self, day: Uuid) -> Result<DayView, ServiceError> {
        let sheet = self.sheet();
        let record = sheet.day(day)?;
        let incomplete =
            |target| -> Result<bool, ServiceError> { Ok(!sheet.gaps(target)?.is_empty()) };

        let mut takes = Vec::new();
        for take in sheet.takes_of(day) {
            takes.push(TakeRow {
                id: take.id,
                slate: self.slate_view(&take.slate.v),
                time: take.time.v.to_string(),
                incomplete: incomplete(Target::Take(take.id))?,
                changes: self.changes_text(take.id)?,
            });
        }
        let mut splats = Vec::new();
        for splat in sheet.splats_of(day) {
            splats.push(SplatRow {
                id: splat.id,
                label: splat.label(),
                room: splat.room.v.clone(),
                incomplete: incomplete(Target::Splat(splat.id))?,
            });
        }

        let day_open = incomplete(Target::Day(day))?;
        let open_count = takes.iter().filter(|t| t.incomplete).count()
            + splats.iter().filter(|s| s.incomplete).count()
            + usize::from(day_open);

        Ok(DayView {
            id: day,
            name: record.name.v.clone(),
            date: record.date.v.to_string(),
            incomplete: day_open,
            take_count: takes.len(),
            splat_count: splats.len(),
            takes,
            splats,
            open_count,
        })
    }

    /// The fields of the day level (asked once per day).
    pub fn day_fields(&self, day: Uuid) -> Result<Vec<FieldRow>, ServiceError> {
        let values = &self.sheet().day(day)?.values;
        let gaps = self.sheet().gaps(Target::Day(day))?;

        let date = self.default_on(None, self.sheet().day(day)?.date.v);

        Ok(self.rows(Level::Day, values, (&[], &gaps), date))
    }

    pub fn take_view(&self, id: Uuid) -> Result<TakeView, ServiceError> {
        let sheet = self.sheet();
        let take = sheet.take(id)?;
        let answers = sheet.answers_of(take);
        let empty = Values::new();
        let setup_values = answers.map_or(&empty, |s| &s.values);

        let day = sheet.day(take.day_id)?.date.v;
        let take_date = self.default_on(Some(&take.time.v), day);
        let day_date = self.default_on(None, day);
        let changed = sheet.changed_fields(id)?;
        let gaps = sheet.gaps(Target::Take(id))?;
        let warnings = self.warning_texts(Target::Take(id))?;
        let order: Vec<Uuid> = sheet.takes_of(take.day_id).map(|t| t.id).collect();
        let at = order.iter().position(|t| *t == id);
        let next = at.and_then(|i| order.get(i + 1)).copied();
        let last = order.last().copied().filter(|l| *l != id);

        Ok(TakeView {
            id,
            day_id: take.day_id,
            slate: self.slate_view(&take.slate.v),
            time: take.time.v.to_string(),
            previous: sheet.previous_take(id)?.map(|t| t.id),
            next,
            last,
            setup_id: answers.map(|s| s.id),
            fields: self.rows(Level::Take, &take.values, (&changed, &gaps), take_date),
            setup_fields: self.rows(Level::NewSetup, setup_values, (&[], &gaps), day_date),
            shot: self.shot_row(&take.slate.v.picture, &take.slate.v.setup, Some(id))?,
            splat: self.splat_row(id)?,
            incomplete: !gaps.is_empty(),
            warnings,
        })
    }

    /// The sheet shown before "Neue Einstellung" (LF-20).
    pub fn new_setup_view(&self, take_id: Uuid) -> Result<NewSetupView, ServiceError> {
        let sheet = self.sheet();
        let take = sheet.take(take_id)?;

        Ok(NewSetupView {
            take_id: Some(take_id),
            picture: take.slate.v.picture.clone(),
            proposed: sheet.propose_setup(take_id)?,
            fields: self.rows(Level::NewSetup, &Values::new(), (&[], &[]), self.today()),
            lens: self.lens_row(&take.values),
        })
    }

    /// The same sheet for a day without a take: picture and setup are typed.
    pub fn first_setup_view(&self, day: Uuid) -> Result<NewSetupView, ServiceError> {
        self.sheet().day(day)?;

        Ok(NewSetupView {
            take_id: None,
            picture: String::new(),
            proposed: FIRST_SETUP.to_string(),
            fields: self.rows(Level::NewSetup, &Values::new(), (&[], &[]), self.today()),
            lens: self.lens_row(&Values::new()),
        })
    }

    /// The row that asks the shot of a setup (LF-73): the shots of the scene `picture`
    /// as suggestions; none without a Klappe link. With `take` (a take of the setup) the value
    /// is the setup's choice; without, the shot numbered `<picture>.<setup>` if the plan has it.
    pub fn shot_row(
        &self,
        picture: &str,
        setup: &str,
        take: Option<Uuid>,
    ) -> Result<Option<FieldRow>, ServiceError> {
        // An unreadable link reads as none: recording never waits for Klappe.
        match self.klappe_link() {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(None),
            Err(e) => {
                eprintln!("Klappe link unreadable: {e}");
                return Ok(None);
            }
        }

        let (picture, setup) = as_stored(picture, setup);
        let shots = self.scene_shots(&picture);
        let proposed = format!("{picture}.{setup}");
        // A take shows what is stored; only a setup not yet made shows the proposal.
        let value = match take {
            Some(take) => {
                let answers = self.sheet().answers_of(self.sheet().take(take)?);
                answers
                    .and_then(|a| a.shot.v.as_ref())
                    .map(|s| s.number.clone())
            }
            None => shots
                .iter()
                .find(|s| s.number == proposed)
                .map(|s| s.number.clone()),
        };

        Ok(Some(FieldRow {
            id: SHOT_FIELD.to_string(),
            label: self.text(SHOT_LABEL_KEY).to_string(),
            short: None,
            kind: self.kind_view(&Kind::Text),
            value: value.map(Value::String),
            default_date: None,
            changed: false,
            gap: false,
            required: false,
            suggestions: shots
                .iter()
                .map(|s| SuggestionView {
                    value: Value::String(s.number.clone()),
                    text: match s.name.is_empty() {
                        true => s.number.clone(),
                        false => format!("{} {}", s.number, s.name),
                    },
                })
                .collect(),
            shown: None,
            pair: None,
        }))
    }

    /// The name to offer for a new day of the project shown (QA Q1-03): the newest day's name
    /// counted on (`DT05` gives `DT06`), the catalogue's first name while there is none.
    pub fn day_proposal(&self) -> String {
        self.sheet().propose_day(self.text(FIRST_DAY_KEY))
    }

    /// The row that asks the splat of a take (LF-17): "no scan" and the living splats of its
    /// day. None when the day has no splat.
    fn splat_row(&self, take: Uuid) -> Result<Option<FieldRow>, ServiceError> {
        let sheet = self.sheet();
        let take = sheet.take(take)?;
        let splats: Vec<_> = sheet.splats_of(take.day_id).collect();
        if splats.is_empty() {
            return Ok(None);
        }

        let option = |value: String, text: String| OptionView { value, text };
        let none = option(String::new(), self.text(NO_SPLAT_KEY).to_string());
        let mut kind = self.kind_view(&Kind::Choice {
            options: Vec::new(),
        });
        kind.options = std::iter::once(none)
            .chain(
                splats
                    .iter()
                    .map(|s| option(s.id.to_string(), splat_name(s))),
            )
            .collect();
        let held = sheet
            .take_splat(take)
            .map_or(String::new(), |s| s.id.to_string());

        Ok(Some(FieldRow {
            id: SPLAT_FIELD.to_string(),
            label: self.text(SPLAT_LABEL_KEY).to_string(),
            short: None,
            kind,
            value: Some(Value::String(held)),
            default_date: None,
            // A scan made since the take before is a change, not "unchanged" (QA Q2-05).
            changed: sheet.splat_changed(take.id)?,
            gap: false,
            required: false,
            suggestions: Vec::new(),
            shown: None,
            pair: None,
        }))
    }

    /// The setup the sheet offers for the picture typed on it (a rule of `vfx`).
    pub fn setup_proposal(&self, day: Uuid, picture: &str) -> Result<String, ServiceError> {
        Ok(self.sheet().setup_in(day, picture)?)
    }

    /// The take's lens field, for a quick change.
    fn lens_row(&self, values: &Values) -> Option<FieldRow> {
        self.sheet()
            .template
            .visible(Level::Take, values)
            .into_iter()
            .find(|f| f.kind == Kind::Lens)
            .map(|f| self.row(f, values, (&[], &[]), self.today()))
    }

    /// The date a time input starts with (a rule of `vfx`); see `default_date`.
    fn default_on(&self, own: Option<&Stamp>, day: Date) -> Date {
        default_date(own, day, &self.now())
    }

    /// The date of the moment of the call: a take being made now.
    fn today(&self) -> Date {
        self.now().local().date()
    }

    pub fn splat_view(&self, id: Uuid) -> Result<SplatView, ServiceError> {
        let sheet = self.sheet();
        let splat = sheet.splat(id)?;
        let gaps = sheet.gaps(Target::Splat(id))?;
        let date = self.default_on(splat.time.v.as_ref(), sheet.day(splat.day_id)?.date.v);
        let warnings = self.warning_texts(Target::Splat(id))?;

        Ok(SplatView {
            id,
            day_id: splat.day_id,
            label: splat.label(),
            room: splat.room.v.clone(),
            light: splat.light.v.clone(),
            time: splat.time.v.map(|t| t.to_string()),
            default_date: date.to_string(),
            fields: self.rows(Level::Splat, &splat.values, (&[], &gaps), date),
            incomplete: !gaps.is_empty(),
            warnings,
        })
    }

    /// The texts of the warnings `vfx` gives for a take or splat.
    fn warning_texts(&self, target: Target) -> Result<Vec<String>, ServiceError> {
        let keys = self.sheet().warnings(target)?;

        Ok(keys.iter().map(|k| self.text(k).to_string()).collect())
    }

    /// LF-51: what is open on the day, as texts.
    pub fn open_view(&self, day: Uuid) -> Result<OpenView, ServiceError> {
        Ok(OpenView {
            items: self.open_items(day)?,
        })
    }

    pub(crate) fn open_items(&self, day: Uuid) -> Result<Vec<OpenItem>, ServiceError> {
        let sheet = self.sheet();
        let mut items = Vec::new();

        for open in sheet.open(day)? {
            let (kind, id, place, kind_key) = match open.target {
                Target::Day(id) => (
                    EntityKind::Day,
                    id,
                    sheet.day(id)?.name.v.clone(),
                    OPEN_DAY_KEY,
                ),
                Target::Take(id) => (
                    EntityKind::Take,
                    id,
                    self.slate_text(&sheet.take(id)?.slate.v),
                    OPEN_TAKE_KEY,
                ),
                Target::Splat(id) => (
                    EntityKind::Splat,
                    id,
                    sheet.splat(id)?.label(),
                    OPEN_SPLAT_KEY,
                ),
            };
            // The slate twice in the day is a warning, not a value that is missing (Q3-03).
            let (warned, gaps): (Vec<&Gap>, Vec<&Gap>) = open
                .gaps
                .iter()
                .partition(|g| g.kind == GapKind::DuplicateSlate);
            items.push(OpenItem {
                kind,
                id,
                place,
                kind_text: self.text(kind_key).to_string(),
                missing: gaps.into_iter().map(|g| self.gap_text(g)).collect(),
                warnings: warned.into_iter().map(|g| self.gap_text(g)).collect(),
            });
        }

        Ok(items)
    }

    fn gap_text(&self, gap: &Gap) -> String {
        let field = gap
            .field
            .as_ref()
            .and_then(|id| self.sheet().template.field(id));

        match field {
            Some(f) => self.label_text(&f.label),
            None => self.text(GapKind::DUPLICATE_SLATE).to_string(),
        }
    }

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
            languages: self.language_options(),
        }
    }
}

/// A plain enum's name as stored: `m`, `ft` of a unit, `new_setup` of a level.
pub(super) fn stored_name(value: impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// A splat as the take's choice names it: "S1 · Küche", or "S1" without a room (QA Q2-05).
fn splat_name(splat: &Splat) -> String {
    let room = splat.room.v.trim();
    if room.is_empty() {
        return splat.label();
    }

    format!("{}{ROOM_SEPARATOR}{room}", splat.label())
}
