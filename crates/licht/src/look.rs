//! The settings of the analysis views, kept per phone.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::book::LightError;
use crate::templates::Template;

/// The frames the person may set, width to height: from a narrow column to a wide strip.
pub(crate) const RATIO_RANGE: core::ops::RangeInclusive<f64> = 0.2..=10.0;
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
    /// Measures a greenscreen: the wall's numbers and warnings, the grey card. Without it the page
    /// is a plain monitor (owner, 15.12.2026).
    pub greenscreen: bool,
    pub frame_on: bool,
    pub frame_ratio: f64,
    pub legend: bool,
    /// The false colour of the monitor, and of the greenscreen: only there is a wall to show.
    pub false_template: Template,
    /// A template of the project's own on the monitor, in place of the maker's.
    pub false_own: Option<Uuid>,
    pub green_template: Template,
    pub wave_opacity: f64,
    /// The waveform of the monitor, and of the greenscreen.
    pub wave_mode: WaveMode,
    pub green_wave: WaveMode,
    /// The vectorscope: twice the reach, twice the brightness, the skin line, the targets.
    pub scope_gain: bool,
    pub scope_bright: bool,
    pub scope_skin: bool,
    pub scope_targets: bool,
    pub mono: Mono,
    /// The look LUT on the picture (`Material::luts`), and whether it is shown.
    pub lut: Option<Uuid>,
    pub lut_on: bool,
    /// The view shown; the meter opens with the one used last.
    pub view: View,
    /// The picture is cropped to the screen's edge; otherwise the whole sensor shows (open gate).
    pub fill: bool,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            greenscreen: false,
            frame_on: true,
            frame_ratio: 2.39,
            legend: true,
            false_template: Template::Arri,
            false_own: None,
            green_template: Template::Wall,
            wave_opacity: 1.0,
            wave_mode: WaveMode::Luma,
            green_wave: WaveMode::Wall,
            scope_gain: false,
            scope_bright: false,
            scope_skin: true,
            scope_targets: true,
            mono: Mono::Luma,
            lut: None,
            lut_on: false,
            view: View::FalseColor,
            fill: false,
        }
    }
}

/// A number as a person types it, with a comma or a point.
pub(crate) fn typed(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse().ok()
}

/// The ratio of a width and a height as typed (`2,00` and `1`); none if either is no positive
/// number or the ratio is out of range.
pub(crate) fn ratio_of(width: &str, height: &str) -> Option<f64> {
    let (width, height) = (typed(width)?, typed(height)?);
    if width <= 0.0 || height <= 0.0 {
        return None;
    }

    let ratio = width / height;
    RATIO_RANGE.contains(&ratio).then_some(ratio)
}

impl Look {
    /// The false colour of the mode shown.
    pub fn template(&self) -> Template {
        if self.greenscreen {
            self.green_template
        } else {
            self.false_template
        }
    }

    /// The project's own template, where it is shown.
    pub fn own_template(&self) -> Option<Uuid> {
        self.false_own.filter(|_| !self.greenscreen)
    }

    /// The waveform of the mode shown.
    pub fn wave(&self) -> WaveMode {
        if self.greenscreen {
            self.green_wave
        } else {
            self.wave_mode
        }
    }

    /// A look from before the two modes: the wall's own views moved to the greenscreen, the monitor
    /// takes its defaults in their place.
    pub(crate) fn mended(mut self) -> Self {
        let fresh = Self::default();
        if self.false_template == Template::Wall {
            self.false_template = fresh.false_template;
        }
        if self.wave_mode == WaveMode::Wall {
            self.wave_mode = fresh.wave_mode;
        }

        self
    }

    /// Refuses what no view can show: a frame, an opacity, the wall without a greenscreen.
    pub fn check(&self) -> Result<(), LightError> {
        if !RATIO_RANGE.contains(&self.frame_ratio) {
            return Err(LightError::Look("frame_ratio"));
        }
        if !OPACITY_RANGE.contains(&self.wave_opacity) {
            return Err(LightError::Look("wave_opacity"));
        }
        if self.false_template == Template::Wall {
            return Err(LightError::Look("false_template"));
        }
        if self.wave_mode == WaveMode::Wall {
            return Err(LightError::Look("wave_mode"));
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
        assert_eq!(
            (look.frame_ratio, look.view, look.fill),
            (2.39, View::FalseColor, false)
        );
    }

    // The monitor has no wall to show (owner, 15.12.2026); each mode keeps its own choice.
    #[test]
    fn each_mode_has_its_own_false_colour() {
        let monitor = Look {
            false_template: Template::Red,
            ..Look::default()
        };
        assert_eq!(monitor.template(), Template::Red);
        let green = Look {
            greenscreen: true,
            ..monitor
        };
        assert_eq!(green.template(), Template::Wall);
    }

    #[test]
    fn a_look_from_before_the_modes_keeps_the_rest() {
        let text = "schema: 1\nlooks:\n  00000000-0000-0000-0000-000000000000:\n    false_template: wall\n    wave_mode: wall\n    mono: green\n";
        let book: crate::Book = serde_norway::from_str(text).unwrap();
        let expected = Look {
            mono: Mono::Green,
            ..Look::default()
        };
        assert_eq!(book.look(None), expected);
    }

    #[test]
    fn a_book_without_a_look_reads() {
        let book: crate::Book = serde_norway::from_str("schema: 1\n").unwrap();
        assert_eq!(book.look(None), Look::default());
        let part: Look = serde_norway::from_str("view: scope\nwave_mode: parade\n").unwrap();
        assert_eq!(
            (part.view, part.wave_mode, part.legend),
            (View::Scope, WaveMode::Parade, true)
        );
    }

    // Review #177: a look an earlier build wrote (`view: ""`) set the whole book aside, with its
    // measurements; only the look goes back to its defaults.
    #[test]
    fn a_book_with_an_unreadable_look_keeps_the_rest() {
        let text = "schema: 1\nsetup:\n  distance_cm: 300\nlooks:\n  00000000-0000-0000-0000-000000000000:\n    view: \"\"\n    legend: false\n";
        let book: crate::Book = serde_norway::from_str(text).unwrap();
        assert_eq!(book.setup.distance_cm, Some(300));
        assert_eq!(book.look(None), Look::default());
    }

    // Review #185: a picture kept in a view a later app no longer knows set the measurements aside.
    #[test]
    fn a_picture_of_an_unknown_view_keeps_the_rest() {
        let text = "schema: 1\nsetup:\n  distance_cm: 300\npictures:\n- id: 00000000-0000-0000-0000-000000000001\n  name: Bild 1\n  at: 2026-12-15T10:00:00Z\n  file: a.jpg\n  look:\n    view: \"\"\n";
        let book: crate::Book = serde_norway::from_str(text).unwrap();
        assert_eq!(book.setup.distance_cm, Some(300));
        assert_eq!(book.pictures.len(), 1);
    }

    // Review #177: a look with a wrong number read, and every later setLook was refused.
    #[test]
    fn a_book_with_wrong_numbers_in_its_look_reads_the_defaults() {
        let book: crate::Book = serde_norway::from_str(
            "schema: 1\nlooks:\n  00000000-0000-0000-0000-000000000000:\n    frame_ratio: 50\n",
        )
        .unwrap();
        assert_eq!(book.look(None), Look::default());
    }

    #[test]
    fn an_unknown_view_does_not_read() {
        assert!(serde_norway::from_str::<Look>("view: vectorscope\n").is_err());
        assert!(serde_norway::from_str::<Look>("false_template: sony\n").is_err());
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
            (
                "false_template",
                Look {
                    false_template: Template::Wall,
                    ..Look::default()
                },
            ),
            (
                "wave_mode",
                Look {
                    wave_mode: WaveMode::Wall,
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
