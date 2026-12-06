//! Views: the sheet turned into data ready to show, texts resolved.

mod changes;
mod day;
mod rows;
mod template;

/// A unit ending like this stands before the number.
const UNIT_FIRST_END: char = '/';
/// "nur mit %1" of a field shown only while a check box is set.
pub(crate) const ONLY_WITH_KEY: &str = "ui.field.only_with";
/// The catalogue's form of a slate: `%1/%2 T%3` (picture, setup, take).
pub(crate) const SLATE_KEY: &str = "ui.slate";
/// The name offered for the first day of a project.
pub(crate) const FIRST_DAY_KEY: &str = "ui.day.first";
/// The catalogue's name of the shot row.
pub(crate) const SHOT_LABEL_KEY: &str = "ui.shot";
pub(crate) const SPLAT_LABEL_KEY: &str = "ui.take.splat";
pub(crate) const NO_SPLAT_KEY: &str = "ui.take.no_splat";

/// A plain enum's name as stored: `m`, `ft` of a unit, `new_setup` of a level.
pub(super) fn stored_name(value: impl serde::Serialize) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(str::to_string))
        .unwrap_or_default()
}
