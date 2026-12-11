//! What a lens name says about the lens.

const UNIT: &str = "mm";
const RANGE_SIGNS: [char; 2] = ['-', '–'];

/// The focal length in a lens name, in mm: "Master Prime 35 mm" gives 35. `None` for a zoom
/// ("24-70mm"), which has no single one, and for a name without one.
pub fn focal_in(name: &str) -> Option<f64> {
    let lower = name.to_lowercase();
    let before = lower[..lower.find(UNIT)?].trim_end();
    let rest = before.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ',');
    if rest.trim_end().ends_with(RANGE_SIGNS) {
        return None;
    }

    let number = before[rest.len()..].replace(',', ".");
    number.parse().ok().filter(|mm| *mm > 0.0)
}
