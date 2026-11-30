//! Edits: each one changes the sheet through `vfx` and is saved before it returns.

use companion_vfx::{
    Date, EntityKind, FieldEdit, FieldId, Kind, LensEdit, Level, Settings, Sheet, SplatEdit, Stamp,
    Time, VfxError,
};
use serde_json::Value;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

/// Text length of `HH:MM`.
const CLOCK_LEN: usize = 5;
/// The text that means the moment of the call.
const NOW: &str = "now";
/// Digits of a year.
const YEAR_LEN: usize = 4;
const NOON_HOUR: i8 = 12;

/// Which day a time typed as `HH:MM` falls on, from the stamp it is typed beside.
#[derive(Debug, Clone, Copy)]
enum Anchor {
    /// The day of the base, or the one beside it that puts the time nearest to the base: a take
    /// at 00:10 corrected to `23:55` is the evening before, not 23 hours later.
    Nearest,
    /// The calendar date of the base, in its own offset: a field "Ende" = `01:10` of a take at
    /// 00:30 is 01:10 that night.
    SameDate,
}

/// A time from a page: full ISO 8601, `HH:MM` (seconds 00) beside `base` by `anchor`, or `now`.
fn stamp(text: &str, base: Stamp, now: Stamp, anchor: Anchor) -> Result<Stamp, ServiceError> {
    if text == NOW {
        return Ok(now);
    }
    if text.len() != CLOCK_LEN {
        return Ok(text.parse::<Stamp>()?);
    }

    let time: Time = text.parse().map_err(|_| VfxError::Time(text.to_string()))?;
    let date = base.local().date();
    let days = match anchor {
        Anchor::Nearest => vec![date.yesterday(), Ok(date), date.tomorrow()],
        Anchor::SameDate => vec![Ok(date)],
    };

    let mut nearest: Option<Stamp> = None;
    for day in days.into_iter().flatten() {
        let found = Stamp::at_clock(day, time, base.offset())?;
        let gap = |s: &Stamp| s.secs_since(&base).abs();
        nearest = match nearest {
            Some(best) if gap(&best) <= gap(&found) => Some(best),
            _ => Some(found),
        };
    }

    nearest.ok_or_else(|| VfxError::Time(text.to_string()).into())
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

/// Noon of the day's date: the base for a time typed as `HH:MM` when its entity has no time of
/// its own. In the offset the day's first take was made in (the clock may read another one by
/// now), else the offset of `now`.
fn on_date(sheet: &Sheet, day: Uuid, now: Stamp) -> Result<Stamp, ServiceError> {
    let offset = sheet.takes_of(day).next().map_or(now, |t| t.time).offset();
    let noon = Time::new(NOON_HOUR, 0, 0, 0).map_err(|_| VfxError::Time("noon".into()))?;

    Ok(Stamp::at_clock(sheet.day(day)?.date, noon, offset)?)
}

/// What a time typed as `HH:MM` into a field of this entity is read beside: the entity's own
/// time (a take, a splat that has one), so its calendar date counts; else the day's date.
fn date_base(sheet: &Sheet, kind: EntityKind, id: Uuid, now: Stamp) -> Result<Stamp, ServiceError> {
    let day = match kind {
        EntityKind::Take => return Ok(sheet.take(id)?.time),
        EntityKind::Splat => {
            let splat = sheet.splat(id)?;
            if let Some(own) = splat.time {
                return Ok(own);
            }
            splat.day_id
        }
        EntityKind::Setup => sheet.setup(id)?.day_id,
        EntityKind::Day => id,
        EntityKind::Lens => return Ok(now),
    };

    on_date(sheet, day, now)
}

/// A page's value for a field; a time field also takes `HH:MM` and `now` (see `stamp`).
fn time_value(
    sheet: &Sheet,
    kind: EntityKind,
    id: Uuid,
    field: &FieldId,
    value: &Value,
    now: Stamp,
) -> Result<Value, ServiceError> {
    let is_time = sheet
        .template
        .field(field)
        .is_some_and(|f| f.kind == Kind::Time);

    match value.as_str() {
        Some(text) if is_time && !text.is_empty() => {
            let base = date_base(sheet, kind, id, now)?;

            let at = stamp(text, base, now, Anchor::SameDate)?;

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
    now: Stamp,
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
    /// A new shooting day dated today.
    pub fn add_day(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_day(name, now)))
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
        let slate = companion_vfx::Slate {
            picture: picture.to_string(),
            setup: setup.to_string(),
            take,
        };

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

    /// LF-20 in one call: take 1 of setup `setup`, with the answers given on the sheet
    /// (an object of field id to value; a take field goes to the take, a field of the level
    /// Neue Einstellung to the setup's answers). Saved once; a bad answer makes no take.
    pub fn open_setup(
        &mut self,
        take: Uuid,
        setup: &str,
        answers: &Value,
    ) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            let id = sheet.new_setup(take, setup, now)?;
            put_answers(sheet, id, answers, now)?;

            Ok(id)
        })
    }

    /// The first take of a day, with its answers as `open_setup` takes them.
    pub fn open_first(
        &mut self,
        day: Uuid,
        picture: &str,
        setup: &str,
        answers: &Value,
    ) -> Result<Uuid, ServiceError> {
        let slate = companion_vfx::Slate {
            picture: picture.to_string(),
            setup: setup.to_string(),
            take: 1,
        };

        self.edit(|sheet, now| {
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
        let slate = companion_vfx::Slate {
            picture: picture.to_string(),
            setup: setup.to_string(),
            take: number,
        };

        self.edit(|sheet, now| Ok(sheet.set_slate(take, slate, now)?))
    }

    /// The take's time: ISO 8601 with offset, `HH:MM` on the take's date, or `now`.
    pub fn set_time(&mut self, take: Uuid, time: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            let time = stamp(time, sheet.take(take)?.time, now, Anchor::Nearest)?;

            Ok(sheet.set_take_time(take, time, now)?)
        })
    }

    pub fn add_splat(&mut self, day: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            let id = sheet.add_splat(day, now)?;
            let edit = SplatEdit {
                time: Some(Some(now)),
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

    /// The splat's time: ISO 8601 with offset, `HH:MM` on the splat's date, `now`, or empty
    /// for no time.
    pub fn set_splat_time(&mut self, splat: Uuid, time: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            // Empty clears the time.
            let time = match time.is_empty() {
                true => None,
                false => {
                    // Its own time, else its day: a correction stays near the first time.
                    let base = match sheet.splat(splat)?.time {
                        Some(own) => own,
                        None => date_base(sheet, EntityKind::Splat, splat, now)?,
                    };
                    Some(stamp(time, base, now, Anchor::Nearest)?)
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
                time: Some(Some(now)),
                ..SplatEdit::default()
            };

            Ok(sheet.edit_splat(splat, edit, now)?)
        })
    }

    /// Deletes the entity; a day takes its takes and splats along.
    pub fn delete(&mut self, kind: EntityKind, id: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, _| Ok(sheet.remove(kind, id)?))
    }

    /// Sets a field value from the page's JSON; null or empty text clears it. A value of
    /// the wrong type for the field's kind is an error and changes nothing. A time field
    /// also takes `HH:MM` (on the entity's date) and `now`.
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

    /// A user field only; a standard field is switched off by `edit_field`.
    pub fn remove_field(&mut self, field: &str) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| Ok(sheet.remove_field(&field, now)?))
    }

    pub fn set_project(&mut self, name: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, _| {
            sheet.project = name.to_string();

            Ok(())
        })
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

        self.edit(|sheet, _| {
            sheet.settings = settings;

            Ok(())
        })
    }
}
