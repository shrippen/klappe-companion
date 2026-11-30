//! Edits of days, takes, splats and the lens list.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Now, Reg};
use crate::model::{Day, Deletable, Deleted, Entity, Lens, LensSpec, Optics, Sheet, Splat};
use crate::stamp::Stamp;
use crate::template::{FieldId, Values};
use crate::value::Value;

/// Which list of the sheet an id belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Day,
    Take,
    /// The answers of a new setup.
    Setup,
    Splat,
    Lens,
}

/// Changes to a splat; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct SplatEdit {
    pub room: Option<String>,
    pub light: Option<String>,
    pub time: Option<Option<Stamp>>,
}

/// Changes to a lens; `None` leaves a part as it is.
#[derive(Debug, Clone, Default)]
pub struct LensEdit {
    pub name: Option<String>,
    pub focal_mm: Option<Option<f64>>,
    pub optics: Option<Optics>,
    pub squeeze: Option<Option<f64>>,
}

/// Marks the entry with this id (deleted or not) as restored.
fn undelete<T: Deletable>(
    list: &mut [T],
    kind: &'static str,
    id: Uuid,
    back: Deleted,
) -> Result<(), VfxError> {
    let entry = list.iter_mut().find(|e| e.id() == id);
    *entry.ok_or(VfxError::NotFound { kind, id })?.deleted_reg() = back;

    Ok(())
}

impl Sheet {
    /// A new shooting day dated by `now`'s local date. Its id is random: a day of the same
    /// name made on another device is another day (LF-05).
    pub fn add_day(&mut self, name: &str, now: Now) -> Uuid {
        let day = Day {
            id: Uuid::new_v4(),
            born: now.mark,
            name: Reg::new(name.to_string(), now.mark),
            date: Reg::new(now.stamp.local().date(), now.mark),
            values: Values::new(),
            deleted: Reg::zero(None),
        };
        let id = day.id;
        self.days.push(day);

        id
    }

    /// Changes what differs from the stored name and date.
    pub fn edit_day(&mut self, id: Uuid, name: &str, date: Date, now: Now) -> Result<(), VfxError> {
        let day = self.day_mut(id)?;
        if day.name.v != name {
            day.name = Reg::new(name.to_string(), now.mark);
        }
        if day.date.v != date {
            day.date = Reg::new(date, now.mark);
        }

        Ok(())
    }

    pub fn set_take_time(&mut self, id: Uuid, time: Stamp, now: Now) -> Result<(), VfxError> {
        let take = self.take_mut(id)?;
        take.time = Reg::new(time, now.mark);

        Ok(())
    }

    /// A new splat, numbered after the highest of the day (S1, S2, ...). Two devices may
    /// give the same number; that is warned about, never changed (LF-30).
    pub fn add_splat(&mut self, day_id: Uuid, now: Now) -> Result<Uuid, VfxError> {
        self.day(day_id)?;
        let number = self.splats_of(day_id).map(|s| s.number).max().unwrap_or(0) + 1;
        let splat = Splat {
            id: Uuid::new_v4(),
            born: now.mark,
            day_id,
            number,
            room: Reg::new(String::new(), now.mark),
            light: Reg::new(String::new(), now.mark),
            time: Reg::new(None, now.mark),
            values: Values::new(),
            deleted: Reg::zero(None),
        };
        let id = splat.id;
        self.splats.push(splat);

        Ok(id)
    }

    pub fn edit_splat(&mut self, id: Uuid, edit: SplatEdit, now: Now) -> Result<(), VfxError> {
        let splat = self.splat_mut(id)?;
        if let Some(room) = edit.room {
            splat.room = Reg::new(room, now.mark);
        }
        if let Some(light) = edit.light {
            splat.light = Reg::new(light, now.mark);
        }
        if let Some(time) = edit.time {
            splat.time = Reg::new(time, now.mark);
        }

        Ok(())
    }

    pub fn add_lens(&mut self, name: &str, now: Now) -> Uuid {
        let spec = LensSpec {
            name: name.to_string(),
            focal_mm: None,
            optics: Optics::Spherical,
            squeeze: None,
        };
        let lens = Lens {
            id: Uuid::new_v4(),
            born: now.mark,
            spec: Reg::new(spec, now.mark),
            deleted: Reg::zero(None),
        };
        let id = lens.id;
        self.lenses.push(lens);

        id
    }

    pub fn edit_lens(&mut self, id: Uuid, edit: LensEdit, now: Now) -> Result<(), VfxError> {
        let lens = self.lens_mut(id)?;
        let mut spec = lens.spec.v.clone();
        if let Some(name) = edit.name {
            spec.name = name;
        }
        if let Some(focal) = edit.focal_mm {
            spec.focal_mm = focal;
        }
        if let Some(optics) = edit.optics {
            spec.optics = optics;
        }
        if let Some(squeeze) = edit.squeeze {
            spec.squeeze = squeeze;
        }
        lens.spec = Reg::new(spec, now.mark);

        Ok(())
    }

    /// Deletes the entity: it is marked deleted, hidden, nothing is removed (LF-63). A day
    /// takes its takes and splats along with the same mark and stays shown while an entry of
    /// it that nobody here deleted is on it (`live_days`). A lens keeps the values that name
    /// it, they read as empty. The answers of a setup cannot be deleted, only emptied.
    pub fn remove(&mut self, kind: EntityKind, id: Uuid, now: Now) -> Result<(), VfxError> {
        let gone = Reg::new(Some(now.mark), now.mark);
        match kind {
            EntityKind::Day => {
                self.day(id)?;
                self.takes
                    .iter_mut()
                    .filter(|t| t.day_id == id && !t.is_deleted())
                    .for_each(|t| t.deleted = gone.clone());
                self.splats
                    .iter_mut()
                    .filter(|s| s.day_id == id && !s.is_deleted())
                    .for_each(|s| s.deleted = gone.clone());
                self.day_mut(id)?.deleted = gone;
            }
            EntityKind::Take => self.take_mut(id)?.deleted = gone,
            EntityKind::Splat => self.splat_mut(id)?.deleted = gone,
            EntityKind::Lens => self.lens_mut(id)?.deleted = gone,
            EntityKind::Setup => self
                .setup_mut(id)?
                .values
                .clear_where(now.mark, |_, _| true),
        }

        Ok(())
    }

    /// Takes a deleted entity back. A day brings back the takes and splats that were deleted
    /// with it. A change with a mark: against a deletion on another device the later one wins.
    pub fn restore(&mut self, kind: EntityKind, id: Uuid, now: Now) -> Result<(), VfxError> {
        let back = Reg::new(None, now.mark);
        match kind {
            EntityKind::Day => {
                let day = self.days.iter_mut().find(|d| d.id == id);
                let day = day.ok_or(VfxError::NotFound { kind: "day", id })?;
                let deleted = day.deleted.v;
                day.deleted = back.clone();
                let with_day = |mark: Option<Mark>| mark.is_some() && mark == deleted;
                self.takes
                    .iter_mut()
                    .filter(|t| t.day_id == id && with_day(t.deleted.v))
                    .for_each(|t| t.deleted = back.clone());
                self.splats
                    .iter_mut()
                    .filter(|s| s.day_id == id && with_day(s.deleted.v))
                    .for_each(|s| s.deleted = back.clone());
            }
            EntityKind::Take => undelete(&mut self.takes, "take", id, back)?,
            EntityKind::Splat => undelete(&mut self.splats, "splat", id, back)?,
            EntityKind::Lens => undelete(&mut self.lenses, "lens", id, back)?,
            EntityKind::Setup => return Err(VfxError::NoValues),
        }

        Ok(())
    }

    /// Clears every value of every entity for which `drop(field, value)` holds.
    pub(crate) fn clear_values(&mut self, at: Mark, drop: impl Fn(&FieldId, &Value) -> bool) {
        self.each_values(|values| values.clear_where(at, &drop));
    }

    /// Runs `change` on the values of every day, take, setup and splat.
    pub(crate) fn each_values(&mut self, mut change: impl FnMut(&mut Values)) {
        for day in &mut self.days {
            change(&mut day.values);
        }
        for take in &mut self.takes {
            change(&mut take.values);
        }
        for setup in &mut self.setups {
            change(&mut setup.values);
        }
        for splat in &mut self.splats {
            change(&mut splat.values);
        }
    }
}
