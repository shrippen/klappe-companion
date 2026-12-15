//! What the Sucher shows over its picture: the frame lines and the look LUT, its own choice apart
//! from Licht's (owner, 15.12.2026), kept per project on this device (`prefs.yaml`). The LUTs loaded are one
//! list for both.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::foot::FootFields;
use super::lenses::FinderLenses;
use crate::error::ServiceError;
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

/// How the Sucher is set in one project.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct FinderPrefs {
    /// What the line under a still shows.
    pub(super) foot: FootFields,
    pub(super) look: FinderLook,
    pub(super) lenses: FinderLenses,
}

impl Session {
    /// The open project's settings, the defaults until it has its own.
    pub(super) fn finder_prefs(&self) -> FinderPrefs {
        self.current()
            .and_then(|id| self.prefs().finders.get(&id).cloned())
            .unwrap_or_default()
    }

    pub(super) fn save_finder(&mut self, set: FinderPrefs) -> Result<(), ServiceError> {
        let project = self.current().ok_or(ServiceError::NoProject)?;
        let mut next = self.prefs().clone();
        next.finders.insert(project, set);

        self.save_prefs(next)
    }

    /// The open project gets the Sucher's settings of `from`, its camera format too.
    pub(crate) fn copy_finder(&mut self, from: Uuid) -> Result<(), ServiceError> {
        if let Some(set) = self.prefs().finders.get(&from).cloned() {
            self.save_finder(set)?;
        }
        let format = self.sucher_sheet_of(from)?.project_format();

        self.sucher_set_format(&format.name, format.width_mm, format.height_mm)
    }

    pub fn sucher_look(&self) -> FinderLook {
        self.finder_prefs().look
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
