//! A location's stills handed on, one by one or all as a ZIP (owner, 15.12.2026).

use std::path::PathBuf;

use klappe_sucher::{Still, SucherError};
use uuid::Uuid;

use super::picture_name;
use crate::error::ServiceError;
use crate::handout::Handout;
use crate::session::Session;

/// The time a still was taken, in its file's name: `2026-12-15 14.20.07`.
const TAKEN: &str = "%Y-%m-%d %H.%M.%S";

impl Session {
    /// The still's picture in the outbox, `<Projekt>_<Drehort>_<Name>_<50-mm>.jpg`.
    pub fn sucher_share(&self, id: Uuid) -> Result<PathBuf, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();
        let still = sheet
            .stills
            .iter()
            .find(|s| s.id == id)
            .ok_or(SucherError::NotFound(id))?;
        let place = places
            .iter()
            .find(|p| still.place_in(&ids) == Some(p.id.as_str()))
            .map(|p| p.name.as_str())
            .unwrap_or_default();

        self.hand_out(place, &self.still_handout(still))
    }

    /// The stills at a location, or with `None` those without one, as a ZIP in the outbox.
    pub fn sucher_share_place(&self, place: Option<&str>) -> Result<PathBuf, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();
        let name = places
            .iter()
            .find(|p| Some(p.id.as_str()) == place)
            .map_or(self.text("ui.sucher.no_place"), |p| &p.name);
        let pictures: Vec<Handout> = sheet
            .stills_at(place, &ids)
            .into_iter()
            .rev()
            .map(|still| self.still_handout(still))
            .collect();

        self.hand_out_all(name, &pictures)
    }

    /// Called by its name, or by when it was taken, and its focal length.
    fn still_handout(&self, still: &Still) -> Handout {
        let taken = still.taken.local().strftime(TAKEN).to_string();
        let name = Some(still.name.v.as_str()).filter(|n| !n.is_empty());

        Handout {
            media: picture_name(still.id),
            name: format!(
                "{} {}",
                name.unwrap_or(&taken),
                self.focal_text(still.focal_mm)
            ),
        }
    }
}
