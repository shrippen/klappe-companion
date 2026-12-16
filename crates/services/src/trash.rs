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
use klappe_datenblatt::{Mark, Reg, Sheet, TrashKind as VfxKind};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::clock::stamp_at;
use crate::copy::SafetyCopy;
use crate::error::ServiceError;
use crate::memo::{self, Memo};
use crate::session::Session;
use crate::sync_media::Held;
use crate::vfx::trash_kind_key as vfx_kind_key;
use crate::{head, licht, sucher};

const DAY_SECS: i64 = 24 * 60 * 60;
/// How long a deleted entry is listed, from when this device saw the deletion.
const KEEP_SECS: i64 = 14 * DAY_SECS;
/// How long a medium must have been due before its file goes: a start with a wrong clock
/// cannot remove a file at once.
const PURGE_DELAY_SECS: i64 = DAY_SECS;

/// What a deleted entry is, by the module that holds it. On the page it is one name (`take`,
/// `still`, `wall`), so no two modules name a kind alike.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TrashKind {
    Shell(head::Kind),
    Vfx(VfxKind),
    Sucher(sucher::Kind),
    Light(licht::Kind),
}

impl From<head::Kind> for TrashKind {
    fn from(kind: head::Kind) -> Self {
        TrashKind::Shell(kind)
    }
}

impl From<VfxKind> for TrashKind {
    fn from(kind: VfxKind) -> Self {
        TrashKind::Vfx(kind)
    }
}

impl From<sucher::Kind> for TrashKind {
    fn from(kind: sucher::Kind) -> Self {
        TrashKind::Sucher(kind)
    }
}

impl From<licht::Kind> for TrashKind {
    fn from(kind: licht::Kind) -> Self {
        TrashKind::Light(kind)
    }
}

impl TrashKind {
    /// Its name on the page.
    pub fn name(self) -> String {
        let name = serde_json::to_value(self).ok();

        name.and_then(|n| n.as_str().map(str::to_string))
            .unwrap_or_default()
    }
}

/// The kind of a deleted entry from its name on the page.
pub fn trash_kind(name: &str) -> Result<TrashKind, ServiceError> {
    serde_json::from_value(name.into()).map_err(|_| ServiceError::Unknown {
        what: "kind",
        name: name.to_string(),
    })
}

/// The keys of the modules' kinds, for the catalogue tests; VFX names its own.
#[cfg(test)]
pub(crate) fn named_keys() -> Vec<&'static str> {
    vec![
        head::Kind::Project.key(),
        sucher::Kind::Still.key(),
        licht::Kind::Wall.key(),
        licht::Kind::Picture.key(),
    ]
}

/// The id of an entry whose key is one.
pub(crate) fn entry_id(key: &str) -> Result<Uuid, ServiceError> {
    Uuid::parse_str(key).map_err(|_| ServiceError::Unknown {
        what: "entry",
        name: key.to_string(),
    })
}

/// A deleted entry as its module hands it over.
#[derive(Debug, Clone)]
pub(crate) struct Trashed {
    pub(crate) project: Uuid,
    pub(crate) project_name: String,
    pub(crate) kind: TrashKind,
    pub(crate) key: String,
    pub(crate) label: String,
    /// The day a take or splat belongs to.
    pub(crate) day: Option<String>,
    pub(crate) deleted: Mark,
    /// The file that goes with the entry once its 14 days are over.
    pub(crate) file: Option<String>,
    /// The file may be the only copy: it stays until the server is known to hold it.
    pub(crate) keep_file: bool,
}

impl Trashed {
    /// `<project>/<kind>/<key>`, its key in the record.
    fn record_key(&self) -> String {
        format!("{}/{}/{}", self.project, self.kind.name(), self.key)
    }
}

/// Something deleted, as the record of when this device saw it needs it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Deletion {
    /// `Trashed::record_key` of a trash entry, `media/<id>` of a medium that is gone.
    pub(crate) key: String,
    pub(crate) mark: Mark,
    /// The file that may be removed from the device.
    pub(crate) file: Option<String>,
    /// As `Trashed::keep_file`.
    pub(crate) keep_file: bool,
}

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

impl Memo for Seen {
    const DOC: &'static str = "papierkorb";
}

impl Seen {
    /// The record of the data folder. A missing or unreadable one is empty: everything is
    /// seen now.
    pub(crate) fn load(store: &Store) -> Self {
        memo::read_or_default(store)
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
        let mut found = self.trashed();
        found.retain(|entry| !self.seen.expired(&entry.record_key(), entry.deleted, now));
        found.sort_by_key(|entry| Reverse(entry.deleted));

        let items = found
            .into_iter()
            .map(|entry| {
                let secs = entry.deleted.secs();
                let stamp = stamp_at(secs, self.offset_at(secs));

                TrashItem {
                    project_id: entry.project,
                    project: entry.project_name,
                    kind: entry.kind,
                    kind_text: self.trash_kind_text(entry.kind),
                    key: entry.key,
                    label: entry.label,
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

    /// Every deleted entry of every module.
    fn trashed(&self) -> Vec<Trashed> {
        let mut out = self.project_trash();
        out.extend(self.vfx_trash());
        out.extend(self.sucher_trash());
        out.extend(self.light_trash());

        out
    }

    /// The deleted projects.
    fn project_trash(&self) -> Vec<Trashed> {
        let gone = self.heads().view().iter().filter_map(|p| {
            Some(Trashed {
                project: p.id,
                project_name: p.name.v.clone(),
                kind: head::Kind::Project.into(),
                key: p.id.to_string(),
                label: p.name.v.clone(),
                day: None,
                deleted: p.deleted.v?,
                file: None,
                keep_file: false,
            })
        });

        gone.collect()
    }

    /// Every trash entry and every medium that is gone.
    fn deletions(&self) -> Vec<Deletion> {
        let entries = self.trashed().into_iter().map(|entry| Deletion {
            key: entry.record_key(),
            mark: entry.deleted,
            file: entry.file,
            keep_file: entry.keep_file,
        });

        entries.chain(self.vfx_gone_media()).collect()
    }

    /// The name of a kind of deleted entry: "Take".
    pub fn trash_kind_text(&self, kind: TrashKind) -> String {
        let key = match kind {
            TrashKind::Shell(kind) => kind.key(),
            TrashKind::Vfx(kind) => vfx_kind_key(kind),
            TrashKind::Sucher(kind) => kind.key(),
            TrashKind::Light(kind) => kind.key(),
        };

        self.text(key).to_string()
    }

    /// Takes a deleted entry back and saves it. A project comes back as the current one.
    pub fn restore(
        &mut self,
        project: Uuid,
        kind: TrashKind,
        key: &str,
    ) -> Result<(), ServiceError> {
        match kind {
            TrashKind::Shell(_) => self.project_restore(project),
            TrashKind::Vfx(kind) => {
                self.edit_in(project, |sheet, now| Ok(sheet.restore(kind, key, now)?))
            }
            TrashKind::Sucher(_) => self.sucher_restore(project, key),
            TrashKind::Light(_) => self.light_restore(key),
        }
    }

    fn project_restore(&mut self, project: Uuid) -> Result<(), ServiceError> {
        let head = self.heads().of(project).ok_or(ServiceError::NoProject)?;
        let mark = head.deleted.v.ok_or(ServiceError::NoProject)?;
        // Up to schema 8 a deleted project marked its days deleted too, all with its own mark.
        let marked = |sheet: &Sheet| -> Vec<String> {
            let days = sheet.days.iter().filter(|d| d.deleted.v == Some(mark));
            days.map(|d| d.id.to_string()).collect()
        };
        let days = self.sheet_of(project).map(marked).unwrap_or_default();

        if !days.is_empty() {
            self.edit_in(project, |sheet, now| {
                for day in &days {
                    sheet.restore(VfxKind::Day, day, now)?;
                }

                Ok(())
            })?;
        }
        // Last, as it takes the mark the days are found by: a restore that failed is done again.
        self.edit_head(project, |head, now| head.deleted = Reg::new(None, now.mark))?;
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
            if d.keep_file && !held.has(&file) {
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
                continue;
            }
            self.light_forget(&file);
        }
    }

    /// Writes the record and takes it over; a failed write leaves the memory as it was.
    fn keep_seen(&mut self, next: Seen) {
        if let Err(e) = memo::write(self.store(), &next) {
            eprintln!("{}.yaml not written: {e}", Seen::DOC);
            return;
        }

        self.seen = next;
    }
}
