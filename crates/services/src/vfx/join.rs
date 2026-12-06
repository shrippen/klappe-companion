//! Joining (LF-05): what the app offers to join, and the join of two projects or two days.
//!
//! ```text
//! offers   pairs of the same name, the older first      (after an import, on the pages)
//! join     the younger gets the mark "belongs to"; nothing is copied or removed
//! ```

use std::collections::BTreeSet;

use klappe_datenblatt::{join_projects, project_offers, Sheet};
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferKind {
    Project,
    Day,
}

/// How much an entry holds, to tell two of one name apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Size {
    pub days: usize,
    pub takes: usize,
}

/// The shown days of the sheet and their takes.
pub(super) fn size_of(sheet: &Sheet) -> Size {
    let days = sheet.live_days();

    Size {
        days: days.len(),
        takes: days.iter().map(|d| sheet.takes_of(d.id).count()).sum(),
    }
}

/// Two entries of one name that can be joined: the older and the younger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub kind: OfferKind,
    /// The project: the older one for two projects, the one the days are in for two days.
    pub project: Uuid,
    pub older: Uuid,
    pub younger: Uuid,
    pub name: String,
    /// What each holds: its days and takes; for two days one day and its takes.
    pub older_size: Size,
    pub younger_size: Size,
}

/// What joining two projects left apart (LF-05): the app tells it. Only what this join made
/// so, not what was already.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct JoinNotes {
    /// Names of fields switched off: same key, other kind.
    pub off: Vec<String>,
    /// Names of lenses that stay two.
    pub lenses: Vec<String>,
}

/// One day and its takes.
fn day_size(sheet: &Sheet, day: Uuid) -> Size {
    Size {
        days: 1,
        takes: sheet.takes_of(day).count(),
    }
}

impl Session {
    /// The projects, and in each project the days, that share a name (LF-05).
    pub fn join_offers(&self) -> Vec<Offer> {
        let name = |id: Uuid| {
            let sheet = self.sheet_of(id);
            sheet.map(|s| s.project.v.clone()).unwrap_or_default()
        };
        let size = |id: Uuid| self.sheet_of(id).map(size_of).unwrap_or_default();
        let projects = project_offers(self.view())
            .into_iter()
            .map(|(older, younger)| Offer {
                kind: OfferKind::Project,
                project: older,
                older,
                younger,
                name: name(older),
                older_size: size(older),
                younger_size: size(younger),
            });
        let days = self.view().iter().filter(|s| s.shown()).flat_map(|sheet| {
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
        });

        projects.chain(days).collect()
    }

    /// Joins two shown projects; the joined one becomes the current. Cannot be undone.
    pub fn join_projects(&mut self, a: Uuid, b: Uuid) -> Result<JoinNotes, ServiceError> {
        self.sheet_of(a)
            .zip(self.sheet_of(b))
            .filter(|(x, y)| x.shown() && y.shown())
            .ok_or(ServiceError::NoProject)?;
        let (off_a, lenses_a) = self.apart_in(a);
        let (off_b, lenses_b) = self.apart_in(b);

        self.change_stored(|sheets, now| Ok(join_projects(sheets, a, b, now)?))?;

        // Of the two ids only the older is still a project of its own.
        let joined = self.view().iter().find(|s| s.id == a || s.id == b);
        let id = joined.map(|s| s.id).ok_or(ServiceError::NoProject)?;
        self.set_current(Some(id));
        self.note_use(id, None);

        let (off, lenses) = self.apart_in(id);
        let off: Vec<String> = off.difference(&(&off_a | &off_b)).cloned().collect();

        Ok(JoinNotes {
            off: self.field_labels(&off),
            lenses: lenses
                .difference(&(&lenses_a | &lenses_b))
                .cloned()
                .collect(),
        })
    }

    /// The ids of the switched off fields and the names of the lenses that are two although
    /// they share a name, in the project as shown.
    fn apart_in(&self, id: Uuid) -> (BTreeSet<String>, BTreeSet<String>) {
        let Some(sheet) = self.sheet_of(id) else {
            return Default::default();
        };
        let off = sheet.template.effective_off().into_iter().map(|f| f.0);

        (
            off.collect(),
            sheet.same_name_lenses().into_iter().collect(),
        )
    }

    /// Joins two shown days of the project. Cannot be undone.
    pub fn join_days(&mut self, project: Uuid, a: Uuid, b: Uuid) -> Result<(), ServiceError> {
        self.edit_in(project, |sheet, now| Ok(sheet.join_days(a, b, now)?))
    }
}
