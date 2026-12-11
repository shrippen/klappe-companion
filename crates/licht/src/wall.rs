//! What a frame says about the light on the screen.

use serde::{Deserialize, Serialize};

use crate::frame::{Cell, Frame, Screen, DARK};

/// Even is within this of the middle, in stops.
pub const TOLERANCE: f64 = 1.0 / 3.0;
/// This much of the wall within the tolerance is good.
const EVEN_GOOD: f64 = 0.9;
/// More of the wall clipped than this is worth a note: one cell may be a pin or a reflection.
const CLIPPED_NOTE: f64 = 0.01;
/// The wall against the grey card, in stops: from a stop below it to the same.
pub const KEY_FROM: f64 = -1.0;
pub const KEY_TO: f64 = 0.0;
/// Shown to a tenth of a stop, so a tenth's rounding is no fault.
const KEY_SLACK: f64 = 0.05;

/// Fewer screen cells than this share of the picture is no screen: the whole picture counts.
const SCREEN_SHARE: f64 = 0.05;
/// The darkest and brightest of the wall, without the outermost cells (a fold, a marker).
const LOW_PART: f64 = 0.02;
const HIGH_PART: f64 = 0.98;
/// The card's field: the middle third of the picture each way.
const CARD_PARTS: usize = 3;
/// A card whose cells spread further than this, in stops, is not filling its field.
const CARD_SPREAD: f64 = 0.5;
/// The thirds of the picture the spots are named by.
const THIRDS: usize = 3;
/// Cells of a third that make it worth naming, as a share of the third.
const SPOT_SHARE: f64 = 0.15;
/// A part too dark to measure may be wall if it need not be darker than this, in stops; further
/// down it is more likely the studio beside it. An even blue wall reads 2.5 above the darkest the
/// Pixel 4 can tell, a green one 3.5.
const DOUBT_GREEN: f64 = -3.0;
const DOUBT_BLUE: f64 = -2.5;

/// What a straight camera may cut off the bottom, of 255 (the Pixel 4: 2.7); a curve bends the
/// other way or asks for more.
const BLACK: (f64, f64) = (-1.0, 6.0);
/// How far the light of the two exposures may be from what was asked, as a share. The Pixel 4 over a
/// desk with a monitor (11.12.2026): 0.03 in 46 checks, 0.11 in the worst of 9 earlier ones. A
/// tone curve with a power of 0.8 is 0.13 off in a picture with light and dark; in an even one it
/// shows only from 0.75 down.
const RATIO_SLACK: f64 = 0.12;
/// The bright third of the cells must be this much brighter than the dark one to tell the cut.
const CUT_SPREAD: f64 = 1.5;
/// A stop that reads outside this range means the picture is worked on (HDR).
const USABLE: (f64, f64) = (0.4, 1.6);
const RESPONSE_CELLS: usize = 20;
/// Less difference than this between two exposures tells nothing.
const MIN_RATIO: f64 = 1.2;
/// A cell at half the exposure must be this bright to tell a ratio.
const RESPONSE_LIGHT: f64 = 4.0;

/// The light on the screen in one frame.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Wall {
    /// The colour found; none: no screen in the picture, so all of it was measured.
    pub screen: Option<Screen>,
    /// Per cell the stops from the middle of the wall; none for what is not wall.
    pub stops: Vec<Option<f64>>,
    pub columns: usize,
    /// Share of the wall within `TOLERANCE`, 0 to 1.
    pub even: f64,
    /// The darkest and the brightest of the wall, in stops.
    pub low: f64,
    pub high: f64,
    /// The middle of the wall on the scene's scale.
    pub level: f64,
    /// Share of the wall that is clipped: there it is brighter than it reads.
    pub clipped: f64,
    /// Per column of the grid, for the waveform.
    pub profile: Vec<Option<Column>>,
    /// The darkest and brightest third that is off, if any.
    pub dark_spot: Option<Spot>,
    pub bright_spot: Option<Spot>,
    /// The thirds with cells too dark to tell whether they are wall; `stops`: they are at least
    /// that far down, the same for all.
    pub unseen: Vec<Spot>,
    /// The numbers may be better than the wall: the camera was not to be trusted, or an unseen
    /// part may be wall.
    pub unsure: bool,
}

/// One column of the waveform, in stops.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Column {
    pub low: f64,
    pub mid: f64,
    pub high: f64,
}

/// A third of the picture each way that is too dark or too bright: `row` and `column` 0 to 2,
/// from the top left.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Spot {
    pub row: usize,
    pub column: usize,
    pub stops: f64,
}

/// Why the grey card was not taken.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CardFault {
    #[error("the frame is broken")]
    Frame,
    #[error("the field shows the screen, not a card")]
    Screen,
    #[error("the card is clipped or black")]
    Range,
    #[error("the card does not fill the field evenly")]
    Uneven,
}

/// How the wall stands against the key on the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyState {
    Dark,
    Good,
    Bright,
}

/// How a camera answers to light, read from two exposures of one picture.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Response {
    /// A stop reads as a stop, once `black` is added (the camera cuts that much off the bottom).
    Straight { black: f64 },
    /// A stop reads as `slope` stops.
    Bent { slope: f64 },
    /// The camera works on the picture, or it is too dark: not to be measured.
    Useless,
}

impl Response {
    /// A camera not checked, or not to be checked: its numbers as they are.
    pub const PLAIN: Response = Response::Straight { black: 0.0 };

    /// The light of a cell in stops.
    fn stops(self, light: f64) -> f64 {
        let light = light.max(DARK);
        match self {
            Response::Straight { black } => (light + black).log2(),
            Response::Bent { slope } => light.log2() / slope,
            Response::Useless => light.log2(),
        }
    }
}

/// The value at `part` (0 to 1) of sorted `values`.
fn at(values: &[f64], part: f64) -> Option<f64> {
    let last = values.len().checked_sub(1)?;

    values.get((part * last as f64).round() as usize).copied()
}

fn sorted(values: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut all: Vec<f64> = values.collect();
    all.sort_by(f64::total_cmp);

    all
}

fn median(values: impl Iterator<Item = f64>) -> Option<f64> {
    at(&sorted(values), 0.5)
}

/// The screen's colour if enough of the picture has one.
fn screen_of(cells: &[Cell]) -> Option<Screen> {
    let count = |s: Screen| cells.iter().filter(|c| c.screen() == Some(s)).count();
    let (green, blue) = (count(Screen::Green), count(Screen::Blue));
    let (screen, most) = if green >= blue {
        (Screen::Green, green)
    } else {
        (Screen::Blue, blue)
    };

    (most as f64 >= SCREEN_SHARE * cells.len() as f64).then_some(screen)
}

/// Which cells are wall. Without a screen all are. With a screen: its cells whose neighbours are screen too, since a cell at
/// the edge holds some of what is beside it.
fn wall_cells(cells: &[Cell], columns: usize, screen: Option<Screen>) -> Vec<bool> {
    let Some(screen) = screen else {
        return vec![true; cells.len()];
    };
    let rows = cells.len() / columns;
    let is = |row: usize, column: usize| cells[row * columns + column].screen() == Some(screen);

    (0..cells.len())
        .map(|i| {
            let (row, column) = (i / columns, i % columns);

            !cells[i].dark()
                && is(row, column)
                && (row == 0 || is(row - 1, column))
                && (row + 1 == rows || is(row + 1, column))
                && (column == 0 || is(row, column - 1))
                && (column + 1 == columns || is(row, column + 1))
        })
        .collect()
}

/// Measures the wall in `frame` from a camera that answers as `camera`. None without any light.
pub fn wall(frame: &Frame, camera: Response) -> Option<Wall> {
    let cells = frame.grid()?;
    let columns = frame.columns;
    let mut screen = screen_of(&cells);
    let mut on = wall_cells(&cells, columns, screen);
    // Only slivers and specks of its colour: too little is left without their edges.
    let left = on.iter().filter(|on| **on).count();
    if (left as f64) < SCREEN_SHARE * cells.len() as f64 {
        screen = None;
        on = wall_cells(&cells, columns, None);
    }

    let log = |cell: &Cell| camera.stops(cell.light);
    let wall = || cells.iter().zip(&on).filter(|(_, on)| **on);
    if wall().filter(|(c, _)| c.dark()).count() * 2 >= wall().count() {
        return None;
    }
    let middle = median(wall().map(|(c, _)| log(c)))?;
    let stops: Vec<Option<f64>> = cells
        .iter()
        .zip(&on)
        .map(|(cell, on)| on.then(|| log(cell) - middle))
        .collect();

    let values = sorted(stops.iter().flatten().copied());
    let count = values.len() as f64;
    let even = values.iter().filter(|v| v.abs() <= TOLERANCE).count() as f64 / count;
    let clipped = wall().filter(|(c, _)| c.clipped()).count() as f64 / count;
    let (dark_spot, bright_spot) = spots(&stops, columns);
    // Without a screen they are measured, as dark as the camera can tell.
    let unseen = match screen {
        Some(_) => unseen(&cells, columns, camera.stops(DARK) - middle),
        None => Vec::new(),
    };
    let doubt = match screen {
        Some(Screen::Blue) => DOUBT_BLUE,
        _ => DOUBT_GREEN,
    };
    let unsure = camera == Response::Useless || unseen.iter().any(|s| s.stops > doubt);

    Some(Wall {
        screen,
        even,
        low: at(&values, LOW_PART)?,
        high: at(&values, HIGH_PART)?,
        level: middle - frame.exposure.log2(),
        clipped,
        profile: profile(&stops, columns),
        dark_spot,
        bright_spot,
        unseen,
        unsure,
        stops,
        columns,
    })
}

fn profile(stops: &[Option<f64>], columns: usize) -> Vec<Option<Column>> {
    (0..columns)
        .map(|column| {
            let values = sorted(
                stops
                    .iter()
                    .skip(column)
                    .step_by(columns)
                    .flatten()
                    .copied(),
            );

            Some(Column {
                low: *values.first()?,
                mid: at(&values, 0.5)?,
                high: *values.last()?,
            })
        })
        .collect()
}

/// The cells of each third of a picture of `count` cells, as `(row, column, indices)`.
fn thirds(count: usize, columns: usize) -> impl Iterator<Item = (usize, usize, Vec<usize>)> {
    let rows = count / columns;
    let third = |i: usize, count: usize| i * THIRDS / count;

    (0..THIRDS * THIRDS).map(move |place| {
        let (row, column) = (place / THIRDS, place % THIRDS);
        let cells = (0..count)
            .filter(|i| third(i / columns, rows) == row && third(i % columns, columns) == column);

        (row, column, cells.collect())
    })
}

/// The thirds where more than a few cells are too dark to measure.
fn unseen(cells: &[Cell], columns: usize, stops: f64) -> Vec<Spot> {
    let dark = |at: &[usize]| at.iter().filter(|i| cells[**i].dark()).count();

    thirds(cells.len(), columns)
        .filter(|(.., at)| dark(at) as f64 >= SPOT_SHARE * at.len() as f64)
        .map(|(row, column, _)| Spot { row, column, stops })
        .collect()
}

/// The darkest and the brightest third of the picture whose middle is out of `TOLERANCE`.
fn spots(stops: &[Option<f64>], columns: usize) -> (Option<Spot>, Option<Spot>) {
    let mut dark: Option<Spot> = None;
    let mut bright: Option<Spot> = None;

    for (row, column, cells) in thirds(stops.len(), columns) {
        let values = sorted(cells.iter().filter_map(|i| stops[*i]));
        if (values.len() as f64) < SPOT_SHARE * cells.len() as f64 {
            continue;
        }
        let Some(stops) = at(&values, 0.5) else {
            continue;
        };

        let spot = Spot { row, column, stops };
        if stops < -TOLERANCE && dark.is_none_or(|d| stops < d.stops) {
            dark = Some(spot);
        }
        if stops > TOLERANCE && bright.is_none_or(|b| stops > b.stops) {
            bright = Some(spot);
        }
    }

    (dark, bright)
}

/// The level of the grey card that fills the middle field of `frame`.
pub fn card(frame: &Frame, camera: Response) -> Result<f64, CardFault> {
    let cells = frame.grid().ok_or(CardFault::Frame)?;
    let columns = frame.columns;
    let rows = cells.len() / columns;
    let middle = |i: usize, count: usize| i * CARD_PARTS / count == CARD_PARTS / 2;
    let field: Vec<&Cell> = (0..cells.len())
        .filter(|i| middle(i / columns, rows) && middle(i % columns, columns))
        .map(|i| &cells[i])
        .collect();

    if field.iter().filter(|c| c.screen().is_some()).count() * 2 > field.len() {
        return Err(CardFault::Screen);
    }
    if field.iter().any(|c| c.clipped() || c.dark()) {
        return Err(CardFault::Range);
    }
    let lights = sorted(field.iter().map(|c| camera.stops(c.light)));
    let (low, high) = (at(&lights, 0.1), at(&lights, 0.9));
    let (Some(low), Some(high), Some(mid)) = (low, high, at(&lights, 0.5)) else {
        return Err(CardFault::Frame);
    };
    if high - low > CARD_SPREAD {
        return Err(CardFault::Uneven);
    }

    Ok(mid - frame.exposure.log2())
}

/// Whether `even` (a share of the wall within `TOLERANCE`) is good; a number that is unsure never.
pub fn is_even(even: f64, unsure: bool) -> bool {
    even >= EVEN_GOOD && !unsure
}

/// Whether a share of the wall clipped (`Wall::clipped`) is to be told.
pub fn is_clipped(share: f64) -> bool {
    share > CLIPPED_NOTE
}

/// `stops`: the wall's level less the card's.
pub fn key_state(stops: f64) -> KeyState {
    if stops < KEY_FROM - KEY_SLACK {
        return KeyState::Dark;
    }
    if stops > KEY_TO + KEY_SLACK {
        return KeyState::Bright;
    }

    KeyState::Good
}

/// What a straight camera cuts off the bottom, from the `(full, half)` light of the cells; none if
/// they are not on a straight camera's line.
fn cut(pairs: &[(f64, f64)], ratio: f64) -> Option<f64> {
    let mut sorted = pairs.to_vec();
    sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
    let third = sorted.len() / THIRDS;
    let middle = |part: &[(f64, f64)]| {
        let full = median(part.iter().map(|p| p.0))?;
        let half = median(part.iter().map(|p| p.1))?;
        Some((full, half))
    };
    let dark = middle(&sorted[..third])?;
    let bright = middle(&sorted[sorted.len() - third..])?;

    // Cells of one light name no line: the ratio asked for is the best there is.
    if bright.1 < CUT_SPREAD * dark.1 {
        let (full, half) = middle(&sorted)?;
        let black = ((full - ratio * half) / (ratio - 1.0)).clamp(BLACK.0, BLACK.1);
        let times = (full + black) / (half + black);
        return ((times / ratio - 1.0).abs() <= RATIO_SLACK).then_some(black);
    }

    let times = (bright.0 - dark.0) / (bright.1 - dark.1);
    let black = (dark.0 - times * dark.1) / (times - 1.0);
    let fits = (times / ratio - 1.0).abs() <= RATIO_SLACK && black >= BLACK.0 && black <= BLACK.1;

    fits.then_some(black)
}

/// Compares two frames of the same picture, the second with less exposure.
///
/// A straight camera gives `light = k * exposure - black` with one `black` for all cells, so the
/// pairs lie on a line: `full = times * half + (times - 1) * black`. `times` is only about the ratio
/// asked for. A tone curve is further off it.
pub fn response(full: &Frame, half: &Frame) -> Response {
    let (Some(a), Some(b)) = (full.grid(), half.grid()) else {
        return Response::Useless;
    };
    let ratio = full.exposure / half.exposure;
    if a.len() != b.len() || ratio < MIN_RATIO {
        return Response::Useless;
    }

    let pairs: Vec<(f64, f64)> = a
        .iter()
        .zip(&b)
        .filter(|(a, b)| !a.clipped() && b.light > RESPONSE_LIGHT)
        .map(|(a, b)| (a.light, b.light))
        .collect();
    if pairs.len() < RESPONSE_CELLS {
        return Response::Useless;
    }

    if let Some(black) = cut(&pairs, ratio) {
        return Response::Straight { black };
    }
    let slope = median(pairs.iter().map(|(a, b)| (a / b).log2() / ratio.log2()));
    match slope {
        Some(slope) if slope >= USABLE.0 && slope <= USABLE.1 => Response::Bent { slope },
        _ => Response::Useless,
    }
}

#[cfg(test)]
mod tests;
