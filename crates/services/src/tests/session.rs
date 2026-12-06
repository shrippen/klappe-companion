//! Opening, edits, saving.

use klappe_datenblatt::{Entity, VfxError, MIN_SCHEMA, SCHEMA};

use super::*;
use crate::vfx::{LensEdit, Optics};
use crate::ServiceError;

#[test]
fn a_new_folder_gets_a_saved_sheet_with_the_standard_template() {
    let dir = TempDir::new().unwrap();

    let session = open(&dir);

    assert!(session.sheet().days.is_empty());
    assert_eq!(
        session.sheet().template,
        klappe_datenblatt::Template::standard()
    );
    assert!(project_file(&dir).exists());
}

#[test]
fn an_edit_survives_a_reopen() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let lens = session.make_lens("Nikkor 35", &json!({})).unwrap();
    set(&mut session, EntityKind::Take, take, "aperture", json!(2.8));
    set(
        &mut session,
        EntityKind::Take,
        take,
        "lens",
        json!(lens.to_string()),
    );
    set(
        &mut session,
        EntityKind::Day,
        day,
        "after_backup",
        json!(true),
    );
    session.set_project("Mythos").unwrap();
    drop(session);

    let again = open(&dir);

    let sheet = again.sheet();
    assert_eq!(sheet.project.v, "Mythos");
    assert_eq!(sheet.take(take).unwrap().values.len(), 2);
    assert_eq!(sheet.lens(lens).unwrap().spec.v.name, "Nikkor 35");
    assert_eq!(sheet.day(day).unwrap().values.len(), 1);
}

#[test]
fn a_refused_edit_changes_neither_sheet_nor_file() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let before = session.sheet().clone();
    let file = std::fs::read(project_file(&dir)).unwrap();

    let bad = session.set_value(EntityKind::Take, take, "iso", json!("fast"));

    assert!(matches!(bad, Err(ServiceError::Vfx(VfxError::BadValue(_)))));
    assert_eq!(session.sheet(), &before);
    assert_eq!(std::fs::read(project_file(&dir)).unwrap(), file);
    assert!(session
        .open_first(Uuid::new_v4(), "1", "1", &json!({}))
        .is_err());
    assert_eq!(session.sheet(), &before);
}

#[test]
fn add_day_is_dated_by_the_clock_in_its_offset() {
    let dir = TempDir::new().unwrap();
    // 00:30 at +01:00 is still the 2nd in UTC.
    let mut session = open_at(dir.path(), "2026-12-03T00:30:00+01:00");

    let day = session.add_day("DT01").unwrap().id();

    assert_eq!(
        session.sheet().day(day).unwrap().date.v.to_string(),
        "2026-12-03"
    );
}

#[test]
fn next_take_and_new_setup_are_saved() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    set(&mut session, EntityKind::Take, take, "iso", json!(800));

    let second = session.next_take(take).unwrap();
    let other = session.open_setup(second, "12", "5", &json!({})).unwrap();
    let setup = session.take_view(other).unwrap().setup_id.unwrap();
    set(&mut session, EntityKind::Setup, setup, "hdri", json!(true));
    drop(session);

    let again = open(&dir);
    let sheet = again.sheet();
    assert_eq!(sheet.take(second).unwrap().slate.v.take, 2);
    assert_eq!(sheet.take(other).unwrap().slate.v.setup, "5");
    assert_eq!(sheet.take(other).unwrap().values.len(), 1);
    assert_eq!(sheet.setup(setup).unwrap().values.len(), 1);
}

#[test]
fn time_and_slate_edits_work_and_bad_times_are_errors() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    session.set_time(take, "2026-12-03T22:13:00+01:00").unwrap();
    session.set_slate(take, "13", "2", 7).unwrap();

    let t = session.sheet().take(take).unwrap();
    assert_eq!(t.time.v, at("2026-12-03T22:13:00+01:00"));
    assert_eq!((t.slate.v.picture.as_str(), t.slate.v.take), ("13", 7));
    assert!(session.set_time(take, "gestern").is_err());
}

#[test]
fn splat_edits_and_the_now_button() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();

    session.set_splat_room(splat, "Salon").unwrap();
    session.set_splat_light(splat, "Nacht").unwrap();
    session.splat_now(splat).unwrap();

    let s = session.sheet().splat(splat).unwrap();
    assert_eq!((s.room.v.as_str(), s.light.v.as_str()), ("Salon", "Nacht"));
    assert_eq!(s.time.v, Some(at(NOW)));
    session
        .set_splat_time(splat, "2026-12-03T20:00:00+01:00")
        .unwrap();
    assert_eq!(
        session.sheet().splat(splat).unwrap().time.v,
        Some(at("2026-12-03T20:00:00+01:00"))
    );
}

#[test]
fn lens_template_and_day_edits_are_saved() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let lens = session.make_lens("SIRUI", &json!({})).unwrap();
    let edit = LensEdit {
        optics: Some(Optics::Anamorphic133),
        focal_mm: Some(Some(75.0)),
        ..LensEdit::default()
    };
    session.edit_lens(lens, edit).unwrap();
    session.edit_day(day, "DT06", "2026-12-04").unwrap();
    let field = session
        .add_field(crate::vfx::Level::Take, "Filter", crate::vfx::Kind::Text)
        .unwrap();
    drop(session);

    let again = open(&dir);

    assert_eq!(
        again.sheet().lens(lens).unwrap().spec.v.optics,
        Optics::Anamorphic133
    );
    assert_eq!(again.sheet().day(day).unwrap().name.v, "DT06");
    assert!(again
        .sheet()
        .template
        .field(&klappe_datenblatt::FieldId::new(&field))
        .is_some());
}

#[test]
fn delete_takes_the_children_along() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    session.add_splat(day).unwrap();

    session.delete(EntityKind::Day, day).unwrap();

    let sheet = session.sheet();
    assert!(session.day_list().is_empty());
    assert!(sheet.takes.iter().all(|t| t.is_deleted()));
    assert!(sheet.splats.iter().all(|s| s.is_deleted()));
}

#[test]
fn project_and_settings_are_edited_and_saved() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    session.set_settings(3.5, "05:30", "21:00", "ft").unwrap();
    drop(session);

    let view = open(&dir).settings_view();
    assert_eq!(
        (
            view.scan_gap_h,
            view.day_start.as_str(),
            view.day_end.as_str(),
            view.focus_unit.as_str()
        ),
        (3.5, "05:30", "21:00", "ft")
    );
}

#[test]
fn bad_settings_change_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let before = session.sheet().clone();

    assert!(session.set_settings(-1.0, "06:00", "20:00", "m").is_err());
    assert!(session
        .set_settings(f64::NAN, "06:00", "20:00", "m")
        .is_err());
    assert!(session.set_settings(2.0, "6 Uhr", "20:00", "m").is_err());
    assert!(session.set_settings(2.0, "06:00", "20:00", "yd").is_err());
    assert_eq!(session.sheet(), &before);
}

#[test]
fn an_unreadable_project_is_skipped_kept_and_named_on_the_home_page() {
    let dir = TempDir::new().unwrap();
    let (mut first, _, _) = with_take(&dir);
    first.set_project("Mythos").unwrap();
    drop(first);
    let data = dir.path().join("data");
    let broken = [
        ("garbage", "schema: [unclosed".to_string()),
        (
            "newer",
            format!("schema: {}\nsomething_new: true\n", SCHEMA + 1),
        ),
        ("older", "schema: 1\n".to_string()),
    ];
    for (name, text) in &broken {
        std::fs::write(data.join(format!("project-{name}.yaml")), text).unwrap();
    }

    let mut session = open(&dir);

    assert_eq!(session.sheet().project.v, "Mythos");
    assert_eq!(session.home_view().projects.len(), 1);
    assert_eq!(
        session.home_view().unreadable,
        ["project-garbage", "project-newer", "project-older"]
    );
    session.add_day("DT06").unwrap();
    for (name, text) in &broken {
        let kept = std::fs::read_to_string(data.join(format!("project-{name}.yaml"))).unwrap();
        assert_eq!(&kept, text, "{name}");
    }
}

/// Removes `key` from every mapping in `doc`; whether one had it.
fn drop_key(doc: &mut serde_norway::Value, key: &str) -> bool {
    let mut dropped = false;
    if let Some(map) = doc.as_mapping_mut() {
        dropped |= map.remove(key).is_some();
        for value in map.values_mut() {
            dropped |= drop_key(value, key);
        }
    }
    if let Some(list) = doc.as_sequence_mut() {
        for value in list {
            dropped |= drop_key(value, key);
        }
    }

    dropped
}

#[test]
fn a_project_of_the_older_schema_is_read_and_written_as_the_current() {
    let dir = TempDir::new().unwrap();
    let (first, _, take) = with_take(&dir);
    drop(first);
    let file = std::fs::read_dir(dir.path().join("data"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("project-")
        })
        .unwrap();
    // As schema 4 wrote it: the number, and no `shot` anywhere.
    let text = std::fs::read_to_string(&file).unwrap();
    let mut doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    doc["schema"] = MIN_SCHEMA.into();
    assert!(drop_key(&mut doc, "shot"), "the setup had a shot to drop");
    std::fs::write(&file, serde_norway::to_string(&doc).unwrap()).unwrap();

    let mut session = open(&dir);
    session.add_day("DT06").unwrap();

    assert!(session.take_view(take).is_ok(), "the take is still there");
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(saved.contains(&format!("schema: {SCHEMA}\n")), "{saved}");
}

#[test]
fn the_language_switches_the_texts() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let label = |s: &Session| s.take_view(take).unwrap().fields[5].label.clone();

    assert_eq!(label(&session), "Blende");
    session.set_prefs("dark", "en").unwrap();
    assert_eq!(session.language(), Language::English);
    assert_eq!(label(&session), "Aperture");
}

/// Audit finding 3: the session decides the language. The person's choice, else the
/// device's (English or German), else German.
#[test]
fn the_language_is_the_choice_else_the_device() {
    let dir = TempDir::new().unwrap();
    let on = |device| {
        let clock = Box::new(Fixed(at(NOW)));
        let path = dir.path();
        Session::open(&path.join("data"), &path.join("out"), clock, device).unwrap()
    };

    let mut session = on(Language::English);
    assert_eq!(session.language(), Language::English);
    assert_eq!(session.text("ui.settings"), "Settings");

    session.set_prefs("dark", "de").unwrap();
    assert_eq!(session.language(), Language::German);
    drop(session);

    // The choice outlives a reopen on a device in another language.
    let mut session = on(Language::English);
    assert_eq!(session.language(), Language::German);

    // No choice: the device's language again.
    session.set_prefs("dark", "").unwrap();
    assert_eq!(session.language(), Language::English);
}

/// What the platform names a device language: two letters (`QLocale`), anything the
/// catalogue lacks is German.
#[test]
fn a_device_language_the_app_lacks_is_german() {
    assert_eq!(Language::from_locale("en"), Language::English);
    assert_eq!(Language::from_locale("de"), Language::German);
    assert_eq!(Language::from_locale("fr"), Language::German);
    assert_eq!(Language::from_locale(""), Language::German);
}
