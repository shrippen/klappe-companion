//! What a page shows of the sync (LF-75): when this device last synced the linked project
//! and whether edits wait for the upload. The record lives in `abgleich.yaml` of the data
//! folder, never in a backup or export (a backup holds the projects only).
//!
//! ```text
//! SyncPut::run ─ok─▶ SyncDone{link, high} ─▶ Session::sync_done ─▶ abgleich.yaml
//! Session::sync_status: edits wait while the project's highest mark is above `high`, or own
//! media files were left on the device
//! ```

use std::collections::BTreeMap;

use klappe_datenblatt::{Mark, Stamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::i18n::fill;
use crate::klappe::KlappeLink;
use crate::memo::{self, Memo};
use crate::session::Session;
use crate::sync::SyncOutcome;
use crate::sync_media::Held;

const DATE_KEY: &str = "ui.date.day_month";

/// A sync that put this device's file: through which link, and the project's highest mark then.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncDone {
    pub(crate) link: KlappeLink,
    pub(crate) high: Mark,
    /// A module's part did not go up, as its file there was left alone.
    pub(crate) left_out: bool,
    /// Own media files not on the server after the sync.
    pub(crate) media_waiting: usize,
    /// Own media files the server holds (`sync_media::Held`).
    pub(crate) held: Vec<String>,
}

/// The last upload of each linked project, by project id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Record {
    projects: BTreeMap<Uuid, Last>,
}

impl Memo for Record {
    const DOC: &'static str = "abgleich";
}

#[derive(Debug, Serialize, Deserialize)]
struct Last {
    /// The Klappe folder it went to: another link starts over.
    folder: String,
    /// When it ended, as a stamp (instant and offset).
    at: String,
    /// The highest mark of the project in the file that went up.
    high: Mark,
    /// Own media files that were not on the server then.
    media: usize,
    /// A module's part did not go up then.
    left_out: bool,
}

/// The sync status of the project shown, as the page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SyncStatus {
    /// The project has a Klappe link; without one nothing is shown.
    pub linked: bool,
    /// When the last sync ended, ready to show (`14:20`, or `5.12. 14:20` on another day);
    /// empty before the first one.
    pub last: String,
    /// An edit was made after the last upload, or a media file of this device is not on the
    /// server yet.
    pub waiting: bool,
}

impl Session {
    /// Records a sync that went up; any other outcome changes nothing, nor does one whose link
    /// changed meanwhile. A failure to write is logged: the status is only a hint.
    pub fn sync_done(&self, outcome: &SyncOutcome) {
        let Some(done) = &outcome.done else {
            return;
        };
        if !outcome.key.is_empty() {
            return;
        }
        if !matches!(self.link_holds(&done.link), Ok(true)) {
            return;
        }
        if let Err(e) = self.record(done) {
            eprintln!("sync status not kept: {e}");
        }
        if let Err(e) = Held::keep(self.store(), &done.held) {
            eprintln!("held media not kept: {e}");
        }
    }

    pub(crate) fn forget_sync(&self, ids: &[Uuid]) -> Result<(), ServiceError> {
        let mut record = self.sync_record();
        record.projects.retain(|id, _| !ids.contains(id));

        memo::write(self.store(), &record)
    }

    /// The status of the project shown.
    pub fn sync_status(&self) -> Result<SyncStatus, ServiceError> {
        let Some(link) = self.klappe_link()? else {
            return Ok(SyncStatus::default());
        };
        let record = self.sync_record();
        let last = record
            .projects
            .get(&link.project)
            .filter(|last| last.folder == link.folder);
        // Never uploaded to this folder: all of the project's data waits.
        let Some(last) = last else {
            return Ok(SyncStatus {
                linked: true,
                last: String::new(),
                waiting: true,
            });
        };

        Ok(SyncStatus {
            linked: true,
            last: self.when(&last.at),
            waiting: self.group_high(link.project) > last.high || last.media > 0 || last.left_out,
        })
    }

    fn record(&self, done: &SyncDone) -> Result<(), ServiceError> {
        let mut record = self.sync_record();
        let last = Last {
            folder: done.link.folder.clone(),
            at: self.now().to_string(),
            high: done.high,
            media: done.media_waiting,
            left_out: done.left_out,
        };
        record.projects.insert(done.link.project, last);
        memo::write(self.store(), &record)?;

        Ok(())
    }

    /// The record as kept; one that cannot be read (an earlier form) counts as empty and is
    /// written anew by the next upload: the status is only a hint.
    fn sync_record(&self) -> Record {
        memo::read_or_default(self.store())
    }

    /// A stamp as `14:20`; with the date before it when it is not today.
    pub(crate) fn when(&self, at: &str) -> String {
        let Ok(stamp) = at.parse::<Stamp>() else {
            return String::new();
        };

        self.when_stamp(stamp)
    }

    /// A stamp as `14:20`, in the offset it was written in; never with a date (a day's sheet).
    pub(crate) fn clock_text(&self, stamp: Stamp) -> String {
        let local = stamp.local();

        format!("{:02}:{:02}", local.hour(), local.minute())
    }

    /// A stamp as `14:20`; with the date before it when it is not today.
    pub(crate) fn when_stamp(&self, stamp: Stamp) -> String {
        let local = stamp.local();
        let time = self.clock_text(stamp);
        if local.date() == self.now().local().date() {
            return time;
        }
        let day = local.day().to_string();
        let month = local.month().to_string();
        let date = fill(self.text(DATE_KEY), &[&day, &month]);

        format!("{date} {time}")
    }
}
