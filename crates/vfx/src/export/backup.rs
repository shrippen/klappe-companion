//! Backup of the whole sheet as JSON and merging it back (LF-72).

use serde_json::Value;

use crate::error::VfxError;
use crate::model::{Entity, Sheet, SCHEMA};

/// The whole sheet as JSON text.
pub fn backup_json(sheet: &Sheet) -> Result<String, VfxError> {
    Ok(serde_json::to_string_pretty(sheet)?)
}

/// Reads a backup. A newer schema than `SCHEMA` is refused; older ones would be migrated
/// here, there is none yet (version 1 is the first).
pub fn restore(json: &str) -> Result<Sheet, VfxError> {
    let value: Value = serde_json::from_str(json)?;
    let found = value
        .get("schema")
        .and_then(Value::as_u64)
        .ok_or(VfxError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooNew { found, max: SCHEMA });
    }

    Ok(serde_json::from_value(value)?)
}

/// Merges `from` into `into` by id: a new id is added, a known id is replaced when
/// `from`'s copy changed later. Project name and settings of `into` stay.
pub fn merge(into: &mut Sheet, from: Sheet) {
    merge_list(&mut into.days, from.days);
    merge_list(&mut into.runs, from.runs);
    merge_list(&mut into.setups, from.setups);
    merge_list(&mut into.takes, from.takes);
    merge_list(&mut into.lenses, from.lenses);
}

fn merge_list<T: Entity>(into: &mut Vec<T>, from: Vec<T>) {
    for item in from {
        let Some(have) = into.iter_mut().find(|e| e.id() == item.id()) else {
            into.push(item);
            continue;
        };
        if item.changed() > have.changed() {
            *have = item;
        }
    }
}
