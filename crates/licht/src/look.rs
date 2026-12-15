//! The settings of the analysis views, kept per phone.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::book::LightError;
use crate::templates::Template;

/// The frames the person may set, width to height: from a narrow column to a wide strip.
const RATIO_RANGE: core::ops::RangeInclusive<f64> = 0.2..=10.0;
const OPACITY_RANGE: core::ops::RangeInclusive<f64> = 0.0..=1.0;

/// One analysis view of the meter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum View {
    Picture,
    FalseColor,
    Mono,
    Wave,
    Scope,
}

/// What the waveform draws: Klappe's own (the wall in stops against its middle, on the coarse
/// grid), the luma of every pixel, the three channels side by side, or one channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum WaveMode {
    #[default]
    Wall,
    Luma,
    Parade,
    Red,
    Green,
    Blue,
}

/// Which signal the black-and-white view shows: the luma or one channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Mono {
    #[default]
    Luma,
    Red,
    Green,
    Blue,
}

/// How the analysis views are set. A view that is not known fails to read.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub frame_on: bool,
    pub frame_ratio: f64,
    pub legend: bool,
    pub false_template: Template,
    pub wave_opacity: f64,
    pub wave_mode: WaveMode,
    /// The vectorscope: twice the reach, twice the brightness, the skin line, the targets.
    pub scope_gain: bool,
    pub scope_bright: bool,
    pub scope_skin: bool,
    pub scope_targets: bool,
    pub mono: Mono,
    /// The look LUT on the picture (`Book::luts`), and whether it is shown.
    pub lut: Option<Uuid>,
    pub lut_on: bool,
    /// The views of the two areas of the upright phone.
    pub top_view: View,
    pub bottom_view: View,
    /// The view as large as the screen on its side; none: all views.
    pub focus: Option<View>,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            frame_on: true,
            frame_ratio: 2.39,
            legend: true,
            false_template: Template::Wall,
            wave_opacity: 1.0,
            wave_mode: WaveMode::Wall,
            scope_gain: false,
            scope_bright: false,
            scope_skin: true,
            scope_targets: true,
            mono: Mono::Luma,
            lut: None,
            lut_on: false,
            top_view: View::FalseColor,
            bottom_view: View::Wave,
            focus: None,
        }
    }
}

fn number(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse().ok()
}

/// The ratio of a width and a height as typed (`2,00` and `1`); none if either is no positive
/// number or the ratio is out of range.
pub fn ratio_of(width: &str, height: &str) -> Option<f64> {
    let (width, height) = (number(width)?, number(height)?);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }

    let ratio = width / height;
    RATIO_RANGE.contains(&ratio).then_some(ratio)
}

impl Look {
    /// Refuses a frame or an opacity no view can show.
    pub fn check(&self) -> Result<(), LightError> {
        if !RATIO_RANGE.contains(&self.frame_ratio) {
            return Err(LightError::Look("frame_ratio"));
        }
        if !OPACITY_RANGE.contains(&self.wave_opacity) {
            return Err(LightError::Look("wave_opacity"));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_defaults_are_valid() {
        let look = Look::default();
        assert_eq!(look.check(), Ok(()));
        assert_eq!((look.frame_ratio, look.focus), (2.39, None));
    }

    #[test]
    fn a_book_without_a_look_reads() {
        let book: crate::Book = serde_norway::from_str("schema: 1\n").unwrap();
        assert_eq!(book.look, Look::default());
        let part: Look = serde_norway::from_str("focus: scope\nwave_mode: parade\n").unwrap();
        assert_eq!(
            (part.focus, part.wave_mode, part.legend),
            (Some(View::Scope), WaveMode::Parade, true)
        );
    }

    // Review #177: a look an earlier build wrote (`focus: ""`) set the whole book aside, with its
    // measurements; only the look goes back to its defaults.
    #[test]
    fn a_book_with_an_unreadable_look_keeps_the_rest() {
        let text = "schema: 1\nsetup:\n  distance_cm: 300\nlook:\n  focus: \"\"\n  legend: false\n";
        let book: crate::Book = serde_norway::from_str(text).unwrap();
        assert_eq!(book.setup.distance_cm, Some(300));
        assert_eq!(book.look, Look::default());
    }

    // Review #177: a look with a wrong number read, and every later setLook was refused.
    #[test]
    fn a_book_with_wrong_numbers_in_its_look_reads_the_defaults() {
        let book: crate::Book =
            serde_norway::from_str("schema: 1\nlook:\n  frame_ratio: 50\n").unwrap();
        assert_eq!(book.look, Look::default());
    }

    #[test]
    fn an_unknown_view_does_not_read() {
        assert!(serde_norway::from_str::<Look>("focus: vectorscope\n").is_err());
        assert!(serde_norway::from_str::<Look>("false_template: sony\n").is_err());
        assert!(serde_norway::from_str::<Look>("top_view: \"\"\n").is_err());
    }

    #[test]
    fn a_wrong_number_is_refused() {
        let wrong = [
            (
                "frame_ratio",
                Look {
                    frame_ratio: 0.1,
                    ..Look::default()
                },
            ),
            (
                "frame_ratio",
                Look {
                    frame_ratio: 11.0,
                    ..Look::default()
                },
            ),
            (
                "wave_opacity",
                Look {
                    wave_opacity: 1.5,
                    ..Look::default()
                },
            ),
            (
                "wave_opacity",
                Look {
                    wave_opacity: -0.1,
                    ..Look::default()
                },
            ),
        ];
        for (field, look) in wrong {
            assert_eq!(look.check(), Err(LightError::Look(field)), "{field}");
        }
    }

    #[test]
    fn a_ratio_is_typed_as_two_numbers() {
        assert_eq!(ratio_of("2,00", "1"), Some(2.0));
        assert_eq!(ratio_of(" 2.39 ", "1"), Some(2.39));
        let wide = ratio_of("1920", "1080").unwrap();
        assert!((wide - 16.0 / 9.0).abs() < 1e-9);
        for (w, h) in [("0", "1"), ("", "1"), ("x", "1"), ("1", "100"), ("2", "-1")] {
            assert_eq!(ratio_of(w, h), None, "{w}:{h}");
        }
    }
}
