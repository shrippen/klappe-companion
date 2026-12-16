//! What the Sucher's pages show: the stills of a location, the counts and the format.

use klappe_sucher::{presets, Format, Sheet, Still};
use serde::Serialize;
use uuid::Uuid;

use super::klappe::PlaceView;
use super::picture_name;
use crate::error::ServiceError;
use crate::session::Session;

/// The id of the stills without a location.
const NO_PLACE: &str = "";
/// So many stills of a location the overview shows: one row of a phone on its side.
const NEWEST: usize = 6;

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

/// A location of the overview, with how many stills it has and the newest of them.
#[derive(Debug, Serialize)]
pub struct PlaceStills {
    /// Empty for the stills without a location.
    pub id: String,
    pub name: String,
    pub count: usize,
    pub newest: Vec<StillView>,
}

/// The project's camera format as the page shows it.
pub type FormatView = Format;

impl Session {
    /// How many living stills the project has; none while they cannot be read.
    pub(crate) fn still_count(&self, project: Uuid) -> usize {
        let sheet = self.project_file::<Sheet>(project).unwrap_or_default();
        let living = sheet.stills.iter().filter(|s| s.deleted.v.is_none());

        living.count()
    }

    /// The living stills at a location, or with `None` those without one, newest first.
    pub fn sucher_stills(&self, place: Option<&str>) -> Result<Vec<StillView>, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();

        sheet
            .stills_at(place, &ids)
            .into_iter()
            .map(|still| self.still_view(still, &places, &ids))
            .collect()
    }

    /// Every location with its newest stills, those without one first (owner, 15.12.2026: the
    /// overview shows the pictures).
    pub fn sucher_gallery(&self) -> Result<Vec<PlaceStills>, ServiceError> {
        let sheet = self.sucher_sheet()?;
        let places = self.sucher_places();
        let ids: Vec<String> = places.iter().map(|p| p.id.clone()).collect();
        let none = PlaceView {
            id: NO_PLACE.to_string(),
            name: self.text("ui.sucher.no_place").to_string(),
        };

        std::iter::once(&none)
            .chain(&places)
            .map(|place| {
                let at = Some(place.id.as_str()).filter(|id| *id != NO_PLACE);
                let stills = sheet.stills_at(at, &ids);
                let newest = stills.iter().take(NEWEST);

                Ok(PlaceStills {
                    id: place.id.clone(),
                    name: place.name.clone(),
                    count: stills.len(),
                    newest: newest
                        .map(|still| self.still_view(still, &places, &ids))
                        .collect::<Result<_, _>>()?,
                })
            })
            .collect()
    }

    fn still_view(
        &self,
        still: &Still,
        places: &[PlaceView],
        ids: &[String],
    ) -> Result<StillView, ServiceError> {
        let file = self.store().media_path(&picture_name(still.id))?;
        let at = still.place_in(ids);

        Ok(StillView {
            id: still.id,
            name: still.name.v.clone(),
            note: still.note.v.clone(),
            place: at.map(str::to_string).unwrap_or_default(),
            place_name: at.map(|id| name_of(places, id)).unwrap_or_default(),
            file: file
                .map(|p| p.to_string_lossy().into_owned())
                .unwrap_or_default(),
            time: self.when_stamp(still.taken),
            focal: self.focal_text(still.focal_mm),
            format: still.format.name.clone(),
        })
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
