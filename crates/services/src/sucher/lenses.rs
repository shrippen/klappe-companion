//! The focal lengths the Sucher offers in a project: a set of primes, or a zoom lens turned freely
//! between two ends (owner, 15.12.2026); and how far this phone's own lenses differ from what they
//! say of themselves (`linse.yaml`).

use serde::{Deserialize, Serialize};

use super::look::FinderPrefs;
use crate::error::ServiceError;
use crate::memo::{self, Memo};
use crate::session::Session;

/// The focal lengths a lens can have, in mm.
const FOCAL_MIN: f64 = 1.0;
const FOCAL_MAX: f64 = 2000.0;
const STANDARD_SET: [f64; 6] = [18.0, 25.0, 35.0, 50.0, 85.0, 135.0];
/// A phone's lens is never this far from what it says; beyond, something else was matched.
const SCALE_MIN: f64 = 0.5;
const SCALE_MAX: f64 = 2.0;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LensKind {
    /// One of the primes in the set.
    #[default]
    Set,
    /// Anything between the two ends.
    Zoom,
}

/// Both are kept, so switching between them loses nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct FinderLenses {
    pub kind: LensKind,
    /// The primes in mm, the shortest first.
    pub set: Vec<f64>,
    /// The zoom lens, in mm.
    pub zoom_min: f64,
    pub zoom_max: f64,
}

impl Default for FinderLenses {
    fn default() -> Self {
        Self {
            kind: LensKind::Set,
            set: STANDARD_SET.to_vec(),
            zoom_min: STANDARD_SET[0],
            zoom_max: STANDARD_SET[STANDARD_SET.len() - 1],
        }
    }
}

impl FinderLenses {
    /// In order and each once; an error where the Sucher would have nothing to turn.
    fn checked(mut self) -> Result<Self, ServiceError> {
        let ends = [self.zoom_min, self.zoom_max];
        let bad = self.set.iter().chain(&ends).find(|mm| !is_focal(**mm));
        if let Some(mm) = bad {
            return Err(bad_focal(*mm));
        }
        if self.zoom_min >= self.zoom_max {
            return Err(bad_focal(self.zoom_max));
        }
        if self.set.is_empty() {
            return Err(bad_focal(0.0));
        }
        self.set.sort_by(f64::total_cmp);
        self.set.dedup();

        Ok(self)
    }
}

/// This phone's lens, matched once beside a film camera. It stays on this phone: another one's lens
/// is another.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct OwnLens {
    /// The true focal length over the one the phone tells.
    scale: Option<f64>,
}

impl Memo for OwnLens {
    const DOC: &'static str = "linse";
}

fn is_focal(mm: f64) -> bool {
    (FOCAL_MIN..=FOCAL_MAX).contains(&mm)
}

fn bad_focal(mm: f64) -> ServiceError {
    ServiceError::Unknown {
        what: "focal length",
        name: mm.to_string(),
    }
}

/// A focal length as typed, with a comma or a point, in tenths of a mm ("32,5" or "32.5 mm").
pub fn parse_focal(text: &str) -> Option<f64> {
    let number = text.trim().trim_end_matches("mm").trim().replace(',', ".");
    let mm = (number.parse::<f64>().ok()? * 10.0).round() / 10.0;

    is_focal(mm).then_some(mm)
}

impl Session {
    pub fn sucher_lenses(&self) -> FinderLenses {
        self.finder_prefs().lenses
    }

    /// Keeps the lenses given as JSON, as `sucher_lenses` has them.
    pub fn sucher_set_lenses(&mut self, json: &str) -> Result<(), ServiceError> {
        let lenses = serde_json::from_str::<FinderLenses>(json)?.checked()?;

        self.save_finder(FinderPrefs {
            lenses,
            ..self.finder_prefs()
        })
    }

    /// This phone's true focal length over the one it tells; 1 until it was matched.
    pub fn sucher_scale(&self) -> f64 {
        memo::read_or_default::<OwnLens>(self.store())
            .scale
            .unwrap_or(1.0)
    }

    pub fn sucher_set_scale(&mut self, scale: f64) -> Result<(), ServiceError> {
        if !(SCALE_MIN..=SCALE_MAX).contains(&scale) {
            return Err(ServiceError::Unknown {
                what: "focal scale",
                name: scale.to_string(),
            });
        }

        memo::write(self.store(), &OwnLens { scale: Some(scale) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_focal_length_is_read_as_typed() {
        assert_eq!(parse_focal("32,5"), Some(32.5));
        assert_eq!(parse_focal(" 18.04 mm"), Some(18.0));
        for text in ["", "weit", "0", "-5", "3000", "NaN"] {
            assert_eq!(parse_focal(text), None, "{text}");
        }
    }

    #[test]
    fn the_set_is_in_order_and_never_empty() {
        let lenses = |set: &[f64], zoom_min, zoom_max| FinderLenses {
            set: set.to_vec(),
            zoom_min,
            zoom_max,
            ..FinderLenses::default()
        };

        let good = lenses(&[50.0, 21.0, 50.0], 24.0, 70.0).checked().unwrap();
        assert_eq!(good.set, [21.0, 50.0]);
        assert!(lenses(&[], 24.0, 70.0).checked().is_err());
        assert!(lenses(&[f64::NAN], 24.0, 70.0).checked().is_err());
        assert!(lenses(&[50.0], 70.0, 24.0).checked().is_err());
        assert!(lenses(&[50.0], 50.0, 50.0).checked().is_err());
    }
}
