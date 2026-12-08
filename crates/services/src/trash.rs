//! The trash page, restoring (LF-63).
//!
//! ```text
//! delete  -> Removed {project, kind, key}     the page shows "Rückgängig" with it
//! page    -> trash_view()                     every deleted entry, newest first
//! restore -> restore(project, kind, key)      an edit with a mark; saved at once
//! ```

use std::cmp::Reverse;

use klappe_datenblatt::TrashKind;
use serde::Serialize;
use uuid::Uuid;

use crate::clock::stamp_at;
use crate::copy::SafetyCopy;
use crate::error::ServiceError;
use crate::session::Session;

/// The kind of a deleted entry from its name on the page; the module's list, reached through the
/// shell's part so the bridge's `Shell` names no module.
pub use crate::vfx::trash_kind;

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
    /// `deleted` to show: `21:40`, with the date before it when not today.
    pub deleted_text: String,
}

#[derive(Debug, Serialize)]
pub struct TrashView {
    pub items: Vec<TrashItem>,
    /// The safety copies, the newest first; one is made before every replacing import.
    pub copies: Vec<SafetyCopy>,
}

impl Session {
    /// Every deleted entry of all projects, the newest deletion first.
    pub fn trash_view(&self) -> TrashView {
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
                let secs = entry.deleted.secs();
                let stamp = stamp_at(secs, self.offset_at(secs));

                TrashItem {
                    project_id: sheet.id,
                    project: sheet.project.v.clone(),
                    kind: entry.kind,
                    kind_text: self.trash_kind_text(entry.kind),
                    key: entry.key,
                    label: self.trash_name(entry.label),
                    day: entry.day,
                    deleted: stamp.to_string(),
                    deleted_text: self.when_stamp(stamp),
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
