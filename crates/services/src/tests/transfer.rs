//! Export, backup, import.

use std::io::Read;

use super::*;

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
fn backup_and_import_bring_everything_back() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    set(&mut session, EntityKind::Take, take, "iso", json!(800));
    let path = session.backup().unwrap();
    let name = path.file_name().unwrap().to_str().unwrap().to_string();
    assert_eq!(name, "klappe-companion-backup-2026-12-03.json");
    let saved = session.sheet().clone();

    session.delete(EntityKind::Day, day).unwrap();
    session.import(&name).unwrap();

    assert_eq!(session.sheet(), &saved);
    assert_eq!(open(&dir).sheet(), &saved);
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
        assert!(session.import(file).is_err());
    }

    assert_eq!(session.sheet(), &before);
}

#[test]
fn an_import_of_garbage_or_a_missing_file_is_an_error() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    std::fs::write(dir.path().join("out/bad.json"), [0xff, 0xfe]).unwrap();

    assert!(session.import("bad.json").is_err());
    assert!(session.import("missing.json").is_err());
    assert!(session.import("../x").is_err());
}
