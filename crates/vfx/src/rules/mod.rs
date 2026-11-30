//! The rules: carrying values over, completeness, warnings and the edits.

mod dates;
mod gaps;
mod next;
mod records;
mod template_edit;
mod trash;
mod values;
mod warn;

pub use dates::default_date;
pub use gaps::{Gap, GapKind, Open, Target};
pub use records::{EntityKind, LensEdit, SplatEdit};
pub use template_edit::FieldEdit;
pub use trash::TRASH_DAYS;
pub use warn::LightWarning;
