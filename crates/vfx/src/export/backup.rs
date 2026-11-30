//! Backup of the whole sheet as JSON and merging it back (LF-61).

use serde_json::Value;

use crate::error::VfxError;
use crate::model::{Entity, Sheet, SCHEMA};

/// The whole sheet as JSON text.
pub fn backup_json(sheet: &Sheet) -> Result<String, VfxError> {
    Ok(serde_json::to_string_pretty(sheet)?)
}

/// Reads a backup. A newer schema than `SCHEMA` is refused; so is schema 1, the version
/// before the field template (nothing was released, so there is no migration).
pub fn restore(json: &str) -> Result<Sheet, VfxError> {
    let value: Value = serde_json::from_str(json)?;
    let found = value
        .get("schema")
        .and_then(Value::as_u64)
        .ok_or(VfxError::NoSchema)?;
    if found > u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooNew { found, max: SCHEMA });
    }
    if found < u64::from(SCHEMA) {
        return Err(VfxError::SchemaTooOld { found, min: SCHEMA });
    }

    Ok(serde_json::from_value(value)?)
}

/// Merges `from` into `into` by id: a new id is added, a known id is replaced when
/// `from`'s copy changed later. Project name and settings of `into` stay.
///
/// Template: a field id `into` lacks is added. A known field is replaced by `from`'s copy
/// only when `from.template.changed` is later than `into`'s (the template as a whole has
/// one stamp; `None` is older than any edit).
pub fn merge(into: &mut Sheet, from: Sheet) {
    let newer = from.template.changed > into.template.changed;
    for field in from.template.fields {
        let slot = into.template.fields.iter_mut().find(|f| f.id == field.id);
        match slot {
            None => into.template.fields.push(field),
            Some(have) if newer => *have = field,
            Some(_) => {}
        }
    }
    if newer {
        into.template.changed = from.template.changed;
    }

    merge_list(&mut into.lenses, from.lenses);
    merge_list(&mut into.days, from.days);
    merge_list(&mut into.takes, from.takes);
    merge_list(&mut into.splats, from.splats);
    merge_list(&mut into.setups, from.setups);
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
