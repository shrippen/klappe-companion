//! A false colour template of the project's own (E-29): begun as a copy of a scale shown, its
//! bands changed as typed in percent.
//!
//! ```text
//! 0 ─▓▓▓───▓▓──────────────────────── 100 %     a new band goes into the widest gap
//!                 └── here ──┘
//! ```

use serde::Deserialize;

use crate::look::typed;
use crate::material::{FalseColor, Spec};
use crate::templates::{Band, Exposure};

/// As many as Kante's false colour layer shows.
pub const MOST_BANDS: usize = 10;
/// How wide a new band is, where there is room.
const NEW_WIDTH: f64 = 0.05;
/// A gap narrower than this is none.
const LEAST_GAP: f64 = 0.001;

/// A band as the person typed it: percent, with a comma or a point.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TypedBand {
    pub from: String,
    pub to: String,
    pub color: Exposure,
}

impl FalseColor {
    /// From what was typed, the darkest band first; none if the bands cannot be shown: no numbers,
    /// outside 0 to 100 %, one over another, or none at all.
    pub fn from_typed(name: &str, bands: &[TypedBand]) -> Option<Self> {
        let mut read = bands.iter().map(band).collect::<Option<Vec<_>>>()?;
        read.sort_by(|a, b| a.from.total_cmp(&b.from));
        let template = Self {
            name: name.trim().to_string(),
            bands: read,
        };
        let shown = !template.bands.is_empty() && template.bands.len() <= MOST_BANDS;

        (shown && template.is_valid()).then_some(template)
    }

    /// With one more band in the middle of the widest gap, in a colour not used yet; none if
    /// there is no room.
    pub fn with_band(&self) -> Option<Self> {
        let color = Exposure::ALL
            .into_iter()
            .find(|c| self.bands.iter().all(|b| b.color != *c))
            .unwrap_or(Exposure::Green);
        let (from, to) = self.widest_gap();
        if self.bands.len() >= MOST_BANDS || to - from < LEAST_GAP {
            return None;
        }
        let half = NEW_WIDTH.min(to - from) / 2.0;
        let middle = (from + to) / 2.0;
        let mut more = self.clone();
        more.bands.push(Band {
            from: middle - half,
            to: middle + half,
            color,
        });
        more.bands.sort_by(|a, b| a.from.total_cmp(&b.from));

        Some(more)
    }

    /// Where the widest stretch without a band begins and ends.
    fn widest_gap(&self) -> (f64, f64) {
        let mut edge = 0.0;
        let mut widest = (0.0, 0.0);
        let starts = self.bands.iter().map(|b| (b.from, b.to));
        for (from, to) in starts.chain([(1.0, 1.0)]) {
            if from - edge > widest.1 - widest.0 {
                widest = (edge, from);
            }
            edge = to;
        }

        widest
    }
}

fn band(text: &TypedBand) -> Option<Band> {
    Some(Band {
        from: typed(&text.from)? / 100.0,
        to: typed(&text.to)? / 100.0,
        color: text.color,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(from: &str, to: &str, color: Exposure) -> TypedBand {
        TypedBand {
            from: from.to_string(),
            to: to.to_string(),
            color,
        }
    }

    #[test]
    fn bands_are_read_as_typed_and_sorted() {
        let typed = [
            at("90", "100", Exposure::Red),
            at("38,5", "42.5", Exposure::Green),
        ];
        let read = FalseColor::from_typed(" Nacht ", &typed).unwrap();
        assert_eq!(read.name, "Nacht");
        assert_eq!((read.bands[0].from, read.bands[0].to), (0.385, 0.425));
        assert_eq!(read.bands[1].color, Exposure::Red);
    }

    #[test]
    fn bands_that_cannot_be_shown_are_refused() {
        let green = || at("40", "50", Exposure::Green);
        for wrong in [
            vec![],
            vec![at("x", "50", Exposure::Green)],
            vec![at("50", "40", Exposure::Green)],
            vec![at("90", "101", Exposure::Green)],
            vec![green(), at("49", "60", Exposure::Red)],
        ] {
            assert_eq!(FalseColor::from_typed("", &wrong), None, "{wrong:?}");
        }
        assert!(FalseColor::from_typed("", &[green(), at("50", "60", Exposure::Red)]).is_some());
    }

    #[test]
    fn a_new_band_goes_into_the_widest_gap() {
        let one = FalseColor::from_typed("", &[at("0", "40", Exposure::Purple)]).unwrap();
        let two = one.with_band().unwrap();
        let new = two.bands[1];
        assert!((new.from - 0.675).abs() < 1e-9 && (new.to - 0.725).abs() < 1e-9);
        assert_eq!(new.color, Exposure::Blue);
        assert!(two.is_valid());

        let full = FalseColor::from_typed("", &[at("0", "100", Exposure::Red)]).unwrap();
        assert_eq!(full.with_band(), None);
    }
}
