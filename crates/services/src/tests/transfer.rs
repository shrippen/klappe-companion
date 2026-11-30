//! Export, backup, import.

use std::io::Read;

use serde_json::json;

use super::*;
use crate::vfx::{EntityKind, ImportMode};

#[test]
fn export_writes_a_zip_named_after_the_run() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, setup) = with_setup(&dir);
    session
        .patch(EntityKind::Run, run, json!({"name": "Saal/Nacht"}))
        .unwrap();
    session.add_take(setup).unwrap();

    let export = session.export_run(run).unwrap();

    assert_eq!(export.path, dir.path().join("out/Saal_Nacht.zip"));
    let mut head = [0u8; 2];
    std::fs::File::open(&export.path)
        .unwrap()
        .read_exact(&mut head)
        .unwrap();
    assert_eq!(&head, b"PK");
    assert!(!export.gaps.is_empty());
    assert!(export.gaps.iter().all(|g| g.text != g.id.to_string()));
}

#[test]
fn an_empty_run_name_gets_a_fallback_file_name() {
    let dir = TempDir::new().unwrap();
    let (session, _, run, _) = with_setup(&dir);

    let export = session.export_run(run).unwrap();

    assert_eq!(export.path, dir.path().join("out/Durchlauf.zip"));
}

#[test]
fn backup_then_replace_gives_the_same_sheet() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, setup) = with_setup(&dir);
    session.add_take(setup).unwrap();
    session
        .stamp_now(run, crate::vfx::StampField::ScanTime)
        .unwrap();
    let saved = session.sheet().clone();

    let path = session.backup().unwrap();
    session.delete(EntityKind::Run, run).unwrap();
    assert_ne!(session.sheet(), &saved);
    let name = path.file_name().unwrap().to_str().unwrap().to_string();
    session.import(&name, ImportMode::Replace).unwrap();

    assert_eq!(name, "klappe-companion-backup-2026-12-03.json");
    assert_eq!(session.sheet(), &saved);
    assert_eq!(open(&dir).sheet(), &saved);
}

#[test]
fn merge_adds_missing_and_keeps_newer() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, setup) = with_setup(&dir);
    let take = session.add_take(setup).unwrap();
    let path = session.backup().unwrap();
    let name = path.file_name().unwrap().to_str().unwrap().to_string();

    // After the backup: a newer edit, a new day, a deleted take.
    let mut later = open_at(dir.path(), "2026-12-04T09:00:00+01:00");
    later
        .patch(EntityKind::Setup, setup, json!({"scene": "99"}))
        .unwrap();
    let extra = later.add_day("DT06").unwrap();
    later.delete(EntityKind::Take, take).unwrap();

    later.import(&name, ImportMode::Merge).unwrap();

    let sheet = later.sheet();
    assert!(
        sheet.takes.iter().any(|t| t.id == take),
        "deleted take is back"
    );
    assert!(sheet.days.iter().any(|d| d.id == extra), "own day stays");
    assert_eq!(sheet.setup(setup).unwrap().scene, "99", "newer edit wins");
    assert_eq!(open_at(dir.path(), NOW).sheet(), sheet, "merge is saved");
}

#[test]
fn an_import_of_a_newer_schema_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, _) = with_setup(&dir);
    let before = session.sheet().clone();
    std::fs::write(dir.path().join("out/new.json"), r#"{"schema": 99}"#).unwrap();

    let err = session.import("new.json", ImportMode::Replace).unwrap_err();

    assert!(matches!(
        err,
        crate::ServiceError::Vfx(companion_vfx::VfxError::SchemaTooNew { .. })
    ));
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

#[test]
fn zip_folder_and_file_stem_are_the_same_name() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, setup) = with_setup(&dir);
    session
        .patch(EntityKind::Run, run, json!({"name": "Saal:Nacht"}))
        .unwrap();
    session.add_take(setup).unwrap();

    let export = session.export_run(run).unwrap();

    assert_eq!(export.path, dir.path().join("out/Saal_Nacht.zip"));
    let bytes = std::fs::read(&export.path).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("Saal_Nacht/Takes/"));
}
