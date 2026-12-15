//! What the Sucher reads from the linked Klappe project: its locations.

use serde::Serialize;

use crate::session::Session;

/// A location of the Klappe project, as the choice of a still's place shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlaceView {
    pub id: String,
    pub name: String,
}

impl Session {
    /// The locations of the Klappe project, by name; none without a link or a copy.
    pub fn sucher_places(&self) -> Vec<PlaceView> {
        let Some(loaded) = self.klappe_copy() else {
            return Vec::new();
        };

        let mut places: Vec<PlaceView> = loaded
            .project
            .locations
            .iter()
            .filter_map(|l| {
                let name = l.name.trim();

                (!name.is_empty()).then(|| PlaceView {
                    id: l.id.clone(),
                    name: name.to_string(),
                })
            })
            .collect();
        places.sort_by_key(|p| p.name.to_lowercase());

        places
    }
}
