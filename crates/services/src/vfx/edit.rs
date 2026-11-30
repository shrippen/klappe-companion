//! Edits: each one changes the sheet through `vfx` and is saved before it returns.

use companion_vfx::{
    Added, Date, EntityKind, FieldEdit, FieldId, FilterEdit, Kind, LensEdit, Level, Now, Reg,
    Settings, Sheet, Slate, SplatEdit, Stamp, Step, Time, TrashKind, VfxError,
};
use jiff::tz::Offset;
use serde_json::Value;
use uuid::Uuid;

use super::trash::{trashed, Removed};
use crate::error::ServiceError;
use crate::session::Session;

/// Text length of `HH:MM`.
const CLOCK_LEN: usize = 5;
/// The text that means the moment of the call.
const NOW: &str = "now";
/// Digits of a year.
const YEAR_LEN: usize = 4;

/// A time from a page, always with its date: `now`, full ISO 8601 with offset, or
/// `2026-12-03 21:30` / `03.12.2026 21:30` read in `offset`. A bare `21:30` is an error: nothing
/// is guessed about the day.
fn stamp(text: &str, offset: Offset, now: Stamp) -> Result<Stamp, ServiceError> {
    let bad = || VfxError::Time(text.to_string());
    if text == NOW {
        return Ok(now);
    }
    if text.contains('T') {
        return Ok(text.parse::<Stamp>()?);
    }

    let (date, clock) = text.trim().split_once(' ').ok_or_else(bad)?;
    let time: Time = match clock.len() == CLOCK_LEN {
        true => clock.parse().map_err(|_| bad())?,
        false => return Err(bad().into()),
    };

    Ok(Stamp::at_clock(day_date(date)?, time, offset)?)
}

/// A date as `2026-12-03` or in the German form `3.12.2026`.
fn day_date(text: &str) -> Result<Date, ServiceError> {
    let text = text.trim();
    let iso = match text.split('.').collect::<Vec<_>>().as_slice() {
        [day, month, year] if year.len() == YEAR_LEN => format!("{year}-{month:0>2}-{day:0>2}"),
        _ => text.to_string(),
    };

    iso.parse()
        .map_err(|_| VfxError::Time(text.to_string()).into())
}

fn clock(text: &str) -> Result<Time, ServiceError> {
    text.parse::<Time>()
        .map_err(|_| VfxError::Time(text.to_string()).into())
}

/// The offset the times of a day are read in: the one its first take was made in (the clock may
/// read another one by now), else the offset of `now`.
fn day_offset(sheet: &Sheet, day: Uuid, now: Stamp) -> Offset {
    sheet
        .takes_of(day)
        .next()
        .map_or(now, |t| t.time.v)
        .offset()
}

/// The offset a time typed for this entity is read in: that of its shooting day.
fn entity_offset(
    sheet: &Sheet,
    kind: EntityKind,
    id: Uuid,
    now: Stamp,
) -> Result<Offset, ServiceError> {
    let day = match kind {
        EntityKind::Take => sheet.take(id)?.day_id,
        EntityKind::Splat => sheet.splat(id)?.day_id,
        EntityKind::Setup => sheet.setup(id)?.day_id,
        EntityKind::Day => id,
        EntityKind::Lens | EntityKind::Filter => return Ok(now.offset()),
    };

    Ok(day_offset(sheet, day, now))
}

/// A page's value for a field; a time field also takes a time with its date and `now` (see `stamp`).
fn time_value(
    sheet: &Sheet,
    kind: EntityKind,
    id: Uuid,
    field: &FieldId,
    value: &Value,
    now: Now,
) -> Result<Value, ServiceError> {
    let is_time = sheet
        .template
        .field(field)
        .is_some_and(|f| f.kind == Kind::Time);

    match value.as_str() {
        Some(text) if is_time && !text.is_empty() => {
            let at = stamp(text, entity_offset(sheet, kind, id, now.stamp)?, now.stamp)?;

            Ok(Value::String(at.to_string()))
        }
        _ => Ok(value.clone()),
    }
}

/// Writes the answers of a new setup into the take just made: a take field to the take, a
/// field of the level Neue Einstellung to the setup's answers.
fn put_answers(
    sheet: &mut Sheet,
    take: Uuid,
    answers: &Value,
    now: Now,
) -> Result<(), ServiceError> {
    let Some(answers) = answers.as_object() else {
        return Ok(());
    };

    for (name, value) in answers {
        let field = FieldId::new(name);
        let level = sheet
            .template
            .field(&field)
            .map(|f| f.level)
            .ok_or_else(|| VfxError::UnknownField(name.clone()))?;
        let (kind, owner) = match level {
            Level::Take => (EntityKind::Take, take),
            Level::NewSetup => {
                let setup = sheet.answers_of(sheet.take(take)?);
                (EntityKind::Setup, setup.map_or(take, |s| s.id))
            }
            _ => return Err(ServiceError::BadEdit(name.clone())),
        };
        let value = time_value(sheet, kind, owner, &field, value, now)?;
        sheet.set_value(kind, owner, &field, &value, now)?;
    }

    Ok(())
}

impl Session {
    /// A new shooting day dated today, now the day used last; or the day that already has
    /// the name (LF-04), which is not opened.
    pub fn add_day(&mut self, name: &str) -> Result<Added, ServiceError> {
        let added = self.edit(|sheet, now| Ok(sheet.add_day(name, now)?))?;
        let Some(project) = self.current().filter(|_| added.is_new()) else {
            return Ok(added);
        };
        self.note_use(project, Some(added.id()));

        Ok(added)
    }

    /// Name and date (`2026-12-03` or `3.12.2026`) of a day.
    pub fn edit_day(&mut self, day: Uuid, name: &str, date: &str) -> Result<(), ServiceError> {
        let date = day_date(date)?;

        self.edit(|sheet, now| Ok(sheet.edit_day(day, name, date, now)?))
    }

    /// A blank take with the given slate.
    pub fn add_take(
        &mut self,
        day: Uuid,
        picture: &str,
        setup: &str,
        take: u32,
    ) -> Result<Uuid, ServiceError> {
        let slate = Slate::from_input(picture, setup, take)?;

        self.edit(|sheet, now| Ok(sheet.add_take(day, slate, now)?))
    }

    /// LF-11: take + 1 with the carried values.
    pub fn next_take(&mut self, take: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.next_take(take, now)?))
    }

    /// LF-20: take 1 of the setup `setup`. The answers go in by `set_value` on the
    /// `setup_id` of the new take's view.
    pub fn new_setup(&mut self, take: Uuid, setup: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.new_setup(take, setup, now)?))
    }

    /// LF-20 in one call: take 1 of setup `setup` in `picture` (the sheet's, typed; a new scene
    /// when it differs from the take's), with the answers given on the sheet
    /// (an object of field id to value; a take field goes to the take, a field of the level
    /// Neue Einstellung to the setup's answers). Saved once; a bad answer makes no take.
    pub fn open_setup(
        &mut self,
        take: Uuid,
        picture: &str,
        setup: &str,
        answers: &Value,
    ) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            let id = sheet.new_setup_in(take, picture, setup, now)?;
            put_answers(sheet, id, answers, now)?;

            Ok(id)
        })
    }

    /// The first take of a day, with its answers as `open_setup` takes them; refused when the
    /// day already has takes.
    pub fn open_first(
        &mut self,
        day: Uuid,
        picture: &str,
        setup: &str,
        answers: &Value,
    ) -> Result<Uuid, ServiceError> {
        let slate = Slate::from_input(picture, setup, 1)?;

        self.edit(|sheet, now| {
            // The first take only: a later one is a new setup or the next take.
            if sheet.takes_of(day).next().is_some() {
                return Err(ServiceError::BadEdit("the day has takes".into()));
            }
            let id = sheet.add_take(day, slate, now)?;
            put_answers(sheet, id, answers, now)?;

            Ok(id)
        })
    }

    pub fn set_slate(
        &mut self,
        take: Uuid,
        picture: &str,
        setup: &str,
        number: u32,
    ) -> Result<(), ServiceError> {
        let slate = Slate::from_input(picture, setup, number)?;

        self.edit(|sheet, now| Ok(sheet.set_slate(take, slate, now)?))
    }

    /// The take's time, with its date: see `stamp`.
    pub fn set_time(&mut self, take: Uuid, time: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            let time = stamp(
                time,
                entity_offset(sheet, EntityKind::Take, take, now.stamp)?,
                now.stamp,
            )?;

            Ok(sheet.set_take_time(take, time, now)?)
        })
    }

    pub fn add_splat(&mut self, day: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            let id = sheet.add_splat(day, now)?;
            let edit = SplatEdit {
                time: Some(Some(now.stamp)),
                ..SplatEdit::default()
            };
            sheet.edit_splat(id, edit, now)?;

            Ok(id)
        })
    }

    pub fn set_splat_room(&mut self, splat: Uuid, room: &str) -> Result<(), ServiceError> {
        let edit = SplatEdit {
            room: Some(room.to_string()),
            ..SplatEdit::default()
        };

        self.edit(|sheet, now| Ok(sheet.edit_splat(splat, edit, now)?))
    }

    pub fn set_splat_light(&mut self, splat: Uuid, light: &str) -> Result<(), ServiceError> {
        let edit = SplatEdit {
            light: Some(light.to_string()),
            ..SplatEdit::default()
        };

        self.edit(|sheet, now| Ok(sheet.edit_splat(splat, edit, now)?))
    }

    /// The splat's time, with its date (see `stamp`), or empty for no time.
    pub fn set_splat_time(&mut self, splat: Uuid, time: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            // Empty clears the time.
            let time = match time.is_empty() {
                true => None,
                false => {
                    let offset = entity_offset(sheet, EntityKind::Splat, splat, now.stamp)?;
                    Some(stamp(time, offset, now.stamp)?)
                }
            };
            let edit = SplatEdit {
                time: Some(time),
                ..SplatEdit::default()
            };

            Ok(sheet.edit_splat(splat, edit, now)?)
        })
    }

    /// The "jetzt" button (LF-30).
    pub fn splat_now(&mut self, splat: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            let edit = SplatEdit {
                time: Some(Some(now.stamp)),
                ..SplatEdit::default()
            };

            Ok(sheet.edit_splat(splat, edit, now)?)
        })
    }

    /// Deletes the entity; a day takes its takes and splats along. What went to the trash,
    /// for "Rückgängig"; nothing for the answers of a setup, which are only emptied.
    pub fn delete(&mut self, kind: EntityKind, id: Uuid) -> Result<Option<Removed>, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.remove(kind, id, now)?))?;

        Ok(trashed(kind).map(|kind| self.removed(kind, id.to_string())))
    }

    /// Sets a field value from the page's JSON; null or empty text clears it. A value of
    /// the wrong type for the field's kind is an error and changes nothing. A time field
    /// also takes a time with its date and `now` (see `stamp`).
    pub fn set_value(
        &mut self,
        kind: EntityKind,
        id: Uuid,
        field: &str,
        value: Value,
    ) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| {
            let value = time_value(sheet, kind, id, &field, &value, now)?;

            Ok(sheet.set_value(kind, id, &field, &value, now)?)
        })
    }

    pub fn add_lens(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_lens(name, now)))
    }

    pub fn edit_lens(&mut self, lens: Uuid, edit: LensEdit) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.edit_lens(lens, edit, now)?))
    }

    /// A lens edit as JSON: `name`, `focal_mm`, `optics`, `squeeze`; see `parse`.
    pub fn patch_lens(&mut self, lens: Uuid, edit: &Value) -> Result<(), ServiceError> {
        self.edit_lens(lens, super::parse::lens_edit(edit)?)
    }

    pub fn add_filter(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_filter(name, now)?))
    }

    pub fn edit_filter(&mut self, filter: Uuid, edit: FilterEdit) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.edit_filter(filter, edit, now)?))
    }

    /// A filter edit as JSON: `name`, `strengths` (a list of texts); see `parse`.
    pub fn patch_filter(&mut self, filter: Uuid, edit: &Value) -> Result<(), ServiceError> {
        self.edit_filter(filter, super::parse::filter_edit(edit)?)
    }

    /// A field edit as JSON: `label`, `kind`, `unit`, `choices`, `enabled`, `required`,
    /// `carry`, `condition`, `export_key`, `order`.
    pub fn patch_field(&mut self, field: &str, edit: &Value) -> Result<(), ServiceError> {
        let id = FieldId::new(field);
        let current = self
            .sheet()
            .template
            .field(&id)
            .ok_or_else(|| VfxError::UnknownField(field.to_string()))?;
        let edit = super::parse::field_edit(edit, current)?;

        self.edit_field(field, edit)
    }

    pub fn add_field(
        &mut self,
        level: Level,
        label: &str,
        kind: Kind,
    ) -> Result<String, ServiceError> {
        let id = self.edit(|sheet, now| Ok(sheet.add_field(level, label, kind, now)?))?;

        Ok(id.0)
    }

    pub fn edit_field(&mut self, field: &str, edit: FieldEdit) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| Ok(sheet.edit_field(&field, edit, now)?))
    }

    /// Moves a field one place up or down among the fields of its level.
    pub fn move_field(&mut self, field: &str, step: Step) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| Ok(sheet.move_field(&field, step, now)?))
    }

    /// A user field only; a standard field is switched off by `edit_field`.
    pub fn remove_field(&mut self, field: &str) -> Result<Removed, ServiceError> {
        let id = FieldId::new(field);
        self.edit(|sheet, now| Ok(sheet.remove_field(&id, now)?))?;

        Ok(self.removed(TrashKind::Field, field.to_string()))
    }

    pub fn set_project(&mut self, name: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.rename(name, now)?))
    }

    /// LF-32: the span in hours and the daylight window as `HH:MM`.
    pub fn set_settings(
        &mut self,
        scan_gap_h: f64,
        day_start: &str,
        day_end: &str,
    ) -> Result<(), ServiceError> {
        let settings = Settings {
            scan_gap_h,
            day_start: clock(day_start)?,
            day_end: clock(day_end)?,
        };
        settings.validate()?;

        self.edit(|sheet, now| {
            if sheet.settings.v != settings {
                sheet.settings = Reg::new(settings, now.mark);
            }

            Ok(())
        })
    }
}
