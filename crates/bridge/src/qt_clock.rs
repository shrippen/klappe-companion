//! The clock of the session: Qt's local time with the device's UTC offset, so the time
//! zone of an Android phone is right.
// cxx-qt-lib's `QDateTime` needs no unsafe here.

use companion_services::{stamp_at, Clock, Stamp};
use cxx_qt_lib::{QDateTime, QTimeZone};

#[derive(Debug)]
pub struct QtClock;

impl Clock for QtClock {
    fn now(&self) -> Stamp {
        let now = QDateTime::current_date_time();

        stamp_at(now.to_secs_since_epoch(), now.offset_from_utc())
    }

    fn offset_at(&self, unix_secs: i64) -> i32 {
        let zone = QTimeZone::system_time_zone();

        QDateTime::from_secs_since_epoch(unix_secs, &zone).offset_from_utc()
    }
}
