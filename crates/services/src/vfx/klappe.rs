//! What the VFX data sheet reads from the linked Klappe project: the shots a take can belong
//! to (E-23), from the copy on the device.

use klappe_datenblatt::{ShotRef, Slate};
use serde::Serialize;
use uuid::Uuid;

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

/// Picture and setup as the slate stores them (`12a`, `04` → `12A`, `4`), so they match the
/// plan's numbers; as typed while they are no slate yet.
pub(super) fn as_stored(picture: &str, setup: &str) -> (String, String) {
    match Slate::from_input(picture, setup, 1) {
        Ok(slate) => (slate.picture, slate.setup),
        Err(_) => (picture.trim().to_string(), setup.trim().to_string()),
    }
}

/// The id of the shot row, and the key of a typed shot among the answers of a new setup.
pub(super) const SHOT_FIELD: &str = "shot";

impl Session {
    /// Sets the shot of the take's setup, for all its takes: the number of a shot of the
    /// scene keeps that shot's id, other text stays free text, empty clears it.
    pub fn set_shot(&mut self, take: Uuid, text: &str) -> Result<(), ServiceError> {
        let record = self.sheet().take(take)?;
        let (day, slate) = (record.day_id, record.slate.v.clone());
        let shot = self.shot_named(&slate.picture, text);

        self.edit(|sheet, now| Ok(sheet.set_shot(day, &slate, shot, now)?))
    }

    /// The shots of scene `picture`. None when the copy cannot be read: recording never
    /// waits for Klappe (the reason goes to the log).
    pub(super) fn scene_shots(&self, picture: &str) -> Vec<ShotChoice> {
        let all = match self.shot_choices() {
            Ok(all) => all,
            Err(e) => {
                eprintln!("shots of the Klappe copy unreadable: {e}");
                return Vec::new();
            }
        };

        all.into_iter().filter(|s| s.scene == picture).collect()
    }

    /// The shot a new setup starts with: the one typed, else the planned `<picture>.<setup>`.
    pub(super) fn new_shot(
        &self,
        picture: &str,
        setup: &str,
        typed: Option<&str>,
    ) -> Option<ShotRef> {
        let (picture, setup) = as_stored(picture, setup);
        let (picture, setup) = (picture.as_str(), setup.as_str());
        if let Some(text) = typed {
            return self.shot_named(picture, text);
        }

        self.planned_shot(picture, setup)
    }

    /// The shot proposed for a setup, as stored names (`planned_in`).
    pub(super) fn planned_shot(&self, picture: &str, setup: &str) -> Option<ShotRef> {
        planned_in(&self.scene_shots(picture), picture, setup)
    }

    /// The shot `text` names in scene `picture`: `12.2` of the plan keeps its id, other text
    /// is free; empty is none.
    fn shot_named(&self, picture: &str, text: &str) -> Option<ShotRef> {
        let text = text.trim();
        if text.is_empty() {
            return None;
        }
        let known = self
            .scene_shots(picture)
            .into_iter()
            .find(|s| s.number == text);

        Some(ShotRef {
            id: known.map(|s| s.id),
            number: text.to_string(),
        })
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

/// The shot proposed for a setup among the scene's `shots`: `<picture>.<setup>` if the plan has
/// it (LF-73). One rule for what the sheet shows and what a new setup saves.
pub(super) fn planned_in(shots: &[ShotChoice], picture: &str, setup: &str) -> Option<ShotRef> {
    let proposed = format!("{picture}.{setup}");

    shots
        .iter()
        .find(|s| s.number == proposed)
        .map(|s| ShotRef {
            id: Some(s.id.clone()),
            number: s.number.clone(),
        })
}
