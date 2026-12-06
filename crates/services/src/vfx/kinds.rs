//! What the pages need to know about a field's kind besides its name: where the take page
//! puts it, whether it fills a row, what its field page offers. One match per question, none
//! with a catch-all arm: a new kind does not compile until each is answered.

use klappe_datenblatt::Kind;
use serde::Serialize;

/// The block of the take page a field is shown in; the order inside is the template's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Group {
    Checks,
    Lens,
    Choices,
    Numbers,
    Texts,
}

pub(super) fn group(kind: &Kind) -> Group {
    match kind {
        Kind::Check | Kind::YesNo => Group::Checks,
        Kind::Lens | Kind::Filter => Group::Lens,
        Kind::Choice { .. } => Group::Choices,
        Kind::Number { .. } | Kind::Distance => Group::Numbers,
        Kind::Text | Kind::Time => Group::Texts,
    }
}

/// The input needs a whole row; the others share one.
pub(super) fn whole_row(kind: &Kind) -> bool {
    match kind {
        Kind::YesNo | Kind::Choice { .. } | Kind::Lens | Kind::Filter | Kind::Time => true,
        Kind::Check | Kind::Text | Kind::Number { .. } | Kind::Distance => false,
    }
}

/// The field takes preset values (LF-46).
// Klappe's `Kind::takes_suggestions()` (Klappe PR #533) is the rule; use it instead of this
// function once the Companion takes that revision.
pub(super) fn takes_suggestions(kind: &Kind) -> bool {
    match kind {
        Kind::Text | Kind::Number { .. } => true,
        Kind::Check
        | Kind::YesNo
        | Kind::Choice { .. }
        | Kind::Lens
        | Kind::Filter
        | Kind::Time
        | Kind::Distance => false,
    }
}

/// The field page lets a field of the project set a unit.
pub(super) fn takes_unit(kind: &Kind) -> bool {
    matches!(kind, Kind::Number { .. })
}

/// The field page lets a field of the project list its values.
pub(super) fn takes_choices(kind: &Kind) -> bool {
    matches!(kind, Kind::Choice { .. })
}
