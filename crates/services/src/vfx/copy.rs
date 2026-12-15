//! The module's share of a new project's settings taken from another one.

use klappe_datenblatt::Sheet;

/// The field template, the settings, the lenses and the filters of `from`, as a copy: later edits
/// of one leave the other alone. What was deleted stays behind.
pub(crate) fn copy_settings(from: &Sheet, to: &mut Sheet) {
    to.template = from.template.clone();
    to.template.fields.retain(|f| f.deleted.v.is_none());
    to.settings = from.settings.clone();
    to.lenses = from.live_lenses().into_iter().cloned().collect();
    to.filters = from.live_filters().into_iter().cloned().collect();
}
