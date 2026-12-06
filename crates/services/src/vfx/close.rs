//! The day close (LF-76): this device's note that it closed a shooting day, and when. The
//! record lives in `tagesabschluss.yaml` of the data folder, never in a backup or export (a
//! backup holds the projects only).
//!
//! ```text
//! Session::close_day ─▶ tagesabschluss.yaml {day: at, high}
//! day_close: closed while the day's highest mark is still `high`, else changed since
//! ```

use std::collections::BTreeMap;

use klappe_datenblatt::{Mark, Sheet, Stamp};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

/// Name of the record's document in the data folder.
const DOC: &str = "tagesabschluss";
const DATE_KEY: &str = "ui.date.day_month";
pub(super) const CLOSED_KEY: &str = "ui.close.marked";
pub(super) const CHANGED_KEY: &str = "ui.close.changed";

/// The close of each day, by day id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct CloseRecord {
    days: BTreeMap<Uuid, Closed>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Closed {
    /// When it was closed, as a stamp (instant and offset).
    at: String,
    /// The highest mark of the day's data then.
    high: Mark,
}

/// Whether and how the day was closed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CloseState {
    #[default]
    Never,
    Closed,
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

/// The records of a day's entities only, so that its `high` ignores the rest of the project.
fn day_high(sheet: &Sheet, blank: &Sheet, day: Uuid) -> Mark {
    let part = Sheet {
        days: sheet.days.iter().filter(|d| d.id == day).cloned().collect(),
        takes: sheet
            .takes
            .iter()
            .filter(|t| t.day_id == day)
            .cloned()
            .collect(),
        splats: sheet
            .splats
            .iter()
            .filter(|s| s.day_id == day)
            .cloned()
            .collect(),
        setups: sheet
            .setups
            .iter()
            .filter(|s| s.day_id == day)
            .cloned()
            .collect(),
        ..blank.clone()
    };

    part.high()
}

impl Session {
    /// Marks the day closed now, above everything it holds. Closing again replaces the mark.
    pub fn close_day(&self, day: Uuid) -> Result<DayClose, ServiceError> {
        let sheet = self.sheet();
        sheet.day(day)?;

        let mut record = self.close_record();
        let closed = Closed {
            at: self.now().to_string(),
            high: day_high(sheet, self.blank_sheet(), day),
        };
        record.days.insert(day, closed);
        self.store().save(DOC, &record)?;

        self.day_close(day)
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
        let time = self.close_time(&closed.at);
        let changed = day_high(sheet, self.blank_sheet(), day) > closed.high;
        if changed {
            return DayClose {
                state: CloseState::Changed,
                text: fill(self.text(CHANGED_KEY), &[&time]),
            };
        }

        DayClose {
            state: CloseState::Closed,
            text: fill(self.text(CLOSED_KEY), &[&time]),
        }
    }

    /// The record as kept; one that cannot be read counts as empty: it is only a note.
    pub(crate) fn close_record(&self) -> CloseRecord {
        self.store()
            .load(DOC)
            .unwrap_or_else(|e| {
                eprintln!("day close record unreadable, starting over: {e}");
                None
            })
            .unwrap_or_default()
    }

    /// A stamp as `21:40`; with the date before it when it is not today.
    fn close_time(&self, at: &str) -> String {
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
