//! Opening, edits, saving.

use companion_vfx::{VfxError, SCHEMA};
use serde_json::json;
use uuid::Uuid;

use super::*;
use crate::vfx::{EntityKind, StampField};
use crate::ServiceError;

#[test]
fn a_new_folder_gets_an_empty_saved_sheet() {
    let dir = TempDir::new().unwrap();

    let session = open(&dir);

    assert!(session.sheet().days.is_empty());
    assert_eq!(session.sheet().project, "");
    assert!(dir.path().join("data/vfx.yaml").exists());
}

#[test]
fn an_edit_survives_a_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, setup) = with_setup(&dir);
    session
        .patch(
            EntityKind::Setup,
            setup,
            json!({"scene": "12", "aperture": 2.8}),
        )
        .unwrap();
    session
        .patch(EntityKind::Run, run, json!({"scan": {"in_light": true}}))
        .unwrap();
    drop(session);

    let again = open(&dir);

    let setup = again.sheet().setup(setup).unwrap();
    assert_eq!((setup.scene.as_str(), setup.aperture), ("12", Some(2.8)));
    assert!(again.sheet().run(run).unwrap().scan.in_light);
}

#[test]
fn a_nested_patch_keeps_the_other_fields() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, _) = with_setup(&dir);
    session
        .patch(EntityKind::Run, run, json!({"scan": {"pattern": true}}))
        .unwrap();

    session
        .patch(EntityKind::Run, run, json!({"scan": {"osmo": true}}))
        .unwrap();

    let scan = &session.sheet().run(run).unwrap().scan;
    assert!(scan.pattern && scan.osmo);
}

#[test]
fn patch_sets_changed_to_now() {
    let dir = TempDir::new().unwrap();
    let (session, _, _, setup) = with_setup(&dir);
    drop(session);
    let mut later = open_at(dir.path(), "2026-12-03T23:00:00+01:00");

    later
        .patch(EntityKind::Setup, setup, json!({"scene": "1"}))
        .unwrap();

    let changed = later.sheet().setup(setup).unwrap().changed;
    assert_eq!(changed, at("2026-12-03T23:00:00+01:00"));
    let again = open(&dir);
    assert_eq!(again.sheet().setup(setup).unwrap().changed, changed);
}

#[test]
fn a_bad_patch_changes_neither_sheet_nor_file() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, run, setup) = with_setup(&dir);
    let before = session.sheet().clone();
    let file = std::fs::read(dir.path().join("data/vfx.yaml")).unwrap();

    let bad = [
        (EntityKind::Setup, setup, json!({"scene": "ok", "nope": 1})),
        (EntityKind::Setup, setup, json!({"aperture": "wide"})),
        (EntityKind::Setup, setup, json!({"scene": null})),
        (EntityKind::Setup, setup, json!({"ring": {"nope": 1}})),
        (EntityKind::Setup, setup, json!({"run_id": Uuid::new_v4()})),
        (EntityKind::Run, run, json!({"id": Uuid::new_v4()})),
        (EntityKind::Day, day, json!(["name"])),
        (EntityKind::Take, Uuid::new_v4(), json!({})),
    ];
    for (kind, id, fields) in bad {
        assert!(session.patch(kind, id, fields.clone()).is_err(), "{fields}");
    }

    assert_eq!(session.sheet(), &before);
    assert_eq!(
        std::fs::read(dir.path().join("data/vfx.yaml")).unwrap(),
        file
    );
}

#[test]
fn the_error_names_an_unknown_field() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, setup) = with_setup(&dir);

    let err = session
        .patch(EntityKind::Setup, setup, json!({"ring": {"nope": 1}}))
        .unwrap_err();

    assert!(matches!(err, ServiceError::UnknownField(f) if f == "ring.nope"));
}

#[test]
fn next_take_counts_clip_names_and_is_saved() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, setup) = with_setup(&dir);
    let first = session.add_take(setup).unwrap();
    session
        .patch(
            EntityKind::Take,
            first,
            json!({"hero_clip": "DSC_6529.MP4"}),
        )
        .unwrap();

    let second = session.next_take(first).unwrap();
    drop(session);

    let again = open(&dir);
    let take = again.sheet().take(second).unwrap();
    assert_eq!(take.number, 2);
    assert_eq!(take.hero_clip.as_deref(), Some("DSC_6530.MP4"));
}

#[test]
fn add_day_is_dated_by_the_clock_in_its_offset() {
    let dir = TempDir::new().unwrap();
    let mut session = open_at(dir.path(), "2026-12-03T23:30:00-05:00");

    let day = session.add_day("DT01").unwrap();

    assert_eq!(
        session.sheet().day(day).unwrap().date.to_string(),
        "2026-12-03"
    );
}

#[test]
fn stamp_now_sets_the_scan_and_hdri_time() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, _) = with_setup(&dir);

    session.stamp_now(run, StampField::ScanTime).unwrap();
    session.stamp_now(run, StampField::HdriTime).unwrap();

    let run = session.sheet().run(run).unwrap();
    assert_eq!(run.scan.time, Some(at(NOW)));
    assert_eq!(run.hdri.time, Some(at(NOW)));
}

#[test]
fn duplicate_and_apply_lens_work_through_the_session() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, setup) = with_setup(&dir);
    let lens = session.add_lens("Nikkor 35").unwrap();
    session
        .patch(
            EntityKind::Lens,
            lens,
            json!({"focal_mm": 35.0, "optics": "spherical"}),
        )
        .unwrap();

    session.apply_lens(setup, lens).unwrap();
    let copy = session.duplicate_setup(setup).unwrap();
    let run2 = session.duplicate_run(run).unwrap();

    let sheet = session.sheet();
    assert_eq!(sheet.setup(copy).unwrap().focal_mm, Some(35.0));
    assert_ne!(
        sheet.setup(copy).unwrap().number,
        sheet.setup(setup).unwrap().number
    );
    assert_ne!(run2, run);
}

#[test]
fn delete_takes_the_children_along() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _, setup) = with_setup(&dir);
    session.add_take(setup).unwrap();

    session.delete(EntityKind::Day, day).unwrap();

    let sheet = session.sheet();
    assert!(sheet.runs.is_empty() && sheet.setups.is_empty() && sheet.takes.is_empty());
    assert!(session.delete(EntityKind::Day, day).is_err());
}

#[test]
fn a_newer_schema_is_refused_on_open() {
    let dir = TempDir::new().unwrap();
    let store =
        companion_store::Store::open(&dir.path().join("data"), &dir.path().join("out")).unwrap();
    store
        .save("vfx", &json!({"schema": SCHEMA + 1, "something_new": true}))
        .unwrap();

    let err = Session::open(
        &dir.path().join("data"),
        &dir.path().join("out"),
        Box::new(Fixed(at(NOW))),
        Language::German,
    )
    .unwrap_err();

    assert!(matches!(
        err,
        ServiceError::Vfx(VfxError::SchemaTooNew { .. })
    ));
}

#[test]
fn project_and_settings_are_edited_and_saved() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    session.set_project("Mythos").unwrap();
    session
        .patch_settings(json!({"scan_gap_h": 3.5, "day_start": "07:00:00"}))
        .unwrap();

    let view = session.settings_view().unwrap();
    assert_eq!(view.project, "Mythos");
    assert_eq!(view.data["scan_gap_h"], 3.5);
    assert_eq!(view.data["day_start"], "07:00:00");
    assert_eq!(view.labels.len(), 4);
    assert!(view.labels.iter().all(|l| !l.text.starts_with("vfx.")));

    let again = open(&dir);
    assert_eq!(again.sheet().project, "Mythos");
    assert_eq!(again.sheet().settings.scan_gap_h, 3.5);
}

#[test]
fn a_bad_settings_patch_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let before = session.sheet().clone();

    let unknown = session.patch_settings(json!({"scan_gap_h": 1.0, "nope": 1}));
    let wrong_type = session.patch_settings(json!({"scan_gap_h": "x"}));
    let not_object = session.patch_settings(json!(5));

    assert!(matches!(unknown, Err(ServiceError::UnknownField(f)) if f == "nope"));
    assert!(wrong_type.is_err());
    assert!(not_object.is_err());
    assert_eq!(session.sheet(), &before);
}
