//! A camera picture as a coarse grid of linear light.

use serde::{Deserialize, Serialize};

/// Numbers per cell in `cells`: Y, Cb, Cr.
const PARTS: usize = 3;
/// Cb and Cr of grey.
const NEUTRAL: f64 = 128.0;
/// A channel above this is clipped: the sensor saw more than it can tell.
const CLIPPED: f64 = 245.0;
/// A cell darker than this is noise: it has no colour, and its light is at most this.
pub(crate) const DARK: f64 = 1.5;
/// How far the screen's channel is above the others for a cell to be screen: lit grey and skin
/// are below 1.2, a green or blue cloth above 1.5, also in a bad white balance.
const SCREEN_RATIO: f64 = 1.3;
/// A pale or yellowish green is this far above the next channel and that far above the weakest.
/// Grey in green light is not: its weakest is close behind. Blue has no such rule, as grey in cold
/// light looks the same.
const PALE_RATIO: f64 = 1.1;
const PALE_DEPTH: f64 = 2.0;
/// Only above this light, of 255: below it, what the camera cuts off the bottom colours a grey.
const PALE_LIGHT: f64 = 6.0;

/// What the camera gave: means of an evenly divided picture, row by row, each `Y, Cb, Cr`
/// (0 to 255, full range, BT.601) in linear light: twice the light is twice the number.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Frame {
    pub columns: usize,
    /// Exposure time in milliseconds times ISO.
    pub exposure: f64,
    pub cells: Vec<f64>,
}

/// The colour of the screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Screen {
    Green,
    Blue,
}

/// One cell in linear light, 0 to 255.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Cell {
    pub(crate) light: f64,
    red: f64,
    green: f64,
    blue: f64,
}

impl Cell {
    fn new(y: f64, cb: f64, cr: f64) -> Self {
        let (cb, cr) = (cb - NEUTRAL, cr - NEUTRAL);

        Self {
            light: y,
            red: y + 1.402 * cr,
            green: y - 0.344_136 * cb - 0.714_136 * cr,
            blue: y + 1.772 * cb,
        }
    }

    pub(crate) fn clipped(&self) -> bool {
        self.red.max(self.green).max(self.blue) > CLIPPED
    }

    pub(crate) fn dark(&self) -> bool {
        self.light < DARK
    }

    /// The screen colour this cell has, none for anything else.
    pub(crate) fn screen(&self) -> Option<Screen> {
        // A negative channel is a saturated colour; one unit keeps the ratio sane in the dark.
        let over = |channel: f64, a: f64, b: f64| channel > SCREEN_RATIO * a.max(b).max(1.0);
        let pale = self.light > PALE_LIGHT
            && self.green > PALE_RATIO * self.red.max(self.blue).max(1.0)
            && self.green > PALE_DEPTH * self.red.min(self.blue).max(1.0);
        if pale || over(self.green, self.red, self.blue) {
            return Some(Screen::Green);
        }
        if over(self.blue, self.red, self.green) {
            return Some(Screen::Blue);
        }

        None
    }
}

impl Frame {
    /// The cells of a whole grid; none when the numbers do not fit (a broken frame).
    pub(crate) fn grid(&self) -> Option<Vec<Cell>> {
        let whole = self.columns > 0
            && !self.cells.is_empty()
            && self.cells.len().is_multiple_of(self.columns * PARTS);
        let sane = self.exposure > 0.0 && self.cells.iter().all(|v| v.is_finite());
        if !whole || !sane {
            return None;
        }

        let (cells, _) = self.cells.as_chunks::<PARTS>();
        Some(cells.iter().map(|c| Cell::new(c[0], c[1], c[2])).collect())
    }
}
