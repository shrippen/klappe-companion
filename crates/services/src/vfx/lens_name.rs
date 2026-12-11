//! What a lens name says about the lens.

const UNIT: &str = "mm";
/// What stands between the two ends of a zoom: "24-70mm", "24 bis 70 mm".
const RANGE_SIGNS: [&str; 6] = ["-", "–", "—", "/", " bis", " to"];

/// The focal length in a lens name, in mm: "Summicron 35 mm" gives 35. `None` for a zoom
/// ("24-70mm", "24mm-70mm"), which has no single one, and for a name without one.
pub fn focal_in(name: &str) -> Option<f64> {
    let lower = name.to_lowercase();
    let mut found = None;

    for (at, _) in lower.match_indices(UNIT) {
        let before = lower[..at].trim_end();
        let rest = before.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ',');
        // An "mm" inside a word, as in "Summicron".
        let Ok(mm) = before[rest.len()..].replace(',', ".").parse::<f64>() else {
            continue;
        };

        let range = RANGE_SIGNS.iter().any(|s| rest.trim_end().ends_with(s));
        if range || found.replace(mm).is_some() {
            return None;
        }
    }

    found.filter(|mm| *mm > 0.0)
}
