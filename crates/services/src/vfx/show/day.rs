//! The views of a shooting day: takes, splats and the open points.

use klappe_datenblatt::{
    default_date, Date, EntityKind, FieldId, Gap, GapKind, Kind, Level, Splat, Stamp, Target,
    Values, VfxError,
};
use serde_json::Value;
use uuid::Uuid;

use super::super::days::open_count;
use super::super::edit::time_value;
use super::super::klappe::{as_stored, planned_in, SHOT_FIELD};
use super::super::names::{OPEN_DAY_KEY, OPEN_SPLAT_KEY, OPEN_TAKE_KEY};
use super::super::views::{
    DayItem, DayView, FieldRow, NewSetupView, OpenItem, OpenView, OptionView, SplatRow, SplatView,
    SuggestionView, TakeRow, TakeView,
};
use super::{NO_SPLAT_KEY, SHOT_LABEL_KEY, SPLAT_LABEL_KEY};
use crate::error::ServiceError;
use crate::session::Session;

/// The setup number offered for the first take of a day.
const FIRST_SETUP: &str = "1";
/// Between a splat's number and its room: "S1 · Küche".
const ROOM_SEPARATOR: &str = " · ";
/// The id of the splat row.
const SPLAT_FIELD: &str = "splat";

impl Session {
    pub fn day_list(&self) -> Vec<DayItem> {
        let record = self.close_record();

        self.sheet()
            .live_days()
            .into_iter()
            .map(|d| DayItem {
                id: d.id,
                name: d.name.v.clone(),
                date: d.date.v.to_string(),
                close: self.close_of(&record, self.sheet(), d.id),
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
                time_text: self.when(&take.time.v.to_string()),
                incomplete: incomplete(Target::Take(take.id))?,
                changes: self.take_changes(take.id)?.text,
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
        let open_count = open_count(sheet, day)?;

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
            close: self.day_close(day)?,
            contents: self.day_contents(day)?,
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
        let before = sheet.previous_take(id)?;
        let next = at.and_then(|i| order.get(i + 1)).copied();
        let last = order.last().copied().filter(|l| *l != id);

        let mut fields = self.rows(Level::Take, &take.values, (&changed, &gaps), take_date);
        self.mark_carried(take, before, &mut fields);

        Ok(TakeView {
            id,
            day_id: take.day_id,
            slate: self.slate_view(&take.slate.v),
            time: take.time.v.to_string(),
            time_text: self.when(&take.time.v.to_string()),
            previous: before.map(|t| t.id),
            like: self.like_text(take, before),
            next,
            last,
            setup_id: answers.map(|s| s.id),
            fields,
            setup_fields: self.rows(Level::NewSetup, setup_values, (&[], &gaps), day_date),
            shot: self.shot_row(&take.slate.v.picture, &take.slate.v.setup, Some(id))?,
            splat: self.splat_row(id)?,
            incomplete: !gaps.is_empty(),
            changed_count: self.take_changes(id)?.count,
            changed_by: self.take_who(take),
            media: self.media_views(id)?,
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

    /// The row of a field of the new-setup sheet as the sheet shows it with `value`, which is
    /// not saved: read as `set_value` reads it (`now` is the moment of the call), so the row
    /// carries what the session adds to a value (the clock of a time, the names of filters).
    /// `day` is the shooting day the sheet is for; its first take sets the offset of a time.
    pub fn setup_row(
        &self,
        day: Uuid,
        field: &str,
        value: &Value,
    ) -> Result<FieldRow, ServiceError> {
        let sheet = self.sheet();
        let id = FieldId::new(field);
        let def = sheet
            .template
            .field(&id)
            .ok_or_else(|| VfxError::UnknownField(field.to_string()))?;
        let now = self.next_now();
        let value = time_value(sheet, EntityKind::Day, day, &id, value, now)?;
        let mut values = Values::new();
        values.set(id, def.parse(&value)?, now.mark);

        Ok(self.row(def, &values, (&[], &[]), self.today()))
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
        // A take shows what is stored; only a setup not yet made shows the proposal.
        let value = match take {
            Some(take) => {
                let answers = self.sheet().answers_of(self.sheet().take(take)?);
                answers
                    .and_then(|a| a.shot.v.as_ref())
                    .map(|s| s.number.clone())
            }
            None => planned_in(&shots, &picture, &setup).map(|s| s.number),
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
            carried: false,
            pair: None,
        }))
    }

    /// The name to offer for a new day of the project shown (QA Q1-03): the newest day's name
    /// counted on (`DT05` gives `DT06`), the project's first day name while there is none.
    pub fn day_proposal(&self) -> String {
        self.sheet().propose_day()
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
            carried: false,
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
            room_suggestions: self.location_names(),
            light: splat.light.v.clone(),
            time: splat.time.v.map(|t| t.to_string()),
            default_date: date.to_string(),
            fields: self.rows(Level::Splat, &splat.values, (&[], &gaps), date),
            incomplete: !gaps.is_empty(),
            changed_by: self.splat_who(splat),
            media: self.media_views(id)?,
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
}

/// A splat as the take's choice names it: "S1 · Küche", or "S1" without a room (QA Q2-05).
pub(super) fn splat_name(splat: &Splat) -> String {
    let room = splat.room.v.trim();
    if room.is_empty() {
        return splat.label();
    }

    format!("{}{ROOM_SEPARATOR}{room}", splat.label())
}
