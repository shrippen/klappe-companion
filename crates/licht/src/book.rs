//! What the module keeps: the setup being lit and the measurements of earlier ones.

use std::collections::{BTreeMap, BTreeSet};

use jiff::Timestamp;
use klappe_unterwegs::Mark;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::frame::Screen;
use crate::look::Look;
use crate::wall::Wall;

mod checks;
pub use checks::{standard_checks, Check, CHECKS};

/// The version of the document.
pub const SCHEMA: u32 = 1;
/// Closer to the wall than this, its colour and the person's shadow reach each other.
const MIN_DISTANCE_CM: u32 = 200;
const MAX_DISTANCE_CM: u32 = 10_000;

/// Whether the person stands too close to the wall.
pub fn too_near(cm: u32) -> bool {
    cm < MIN_DISTANCE_CM
}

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
    /// The whole list as it was then, the standard one too: that may change later.
    pub check_list: Vec<Check>,
    pub columns: usize,
    /// Per cell the stops from the middle, to a hundredth as the measuring page shows them; null:
    /// not wall.
    pub stops: Vec<Option<f64>>,
    /// The numbers may be better than the wall was (`Wall::unsure`).
    #[serde(default)]
    pub unsure: bool,
    /// The picture's file among the app's media: the photo beside the wall's colours, with the
    /// numbers under them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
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

/// What was taken out of the lists: the trash still has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kept {
    Wall(Box<Measurement>),
    Picture(Picture),
}

impl Kept {
    pub fn id(&self) -> Uuid {
        match self {
            Kept::Wall(wall) => wall.id,
            Kept::Picture(picture) => picture.id,
        }
    }

    pub fn name(&self) -> &str {
        match self {
            Kept::Wall(wall) => &wall.name,
            Kept::Picture(picture) => &picture.name,
        }
    }

    /// Its picture's file among the app's media.
    pub fn file(&self) -> Option<&str> {
        match self {
            Kept::Wall(wall) => wall.picture.as_deref(),
            Kept::Picture(picture) => Some(&picture.file),
        }
    }
}

/// An entry of the trash, with the mark of its deletion.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Gone {
    pub deleted: Mark,
    pub what: Kept,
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
    /// The deleted measurements and pictures, until their files go.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gone: Vec<Gone>,
    /// The settings of the analysis views by project, the nil id for "Kein Projekt" (owner,
    /// 15.12.2026); ones that cannot be read are the defaults, so the measurements are never set
    /// aside for them.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    looks: BTreeMap<Uuid, KeptLook>,
    /// The checks of the projects that changed them, the nil id for "Kein Projekt".
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    check_lists: BTreeMap<Uuid, Vec<Check>>,
}

impl Default for Book {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            setup: Setup::default(),
            measurements: Vec::new(),
            pictures: Vec::new(),
            gone: Vec::new(),
            looks: BTreeMap::new(),
            check_lists: BTreeMap::new(),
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
        Written::Known(look) => look,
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

    /// Starts the next setup: card, distance and checks are empty again.
    pub fn next_setup(&mut self) {
        self.setup = Setup::default();
    }

    /// Keeps the wall with the setup as it is now, and the checks of `project`.
    pub fn keep(
        &mut self,
        project: Option<Uuid>,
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
            check_list: self.checks(project),
            columns: wall.columns,
            stops: wall.stops.iter().map(|s| s.map(hundredth)).collect(),
            unsure: wall.unsure,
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

    /// Keeps the settings of the analysis views of `project`.
    pub fn set_look(&mut self, project: Option<Uuid>, look: Look) -> Result<(), LightError> {
        look.check()?;
        self.looks
            .insert(project.unwrap_or_default(), KeptLook(look));

        Ok(())
    }

    /// Forgets what is set in these projects.
    pub fn forget_projects(&mut self, ids: &[Uuid]) {
        self.looks.retain(|id, _| !ids.contains(id));
        self.check_lists.retain(|id, _| !ids.contains(id));
    }

    /// A project joined into `root` leaves it its settings, unless `root` has its own. False when
    /// there is nothing to do.
    pub fn join_looks(&mut self, root: impl Fn(Uuid) -> Uuid) -> bool {
        let joined: BTreeSet<Uuid> = self
            .looks
            .keys()
            .chain(self.check_lists.keys())
            .copied()
            .filter(|id| root(*id) != *id)
            .collect();
        for id in &joined {
            if let Some(look) = self.looks.remove(id) {
                self.looks.entry(root(*id)).or_insert(look);
            }
            if let Some(list) = self.check_lists.remove(id) {
                self.check_lists.entry(root(*id)).or_insert(list);
            }
        }

        !joined.is_empty()
    }

    /// Moves a measurement or a picture to the trash.
    pub fn remove(&mut self, id: Uuid, mark: Mark) -> Result<(), LightError> {
        let what = if let Some(at) = self.pictures.iter().position(|p| p.id == id) {
            Kept::Picture(self.pictures.remove(at))
        } else {
            let at = self.measurements.iter().position(|m| m.id == id);
            let at = at.ok_or(LightError::NoMeasurement(id))?;
            Kept::Wall(Box::new(self.measurements.remove(at)))
        };
        self.gone.push(Gone {
            deleted: mark,
            what,
        });

        Ok(())
    }

    /// Takes a measurement or a picture back, to where it was among the others.
    pub fn restore(&mut self, id: Uuid) -> Result<(), LightError> {
        let at = self.gone.iter().position(|g| g.what.id() == id);
        match self
            .gone
            .remove(at.ok_or(LightError::NoMeasurement(id))?)
            .what
        {
            Kept::Wall(wall) => {
                let at = self.measurements.partition_point(|m| m.at <= wall.at);
                self.measurements.insert(at, *wall);
            }
            Kept::Picture(picture) => {
                let at = self.pictures.partition_point(|p| p.at <= picture.at);
                self.pictures.insert(at, picture);
            }
        }

        Ok(())
    }

    /// Forgets the deleted entry whose file is gone for good.
    pub fn forget(&mut self, file: &str) {
        self.gone.retain(|g| g.what.file() != Some(file));
    }
}

#[cfg(test)]
mod tests;
