//! The trash page, restoring (LF-63).
//!
//! ```text
//! delete  -> Removed {project, kind, key}     the page shows "Rückgängig" with it
//! page    -> trash_view()                     every deleted entry, newest first
//! restore -> restore(project, kind, key)      an edit with a mark; saved at once
//! ```

use std::cmp::Reverse;

use jiff::Timestamp;
use klappe_datenblatt::{EntityKind, Stamp, TrashKind, TrashName};
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

/// What a delete took away: enough to put it back (the "Rückgängig" of the page).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Removed {
    pub project: Uuid,
    pub kind: TrashKind,
    pub key: String,
}

/// One entry of the trash page.
#[derive(Debug, Serialize)]
pub struct TrashItem {
    pub project_id: Uuid,
    pub project: String,
    pub kind: TrashKind,
    /// What it is: "Take".
    pub kind_text: String,
    pub key: String,
    pub label: String,
    /// The day a take or splat belongs to.
    pub day: Option<String>,
    /// When it was deleted, as a stamp.
    pub deleted: String,
}

/// A safety copy of the device's data (the app's `auto/` folder).
#[derive(Debug, Serialize)]
pub struct SafetyCopy {
    pub name: String,
    /// When it was made: `2026-12-03 21:30:00`.
    pub at: String,
}

#[derive(Debug, Serialize)]
pub struct TrashView {
    pub items: Vec<TrashItem>,
    /// The safety copies, the newest first; one is made before every replacing import.
    pub copies: Vec<SafetyCopy>,
}

/// The trash kind of what the pages delete; the answers of a setup are only emptied.
pub(super) fn trashed(kind: EntityKind) -> Option<TrashKind> {
    match kind {
        EntityKind::Day => Some(TrashKind::Day),
        EntityKind::Take => Some(TrashKind::Take),
        EntityKind::Splat => Some(TrashKind::Splat),
        EntityKind::Lens => Some(TrashKind::Lens),
        EntityKind::Filter => Some(TrashKind::Filter),
        EntityKind::Setup => None,
    }
}

impl Session {
    /// What the current project's delete took, for the page's "Rückgängig".
    pub(super) fn removed(&self, kind: TrashKind, key: String) -> Removed {
        Removed {
            project: self.sheet().id,
            kind,
            key,
        }
    }

    /// The name a trash entry shows: a take by its slate in the language.
    fn trash_name(&self, name: TrashName) -> String {
        match name {
            TrashName::Text(text) => text,
            TrashName::Slate(slate) => self.slate_text(&slate),
        }
    }

    /// Every deleted entry of all projects, the newest deletion first.
    pub fn trash_view(&self) -> TrashView {
        let now = self.now();

        let mut found = Vec::new();
        for sheet in self.view() {
            for entry in sheet.trash() {
                found.push((sheet, entry));
            }
        }
        found.sort_by_key(|(_, entry)| Reverse(entry.deleted));

        let items = found
            .into_iter()
            .map(|(sheet, entry)| {
                let at = Timestamp::from_second(entry.deleted.secs()).unwrap_or(now.timestamp());

                TrashItem {
                    project_id: sheet.id,
                    project: sheet.project.v.clone(),
                    kind: entry.kind,
                    kind_text: self.trash_kind_text(entry.kind),
                    key: entry.key,
                    label: self.trash_name(entry.label),
                    day: entry.day,
                    deleted: Stamp::new(at, now.offset()).to_string(),
                }
            })
            .collect();

        TrashView {
            items,
            copies: self.safety_copies(),
        }
    }

    /// Takes a deleted entry of the project back and saves it. A project comes back as the
    /// current one.
    pub fn restore(
        &mut self,
        project: Uuid,
        kind: TrashKind,
        key: &str,
    ) -> Result<(), ServiceError> {
        self.edit_in(project, |sheet, now| Ok(sheet.restore(kind, key, now)?))?;
        if kind != TrashKind::Project {
            return Ok(());
        }

        self.set_current(Some(project));
        self.note_use(project, None);

        Ok(())
    }
}
