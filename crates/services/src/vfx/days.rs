//! The days of a project and how much they hold.

use klappe_datenblatt::Sheet;
use serde::Serialize;
use uuid::Uuid;

use super::views::DayItem;
use crate::session::Session;

/// How much an entry holds, to tell two of one name apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Size {
    pub days: usize,
    pub takes: usize,
}

/// The shown days of the sheet and their takes.
pub(crate) fn size_of(sheet: &Sheet) -> Size {
    let days = sheet.live_days();

    Size {
        days: days.len(),
        takes: days.iter().map(|d| sheet.takes_of(d.id).count()).sum(),
    }
}

/// One day and its takes.
pub(super) fn day_size(sheet: &Sheet, day: Uuid) -> Size {
    Size {
        days: 1,
        takes: sheet.takes_of(day).count(),
    }
}

/// The shown days of a project, the newest first: by date, then by when they were made.
pub(crate) fn days_newest_first(session: &Session, sheet: &Sheet) -> Vec<DayItem> {
    let record = session.close_record();
    let mut days = sheet.live_days();
    days.sort_by_key(|d| std::cmp::Reverse((d.date.v, d.born, d.id)));

    days.into_iter()
        .map(|d| DayItem {
            id: d.id,
            name: d.name.v.clone(),
            date: d.date.v.to_string(),
            close: session.close_of(&record, sheet, d.id),
        })
        .collect()
}
