//! The frames a page offers: the usual ones and the project's own (E-29).

use crate::look::{ratio_of, typed};
use crate::material::{FrameSpec, Material};
use uuid::Uuid;

/// Width, height and the usual name; "" for one named by its numbers.
const USUAL: [(f64, f64, &str); 5] = [
    (2.39, 1.0, ""),
    (1.85, 1.0, ""),
    (16.0, 9.0, "16:9"),
    (4.0, 3.0, "4:3"),
    (9.0, 16.0, "9:16"),
];
/// Two frames closer than this are the same lines on the picture.
const SAME_RATIO: f64 = 0.005;

/// A frame to choose.
#[derive(Debug, Clone, PartialEq)]
pub struct Offered {
    /// Of the project's own; none for a usual one.
    pub id: Option<Uuid>,
    pub spec: FrameSpec,
}

impl FrameSpec {
    pub fn ratio(&self) -> f64 {
        self.width / self.height
    }

    /// From a width and a height as typed (`2,00` and `1`); none if they make no frame.
    pub fn from_typed(width: &str, height: &str) -> Option<Self> {
        ratio_of(width, height)?;

        Some(Self {
            name: String::new(),
            width: typed(width)?,
            height: typed(height)?,
        })
    }
}

/// The usual frames, then the project's, the oldest first.
pub fn frames(material: &Material) -> Vec<Offered> {
    let usual = USUAL.iter().map(|&(width, height, name)| Offered {
        id: None,
        spec: FrameSpec {
            name: name.to_string(),
            width,
            height,
        },
    });
    let own = material
        .living::<FrameSpec>()
        .into_iter()
        .map(|item| Offered {
            id: Some(item.id),
            spec: item.spec.v.clone(),
        });

    usual.chain(own).collect()
}

/// Whether the lines of `spec` are offered already.
pub fn is_offered(material: &Material, spec: &FrameSpec) -> bool {
    frames(material)
        .iter()
        .any(|f| (f.spec.ratio() - spec.ratio()).abs() < SAME_RATIO)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_is_read_as_typed() {
        let spec = FrameSpec::from_typed(" 2,00", "1").unwrap();
        assert_eq!((spec.width, spec.height, spec.ratio()), (2.0, 1.0, 2.0));
        assert_eq!(FrameSpec::from_typed("2", "0"), None);
        assert_eq!(FrameSpec::from_typed("breit", "1"), None);
    }

    #[test]
    fn a_usual_frame_is_known_by_its_lines() {
        let material = Material::default();
        let full_hd = FrameSpec::from_typed("1920", "1080").unwrap();
        assert!(is_offered(&material, &full_hd), "16:9");
        let univisium = FrameSpec::from_typed("2", "1").unwrap();
        assert!(!is_offered(&material, &univisium));
    }
}
