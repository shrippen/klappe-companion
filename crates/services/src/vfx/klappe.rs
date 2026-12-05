//! What the VFX data sheet reads from the linked Klappe project: the shots a take can belong
//! to (E-23), from the copy on the device.

use serde::Serialize;

use crate::error::ServiceError;
use crate::session::Session;

/// A shot of the Klappe project, as the choice of a take's shot shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ShotChoice {
    /// Klappe's id of the shot, stable through renumbering.
    pub id: String,
    /// As on the slate: `12.3`.
    pub number: String,
    /// The short name beside the number; empty for none.
    pub name: String,
    /// The scene's number: `12`.
    pub scene: String,
}

impl Session {
    /// The shots of the Klappe project linked to the project shown, scene by scene and in
    /// cut order; none without a link or before the first fetch.
    pub fn shot_choices(&self) -> Result<Vec<ShotChoice>, ServiceError> {
        let Some(link) = self.klappe_link()? else {
            return Ok(Vec::new());
        };
        let Some(loaded) = self.klappe(link.project)? else {
            return Ok(Vec::new());
        };

        let mut choices = Vec::new();
        for scene in &loaded.project.scenes {
            let shots = scene.plans.iter().flat_map(|plan| &plan.shots);
            choices.extend(shots.map(|shot| ShotChoice {
                id: shot.id.clone(),
                number: shot.number.clone(),
                name: shot.short_name.clone(),
                scene: scene.number.clone(),
            }));
        }

        Ok(choices)
    }
}

/// The link of the project shown, as the page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct KlappeView {
    /// The Klappe project's folder on the account; empty without a link.
    pub folder: String,
    /// How many shots its copy offers; 0 before the first sync.
    pub shots: usize,
}

impl Session {
    /// The link of the project shown and what its copy holds.
    pub fn klappe_view(&self) -> Result<KlappeView, ServiceError> {
        let Some(link) = self.klappe_link()? else {
            return Ok(KlappeView::default());
        };

        Ok(KlappeView {
            folder: link.folder,
            shots: self.shot_choices()?.len(),
        })
    }
}
