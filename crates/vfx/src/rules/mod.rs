//! The sheet's rules as pure functions: no clock, no files.

mod build;
mod points;
mod remove;
mod warn;

pub use points::{gaps, open, progress, Gap, Kind, Point, Progress, Target};
pub use warn::{ScanWarning, Warning};
