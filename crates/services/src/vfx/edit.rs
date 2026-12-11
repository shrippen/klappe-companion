//! Edits: each one changes the sheet through `klappe_datenblatt` and is saved before it returns.

use jiff::tz::Offset;
use klappe_datenblatt::{
    Added, Date, EntityKind, FieldEdit, FieldId, FilterEdit, Kind, LensEdit, Now, Reach, Reg,
    Settings, Sheet, ShotRef, Slate, SplatEdit, Stamp, Time, TrashKind, Value as CoreValue, Values,
    VfxError,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uuid::Uuid;

use super::klappe::SHOT_FIELD;
use super::parse;
use super::trash::trashed;
use crate::error::ServiceError;
use crate::session::Session;
use crate::trash::Removed;

/// Text length of `HH:MM`.
const CLOCK_LEN: usize = 5;
/// The text that means the moment of the call.
const NOW: &str = "now";
/// Digits of a year.
const YEAR_LEN: usize = 4;
/// ∞ as a page sends it for a distance.
const INFINITE: &str = "inf";

/// What `fill_followers` did: the takes it filled and the value it gave them, for `unfill`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Filled {
    pub takes: Vec<Uuid>,
    pub value: Option<Value>,
}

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

/// A page's value for a field; a time field also takes a time with its date and `now` (see `stamp`).
pub(super) fn time_value(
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
            let at = stamp(text, sheet.offset_of(kind, id, now.stamp)?, now.stamp)?;

            Ok(Value::String(at.to_string()))
        }
        _ => Ok(value.clone()),
    }
}

/// A page's value for a distance field: a number or `inf` the person entered becomes the
/// distance Klappe's rule makes of it, in the project's focus unit (LF-14, `typed_distance`):
/// `2.4` -> `{reach: 2.4, unit: m}`; `None` when the field holds that distance already, so
/// nothing is written. Any other value passes as it is.
fn distance_value(
    sheet: &Sheet,
    kind: EntityKind,
    id: Uuid,
    field: &FieldId,
    value: Value,
) -> Result<Option<Value>, ServiceError> {
    let Some(def) = sheet.template.field(field) else {
        return Ok(Some(value));
    };
    let reach = match (&value, def.kind == Kind::Distance) {
        (Value::Number(n), true) => Reach::Finite(n.as_f64().unwrap_or_default()),
        (Value::String(s), true) if s == INFINITE => Reach::Infinite,
        _ => return Ok(Some(value)),
    };
    let held = match sheet.read(def, values_of(sheet, kind, id)?) {
        Some(CoreValue::Distance(d)) => Some(*d),
        _ => None,
    };

    Ok(sheet
        .typed_distance(reach, held.as_ref())
        .map(|d| json!({"reach": value, "unit": d.unit})))
}

/// The values of a day, take, setup or splat.
fn values_of(sheet: &Sheet, kind: EntityKind, id: Uuid) -> Result<&Values, ServiceError> {
    Ok(match kind {
        EntityKind::Day => &sheet.day(id)?.values,
        EntityKind::Take => &sheet.take(id)?.values,
        EntityKind::Setup => &sheet.setup(id)?.values,
        EntityKind::Splat => &sheet.splat(id)?.values,
        EntityKind::Lens | EntityKind::Filter => return Err(VfxError::NoValues.into()),
    })
}

/// Writes the answers of a new setup into the take just made, each where `vfx` puts it.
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
        let (kind, owner) = sheet.answer_owner(take, &field)?;
        let value = time_value(sheet, kind, owner, &field, value, now)?;
        let Some(value) = distance_value(sheet, kind, owner, &field, value)? else {
            continue;
        };
        sheet.set_value(kind, owner, &field, &value, now)?;
    }

    Ok(())
}

/// The shot typed on the sheet, taken out of its answers: `{"shot": "12.9", "hdri": true}`.
fn split_shot(answers: &Value) -> Result<(Option<String>, Value), ServiceError> {
    let mut rest = answers.clone();
    let Some(map) = rest.as_object_mut() else {
        return Ok((None, rest));
    };
    let typed = match map.remove(SHOT_FIELD) {
        None => None,
        Some(Value::String(text)) => Some(text),
        Some(_) => return Err(ServiceError::BadEdit(SHOT_FIELD.to_string())),
    };

    Ok((typed, rest))
}

/// The shot of the new take's setup, in the same save as the take.
fn put_shot(
    sheet: &mut Sheet,
    take: Uuid,
    shot: Option<ShotRef>,
    now: Now,
) -> Result<(), ServiceError> {
    if shot.is_none() {
        return Ok(());
    }
    let record = sheet.take(take)?;
    let (day, slate) = (record.day_id, record.slate.v.clone());
    sheet.set_shot(day, &slate, shot, now)?;

    Ok(())
}

/// Whether an input was written: the same distance typed again is not (LF-14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Saved {
    Written,
    Same,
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

    /// LF-17: the splat the take belongs to; `None` is "no scan".
    pub fn set_take_splat(&mut self, take: Uuid, splat: Option<Uuid>) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.set_take_splat(take, splat, now)?))
    }

    /// LF-11: take + 1 with the carried values.
    pub fn next_take(&mut self, take: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.next_take(take, now)?))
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
        let (typed, answers) = split_shot(answers)?;
        let shot = self.new_shot(picture, setup, typed.as_deref());

        self.edit(|sheet, now| {
            let id = sheet.new_setup_in(take, picture, setup, now)?;
            put_answers(sheet, id, &answers, now)?;
            put_shot(sheet, id, shot, now)?;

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
        let (typed, answers) = split_shot(answers)?;
        let shot = self.new_shot(&slate.picture, &slate.setup, typed.as_deref());

        self.edit(|sheet, now| {
            let id = sheet.add_first_take(day, slate, now)?;
            put_answers(sheet, id, &answers, now)?;
            put_shot(sheet, id, shot, now)?;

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
            let offset = sheet.offset_of(EntityKind::Take, take, now.stamp)?;
            let time = stamp(time, offset, now.stamp)?;

            Ok(sheet.set_take_time(take, time, now)?)
        })
    }

    pub fn add_splat(&mut self, day: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_splat(day, now)?))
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
                    let offset = sheet.offset_of(EntityKind::Splat, splat, now.stamp)?;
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
    pub fn delete(&mut self, kind: &str, id: Uuid) -> Result<Option<Removed>, ServiceError> {
        let kind = parse::entity_kind(kind)?;
        self.edit(|sheet, now| Ok(sheet.remove(kind, id, now)?))?;

        Ok(trashed(kind).map(|kind| self.removed(kind, id.to_string())))
    }

    /// Sets a field value from the page's JSON; null or empty text clears it. A value of
    /// the wrong type for the field's kind is an error and changes nothing. A time field
    /// also takes a time with its date and `now` (see `stamp`).
    pub fn set_value(
        &mut self,
        kind: &str,
        id: Uuid,
        field: &str,
        value: Value,
    ) -> Result<Saved, ServiceError> {
        let kind = parse::entity_kind(kind)?;
        let field = FieldId::new(field);

        // The same distance again writes nothing, not even the file.
        let Some(value) = distance_value(self.sheet(), kind, id, &field, value)? else {
            return Ok(Saved::Same);
        };

        self.edit(|sheet, now| {
            let value = time_value(sheet, kind, id, &field, &value, now)?;

            Ok(sheet.set_value(kind, id, &field, &value, now)?)
        })?;

        Ok(Saved::Written)
    }

    /// The takes after `take` that still lack `field`: where a value filled in later could go
    /// too (QA Q3-05). Empty for a field that is not carried over.
    /// Nothing while `take` itself has no value: a field cleared again or a box unticked
    /// again offers nothing.
    pub fn gap_followers(&self, take: Uuid, field: &str) -> Result<Vec<Uuid>, ServiceError> {
        let sheet = self.sheet();
        let field = FieldId::new(field);
        let check = sheet
            .template
            .field(&field)
            .is_some_and(|f| f.kind == Kind::Check);
        match take_value(sheet, take, &field)? {
            None => return Ok(Vec::new()),
            Some(Value::Bool(false)) if check => return Ok(Vec::new()),
            Some(_) => {}
        }

        Ok(sheet.gap_followers(take, &field)?)
    }

    /// Copies the value of `field` on `take` into the takes `gap_followers` names, in one
    /// step.
    pub fn fill_followers(&mut self, take: Uuid, field: &str) -> Result<Filled, ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| {
            let Some(value) = take_value(sheet, take, &field)? else {
                return Ok(Filled {
                    takes: Vec::new(),
                    value: None,
                });
            };
            let takes = sheet.gap_followers(take, &field)?;
            for id in &takes {
                sheet.set_value(EntityKind::Take, *id, &field, &value, now)?;
            }

            Ok(Filled {
                takes,
                value: Some(value),
            })
        })
    }

    /// Takes a `fill_followers` back (QA Q4-06): empties `field` on the takes that still have
    /// the value it gave them; one changed since keeps what it has.
    pub fn unfill(&mut self, field: &str, filled: &Filled) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| {
            for id in &filled.takes {
                if take_value(sheet, *id, &field)? == filled.value {
                    sheet.set_value(EntityKind::Take, *id, &field, &Value::Null, now)?;
                }
            }

            Ok(())
        })
    }

    /// A lens with its details, saved in one step (QA Q2-06): `details` as for `patch_lens`
    /// (`focal_mm`, `optics`, `squeeze`), read before anything is made.
    pub fn make_lens(&mut self, name: &str, details: &Value) -> Result<Uuid, ServiceError> {
        let edit = parse::lens_edit(details)?;

        self.edit(|sheet, now| {
            let id = sheet.add_lens(name, now);
            sheet.edit_lens(id, edit, now)?;
            Ok(id)
        })
    }

    pub fn edit_lens(&mut self, lens: Uuid, edit: LensEdit) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.edit_lens(lens, edit, now)?))
    }

    /// A lens edit as JSON: `name`, `focal_mm`, `optics`, `squeeze`; see `parse`.
    pub fn patch_lens(&mut self, lens: Uuid, edit: &Value) -> Result<(), ServiceError> {
        self.edit_lens(lens, parse::lens_edit(edit)?)
    }

    pub fn add_filter(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_filter(name, now)?))
    }

    pub fn edit_filter(&mut self, filter: Uuid, edit: FilterEdit) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.edit_filter(filter, edit, now)?))
    }

    /// A filter edit as JSON: `name`, `strengths` (a list of texts); see `parse`.
    pub fn patch_filter(&mut self, filter: Uuid, edit: &Value) -> Result<(), ServiceError> {
        self.edit_filter(filter, parse::filter_edit(edit)?)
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
        let edit = parse::field_edit(edit, current)?;

        self.edit_field(field, edit)
    }

    /// `level` and `kind` by name, see `parse::level` and `parse::field_kind`.
    pub fn add_field(
        &mut self,
        level: &str,
        label: &str,
        kind: &str,
    ) -> Result<String, ServiceError> {
        let (level, kind) = (parse::level(level)?, parse::field_kind(kind)?);
        let id = self.edit(|sheet, now| Ok(sheet.add_field(level, label, kind, now)?))?;

        Ok(id.0)
    }

    pub fn edit_field(&mut self, field: &str, edit: FieldEdit) -> Result<(), ServiceError> {
        let field = FieldId::new(field);

        self.edit(|sheet, now| Ok(sheet.edit_field(&field, edit, now)?))
    }

    /// Moves a field one place up or down among the fields of its level.
    pub fn move_field(&mut self, field: &str, step: &str) -> Result<(), ServiceError> {
        let (field, step) = (FieldId::new(field), parse::step(step)?);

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

    /// The name of the project's first shooting day (`DT01`, `Tag 01`, …); it must end in a
    /// number, so the next days count on. A project setting: every device offers the same name,
    /// and days of one name are joined.
    pub fn set_first_day(&mut self, name: &str) -> Result<(), ServiceError> {
        let settings = Settings {
            first_day: name.trim().to_string(),
            ..self.sheet().settings.v.clone()
        };
        settings.validate()?;

        self.edit(|sheet, now| {
            if sheet.settings.v != settings {
                sheet.settings = Reg::new(settings, now.mark);
            }

            Ok(())
        })
    }

    /// LF-32: the span in hours and the daylight window as `HH:MM`; LF-14: the unit of new
    /// focus input, `m` or `ft`.
    pub fn set_settings(
        &mut self,
        scan_gap_h: f64,
        day_start: &str,
        day_end: &str,
        focus_unit: &str,
    ) -> Result<(), ServiceError> {
        let settings = Settings {
            scan_gap_h,
            day_start: clock(day_start)?,
            day_end: clock(day_end)?,
            focus_unit: parse::unit(focus_unit)?,
            first_day: self.sheet().settings.v.first_day.clone(),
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

/// The value of `field` on `take` as a page gives it; `None` while it has none.
fn take_value(sheet: &Sheet, take: Uuid, field: &FieldId) -> Result<Option<Value>, ServiceError> {
    let Some(def) = sheet.template.field(field) else {
        return Ok(None);
    };

    Ok(sheet
        .read(def, &sheet.take(take)?.values)
        .map(|v| v.to_json()))
}
