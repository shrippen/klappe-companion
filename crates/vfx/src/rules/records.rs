//! Edits of days, takes, splats and the lens list.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Lens, Optics, Sheet, Splat};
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

impl Sheet {
    /// A new shooting day dated by `now`'s local date.
    pub fn add_day(&mut self, name: &str, now: Stamp) -> Uuid {
        let day = Day {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            name: name.to_string(),
            date: now.local().date(),
            values: Values::new(),
        };
        let id = day.id;
        self.days.push(day);

        id
    }

    pub fn edit_day(
        &mut self,
        id: Uuid,
        name: &str,
        date: Date,
        now: Stamp,
    ) -> Result<(), VfxError> {
        let day = self.day_mut(id)?;
        day.name = name.to_string();
        day.date = date;
        day.changed = now;

        Ok(())
    }

    pub fn set_take_time(&mut self, id: Uuid, time: Stamp, now: Stamp) -> Result<(), VfxError> {
        let take = self.take_mut(id)?;
        take.time = time;
        take.changed = now;

        Ok(())
    }

    /// A new splat, numbered after the highest of the day (S1, S2, ...).
    pub fn add_splat(&mut self, day_id: Uuid, now: Stamp) -> Result<Uuid, VfxError> {
        self.day(day_id)?;
        let number = self.splats_of(day_id).map(|s| s.number).max().unwrap_or(0) + 1;
        let splat = Splat {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            day_id,
            number,
            room: String::new(),
            light: String::new(),
            time: None,
            values: Values::new(),
        };
        let id = splat.id;
        self.splats.push(splat);

        Ok(id)
    }

    pub fn edit_splat(&mut self, id: Uuid, edit: SplatEdit, now: Stamp) -> Result<(), VfxError> {
        let splat = self.splat_mut(id)?;
        if let Some(room) = edit.room {
            splat.room = room;
        }
        if let Some(light) = edit.light {
            splat.light = light;
        }
        if let Some(time) = edit.time {
            splat.time = time;
        }
        splat.changed = now;

        Ok(())
    }

    pub fn add_lens(&mut self, name: &str, now: Stamp) -> Uuid {
        let lens = Lens {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            name: name.to_string(),
            focal_mm: None,
            optics: Optics::Spherical,
            squeeze: None,
        };
        let id = lens.id;
        self.lenses.push(lens);

        id
    }

    pub fn edit_lens(&mut self, id: Uuid, edit: LensEdit, now: Stamp) -> Result<(), VfxError> {
        let lens = self.lens_mut(id)?;
        if let Some(name) = edit.name {
            lens.name = name;
        }
        if let Some(focal) = edit.focal_mm {
            lens.focal_mm = focal;
        }
        if let Some(optics) = edit.optics {
            lens.optics = optics;
        }
        if let Some(squeeze) = edit.squeeze {
            lens.squeeze = squeeze;
        }
        lens.changed = now;

        Ok(())
    }

    /// Deletes the entity; a day takes its takes, splats and answers along, a lens is
    /// cleared from every value that used it.
    pub fn remove(&mut self, kind: EntityKind, id: Uuid) -> Result<(), VfxError> {
        match kind {
            EntityKind::Day => {
                self.day(id)?;
                self.days.retain(|d| d.id != id);
                self.takes.retain(|t| t.day_id != id);
                self.splats.retain(|s| s.day_id != id);
                self.setups.retain(|s| s.day_id != id);
            }
            EntityKind::Take => {
                self.take(id)?;
                self.takes.retain(|t| t.id != id);
            }
            EntityKind::Setup => {
                self.setup(id)?;
                self.setups.retain(|s| s.id != id);
            }
            EntityKind::Splat => {
                self.splat(id)?;
                self.splats.retain(|s| s.id != id);
            }
            EntityKind::Lens => {
                self.lens(id)?;
                self.lenses.retain(|l| l.id != id);
                self.clear_values(|_, v| v == &Value::Lens(id));
            }
        }

        Ok(())
    }

    /// Drops every value of every entity for which `drop(field, value)` holds.
    pub(crate) fn clear_values(&mut self, drop: impl Fn(&FieldId, &Value) -> bool) {
        let lists = [
            self.days
                .iter_mut()
                .map(|e| &mut e.values)
                .collect::<Vec<_>>(),
            self.takes.iter_mut().map(|e| &mut e.values).collect(),
            self.setups.iter_mut().map(|e| &mut e.values).collect(),
            self.splats.iter_mut().map(|e| &mut e.values).collect(),
        ];
        for values in lists.into_iter().flatten() {
            values.retain(|k, v| !drop(k, v));
        }
    }
}
