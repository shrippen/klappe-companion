//! Backup of the whole sheet as JSON and reading it back (LF-61).

use serde_json::Value;

use crate::error::VfxError;
use crate::model::{Sheet, SCHEMA};

/// The whole sheet as JSON text, with the marks and the list of what is deleted: what a
/// merge needs (LF-61, 6.3).
pub fn backup_json(sheet: &Sheet) -> Result<String, VfxError> {
    Ok(serde_json::to_string_pretty(sheet)?)
}

/// Refuses a schema other than `SCHEMA`: newer ones this app cannot read, and schema 1,
/// the version before the field template (nothing was released, so no migration). `None`
/// is a document without a schema number. Used for backups and the app's own file.
pub fn check_schema(found: Option<u64>) -> Result<(), VfxError> {
    let found = found.ok_or(VfxError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooNew { found, max: SCHEMA });
    }
    if found < u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooOld { found, min: SCHEMA });
    }

    Ok(())
}

/// Reads a backup: its schema is checked first, then its settings.
pub fn restore(json: &str) -> Result<Sheet, VfxError> {
    let value: Value = serde_json::from_str(json)?;
    check_schema(value.get("schema").and_then(Value::as_u64))?;

    let mut sheet: Sheet = serde_json::from_value(value)?;
    sheet.settings.v.validate()?;
    sheet.template.normalize();

    Ok(sheet)
}
