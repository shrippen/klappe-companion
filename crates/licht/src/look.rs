//! The settings of the analysis views, kept per phone.

use serde::{Deserialize, Serialize};

use crate::book::LightError;

const RATIO_RANGE: core::ops::RangeInclusive<f64> = 0.2..=10.0;
const OPACITY_RANGE: core::ops::RangeInclusive<f64> = 0.0..=1.0;
const TEMPLATES: [&str; 5] = ["wall", "arri", "red", "blackmagic", "smallhd"];
const WAVES: [&str; 5] = ["luma", "parade", "red", "green", "blue"];
const MONOS: [&str; 4] = ["luma", "red", "green", "blue"];
const VIEWS: [&str; 5] = ["picture", "false_color", "wave", "scope", "mono"];

/// How the analysis views are set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub frame_on: bool,
    pub frame_ratio: f64,
    pub lut_on: bool,
    pub legend: bool,
    pub false_template: String,
    pub wave_opacity: f64,
    pub wave_mode: String,
    pub scope_gain: bool,
    pub scope_bright: bool,
    pub scope_skin: bool,
    pub scope_targets: bool,
    pub mono: String,
    /// The views of the two portrait areas; `focus` is the big one in landscape, empty: the grid.
    pub top_view: String,
    pub bottom_view: String,
    pub focus: String,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            frame_on: true,
            frame_ratio: 2.39,
            lut_on: false,
            legend: true,
            false_template: "wall".into(),
            wave_opacity: 1.0,
            wave_mode: "luma".into(),
            scope_gain: false,
            scope_bright: false,
            scope_skin: true,
            scope_targets: true,
            mono: "luma".into(),
            top_view: "false_color".into(),
            bottom_view: "wave".into(),
            focus: String::new(),
        }
    }
}

fn one_of(field: &'static str, value: &str, allowed: &[&str]) -> Result<(), LightError> {
    if allowed.contains(&value) {
        return Ok(());
    }

    Err(LightError::Look(field))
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
    /// Refuses a setting no view can show.
    pub fn check(&self) -> Result<(), LightError> {
        if !RATIO_RANGE.contains(&self.frame_ratio) {
            return Err(LightError::Look("frame_ratio"));
        }
        if !OPACITY_RANGE.contains(&self.wave_opacity) {
            return Err(LightError::Look("wave_opacity"));
        }
        one_of("false_template", &self.false_template, &TEMPLATES)?;
        one_of("wave_mode", &self.wave_mode, &WAVES)?;
        one_of("mono", &self.mono, &MONOS)?;
        one_of("top_view", &self.top_view, &VIEWS)?;
        one_of("bottom_view", &self.bottom_view, &VIEWS)?;
        if self.focus.is_empty() {
            return Ok(());
        }

        one_of("focus", &self.focus, &VIEWS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Change = fn(&mut Look);

    #[test]
    fn the_defaults_are_valid() {
        let look = Look::default();

        assert_eq!(look.check(), Ok(()));
        assert!(look.frame_on && look.scope_skin && !look.lut_on);
        assert_eq!((look.frame_ratio, look.focus.as_str()), (2.39, ""));
    }

    #[test]
    fn a_book_without_a_look_reads() {
        let book: crate::Book = serde_norway::from_str("schema: 1\n").unwrap();

        assert_eq!(book.look, Look::default());
        let part: Look = serde_norway::from_str("mono: red\n").unwrap();
        assert_eq!((part.mono.as_str(), part.legend), ("red", true));
    }

    #[test]
    fn a_wrong_setting_is_refused() {
        let wrong: [(&str, Change); 9] = [
            ("frame_ratio", |l| l.frame_ratio = 0.1),
            ("frame_ratio", |l| l.frame_ratio = 11.0),
            ("wave_opacity", |l| l.wave_opacity = 1.5),
            ("false_template", |l| l.false_template = "x".into()),
            ("wave_mode", |l| l.wave_mode = "x".into()),
            ("mono", |l| l.mono = "parade".into()),
            ("top_view", |l| l.top_view = String::new()),
            ("bottom_view", |l| l.bottom_view = "x".into()),
            ("focus", |l| l.focus = "x".into()),
        ];
        for (field, change) in wrong {
            let mut look = Look::default();
            change(&mut look);
            assert_eq!(look.check(), Err(LightError::Look(field)), "{field}");
        }
    }

    #[test]
    fn a_ratio_is_typed_as_two_numbers() {
        assert_eq!(ratio_of("2,00", "1"), Some(2.0));
        assert_eq!(ratio_of(" 2.5 ", "1,25"), Some(2.0));
        assert_eq!(ratio_of("1920", "1080"), Some(1920.0 / 1080.0));
        for (w, h) in [
            ("0", "1"),
            ("1", "0"),
            ("", "1"),
            ("x", "1"),
            ("1", "100"),
            ("-2", "1"),
        ] {
            assert_eq!(ratio_of(w, h), None, "{w}:{h}");
        }
    }

    #[test]
    fn a_focus_view_is_allowed() {
        let look = Look {
            focus: "scope".into(),
            wave_opacity: 0.0,
            ..Look::default()
        };

        assert_eq!(look.check(), Ok(()));
    }
}
