//! Backup of the whole sheet as JSON and merging it back (LF-61).

use serde_json::Value;

use crate::error::VfxError;
use crate::model::{Entity, SetupAnswers, Sheet, Splat, SCHEMA};
use crate::template::{FieldId, Kind, Level, Template};

/// The whole sheet as JSON text.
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

    let sheet: Sheet = serde_json::from_value(value)?;
    sheet.settings.validate()?;

    Ok(sheet)
}

/// Merges `from` into `into` by id: a new id is added, a known id is replaced when
/// `from`'s copy changed later. Project name and settings of `into` stay. Returns the
/// ids of incoming fields that were switched off (see below).
///
/// Template: a field id `into` lacks is added. A known field is replaced by `from`'s copy
/// only when `from.template.changed` is later than `into`'s (the template as a whole has
/// one stamp; `None` is older than any edit). An incoming field whose condition points
/// nowhere loses the condition; one whose export key clashes with a field already there
/// is kept, switched off, with its values.
///
/// Answers of a new setup are one record per day, picture and setup: records of the same
/// key are combined field by field, the newer record's value wins where both have one.
/// An incoming splat whose number the day already uses gets the day's next free number;
/// a known splat keeps the number it has. Takes are sorted by `created` (stable).
pub fn merge(into: &mut Sheet, from: Sheet) -> Vec<FieldId> {
    let disabled = merge_template(into, from.template);

    merge_list(&mut into.lenses, from.lenses);
    merge_list(&mut into.days, from.days);
    merge_list(&mut into.takes, from.takes);
    merge_splats(into, from.splats);
    for record in from.setups {
        merge_answers(into, record);
    }
    // Foreign takes were appended: back to the order they were made in.
    into.takes.sort_by_key(|t| t.created);

    disabled
}

fn merge_template(into: &mut Sheet, from: Template) -> Vec<FieldId> {
    let newer = from.changed > into.template.changed;
    let mut touched = Vec::new();
    for field in from.fields {
        let slot = into.template.fields.iter_mut().find(|f| f.id == field.id);
        match slot {
            None => {
                touched.push(field.id.clone());
                into.template.fields.push(field);
            }
            Some(have) if newer => {
                touched.push(field.id.clone());
                *have = field;
            }
            Some(_) => {}
        }
    }
    if newer {
        into.template.changed = from.changed;
    }

    settle(&mut into.template, &touched)
}

/// Makes the template consistent again. Conditions of all fields that no longer point to
/// an enabled check field of their level are dropped. Then touched fields are switched
/// off and on again one by one as long as their export keys fit; the ones left off are
/// returned.
fn settle(template: &mut Template, touched: &[FieldId]) -> Vec<FieldId> {
    drop_stale_conditions(template);

    let mut wanted = Vec::new();
    for field in template
        .fields
        .iter_mut()
        .filter(|f| touched.contains(&f.id))
    {
        if field.enabled {
            wanted.push(field.id.clone());
            field.enabled = false;
        }
    }

    let mut left_off = Vec::new();
    for id in wanted {
        set_enabled(template, &id, true);
        if matches!(template.check(), Err(VfxError::BadKey(_))) {
            set_enabled(template, &id, false);
            left_off.push(id);
        }
    }

    left_off
}

fn drop_stale_conditions(template: &mut Template) {
    let checks: Vec<(FieldId, Level)> = template
        .fields
        .iter()
        .filter(|f| f.enabled && f.kind == Kind::Check)
        .map(|f| (f.id.clone(), f.level))
        .collect();

    for field in &mut template.fields {
        let Some(condition) = &field.condition else {
            continue;
        };
        if !checks.contains(&(condition.clone(), field.level)) {
            field.condition = None;
        }
    }
}

fn set_enabled(template: &mut Template, id: &FieldId, on: bool) {
    if let Some(field) = template.fields.iter_mut().find(|f| &f.id == id) {
        field.enabled = on;
    }
}

fn merge_splats(into: &mut Sheet, from: Vec<Splat>) {
    for mut splat in from {
        let known = into.splats.iter().find(|s| s.id == splat.id);
        if let Some(have) = known {
            splat.number = have.number;
            merge_list(&mut into.splats, vec![splat]);
            continue;
        }

        let taken = into
            .splats
            .iter()
            .any(|s| s.day_id == splat.day_id && s.number == splat.number);
        if taken {
            let top = into.splats_of(splat.day_id).map(|s| s.number).max();
            splat.number = top.unwrap_or(0) + 1;
        }
        into.splats.push(splat);
    }
}

/// The same id: as any entity, the newer copy wins as a whole (a cleared value stays
/// cleared). Another id with the same day, picture and setup: combined field by field.
fn merge_answers(into: &mut Sheet, record: SetupAnswers) {
    if into.setups.iter().any(|s| s.id == record.id) {
        merge_list(&mut into.setups, vec![record]);
        return;
    }

    let same = |s: &&mut SetupAnswers| {
        s.day_id == record.day_id && s.picture == record.picture && s.setup == record.setup
    };
    let Some(have) = into.setups.iter_mut().find(same) else {
        into.setups.push(record);
        return;
    };

    let newer = record.changed > have.changed;
    for (field, value) in record.values {
        if newer || !have.values.contains_key(&field) {
            have.values.insert(field, value);
        }
    }
    have.changed = have.changed.max(record.changed);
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
