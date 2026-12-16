//! The day close (LF-76): this device's note that it closed a shooting day, and when. The
//! record lives in `tagesabschluss.yaml` of the data folder, never in a backup or export (a
//! backup holds the projects only).
//!
//! ```text
//! Session::close_day  ─▶ tagesabschluss.yaml {day: at, print, shared: false}
//! Session::day_shared ─▶                      {day: …, shared: true}
//! day_close: changed once the print of the day's data is not `print` any more; else unshared
//!            until `shared`, then closed
//! ```

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use klappe_datenblatt::Sheet;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::i18n::fill;
use crate::memo::{self, Memo};
use crate::session::Session;

pub(super) const CLOSED_KEY: &str = "ui.close.marked";
pub(super) const UNSHARED_KEY: &str = "ui.close.unshared";
pub(super) const CHANGED_KEY: &str = "ui.close.changed";

/// The close of each day, by day id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct CloseRecord {
    days: BTreeMap<Uuid, Closed>,
}

impl Memo for CloseRecord {
    const DOC: &'static str = "tagesabschluss";
}

#[derive(Debug, Serialize, Deserialize)]
struct Closed {
    /// When it was closed, as a stamp (instant and offset).
    at: String,
    /// A print of the day's data then (`day_print`).
    print: String,
    /// Whether the day's ZIP was shared or saved since.
    shared: bool,
}

/// Whether and how the day was closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CloseState {
    #[default]
    Never,
    Closed,
    /// Closed, but the ZIP was neither shared nor saved elsewhere: it lies on the phone only.
    Unshared,
    /// Closed, then edited (or changed by a sync).
    Changed,
}

/// The close of a day as a page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct DayClose {
    pub state: CloseState,
    /// Ready to show ("Tag abgeschlossen 21:40"); empty for a day never closed.
    pub text: String,
}

const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

/// FNV-1a: stable across builds, unlike `DefaultHasher`, as the print is kept on disk.
fn fnv(hash: u64, bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .fold(hash, |h, b| (h ^ u64::from(*b)).wrapping_mul(FNV_PRIME))
}

/// A print of everything the day holds (its entries, deleted ones too, with their marks and
/// values), so that an entry that arrives or changes, whatever its mark, changes the print.
/// Entries are taken by id: the order a merge leaves them in does not matter.
fn day_print(sheet: &Sheet, day: Uuid) -> String {
    let mut parts: Vec<(Uuid, String)> = Vec::new();
    let mut add = |id: Uuid, json: serde_json::Result<String>| {
        parts.push((id, json.unwrap_or_default()));
    };
    for d in sheet.days.iter().filter(|d| d.id == day) {
        add(d.id, serde_json::to_string(d));
    }
    for t in sheet.takes.iter().filter(|t| t.day_id == day) {
        add(t.id, serde_json::to_string(t));
    }
    for sp in sheet.splats.iter().filter(|sp| sp.day_id == day) {
        add(sp.id, serde_json::to_string(sp));
    }
    for st in sheet.setups.iter().filter(|st| st.day_id == day) {
        add(st.id, serde_json::to_string(st));
    }
    parts.sort();

    let hash = parts.iter().fold(FNV_BASIS, |h, (id, json)| {
        fnv(fnv(h, id.as_bytes()), json.as_bytes())
    });

    format!("{hash:016x}")
}

impl Session {
    /// Marks the day closed now, only when the day's ZIP and the backup are in the outbox and
    /// not empty (LF-76). Closing again replaces the mark.
    pub fn close_day(
        &self,
        day: Uuid,
        zip: &Path,
        backup: &Path,
    ) -> Result<DayClose, ServiceError> {
        if !self.in_outbox(zip) || !self.in_outbox(backup) {
            return Err(ServiceError::NotExported);
        }

        let sheet = self.sheet();
        sheet.day(day)?;

        let mut record = self.close_record();
        let closed = Closed {
            at: self.now().to_string(),
            print: day_print(sheet, day),
            shared: false,
        };
        record.days.insert(day, closed);
        memo::write(self.store(), &record)?;

        self.day_close(day)
    }

    /// The day's ZIP was shared or saved: its close no longer asks for it. A day never closed
    /// stays so.
    pub fn day_shared(&self, day: Uuid) -> Result<DayClose, ServiceError> {
        self.sheet().day(day)?;

        let mut record = self.close_record();
        if let Some(closed) = record.days.get_mut(&day) {
            closed.shared = true;
            memo::write(self.store(), &record)?;
        }

        self.day_close(day)
    }

    /// Whether a file of the outbox, by its path, is there and holds bytes.
    fn in_outbox(&self, path: &Path) -> bool {
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            return false;
        };

        self.store().outbox_len(name).is_ok_and(|len| len > 0)
    }

    /// The close of a day of the project shown.
    pub(crate) fn day_close(&self, day: Uuid) -> Result<DayClose, ServiceError> {
        let sheet = self.sheet();
        sheet.day(day)?;

        Ok(self.close_of(&self.close_record(), sheet, day))
    }

    /// The close of a day by an already read record: for lists of days.
    pub(crate) fn close_of(&self, record: &CloseRecord, sheet: &Sheet, day: Uuid) -> DayClose {
        let Some(closed) = record.days.get(&day) else {
            return DayClose::default();
        };
        let time = self.when(&closed.at);
        let changed = day_print(sheet, day) != closed.print;
        if changed {
            return DayClose {
                state: CloseState::Changed,
                text: fill(self.text(CHANGED_KEY), &[&time]),
            };
        }

        let (state, key) = if closed.shared {
            (CloseState::Closed, CLOSED_KEY)
        } else {
            (CloseState::Unshared, UNSHARED_KEY)
        };

        DayClose {
            state,
            text: fill(self.text(key), &[&time]),
        }
    }

    /// Forgets when the days of the projects were closed, but for days another project has too.
    pub(crate) fn forget_closes(&self, projects: &[Uuid]) -> Result<(), ServiceError> {
        let docs = self.sheet_docs().iter();
        let stay = docs.filter(|(id, _)| !projects.contains(id));
        let sheets = stay.flat_map(|(_, doc)| &doc.sheets);
        let days: BTreeSet<Uuid> = sheets.flat_map(|s| s.days.iter().map(|d| d.id)).collect();

        memo::change(self.store(), |record: &mut CloseRecord| {
            record.days.retain(|day, _| days.contains(day));
        })
    }

    /// The record as kept; one that cannot be read counts as empty: it is only a note.
    pub(crate) fn close_record(&self) -> CloseRecord {
        memo::read_or_default(self.store())
    }
}
