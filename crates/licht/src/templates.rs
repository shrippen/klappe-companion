//! False colour templates of camera and monitor makers: which band of the picture's signal gets
//! which colour. Levels are Rec.709 luma of the shown picture, 0 black to 1 white (percent / 100).
//!
//!   0 ──────────────────────────────────────────────── 1
//!   ▓purple▓blue      ▓green▓     ▓pink▓      ▓yellow▓red▓   (ARRI)
//!
//! A level outside every band is shown as grey. Sources, as of 15.12.2026:
//! - ARRI: SmallHD's guide, "ARRI color spectrum" (guide.smallhd.com, exposure assist).
//! - RED: RED's operation guide, false colour "Video" mode (docs.red.com, IRE of the video out).
//! - Blackmagic: Pocket Cinema Camera manual, false colour chart (a picture: levels read off it
//!   between its marks 18 % grey = 38,4 %, 80 % and 95 %).
//! - SmallHD: its "Spectrum" scale has no published levels; here pink, blue, green, yellow and
//!   red spread evenly from black to white.

use serde::{Deserialize, Serialize};

/// A maker's false colour scale; `Wall` is Klappe's own: the wall in stops against its middle,
/// measured on the coarse grid, not per pixel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum Template {
    #[default]
    Wall,
    Arri,
    Red,
    Blackmagic,
    Smallhd,
}

impl Template {
    /// In the order offered.
    pub const ALL: [Self; 5] = [
        Self::Wall,
        Self::Arri,
        Self::Red,
        Self::Blackmagic,
        Self::Smallhd,
    ];
}

/// The colours of the makers' scales, named as Kante names them (`KanteStyle.exposureColor`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Exposure {
    Purple,
    Blue,
    Teal,
    Green,
    Pink,
    Straw,
    Yellow,
    Orange,
    Red,
}

impl Exposure {
    /// From the darkest levels to the brightest, as the makers use them.
    pub const ALL: [Self; 9] = [
        Self::Purple,
        Self::Blue,
        Self::Teal,
        Self::Green,
        Self::Pink,
        Self::Straw,
        Self::Yellow,
        Self::Orange,
        Self::Red,
    ];
}

/// One band: levels from `from` to `to` (0..=1) take `color`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Band {
    pub from: f64,
    pub to: f64,
    pub color: Exposure,
}

const fn band(from_percent: f64, to_percent: f64, color: Exposure) -> Band {
    Band {
        from: from_percent / 100.0,
        to: to_percent / 100.0,
        color,
    }
}

const ARRI: [Band; 6] = [
    band(0.0, 2.5, Exposure::Purple),
    band(2.5, 4.0, Exposure::Blue),
    band(38.0, 42.0, Exposure::Green),
    band(52.0, 56.0, Exposure::Pink),
    band(97.0, 99.0, Exposure::Yellow),
    band(99.0, 100.0, Exposure::Red),
];

const RED: [Band; 9] = [
    band(0.0, 4.0, Exposure::Purple),
    band(4.0, 6.0, Exposure::Blue),
    band(10.0, 12.0, Exposure::Teal),
    band(41.0, 48.0, Exposure::Green),
    band(61.0, 70.0, Exposure::Pink),
    band(92.0, 93.0, Exposure::Straw),
    band(94.0, 95.0, Exposure::Yellow),
    band(96.0, 98.0, Exposure::Orange),
    band(99.0, 100.0, Exposure::Red),
];

const BLACKMAGIC: [Band; 6] = [
    band(0.0, 5.0, Exposure::Purple),
    band(5.0, 15.0, Exposure::Blue),
    band(34.0, 43.0, Exposure::Green),
    band(50.0, 58.0, Exposure::Pink),
    band(80.0, 95.0, Exposure::Yellow),
    band(95.0, 100.0, Exposure::Red),
];

const SMALLHD: [Band; 5] = [
    band(0.0, 20.0, Exposure::Pink),
    band(20.0, 40.0, Exposure::Blue),
    band(40.0, 60.0, Exposure::Green),
    band(60.0, 80.0, Exposure::Yellow),
    band(80.0, 100.0, Exposure::Red),
];

/// The bands of a template, darkest first; none for `Wall`.
pub fn bands(template: Template) -> &'static [Band] {
    match template {
        Template::Wall => &[],
        Template::Arri => &ARRI,
        Template::Red => &RED,
        Template::Blackmagic => &BLACKMAGIC,
        Template::Smallhd => &SMALLHD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL: [Template; 4] = [
        Template::Arri,
        Template::Red,
        Template::Blackmagic,
        Template::Smallhd,
    ];

    #[test]
    fn bands_rise_and_stay_within_the_signal() {
        for template in ALL {
            let list = bands(template);
            assert!(!list.is_empty(), "{template:?}");
            for pair in list.windows(2) {
                assert!(pair[0].to <= pair[1].from, "{template:?}: {pair:?}");
            }
            for b in list {
                assert!(
                    0.0 <= b.from && b.from < b.to && b.to <= 1.0,
                    "{template:?}: {b:?}"
                );
            }
        }
    }

    #[test]
    fn middle_grey_is_green_where_the_maker_says() {
        let green = |t| {
            bands(t)
                .iter()
                .find(|b| b.color == Exposure::Green)
                .copied()
        };
        assert_eq!(
            green(Template::Arri).map(|b| (b.from, b.to)),
            Some((0.38, 0.42))
        );
        assert_eq!(
            green(Template::Red).map(|b| (b.from, b.to)),
            Some((0.41, 0.48))
        );
        let bmd = green(Template::Blackmagic).unwrap();
        assert!(
            bmd.from < 0.384 && 0.384 < bmd.to,
            "Blackmagic marks 18 % grey at 38,4 %"
        );
    }

    #[test]
    fn the_wall_has_no_bands_and_red_fits_kantes_ten() {
        assert!(bands(Template::Wall).is_empty());
        assert!(ALL.iter().all(|&t| bands(t).len() <= 10));
    }
}
