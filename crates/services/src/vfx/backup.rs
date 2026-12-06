//! What a backup holds is the VFX sheets: their bytes, and how a backup is joined into them.

use std::collections::BTreeSet;

use klappe_datenblatt::{
    backup_json, merge_projects, read_as_one, replace_projects, restore, FieldId, Sheet,
};

use crate::error::ServiceError;

/// All projects as the text of a backup file.
pub(crate) fn backup_text(sheets: &[Sheet]) -> Result<String, ServiceError> {
    Ok(backup_json(sheets)?)
}

/// The projects of a backup file's text.
pub(crate) fn read_backup(text: &str) -> Result<Vec<Sheet>, ServiceError> {
    Ok(restore(text)?)
}

/// The backup becomes the data.
pub(crate) fn replaced(own: &[Sheet], backup: Vec<Sheet>) -> Vec<Sheet> {
    replace_projects(own, backup)
}

/// Both are joined: per value the later change wins, deletions hold.
pub(crate) fn joined(own: &[Sheet], backup: &[Sheet]) -> Vec<Sheet> {
    merge_projects(own, backup)
}

/// The fields of all projects, as shown, that count as switched off.
pub(crate) fn off_fields(sheets: &[Sheet]) -> BTreeSet<FieldId> {
    read_as_one(sheets)
        .iter()
        .flat_map(|s| s.template.effective_off())
        .collect()
}
