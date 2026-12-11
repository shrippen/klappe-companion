//! What a lens name says about the lens.

const UNIT: &str = "mm";
/// What stands between the two ends of a zoom: "24-70mm", "24 bis 70 mm".
const RANGE_SIGNS: [&str; 5] = ["-", "–", "—", " bis", " to"];
/// Between the ends of a zoom ("24/70 mm") or after the aperture ("1.4/50 mm").
const SLASH: char = '/';
/// A number before the slash below this is an aperture: focal lengths start at about 6 mm.
const APERTURE_BELOW: f64 = 6.0;

/// The focal length in a lens name, in mm: "Summicron 35 mm" gives 35. `None` for a zoom
/// ("24-70mm", "24mm-70mm"), which has no single one, and for a name without one.
pub fn focal_in(name: &str) -> Option<f64> {
    let lower = name.to_lowercase();
    let mut found = None;

    for (at, _) in lower.match_indices(UNIT) {
        // An "mm" inside a word, as in "Summicron", has no number.
        let (rest, Some(mm)) = last_number(&lower[..at]) else {
            continue;
        };
        if ends_range(rest) || found.replace(mm).is_some() {
            return None;
        }
    }

    found.filter(|mm| *mm > 0.0)
}

/// Whether what stands before the last number makes it the long end of a zoom.
fn ends_range(before: &str) -> bool {
    let before = before.trim_end();
    if let Some(first) = before.strip_suffix(SLASH) {
        return last_number(first).1.is_some_and(|n| n >= APERTURE_BELOW);
    }

    RANGE_SIGNS.iter().any(|s| before.ends_with(s))
}

/// The number `text` ends with, and what stands before it.
fn last_number(text: &str) -> (&str, Option<f64>) {
    let text = text.trim_end();
    let rest = text.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ',');

    (rest, text[rest.len()..].replace(',', ".").parse().ok())
}
