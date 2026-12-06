//! The time source. The platform implements it (Qt knows the device's time zone); the
//! crate never reads the system clock itself.

use std::fmt::Debug;

use jiff::tz::Offset;
use jiff::Timestamp;
use klappe_datenblatt::Stamp;

/// "Now", with the offset of the device's time zone.
pub trait Clock: Debug {
    fn now(&self) -> Stamp;

    /// The device's UTC offset in seconds at the instant `unix_secs`, which differs from
    /// now's across a change between summer and winter time. Now's offset unless the platform
    /// knows the time zone.
    fn offset_at(&self, _unix_secs: i64) -> i32 {
        self.now().offset().seconds()
    }
}

/// The stamp for `unix_secs` read in an offset of `offset_secs` east of UTC; for the
/// platform's clock. A value out of range falls back to the epoch or UTC.
pub fn stamp_at(unix_secs: i64, offset_secs: i32) -> Stamp {
    let at = Timestamp::from_second(unix_secs).unwrap_or(Timestamp::UNIX_EPOCH);
    let offset = Offset::from_seconds(offset_secs).unwrap_or(Offset::UTC);

    Stamp::new(at, offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_offset_is_kept() {
        let stamp = stamp_at(1_780_000_000, 3600);

        assert_eq!(stamp.timestamp().as_second(), 1_780_000_000);
        assert!(stamp.to_string().ends_with("+01:00"));
    }

    #[test]
    fn a_wild_offset_reads_as_utc() {
        assert!(stamp_at(0, i32::MAX).to_string().ends_with("+00:00"));
    }
}
