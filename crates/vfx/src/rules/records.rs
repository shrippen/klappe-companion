//! Edits of days, takes, splats and the lens list.

use jiff::civil::Date;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Now, Reg};
use crate::model::{Day, Lens, LensSpec, Optics, Sheet, Splat};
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
    /// A new shooting day dated by `now`'s local date. Its id comes from the name, so the
    /// same day made on another device is the same day; a name already used gets the next
    /// free counter.
    pub fn add_day(&mut self, name: &str, now: Now) -> Uuid {
        let id = (0..)
            .map(|n| Day::make_id(name, n))
            .find(|id| !self.days.iter().any(|d| &d.id == id) && !self.gone.contains_key(id))
            .unwrap_or_default();
        let day = Day {
            id,
            born: now.mark,
            name: Reg::new(name.to_string(), now.mark),
            date: Reg::new(now.stamp.local().date(), now.mark),
            values: Values::new(),
        };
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

    /// Deletes the entity and lists it in `gone`, so no merge brings it back. A day takes
    /// its takes and splats along but stays in the list, shown only while a take or splat
    /// of another device is on it (`live_days`); its answers stay too. A lens is cleared
    /// from every value that used it; the answers of a setup cannot be deleted, only
    /// emptied.
    pub fn remove(&mut self, kind: EntityKind, id: Uuid, now: Now) -> Result<(), VfxError> {
        let at = now.mark;
        match kind {
            EntityKind::Day => {
                self.day(id)?;
                let children = self
                    .takes_of(id)
                    .map(|t| t.id)
                    .chain(self.splats_of(id).map(|s| s.id));
                let children: Vec<Uuid> = children.collect();
                self.gone.extend(children.iter().map(|c| (*c, at)));
                self.gone.insert(id, at);
                self.takes.retain(|t| t.day_id != id);
                self.splats.retain(|s| s.day_id != id);
            }
            EntityKind::Take => {
                self.take(id)?;
                self.gone.insert(id, at);
                self.takes.retain(|t| t.id != id);
            }
            EntityKind::Setup => {
                let setup = self.setup_mut(id)?;
                setup.values.clear_where(at, |_, _| true);
            }
            EntityKind::Splat => {
                self.splat(id)?;
                self.gone.insert(id, at);
                self.splats.retain(|s| s.id != id);
            }
            EntityKind::Lens => {
                self.lens(id)?;
                self.gone.insert(id, at);
                self.lenses.retain(|l| l.id != id);
                self.clear_values(at, |_, v| v == &Value::Lens(id));
            }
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
