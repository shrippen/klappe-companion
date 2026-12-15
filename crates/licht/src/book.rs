//! What the module keeps: the setup being lit and the measurements of earlier ones.

use std::collections::BTreeMap;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::chain::LutInput;
use crate::frame::Screen;
use crate::look::Look;
use crate::wall::Wall;

/// The version of the document.
pub const SCHEMA: u32 = 1;
/// Closer to the wall than this, its colour and the person's shadow reach each other.
const MIN_DISTANCE_CM: u32 = 200;
const MAX_DISTANCE_CM: u32 = 10_000;

/// Whether the person stands too close to the wall.
pub fn too_near(cm: u32) -> bool {
    cm < MIN_DISTANCE_CM
}

/// What to look at before the shoot, by key; the catalogue names them.
pub const CHECKS: [&str; 7] = [
    "folds", "floor", "shadows", "kelvin", "separate", "shutter", "format",
];

/// What an edit can be refused for.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LightError {
    #[error("document of schema {0}, this app knows {SCHEMA}")]
    Newer(u32),
    #[error("no measurement {0}")]
    NoMeasurement(Uuid),
    #[error("no check {0:?}")]
    NoCheck(String),
    #[error("a distance of {0} cm")]
    Distance(u32),
    #[error("a measurement needs a name")]
    NoName,
    #[error("the view setting {0} is not possible")]
    Look(&'static str),
    #[error("no LUT {0}")]
    NoLut(Uuid),
}

/// A look LUT the person loaded: its file is the media file `<id>.cube`, its strip `<id>.ppm`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LutEntry {
    pub id: Uuid,
    pub name: String,
    pub input: LutInput,
    pub size: usize,
}

/// The setup being lit: what was entered for it so far.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Setup {
    /// The grey card at the person's place, on the scene's scale, and when it was measured.
    pub card: Option<Card>,
    /// From the person to the wall.
    pub distance_cm: Option<u32>,
    /// The checks done, by key.
    pub checks: Vec<String>,
    /// The person was asked for the checks, after a wall of this setup was kept.
    pub asked: bool,
}

impl Setup {
    /// Whether the person is to be asked for the checks once a wall is kept: one time, and not
    /// when all are done.
    pub fn asks(&self) -> bool {
        !self.asked && self.checks.len() < CHECKS.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Card {
    pub level: f64,
    pub at: Timestamp,
}

impl Card {
    /// The wall against the card, in stops.
    pub fn key(&self, wall: &Wall) -> f64 {
        wall.level - self.level
    }
}

/// A measurement kept: the wall as it was and the setup at that moment, with the checks answered
/// right after it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Measurement {
    pub id: Uuid,
    pub name: String,
    pub at: Timestamp,
    pub screen: Option<Screen>,
    /// Share of the wall within the tolerance, 0 to 1.
    pub even: f64,
    pub low: f64,
    pub high: f64,
    /// The wall against the card, in stops; none without a card.
    pub key: Option<f64>,
    pub distance_cm: Option<u32>,
    pub checks: Vec<String>,
    pub columns: usize,
    /// Per cell the stops from the middle, to a hundredth as the measuring page shows them; null:
    /// not wall.
    pub stops: Vec<Option<f64>>,
    /// The numbers may be better than the wall was (`Wall::unsure`).
    #[serde(default)]
    pub unsure: bool,
    /// The picture's file among the app's media.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    /// The picture shows the wall's colours beside the photo, with the numbers under it; before
    /// 15.12.2026 it was the photo alone.
    #[serde(default)]
    pub pair: bool,
}

/// A picture of the monitor kept as seen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Picture {
    pub id: Uuid,
    pub name: String,
    pub at: Timestamp,
    /// How its view was set, in the words of its line: they stay true when a LUT is removed or a
    /// view renamed.
    #[serde(default)]
    pub said: String,
    /// Its file among the app's media.
    pub file: String,
}

/// The module's document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Book {
    pub schema: u32,
    #[serde(default)]
    pub setup: Setup,
    /// The oldest first.
    #[serde(default)]
    pub measurements: Vec<Measurement>,
    /// The oldest first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pictures: Vec<Picture>,
    /// The settings of the analysis views by project, the nil id for "Kein Projekt" (owner,
    /// 15.12.2026); ones that cannot be read are the defaults, so the measurements are never set
    /// aside for them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    looks: BTreeMap<Uuid, KeptLook>,
    /// The look LUTs loaded, the oldest first.
    #[serde(default)]
    pub luts: Vec<LutEntry>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            setup: Setup::default(),
            measurements: Vec::new(),
            pictures: Vec::new(),
            looks: BTreeMap::new(),
            luts: Vec::new(),
        }
    }
}

/// A look in the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
struct KeptLook(#[serde(deserialize_with = "look_or_default")] Look);

/// A look as written, or the defaults for one this app cannot read or would refuse.
fn look_or_default<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<Look, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Written {
        Known(Look),
        Other(serde::de::IgnoredAny),
    }

    let look = match Written::deserialize(reader)? {
        Written::Known(look) => look.mended(),
        Written::Other(_) => return Ok(Look::default()),
    };

    Ok(if look.check().is_ok() {
        look
    } else {
        Look::default()
    })
}

/// Cells as the measuring page shows them, so a kept wall is coloured the same.
fn hundredth(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

impl Book {
    /// Refuses a document of a later app: writing it back would lose what this one cannot read.
    pub fn check(&self) -> Result<(), LightError> {
        if self.schema > SCHEMA {
            return Err(LightError::Newer(self.schema));
        }

        Ok(())
    }

    pub fn set_card(&mut self, level: f64, at: Timestamp) {
        self.setup.card = Some(Card { level, at });
    }

    /// The distance from the person to the wall; none takes it away.
    pub fn set_distance(&mut self, cm: Option<u32>) -> Result<(), LightError> {
        if let Some(cm) = cm.filter(|cm| *cm == 0 || *cm > MAX_DISTANCE_CM) {
            return Err(LightError::Distance(cm));
        }
        self.setup.distance_cm = cm;

        Ok(())
    }

    /// The checks are being asked.
    pub fn ask(&mut self) {
        self.setup.asked = true;
    }

    /// Ticks a check as `toggle` does, also for the wall just kept: asked after it, the answer is
    /// about it.
    pub fn toggle_kept(&mut self, check: &str) -> Result<(), LightError> {
        self.toggle(check)?;
        if let Some(last) = self.measurements.last_mut() {
            last.checks.clone_from(&self.setup.checks);
        }

        Ok(())
    }

    /// Ticks a check, or takes the tick away; the walls kept stay as they were.
    pub fn toggle(&mut self, check: &str) -> Result<(), LightError> {
        if !CHECKS.contains(&check) {
            return Err(LightError::NoCheck(check.to_string()));
        }
        let done = &mut self.setup.checks;
        match done.iter().position(|c| c == check) {
            Some(at) => {
                done.remove(at);
            }
            None => done.push(check.to_string()),
        }

        Ok(())
    }

    /// Starts the next setup: card, distance and checks are empty again.
    pub fn next_setup(&mut self) {
        self.setup = Setup::default();
    }

    /// Keeps the wall with the setup as it is now.
    pub fn keep(
        &mut self,
        id: Uuid,
        name: &str,
        at: Timestamp,
        wall: &Wall,
        picture: Option<String>,
    ) {
        self.measurements.push(Measurement {
            id,
            name: name.to_string(),
            at,
            screen: wall.screen,
            even: wall.even,
            low: wall.low,
            high: wall.high,
            key: self.setup.card.map(|c| c.key(wall)),
            distance_cm: self.setup.distance_cm,
            checks: self.setup.checks.clone(),
            columns: wall.columns,
            stops: wall.stops.iter().map(|s| s.map(hundredth)).collect(),
            unsure: wall.unsure,
            pair: picture.is_some(),
            picture,
        });
    }

    pub fn measurement(&self, id: Uuid) -> Result<&Measurement, LightError> {
        let found = self.measurements.iter().find(|m| m.id == id);

        found.ok_or(LightError::NoMeasurement(id))
    }

    /// Keeps a picture of the monitor.
    pub fn keep_picture(&mut self, picture: Picture) {
        self.pictures.push(picture);
    }

    pub fn picture(&self, id: Uuid) -> Result<&Picture, LightError> {
        let found = self.pictures.iter().find(|p| p.id == id);

        found.ok_or(LightError::NoMeasurement(id))
    }

    /// Names a measurement or a picture.
    pub fn rename(&mut self, id: Uuid, name: &str) -> Result<(), LightError> {
        let name = name.trim();
        if name.is_empty() {
            return Err(LightError::NoName);
        }
        let walls = self.measurements.iter_mut().map(|m| (m.id, &mut m.name));
        let pictures = self.pictures.iter_mut().map(|p| (p.id, &mut p.name));
        let (_, kept) = walls
            .chain(pictures)
            .find(|(kept, _)| *kept == id)
            .ok_or(LightError::NoMeasurement(id))?;
        *kept = name.to_string();

        Ok(())
    }

    /// The settings of the analysis views in `project`, the defaults until it has its own.
    pub fn look(&self, project: Option<Uuid>) -> Look {
        self.looks
            .get(&project.unwrap_or_default())
            .map(|kept| kept.0.clone())
            .unwrap_or_default()
    }

    /// Keeps the settings of the analysis views of `project`; a LUT they name must be loaded.
    pub fn set_look(&mut self, project: Option<Uuid>, look: Look) -> Result<(), LightError> {
        look.check()?;
        if let Some(id) = look.lut.filter(|id| !self.luts.iter().any(|l| l.id == *id)) {
            return Err(LightError::NoLut(id));
        }
        self.looks
            .insert(project.unwrap_or_default(), KeptLook(look));

        Ok(())
    }

    /// A project joined into `root` leaves it its settings, unless `root` has its own. False when
    /// there is nothing to do.
    pub fn join_looks(&mut self, root: impl Fn(Uuid) -> Uuid) -> bool {
        let joined: Vec<Uuid> = self
            .looks
            .keys()
            .copied()
            .filter(|id| root(*id) != *id)
            .collect();
        for id in &joined {
            if let Some(look) = self.looks.remove(id) {
                self.looks.entry(root(*id)).or_insert(look);
            }
        }

        !joined.is_empty()
    }

    /// Adds a loaded LUT; whoever loaded it shows it (Licht and the Sucher each have their choice).
    pub fn add_lut(&mut self, entry: LutEntry) {
        self.luts.push(entry);
    }

    /// Says which space a LUT expects.
    pub fn set_lut_input(&mut self, id: Uuid, input: LutInput) -> Result<(), LightError> {
        let entry = self
            .luts
            .iter_mut()
            .find(|l| l.id == id)
            .ok_or(LightError::NoLut(id))?;
        entry.input = input;

        Ok(())
    }

    /// Removes a LUT; the views show none if it was theirs.
    pub fn remove_lut(&mut self, id: Uuid) -> Result<LutEntry, LightError> {
        let at = self
            .luts
            .iter()
            .position(|l| l.id == id)
            .ok_or(LightError::NoLut(id))?;
        for look in self.looks.values_mut().map(|kept| &mut kept.0) {
            if look.lut == Some(id) {
                look.lut = None;
            }
        }

        Ok(self.luts.remove(at))
    }

    /// Takes a measurement or a picture out of the book; its file, none without one.
    pub fn remove(&mut self, id: Uuid) -> Result<Option<String>, LightError> {
        if let Some(at) = self.pictures.iter().position(|p| p.id == id) {
            return Ok(Some(self.pictures.remove(at).file));
        }
        let at = self.measurements.iter().position(|m| m.id == id);

        Ok(self
            .measurements
            .remove(at.ok_or(LightError::NoMeasurement(id))?)
            .picture)
    }
}

#[cfg(test)]
mod tests;
