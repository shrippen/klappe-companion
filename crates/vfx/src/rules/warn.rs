//! Scan light warning (LF-21). Never blocks; the UI shows the text for the key.

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Settings, Sheet};
use crate::stamp::Stamp;

const SECS_PER_HOUR: f64 = 3600.0;

/// Why the scan may not match the take's light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScanWarning {
    /// Scan and take are further apart than `Settings::scan_gap_h`.
    GapTooLarge,
    /// One is inside the daylight window, the other is not.
    DayNightChange,
}

impl ScanWarning {
    pub fn key(&self) -> &'static str {
        match self {
            ScanWarning::GapTooLarge => "vfx.warn.scan_gap",
            ScanWarning::DayNightChange => "vfx.warn.scan_day_night",
        }
    }
}

/// A warning about one take.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    pub take_id: Uuid,
    pub kind: ScanWarning,
}

impl Settings {
    /// Warnings for a scan taken at `scan` and a take at `take`; local time of each stamp's
    /// own offset decides day or night.
    pub fn scan_light(&self, scan: &Stamp, take: &Stamp) -> Vec<ScanWarning> {
        let mut out = Vec::new();
        let gap_secs = scan.secs_since(take).abs() as f64;
        if gap_secs > self.scan_gap_h * SECS_PER_HOUR {
            out.push(ScanWarning::GapTooLarge);
        }
        if self.is_day(scan) != self.is_day(take) {
            out.push(ScanWarning::DayNightChange);
        }

        out
    }

    /// Inside `[day_start, day_end)`; a window that ends before it starts wraps midnight.
    fn is_day(&self, at: &Stamp) -> bool {
        let t = at.local().time();
        if self.day_start <= self.day_end {
            return t >= self.day_start && t < self.day_end;
        }

        t >= self.day_start || t < self.day_end
    }
}

impl Sheet {
    /// Warnings for every take of a run; none while the run has no scan time.
    pub fn scan_warnings(&self, run_id: Uuid) -> Result<Vec<Warning>, VfxError> {
        let Some(scan) = self.run(run_id)?.scan.time else {
            return Ok(Vec::new());
        };

        let mut out = Vec::new();
        for setup in self.setups_of(run_id) {
            for take in self.takes_of(setup.id) {
                let kinds = self.settings.scan_light(&scan, &take.time);
                out.extend(kinds.into_iter().map(|kind| Warning {
                    take_id: take.id,
                    kind,
                }));
            }
        }

        Ok(out)
    }
}
