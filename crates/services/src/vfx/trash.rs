//! The trash page, restoring and the purge (LF-63).
//!
//! ```text
//! delete  -> Removed {project, kind, key}     the page shows "Rückgängig" with it
//! page    -> trash_view()                     deleted entries of the last 14 days, newest first
//! restore -> restore(project, kind, key)      an edit with a mark; saved at once
//! open    -> purge_all()                      older deletions lose their data on this device
//! ```

use std::cmp::Reverse;

use companion_store::Store;
use companion_vfx::{EntityKind, Sheet, Stamp, TrashKind, TRASH_KEEP_SECS};
use jiff::Timestamp;
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::{doc_name, Session};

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
    pub key: String,
    pub label: String,
    /// The day a take or splat belongs to.
    pub day: Option<String>,
    /// When it was deleted, as a stamp.
    pub deleted: String,
}

#[derive(Debug, Serialize)]
pub struct TrashView {
    pub items: Vec<TrashItem>,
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

    /// The deleted entries of all projects that are not older than the keeping time, the
    /// newest deletion first.
    pub fn trash_view(&self) -> TrashView {
        let now = self.now();
        let since = now.timestamp().as_second() - TRASH_KEEP_SECS;

        let mut found = Vec::new();
        for sheet in self.view() {
            for entry in sheet.trash(since) {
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
                    key: entry.key,
                    label: entry.label,
                    day: entry.day,
                    deleted: Stamp::new(at, now.offset()).to_string(),
                }
            })
            .collect();

        TrashView { items }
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

/// Removes the data of what was deleted longer ago than the keeping time (LF-63), in every
/// project, and writes the ones that changed. A project that cannot be written stays as it
/// was: the purge is retried at the next start.
pub(crate) fn purge_all(store: &Store, sheets: &mut [Sheet], now: Stamp) {
    let before = now.timestamp().as_second() - TRASH_KEEP_SECS;

    for sheet in sheets {
        let mut next = sheet.clone();
        next.purge(before);
        if next == *sheet {
            continue;
        }

        match store.save(&doc_name(next.id), &next) {
            Ok(()) => *sheet = next,
            Err(e) => eprintln!("purge of {} not written: {e}", sheet.id),
        }
    }
}
