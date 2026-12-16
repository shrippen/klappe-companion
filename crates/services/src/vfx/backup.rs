//! The VFX share of an import: what it switched off.

use std::collections::BTreeSet;

use klappe_datenblatt::FieldId;

use crate::session::Session;

/// The fields of all projects, as shown, that count as switched off.
pub(crate) fn off_fields(session: &Session) -> BTreeSet<FieldId> {
    let sheets = session.view().iter();

    sheets.flat_map(|s| s.template.effective_off()).collect()
}
