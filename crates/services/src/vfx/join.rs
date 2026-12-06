//! Joining days (LF-05): what the app offers to join, and the join of two days. Projects
//! are the shell's (`project.rs`).

use uuid::Uuid;

use super::days::day_size;
use crate::error::ServiceError;
use crate::project::{Offer, OfferKind};
use crate::session::Session;

impl Session {
    /// The days that share a name in a project (LF-05).
    pub(crate) fn day_offers(&self) -> impl Iterator<Item = Offer> + '_ {
        self.view().iter().filter(|s| s.shown()).flat_map(|sheet| {
            sheet
                .day_offers()
                .into_iter()
                .map(|(older, younger)| Offer {
                    kind: OfferKind::Day,
                    project: sheet.id,
                    older,
                    younger,
                    name: sheet
                        .day(older)
                        .map(|d| d.name.v.clone())
                        .unwrap_or_default(),
                    older_size: day_size(sheet, older),
                    younger_size: day_size(sheet, younger),
                })
        })
    }

    /// Joins two shown days of the project. Cannot be undone.
    pub fn join_days(&mut self, project: Uuid, a: Uuid, b: Uuid) -> Result<(), ServiceError> {
        self.edit_in(project, |sheet, now| Ok(sheet.join_days(a, b, now)?))
    }
}
