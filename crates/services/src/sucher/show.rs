//! What the Sucher's pages show: the stills of a location, the counts and the format.

use std::collections::BTreeMap;

use klappe_sucher::{presets, Format};
use serde::Serialize;
use uuid::Uuid;

use super::klappe::PlaceView;
use super::picture_name;
use crate::error::ServiceError;
use crate::session::Session;

/// The key of the stills without a location in `sucher_counts`.
const NO_PLACE: &str = "";

/// A still as the list shows it.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StillView {
    pub id: Uuid,
    pub name: String,
    pub note: String,
    /// The location's id, empty for none.
    pub place: String,
    pub place_name: String,
    /// Where the picture is on this device; empty while it is not.
    pub file: String,
    pub time: String,
    /// `50 mm`.
    pub focal: String,
    pub format: String,
}

/// The project's camera format as the page shows it.
pub type FormatView = Format;

impl Session {
    /// The living stills at a location, or with `None` those without one, newest first.
    pub fn sucher_stills(&self, place: Option<&str>) -> Result<Vec<StillView>, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();

        sheet
            .stills_at(place, &ids)
            .into_iter()
            .map(|still| {
                let file = self.store().media_path(&picture_name(still.id))?;
                let at = still.place_in(&ids);

                Ok(StillView {
                    id: still.id,
                    name: still.name.v.clone(),
                    note: still.note.v.clone(),
                    place: at.map(str::to_string).unwrap_or_default(),
                    place_name: at.map(|id| name_of(&places, id)).unwrap_or_default(),
                    file: file
                        .map(|p| p.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    time: self.when_stamp(still.taken),
                    focal: self.focal_text(still.focal_mm),
                    format: still.format.name.clone(),
                })
            })
            .collect()
    }

    /// The location of the newest still that has one; none without such a still.
    pub fn sucher_last_place(&self) -> Result<Option<PlaceView>, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();
        let newest = |place: &PlaceView| {
            sheet
                .stills_at(Some(&place.id), &ids)
                .first()
                .map(|still| still.taken)
        };

        Ok(places
            .iter()
            .filter_map(|place| Some((newest(place)?, place)))
            .max_by_key(|(taken, _)| *taken)
            .map(|(_, place)| place.clone()))
    }

    /// How many living stills each location has, by its id; `""` is those without one.
    pub fn sucher_counts(&self) -> Result<BTreeMap<String, usize>, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();

        let mut counts = BTreeMap::new();
        counts.insert(NO_PLACE.to_string(), sheet.stills_at(None, &ids).len());
        for id in &ids {
            counts.insert(id.clone(), sheet.stills_at(Some(id), &ids).len());
        }

        Ok(counts)
    }

    /// The project's camera format; Super 35 while none is set.
    pub fn sucher_format(&self) -> Result<FormatView, ServiceError> {
        Ok(self.sucher_sheet()?.project_format())
    }

    /// The formats to choose from.
    pub fn sucher_formats(&self) -> Vec<FormatView> {
        presets()
    }
}

fn name_of(places: &[PlaceView], id: &str) -> String {
    places
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.name.clone())
        .unwrap_or_default()
}
