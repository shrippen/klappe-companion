//! Today and the device's clock for the demo data.

use companion_services::{stamp_at, Clock, Stamp};
use jiff::civil::Date;
use jiff::tz::TimeZone;
use jiff::{Span, Timestamp};

use crate::error::DemoError;

/// The prefix of a day relative to today in the world: `@date-1` is yesterday.
const RELATIVE_DAY: &str = "@date";

/// The real clock at a fixed offset east of UTC.
#[derive(Debug)]
pub struct DemoClock {
    offset_secs: i32,
}

impl DemoClock {
    pub fn new(offset_secs: i32) -> Self {
        Self { offset_secs }
    }

    /// Today where the clock is: `DEMO_TODAY` (`2026-12-16`) fixes it.
    pub(crate) fn today(&self, fixed: Option<&str>) -> Result<Date, DemoError> {
        if let Some(text) = fixed {
            return text
                .parse()
                .map_err(|_| DemoError::BadDate(text.to_string()));
        }
        let local = Timestamp::now().as_second() + i64::from(self.offset_secs);
        let at =
            Timestamp::from_second(local).map_err(|_| DemoError::BadDate(local.to_string()))?;

        Ok(at.to_zoned(TimeZone::UTC).date())
    }
}

impl Clock for DemoClock {
    fn now(&self) -> Stamp {
        stamp_at(Timestamp::now().as_second(), self.offset_secs)
    }
}

/// A day of the world as `YYYY-MM-DD`: `@date-1` is the day before `today`.
pub fn day_of(text: &str, today: Date) -> Result<String, DemoError> {
    let bad = || DemoError::BadDate(text.to_string());
    let days: i64 = text
        .strip_prefix(RELATIVE_DAY)
        .and_then(|rest| rest.parse().ok())
        .ok_or_else(bad)?;
    let date = today
        .checked_add(Span::new().days(days))
        .map_err(|_| bad())?;

    Ok(date.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_day_counts_from_today() {
        let today: Date = "2026-12-16".parse().unwrap_or_default();

        assert_eq!(day_of("@date+0", today).unwrap_or_default(), "2026-12-16");
        assert_eq!(day_of("@date-1", today).unwrap_or_default(), "2026-12-15");
        assert_eq!(day_of("@date+20", today).unwrap_or_default(), "2027-01-05");
    }

    #[test]
    fn a_plain_date_is_refused() {
        let today: Date = "2026-12-16".parse().unwrap_or_default();

        assert!(day_of("2026-12-16", today).is_err());
    }
}
