//! The days of a project and how much they hold.

use klappe_datenblatt::{Sheet, Target};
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

/// What the module's tile on the start page says of a day.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct DayTile {
    pub takes: usize,
    /// The entries with an empty required field, counted as in the day's view (`open_count`).
    pub open: usize,
}

pub(crate) fn day_tile(sheet: &Sheet, day: Uuid) -> DayTile {
    let takes = sheet.takes_of(day).map(|t| Target::Take(t.id));
    let splats = sheet.splats_of(day).map(|s| Target::Splat(s.id));
    let open = takes
        .chain(splats)
        .chain([Target::Day(day)])
        .filter(|target| sheet.gaps(*target).is_ok_and(|gaps| !gaps.is_empty()))
        .count();

    DayTile {
        takes: sheet.takes_of(day).count(),
        open,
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
