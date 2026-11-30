//! Export, backup, import.

use std::io::Read;

use super::*;
use crate::vfx::ImportMode;

#[test]
fn export_writes_a_zip_named_after_the_day_and_names_the_gaps() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    session.edit_day(day, "DT:05", "2026-12-03").unwrap();

    let export = session.export_day(day).unwrap();

    assert_eq!(export.path, dir.path().join("out/DT_05.zip"));
    let mut head = [0u8; 2];
    std::fs::File::open(&export.path)
        .unwrap()
        .read_exact(&mut head)
        .unwrap();
    assert_eq!(&head, b"PK");
    let bytes = std::fs::read(&export.path).unwrap();
    assert!(String::from_utf8_lossy(&bytes).contains("DT_05/Takes/12_4_T1/take.yaml"));
    // The take has no values: its required fields are the gaps; the export still ran.
    assert_eq!(export.gaps.len(), 1);
    assert_eq!(export.gaps[0].place, "12/4 T1");
    assert!(export.gaps[0].missing.contains(&"Blende".to_string()));
}

#[test]
fn backup_and_replace_bring_everything_back() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    set(&mut session, EntityKind::Take, take, "iso", json!(800));
    let path = session.backup().unwrap();
    let name = path.file_name().unwrap().to_str().unwrap().to_string();
    assert_eq!(name, "klappe-companion-backup-2026-12-03.json");
    let saved = session.sheet().clone();

    session.delete(EntityKind::Day, day).unwrap();
    session.import(&name, ImportMode::Replace).unwrap();

    assert_eq!(session.sheet(), &saved);
    assert_eq!(open(&dir).sheet(), &saved);
}

#[test]
fn merge_adds_missing_and_keeps_newer() {
    let dir = TempDir::new().unwrap();
    let (session, _, take) = with_take(&dir);
    let path = session.backup().unwrap();
    let name = path.file_name().unwrap().to_str().unwrap().to_string();

    // After the backup: a newer edit, a new day, a deleted second take.
    let mut later = open_at(dir.path(), "2026-12-04T09:00:00+01:00");
    set(&mut later, EntityKind::Take, take, "iso", json!(1600));
    let extra = later.add_day("DT06").unwrap();
    let gone = later.add_take(extra, "1", "1", 1).unwrap();
    later.delete(EntityKind::Take, gone).unwrap();
    drop(later);
    let mut again = open_at(dir.path(), "2026-12-04T10:00:00+01:00");

    again.import(&name, ImportMode::Merge).unwrap();

    let sheet = again.sheet();
    let iso = sheet
        .take(take)
        .unwrap()
        .values
        .get(&companion_vfx::FieldId::new("iso"));
    assert_eq!(
        iso,
        Some(&companion_vfx::Value::Number(1600.0)),
        "newer edit wins"
    );
    assert!(sheet.days.iter().any(|d| d.id == extra), "own day stays");
    assert_eq!(open_at(dir.path(), NOW).sheet(), sheet, "merge is saved");
}

#[test]
fn an_import_of_another_schema_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let before = session.sheet().clone();

    for (file, schema) in [("new.json", 99), ("old.json", 1)] {
        std::fs::write(
            dir.path().join("out").join(file),
            format!(r#"{{"schema": {schema}}}"#),
        )
        .unwrap();
        assert!(session.import(file, ImportMode::Replace).is_err());
    }

    assert_eq!(session.sheet(), &before);
}

#[test]
fn an_import_of_garbage_or_a_missing_file_is_an_error() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    std::fs::write(dir.path().join("out/bad.json"), [0xff, 0xfe]).unwrap();

    assert!(session.import("bad.json", ImportMode::Merge).is_err());
    assert!(session.import("missing.json", ImportMode::Merge).is_err());
    assert!(session.import("../x", ImportMode::Merge).is_err());
}

/// A session whose template has a user field "filter.nd" in the take level.
fn with_filter(dir: &TempDir) -> (Session, String) {
    let mut session = open(dir);
    let field = session
        .add_field(crate::vfx::Level::Take, "Filter", crate::vfx::Kind::Text)
        .unwrap();
    let edit = crate::vfx::FieldEdit {
        export_key: Some("filter.nd".to_string()),
        ..Default::default()
    };
    session.edit_field(&field, edit).unwrap();

    (session, field)
}

#[test]
fn a_merge_reports_the_incoming_fields_it_switched_off() {
    let (mine_dir, theirs_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut mine, own) = with_filter(&mine_dir);
    let (theirs, incoming) = with_filter(&theirs_dir);
    let backup = theirs.backup().unwrap();
    let name = backup.file_name().unwrap().to_str().unwrap();
    std::fs::copy(&backup, mine_dir.path().join("out").join(name)).unwrap();

    let off = mine.import(name, ImportMode::Merge).unwrap();

    assert_eq!(off, std::slice::from_ref(&incoming));
    let template = &mine.sheet().template;
    assert!(
        template
            .field(&companion_vfx::FieldId::new(&own))
            .unwrap()
            .enabled
    );
    assert!(
        !template
            .field(&companion_vfx::FieldId::new(&incoming))
            .unwrap()
            .enabled
    );
    // A replace, or a merge without a clash, reports nothing.
    assert!(mine.import(name, ImportMode::Replace).unwrap().is_empty());
}
