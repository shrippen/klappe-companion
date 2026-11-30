//! Edits: each one changes the sheet through `vfx` and is saved before it returns.

use companion_vfx::{Entity, Kind, VfxError};
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::{patch, EntityKind, StampField};
use crate::error::ServiceError;
use crate::session::Session;

impl Session {
    /// A new shooting day dated today.
    pub fn add_day(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            let day = companion_vfx::Day::new(name, now.local().date(), now);
            let id = day.id;
            sheet.days.push(day);

            Ok(id)
        })
    }

    /// A new run on the day; name and room are filled in later by `patch`.
    pub fn add_run(&mut self, day: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            sheet.day(day)?;
            let run = companion_vfx::Run::new(day, "", "", now);
            let id = run.id;
            sheet.runs.push(run);

            Ok(id)
        })
    }

    pub fn add_setup(&mut self, run: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.new_setup(run, now)?))
    }

    /// A blank take: the first of a setup, or the one after its highest number.
    pub fn add_take(&mut self, setup: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.add_take(setup, now)?))
    }

    pub fn add_lens(&mut self, name: &str) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| {
            let lens = companion_vfx::Lens::new(name, now);
            let id = lens.id;
            sheet.lenses.push(lens);

            Ok(id)
        })
    }

    /// LF-03: take n+1 from the given take.
    pub fn next_take(&mut self, take: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.next_take(take, now)?))
    }

    pub fn duplicate_setup(&mut self, setup: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.duplicate_setup(setup, now)?))
    }

    pub fn duplicate_run(&mut self, run: Uuid) -> Result<Uuid, ServiceError> {
        self.edit(|sheet, now| Ok(sheet.duplicate_run(run, now)?))
    }

    pub fn apply_lens(&mut self, setup: Uuid, lens: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.apply_lens(setup, lens, now)?))
    }

    /// Deletes the entity with everything below it.
    pub fn delete(&mut self, kind: EntityKind, id: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            let result = match kind {
                EntityKind::Day => sheet.remove(Kind::Day, id),
                EntityKind::Run => sheet.remove(Kind::Run, id),
                EntityKind::Setup => sheet.remove(Kind::Setup, id),
                EntityKind::Take => sheet.remove(Kind::Take, id),
                EntityKind::Lens => sheet.remove_lens(id, now),
            };

            Ok(result?)
        })
    }

    /// The "jetzt" buttons (LF-20, LF-25): sets a time of the run to the clock.
    pub fn stamp_now(&mut self, run: Uuid, field: StampField) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            let id = run;
            let run = sheet
                .runs
                .iter_mut()
                .find(|r| r.id == id)
                .ok_or(VfxError::NotFound { kind: "run", id })?;
            match field {
                StampField::ScanTime => run.scan.time = Some(now),
                StampField::HdriTime => run.hdri.time = Some(now),
            }
            run.changed = now;

            Ok(())
        })
    }

    pub fn set_project(&mut self, name: &str) -> Result<(), ServiceError> {
        self.edit(|sheet, _| {
            sheet.project = name.to_string();

            Ok(())
        })
    }

    /// Merges `fields` (a JSON object, e.g. `{"scan_gap_h": 3}`) into the settings; the
    /// rules of `patch` apply.
    pub fn patch_settings(&mut self, fields: Value) -> Result<(), ServiceError> {
        self.edit(|sheet, now| {
            sheet.settings = patch::apply(&sheet.settings, &fields, now)?;

            Ok(())
        })
    }

    /// Merges `fields` (a JSON object, see `patch`) into the entity.
    pub fn patch(&mut self, kind: EntityKind, id: Uuid, fields: Value) -> Result<(), ServiceError> {
        self.edit(|sheet, now| match kind {
            EntityKind::Day => patch_in(&mut sheet.days, "day", id, &fields, now),
            EntityKind::Run => patch_in(&mut sheet.runs, "run", id, &fields, now),
            EntityKind::Setup => patch_in(&mut sheet.setups, "setup", id, &fields, now),
            EntityKind::Take => patch_in(&mut sheet.takes, "take", id, &fields, now),
            EntityKind::Lens => patch_in(&mut sheet.lenses, "lens", id, &fields, now),
        })
    }
}

fn patch_in<T: Entity + Serialize + DeserializeOwned>(
    list: &mut [T],
    kind: &'static str,
    id: Uuid,
    fields: &Value,
    now: companion_vfx::Stamp,
) -> Result<(), ServiceError> {
    let slot = list
        .iter_mut()
        .find(|e| e.id() == id)
        .ok_or(VfxError::NotFound { kind, id })?;
    *slot = patch::apply(slot, fields, now)?;

    Ok(())
}
