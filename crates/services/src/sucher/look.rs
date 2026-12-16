//! What the Sucher shows over its picture: the frame lines and the look LUT, its own choice apart
//! from Licht's (owner, 15.12.2026), kept on this device, per project
//! (`einstellungen-sucher-<project id>.yaml`). The LUTs are the project's, one list for both.

use std::collections::BTreeMap;

use klappe_datenblatt::Mark;
use serde::{Deserialize, Serialize};
use serde_norway::Value;
use uuid::Uuid;

use super::foot::FootFields;
use super::lenses::FinderLenses;
use crate::error::ServiceError;
use crate::project_file::{known_schema, ProjectFile};
use crate::session::Session;

const FRAME_RATIO: f64 = 2.39;

/// The keys are those of Licht's look, so both pages use the same switches.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinderLook {
    pub frame_on: bool,
    pub frame_ratio: f64,
    /// The LUT chosen, and whether it is shown.
    pub lut: Option<Uuid>,
    pub lut_on: bool,
    /// The picture is cropped to the screen's edge; otherwise the whole sensor shows.
    pub fill: bool,
}

impl Default for FinderLook {
    fn default() -> Self {
        Self {
            frame_on: true,
            frame_ratio: FRAME_RATIO,
            lut: None,
            lut_on: false,
            fill: false,
        }
    }
}

const SCHEMA: u32 = 1;

/// How the Sucher is set in one project (owner, 15.12.2026).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct FinderPrefs {
    pub(super) schema: u32,
    /// What the line under a still shows.
    pub(super) foot: FootFields,
    pub(super) look: FinderLook,
    pub(super) lenses: FinderLenses,
}

impl Default for FinderPrefs {
    fn default() -> Self {
        Self {
            schema: SCHEMA,
            foot: FootFields::default(),
            look: FinderLook::default(),
            lenses: FinderLenses::default(),
        }
    }
}

impl ProjectFile for FinderPrefs {
    const PREFIX: &'static str = "einstellungen-sucher-";

    fn from_doc(doc: Value) -> Result<Self, ServiceError> {
        known_schema(&doc, "einstellungen-sucher", SCHEMA)?;

        Ok(serde_norway::from_value(doc)?)
    }

    /// Settings carry no marks: they stay on this device.
    fn high(&self) -> Mark {
        Mark::ZERO
    }

    /// The older project keeps its own; without any it takes those of the one joined into it.
    fn joined(self, other: Self) -> Self {
        if self == Self::default() {
            return other;
        }

        self
    }
}

impl Session {
    /// The open project's settings, the defaults until it has its own.
    pub(super) fn finder_prefs(&self) -> FinderPrefs {
        self.current()
            .map(|id| self.file_or_default(id))
            .unwrap_or_default()
    }

    pub(super) fn save_finder(&mut self, set: FinderPrefs) -> Result<(), ServiceError> {
        let project = self.current().ok_or(ServiceError::NoProject)?;

        self.put_file(project, set)
    }

    /// The open project gets the Sucher's settings of `from`, its camera format too.
    /// `luts`: the copies of its LUTs by their old ids.
    pub(crate) fn copy_finder(
        &mut self,
        from: Uuid,
        luts: &BTreeMap<Uuid, Uuid>,
    ) -> Result<(), ServiceError> {
        let mut set: FinderPrefs = self.file_or_default(from);
        set.look.lut = set.look.lut.and_then(|id| luts.get(&id).copied());
        self.save_finder(set)?;
        let format = self
            .project_file::<klappe_sucher::Sheet>(from)?
            .project_format();

        self.sucher_set_format(&format.name, format.width_mm, format.height_mm)
    }

    pub fn sucher_look(&self) -> FinderLook {
        let look = self.finder_prefs().look;

        FinderLook {
            // Taken out of the project meanwhile, also by another device.
            lut: look.lut.filter(|id| self.lut_entry(*id).is_some()),
            ..look
        }
    }

    /// Keeps the look given as JSON; a ratio that is no frame is refused.
    pub fn sucher_set_look(&mut self, json: &str) -> Result<(), ServiceError> {
        let look: FinderLook = serde_json::from_str(json)?;
        if !look.frame_ratio.is_finite() || look.frame_ratio <= 0.0 {
            return Err(ServiceError::Unknown {
                what: "frame ratio",
                name: look.frame_ratio.to_string(),
            });
        }

        self.save_finder(FinderPrefs {
            look,
            ..self.finder_prefs()
        })
    }
}
