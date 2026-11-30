//! The date a time input starts with. A time is always entered with its date; this is the
//! date the page offers first.

use jiff::civil::Date;

use crate::stamp::Stamp;

/// The date to offer for a time of an entity: the date of its own time if it has one; else
/// today if the shooting day is today or yesterday (the night after a shooting day belongs to
/// it); else the shooting day's own date.
pub fn default_date(own: Option<&Stamp>, day: Date, now: &Stamp) -> Date {
    if let Some(own) = own {
        return own.local().date();
    }

    let today = now.local().date();
    let recent = day == today || today.yesterday().is_ok_and(|yesterday| yesterday == day);
    if recent {
        return today;
    }

    day
}
