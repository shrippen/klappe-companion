//! The colour chain of the monitor (owner, 14.12.2026): the phone's picture to the space a show's
//! look LUT expects, then the LUT.
//!
//!   phone picture ──sRGB decode──► linear Rec.709 ──matrix──► camera gamut ──encode──► LUT ──► seen
//!                                                  (× the phone model's correction)
//!
//! The phone's processed output is Rec.709 primaries with the sRGB curve (the camera is held to a
//! straight tone curve); a model's correction from a chart refines it, identity until one is known.
//! A LUT is parsed from Adobe's `.cube` text and handed on as a strip: N tiles of N × N side by
//! side, blue picks the tile, red runs along x, green along y.

use serde::{Deserialize, Serialize};

/// The space a look LUT expects as input, as the person names it when loading the LUT.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum LutInput {
    /// ARRI LogC3 (EI 800) in ARRI Wide Gamut 3, the usual input of a show LUT.
    #[default]
    LogC3,
    /// ACEScct in ACES AP1.
    AcesCct,
    /// A display picture: Rec.709 primaries, sRGB curve.
    Rec709,
}

/// A 3 × 3 matrix, row-major, on linear RGB.
pub type Matrix = [f64; 9];

const IDENTITY: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// Rec.709 to ARRI Wide Gamut 3: the inverse of ARRI's published AWG3 to Rec.709 matrix
/// (ARRI, "ALEXA Log C Curve, Usage in VFX", 2017).
const REC709_TO_AWG3: Matrix = [
    0.631_321_3,
    0.270_801,
    0.097_878_3, //
    0.036_820_1,
    0.793_037_1,
    0.170_142_9, //
    0.017_369_9,
    0.148_789_3,
    0.833_840_8,
];

/// Rec.709 (D65) to ACES AP1 (D60), Bradford adapted (ACES TB-2014-004).
const REC709_TO_AP1: Matrix = [
    0.613_097_4,
    0.339_523_1,
    0.047_379_4, //
    0.070_193_7,
    0.916_353_9,
    0.013_452_4, //
    0.020_615_6,
    0.109_569_8,
    0.869_814_7,
];

/// The matrix from the phone's linear Rec.709 to the LUT's gamut, with the phone model's
/// correction applied first.
pub fn matrix_for(input: LutInput, correction: Option<Matrix>) -> Matrix {
    let gamut = match input {
        LutInput::LogC3 => REC709_TO_AWG3,
        LutInput::AcesCct => REC709_TO_AP1,
        LutInput::Rec709 => IDENTITY,
    };

    multiply(&gamut, &correction.unwrap_or(IDENTITY))
}

fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    let mut out = [0.0; 9];
    for row in 0..3 {
        for col in 0..3 {
            out[row * 3 + col] = (0..3).map(|k| a[row * 3 + k] * b[k * 3 + col]).sum();
        }
    }

    out
}

/// The corrections known for phone models, from charts the community sent (`Farbtafel
/// einsenden`); by the model as Android names it. None yet.
pub fn correction_of(_model: &str) -> Option<Matrix> {
    None
}

/// What a `.cube` file can be refused for.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LutError {
    #[error("no LUT_3D_SIZE")]
    NoSize,
    #[error("a size of {0}; 2 to {MAX_SIZE} are possible")]
    Size(usize),
    #[error("line {0} is not three numbers")]
    Line(usize),
    #[error("{found} entries, {wanted} wanted")]
    Count { found: usize, wanted: usize },
}

/// The largest LUT taken: 65 is the largest in common use.
pub const MAX_SIZE: usize = 65;

/// A 3D LUT: `size` steps each way, values red fastest, as in the file.
#[derive(Debug, Clone, PartialEq)]
pub struct Lut {
    pub title: String,
    pub size: usize,
    values: Vec<[f32; 3]>,
}

impl Lut {
    /// Reads Adobe's `.cube` text (comments `#`, `TITLE`, `LUT_3D_SIZE`, `DOMAIN_MIN/MAX` of 0
    /// to 1, then one `r g b` line per entry, red fastest).
    pub fn parse(text: &str) -> Result<Self, LutError> {
        let mut title = String::new();
        let mut size = None;
        let mut values = Vec::new();

        for (number, line) in text.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix("TITLE") {
                title = rest.trim().trim_matches('"').to_string();
                continue;
            }
            if let Some(rest) = line.strip_prefix("LUT_3D_SIZE") {
                size = Some(rest.trim().parse::<usize>().map_err(|_| LutError::NoSize)?);
                continue;
            }
            // Other keywords (DOMAIN_MIN, DOMAIN_MAX, LUT_1D_SIZE …) start with a letter.
            if line.starts_with(|c: char| c.is_ascii_alphabetic()) {
                continue;
            }
            values.push(entry(line).ok_or(LutError::Line(number + 1))?);
        }

        let size = size.ok_or(LutError::NoSize)?;
        if !(2..=MAX_SIZE).contains(&size) {
            return Err(LutError::Size(size));
        }
        let wanted = size * size * size;
        if values.len() != wanted {
            return Err(LutError::Count {
                found: values.len(),
                wanted,
            });
        }

        Ok(Self {
            title,
            size,
            values,
        })
    }

    /// The LUT as a strip of RGBA bytes, `size * size` wide and `size` high (see the top).
    pub fn strip(&self) -> Vec<u8> {
        let n = self.size;
        let width = n * n;
        let mut bytes = vec![0u8; width * n * 4];
        for (index, value) in self.values.iter().enumerate() {
            let (r, g, b) = (index % n, (index / n) % n, index / (n * n));
            let at = (g * width + b * n + r) * 4;
            for (channel, v) in value.iter().enumerate() {
                bytes[at + channel] = (v.clamp(0.0, 1.0) * 255.0).round() as u8;
            }
            bytes[at + 3] = u8::MAX;
        }

        bytes
    }
}

fn entry(line: &str) -> Option<[f32; 3]> {
    let mut parts = line.split_whitespace().map(|p| p.parse::<f32>().ok());
    let value = [parts.next()??, parts.next()??, parts.next()??];

    parts.next().is_none().then_some(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A LUT of size 2 that keeps every colour.
    const KEEP: &str =
        "# a test\nTITLE \"Keep\"\nLUT_3D_SIZE 2\nDOMAIN_MIN 0 0 0\nDOMAIN_MAX 1 1 1\n\
        0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

    #[test]
    fn a_cube_reads_with_its_title() {
        let lut = Lut::parse(KEEP).unwrap();
        assert_eq!((lut.title.as_str(), lut.size), ("Keep", 2));
    }

    #[test]
    fn the_strip_puts_blue_in_tiles_red_along_and_green_down() {
        let strip = Lut::parse(KEEP).unwrap().strip();
        let px = |x: usize, y: usize| &strip[(y * 4 + x) * 4..(y * 4 + x) * 4 + 4];
        assert_eq!(px(1, 0), [255, 0, 0, 255], "red 1, green 0, blue 0");
        assert_eq!(px(0, 1), [0, 255, 0, 255], "green 1");
        assert_eq!(px(2, 0), [0, 0, 255, 255], "blue 1: the second tile");
        assert_eq!(px(3, 1), [255, 255, 255, 255]);
    }

    #[test]
    fn wrong_cubes_are_named() {
        assert_eq!(Lut::parse("0 0 0\n"), Err(LutError::NoSize));
        assert_eq!(Lut::parse("LUT_3D_SIZE 99\n"), Err(LutError::Size(99)));
        assert_eq!(
            Lut::parse("LUT_3D_SIZE 2\n0 0 0\n"),
            Err(LutError::Count {
                found: 1,
                wanted: 8
            })
        );
        assert_eq!(Lut::parse("LUT_3D_SIZE 2\n0 0\n"), Err(LutError::Line(2)));
    }

    #[test]
    fn white_stays_white_in_every_gamut() {
        for input in [LutInput::LogC3, LutInput::AcesCct, LutInput::Rec709] {
            let m = matrix_for(input, None);
            for row in 0..3 {
                let sum: f64 = m[row * 3..row * 3 + 3].iter().sum();
                assert!((sum - 1.0).abs() < 1e-3, "{input:?} row {row}: {sum}");
            }
        }
    }

    #[test]
    fn a_correction_comes_before_the_gamut() {
        let swap = [0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0];
        let m = matrix_for(LutInput::Rec709, Some(swap));
        assert_eq!(m, swap);
        let m = matrix_for(LutInput::AcesCct, Some(swap));
        assert!((m[0] - REC709_TO_AP1[1]).abs() < 1e-9);
    }
}
