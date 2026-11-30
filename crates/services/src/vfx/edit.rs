//! Edits: each one changes the sheet through `vfx` and is saved before it returns.

use companion_vfx::{
    Date, EntityKind, FieldEdit, FieldId, Kind, LensEdit, Level, Reg, Settings, SplatEdit, Stamp,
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
/// Where `HH:MM` sits in `2026-12-03T21:30:00+01:00`.
const CLOCK_AT: std::ops::Range<usize> = 11..16;

/// A time from a page: full ISO 8601, `HH:MM` on the date and offset of `base`, or `now`.
fn stamp(text: &str, base: Stamp, now: Stamp) -> Result<Stamp, ServiceError> {
    if text == NOW {
        return Ok(now);
    }
    if text.len() != CLOCK_LEN {
        return Ok(text.parse::<Stamp>()?);
    }

    let whole = base.to_string();
    let (Some(head), Some(tail)) = (whole.get(..CLOCK_AT.start), whole.get(CLOCK_AT.end..)) else {
        return Err(VfxError::Time(text.to_string()).into());
    };

    Ok(format!("{head}{text}{tail}").parse::<Stamp>()?)
}

fn clock(text: &str) -> Result<Time, ServiceError> {
    text.parse::<Time>()
        .map_err(|_| VfxError::Time(text.to_string()).into())
}

impl Session {
    /// A new shooting day dated today.
    pub fn add_day(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_day(name, now)))
    }

    /// Name and date (`2026-12-03`) of a day.
    pub fn edit_day(&mut self, day: Uuid, name: &str, date: &str) -> Result<(), ServiceError> {
        let date: Date = date.parse().map_err(|_| VfxError::Time(date.to_string()))?;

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
            let time = stamp(time, sheet.take(take)?.time.v, now.stamp)?;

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

    /// The splat's time: ISO 8601 with offset, `HH:MM` today, or `now`.
    pub fn set_splat_time(&mut self, splat: Uuid, time: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            let edit = SplatEdit {
                time: Some(Some(stamp(time, now.stamp, now.stamp)?)),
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

    /// Deletes the entity; a day takes its takes and splats along.
    pub fn delete(&mut self, kind: EntityKind, id: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.remove(kind, id, now)?))
    }

    /// Sets a field value from the page's JSON; null or empty text clears it. A value of
    /// the wrong type for the field's kind is an error and changes nothing. A time field
    /// also takes `HH:MM` (today) and `now`.
    pub fn set_value(
        &mut self,
        kind: EntityKind,
        id: Uuid,
        field: &str,
        value: Value,
    ) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| {
            let is_time = sheet
                .template
                .field(&field)
                .is_some_and(|f| f.kind == Kind::Time);
            let value = match value.as_str() {
                Some(text) if is_time && !text.is_empty() => {
                    Value::String(stamp(text, now.stamp, now.stamp)?.to_string())
                }
                _ => value,
            };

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
        self.edit(|sheet, now| {
            if sheet.project.v != name {
                sheet.project = Reg::new(name.to_string(), now.mark);
            }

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

        self.edit(|sheet, now| {
            if sheet.settings.v != settings {
                sheet.settings = Reg::new(settings, now.mark);
            }

            Ok(())
        })
    }
}
