//! The trash page, restoring (LF-63).
//!
//! ```text
//! delete  -> Removed {project, kind, key}     the page shows "Rückgängig" with it
//! page    -> trash_view()                     every deleted entry, newest first
//! restore -> restore(project, kind, key)      an edit with a mark; saved at once
//! ```
//! After 14 days (counted on this device from when it saw the deletion, `papierkorb.yaml`) an
//! entry leaves the list, and once per start the files of media that are gone are removed.
//! The data of the sheet is never touched, so merging stays right and a restore by another
//! device brings the entry back; the media file comes back with the next sync.
//!
//! ```text
//! save  -> record_deletions()   new or changed deletion: seen = now (or the high mark, if
//!                               the clock is behind); restored: record dropped
//! start -> purge_media()        gone and 14 days seen: first start writes `due`,
//!                               a later start >= 24 h after it removes the file
//! ```

use std::cmp::Reverse;
use std::collections::BTreeMap;

use companion_store::Store;
use klappe_datenblatt::{Mark, TrashKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::clock::stamp_at;
use crate::copy::SafetyCopy;
use crate::error::ServiceError;
use crate::session::Session;
use crate::sync_media::Held;
use crate::vfx::{entry_key, Deletion};

/// Name of the document that holds when each deletion was seen; in no backup, copy or export.
const DOC: &str = "papierkorb";

const DAY_SECS: i64 = 24 * 60 * 60;
/// How long a deleted entry is listed, from when this device saw the deletion.
const KEEP_SECS: i64 = 14 * DAY_SECS;
/// How long a medium must have been due before its file goes: a start with a wrong clock
/// cannot remove a file at once.
const PURGE_DELAY_SECS: i64 = DAY_SECS;

/// The kind of a deleted entry from its name on the page; the module's list, reached through the
/// shell's part so the bridge's `Shell` names no module.
pub use crate::vfx::trash_kind;

/// When this device saw one deletion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    /// The deletion it is about: another mark is another deletion.
    mark: Mark,
    /// Unix seconds.
    seen: i64,
    /// Unix seconds of the first start that found a medium due; its file goes at a later start.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    due: Option<i64>,
}

/// The record of when this device saw each deletion, by key (`Deletion::key`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Seen {
    #[serde(default)]
    entries: BTreeMap<String, Record>,
}

impl Seen {
    /// The record of the data folder. A missing or unreadable one is empty: everything is
    /// seen now.
    pub(crate) fn load(store: &Store) -> Self {
        match store.load(DOC) {
            Ok(found) => found.unwrap_or_default(),
            Err(e) => {
                eprintln!("{DOC}.yaml unreadable, everything counts as seen now: {e}");
                Self::default()
            }
        }
    }

    /// Whether the deletion is past the 14 days at `now`. One without a record, or with
    /// another mark, is not.
    fn expired(&self, key: &str, mark: Mark, now: i64) -> bool {
        let Some(record) = self.entries.get(key) else {
            return false;
        };

        record.mark == mark && now - record.seen >= KEEP_SECS
    }

    /// Takes over what is deleted now: a new key or another mark is seen at `at`, a key no
    /// longer deleted is dropped. Whether anything changed.
    fn reconcile(&mut self, deleted: &[Deletion], at: i64) -> bool {
        let before = self.entries.len();
        self.entries
            .retain(|key, _| deleted.iter().any(|d| d.key == *key));
        let mut changed = self.entries.len() != before;

        for d in deleted {
            if self.entries.get(&d.key).is_some_and(|r| r.mark == d.mark) {
                continue;
            }

            let record = Record {
                mark: d.mark,
                seen: at,
                due: None,
            };
            self.entries.insert(d.key.clone(), record);
            changed = true;
        }

        changed
    }
}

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
    /// Every deleted entry of all projects that is not past its 14 days, the newest deletion
    /// first. Computed at each call, so a corrected clock shows entries again.
    pub fn trash_view(&self) -> TrashView {
        let now = self.now().timestamp().as_second();
        let mut found = Vec::new();
        for sheet in self.view() {
            for entry in sheet.trash() {
                let key = entry_key(sheet.id, entry.kind, &entry.key);
                if self.seen.expired(&key, entry.deleted, now) {
                    continue;
                }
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

    /// Keeps the record of when deletions were seen up to date; run after every save. A new
    /// or changed deletion counts from now, or from the highest mark when the clock is behind
    /// it, so a wrong clock never makes an entry older. A failed write is logged and tried
    /// again by the next save.
    pub(crate) fn record_deletions(&mut self) {
        let at = self.now().timestamp().as_second().max(self.high_secs());
        let mut next = self.seen.clone();
        if !next.reconcile(&self.deletions(), at) {
            return;
        }

        self.keep_seen(next);
    }

    /// Removes the files of media that are gone for 14 days, once per start. The first start
    /// that finds a medium due only notes it; a later one at least a day after that removes
    /// the file, if the medium is still gone with the same mark. A start with the clock behind
    /// the highest mark does nothing. A failure is logged and ends the pass.
    pub(crate) fn purge_media(&mut self) {
        let now = self.now().timestamp().as_second();
        if now < self.high_secs() {
            return;
        }

        let held = Held::load(self.store());
        let mut next = self.seen.clone();
        let mut files = Vec::new();
        for d in self.deletions() {
            let (Some(file), Some(record)) = (d.file, next.entries.get_mut(&d.key)) else {
                continue;
            };
            // An own file the server is not known to hold may be the only copy: a device that
            // restores the medium later could not get it back.
            if d.mine && !held.has(&file) {
                continue;
            }
            if record.mark != d.mark {
                continue;
            }

            if now - record.seen < KEEP_SECS {
                record.due = None;
                continue;
            }
            match record.due {
                None => record.due = Some(now),
                Some(due) if now - due >= PURGE_DELAY_SECS => files.push(file),
                Some(_) => {}
            }
        }

        if next != self.seen {
            self.keep_seen(next);
        }
        for file in files {
            if let Err(e) = self.store().forget_media(&file) {
                eprintln!("medium file {file} not removed: {e}");
            }
        }
    }

    /// Writes the record and takes it over; a failed write leaves the memory as it was.
    fn keep_seen(&mut self, next: Seen) {
        if let Err(e) = self.store().save(DOC, &next) {
            eprintln!("{DOC}.yaml not written: {e}");
            return;
        }

        self.seen = next;
    }
}
