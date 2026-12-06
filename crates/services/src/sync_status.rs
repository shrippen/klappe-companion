//! What a page shows of the sync (LF-75): when this device last synced the linked project
//! and whether edits wait for the upload. The record lives in `abgleich.yaml` of the data
//! folder, never in a backup or export (a backup holds the projects only).
//!
//! ```text
//! SyncPut::run ─ok─▶ SyncDone{project, high} ─▶ Session::sync_done ─▶ abgleich.yaml
//! Session::sync_status: edits wait while the project's highest mark is above `high`
//! ```

use std::collections::BTreeMap;

use klappe_datenblatt::{Mark, Stamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;
use crate::sync::SyncOutcome;

/// Name of the record's document in the data folder.
const DOC: &str = "abgleich";
const DATE_KEY: &str = "ui.date.day_month";

/// A sync that put this device's file: of which project, and its highest mark then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncDone {
    pub(crate) project: Uuid,
    pub(crate) high: Mark,
}

/// The last upload of each linked project, by project id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    projects: BTreeMap<Uuid, Last>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Last {
    /// When it ended, as a stamp (instant and offset).
    at: String,
    /// The highest mark of the project in the file that went up.
    high: Mark,
}

/// The sync status of the project shown, as the page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SyncStatus {
    /// The project has a Klappe link; without one nothing is shown.
    pub linked: bool,
    /// When the last sync ended, ready to show (`14:20`, or `5.12. 14:20` on another day);
    /// empty before the first one.
    pub last: String,
    /// An edit was made after the last upload.
    pub waiting: bool,
}

impl Session {
    /// Records a sync that went up; any other outcome changes nothing. A failure to write is
    /// logged: the status is only a hint.
    pub fn sync_done(&self, outcome: &SyncOutcome) {
        let Some(done) = &outcome.done else {
            return;
        };
        if !outcome.key.is_empty() {
            return;
        }
        if let Err(e) = self.record(done) {
            eprintln!("sync status not kept: {e}");
        }
    }

    /// The status of the project shown.
    pub fn sync_status(&self) -> Result<SyncStatus, ServiceError> {
        let Some(link) = self.klappe_link()? else {
            return Ok(SyncStatus::default());
        };
        let record: Record = self.store().load(DOC)?.unwrap_or_default();
        let Some(last) = record.projects.get(&link.project) else {
            return Ok(SyncStatus {
                linked: true,
                ..SyncStatus::default()
            });
        };

        Ok(SyncStatus {
            linked: true,
            last: self.when(&last.at),
            waiting: self.group_high(link.project) > last.high,
        })
    }

    fn record(&self, done: &SyncDone) -> Result<(), ServiceError> {
        let mut record: Record = self.store().load(DOC)?.unwrap_or_default();
        let last = Last {
            at: self.now().to_string(),
            high: done.high,
        };
        record.projects.insert(done.project, last);
        self.store().save(DOC, &record)?;

        Ok(())
    }

    /// A stamp as `14:20`; with the date before it when it is not today.
    fn when(&self, at: &str) -> String {
        let Ok(stamp) = at.parse::<Stamp>() else {
            return String::new();
        };
        let local = stamp.local();
        let time = format!("{:02}:{:02}", local.hour(), local.minute());
        if local.date() == self.now().local().date() {
            return time;
        }
        let day = local.day().to_string();
        let month = local.month().to_string();
        let date = fill(self.text(DATE_KEY), &[&day, &month]);

        format!("{date} {time}")
    }
}
