//! What the Sucher shows over its picture: the frame lines and the look LUT, its own choice apart
//! from Licht's (owner, 15.12.2026), kept per project on this device (`sucher.yaml`). The LUTs are the
//! project's, one list for both.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::foot::FootFields;
use super::lenses::FinderLenses;
use crate::error::ServiceError;
use crate::memo::{self, Memo};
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

/// How the Sucher is set, by project (owner, 15.12.2026).
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Finders {
    projects: BTreeMap<Uuid, FinderPrefs>,
}

impl Memo for Finders {
    const DOC: &'static str = "sucher";
}

impl Session {
    /// The open project's settings, the defaults until it has its own.
    pub(super) fn finder_prefs(&self) -> FinderPrefs {
        self.current()
            .and_then(|id| self.finders().projects.remove(&id))
            .unwrap_or_default()
    }

    pub(super) fn save_finder(&mut self, set: FinderPrefs) -> Result<(), ServiceError> {
        let project = self.current().ok_or(ServiceError::NoProject)?;
        let mut next = self.finders();
        next.projects.insert(project, set);

        memo::write(self.store(), &next)
    }

    fn finders(&self) -> Finders {
        memo::read_or_default(self.store())
    }

    pub(crate) fn forget_finders(&self, ids: &[Uuid]) -> Result<(), ServiceError> {
        let mut next = self.finders();
        next.projects.retain(|id, _| !ids.contains(id));

        memo::write(self.store(), &next)
    }

    /// The older project keeps its own settings; without any it takes those of the one joined into
    /// it. A failed write is logged: they are only settings.
    pub(crate) fn join_finders(&self, root: impl Fn(Uuid) -> Uuid) {
        let mut next = self.finders();
        let joined: Vec<Uuid> = next.projects.keys().copied().collect();
        let joined: Vec<Uuid> = joined.into_iter().filter(|id| root(*id) != *id).collect();
        if joined.is_empty() {
            return;
        }

        for id in joined {
            if let Some(set) = next.projects.remove(&id) {
                next.projects.entry(root(id)).or_insert(set);
            }
        }
        if let Err(e) = memo::write(self.store(), &next) {
            eprintln!("{}.yaml not written: {e}", Finders::DOC);
        }
    }

    /// The open project gets the Sucher's settings of `from`, its camera format too.
    /// `luts`: the copies of its LUTs by their old ids.
    pub(crate) fn copy_finder(
        &mut self,
        from: Uuid,
        luts: &BTreeMap<Uuid, Uuid>,
    ) -> Result<(), ServiceError> {
        if let Some(mut set) = self.finders().projects.remove(&from) {
            set.look.lut = set.look.lut.and_then(|id| luts.get(&id).copied());
            self.save_finder(set)?;
        }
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
