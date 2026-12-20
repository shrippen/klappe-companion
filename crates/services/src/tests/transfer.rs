//! Export, backup, import.

use std::io::Read;

use super::*;
use crate::ServiceError;

#[test]
fn export_writes_a_zip_named_after_the_day_and_names_the_gaps() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    session.edit_day(day, "DT:05", "2026-12-03").unwrap();

    let export = session.export_day(day).unwrap();

    assert_eq!(export.path, dir.path().join("out/P_DT_05_2130.zip"));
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
    set(&mut session, "take", take, "iso", json!(800));
    let path = session.backup().unwrap();
    let name = path.file_name().unwrap().to_str().unwrap().to_string();
    assert_eq!(name, "klappe-companion-backup-2026-12-03-2130.json");
    let saved = session.sheet().clone();

    session.delete("day", day).unwrap();
    session.import(&name, "replace").unwrap();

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
        assert!(session.import(file, "merge").is_err());
    }

    assert_eq!(session.sheet(), &before);
}

// Audit 16.12.2026: the backup went by the schema of the VFX sheets, which Klappe counts up; a
// change of the backup's own form could not be told.
#[test]
fn a_backup_names_its_own_version() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let text = session.backup_text().unwrap();
    let mut doc: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(doc["backup"], 1);
    assert!(doc.get("schema").is_none(), "each part has its own");

    let before = session.sheet().clone();
    doc["backup"] = 2.into();
    std::fs::write(dir.path().join("out/new.json"), doc.to_string()).unwrap();
    for mode in ["merge", "replace"] {
        let refused = session.import("new.json", mode).unwrap_err();
        assert!(
            matches!(refused, ServiceError::NewerFile { doc: "backup", .. }),
            "{refused}"
        );
    }
    assert_eq!(session.sheet(), &before);
}

// Review of #224: the form of the test builds between was refused only by chance, not without projects.
#[test]
fn a_backup_between_the_two_forms_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    for (file, schema, read) in [("between.json", 9, false), ("old.json", 8, true)] {
        let text = format!(r#"{{"schema": {schema}, "projects": []}}"#);
        std::fs::write(dir.path().join("out").join(file), text).unwrap();
        assert_eq!(session.import(file, "merge").is_ok(), read, "{schema}");
    }
}

#[test]
fn an_import_of_garbage_or_a_missing_file_is_an_error() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    std::fs::write(dir.path().join("out/bad.json"), [0xff, 0xfe]).unwrap();

    assert!(session.import("bad.json", "replace").is_err());
    assert!(session.import("missing.json", "replace").is_err());
    assert!(session.import("../x", "replace").is_err());
}

#[test]
fn a_file_that_is_no_backup_is_named_so_and_nothing_changes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let before = session.sheet().clone();

    for (file, bytes) in [
        ("bin.json", b"\xff\xfe".to_vec()),
        ("text.json", b"no json".to_vec()),
        ("other.json", b"{}".to_vec()),
        ("head.json", br#"{"backup":1,"projects":[{}]}"#.to_vec()),
        ("sheet.json", br#"{"schema":8,"projects":[{}]}"#.to_vec()),
        (
            "part.json",
            br#"{"backup":1,"projects":[],"vfx":{"a7c1f0de-0000-4000-8000-000000000001":{}}}"#
                .to_vec(),
        ),
    ] {
        std::fs::write(dir.path().join("out").join(file), bytes).unwrap();

        let import = session.import(file, "replace").unwrap_err();
        let check = session.check_backup(file).unwrap_err();

        assert_eq!(import.key(), "ui.error.backup", "{file}");
        assert_eq!(check.key(), "ui.error.backup", "{file}");
    }

    assert_eq!(session.sheet(), &before);
}

/// The device id stored beside the sheet.
fn device_of(dir: &TempDir) -> String {
    let text = std::fs::read_to_string(dir.path().join("data/geraet-id.yaml")).unwrap();
    let id = text.lines().find_map(|l| l.strip_prefix("id: "));

    id.unwrap().trim_matches(['"', '\'']).to_string()
}

fn stored(dir: &TempDir) -> String {
    project_files(dir)
        .iter()
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect()
}

/// Makes a backup of `from` and puts it into the outbox of `to` as `<name>`.
pub(super) fn hand_over(from: &Session, from_dir: &TempDir, to_dir: &TempDir, name: &str) {
    let backup = from.backup().unwrap();
    assert!(backup.starts_with(from_dir.path()));
    std::fs::copy(&backup, to_dir.path().join("out").join(name)).unwrap();
}

#[test]
fn the_device_id_is_made_once_kept_and_not_in_the_backup() {
    let dir = TempDir::new().unwrap();
    // The marks of an edit carry the device id by design; the backup holds no device document.
    let session = open_bare(dir.path(), NOW);
    let id = device_of(&dir);
    let backup = session.backup().unwrap();

    assert_eq!(id.len(), 8, "{id}");
    assert!(!std::fs::read_to_string(backup).unwrap().contains(&id));
    drop(session);
    assert_eq!(device_of(&dir), id);
}

#[test]
fn replacing_keeps_the_device_id() {
    let dir = TempDir::new().unwrap();
    let other = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let (mut elsewhere, _, _) = with_take(&other);
    let id = device_of(&dir);
    hand_over(&elsewhere, &other, &dir, "theirs.json");
    rename(&mut elsewhere, "Anderswo");

    session.import("theirs.json", "replace").unwrap();

    assert_eq!(device_of(&dir), id);
    assert_ne!(device_of(&other), id);
    assert_eq!(open(&dir).sheet(), session.sheet());
}

#[test]
fn two_devices_merge_each_into_the_other_and_hold_the_same_data() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open(&dir_a), open_bare(dir_b.path(), NOW));
    assert_ne!(device_of(&dir_a), device_of(&dir_b));

    // One day, made on A and handed to B; then takes and values apart, a splat each.
    let day_a = a.add_day("DT05").unwrap().id();
    hand_over(&a, &dir_a, &dir_b, "first.json");
    b.import("first.json", "merge").unwrap();
    let day_b = day_a;
    let take_a = a.open_first(day_a, "12", "4", &json!({})).unwrap();
    let take_b = b.open_first(day_b, "12", "5", &json!({})).unwrap();
    set(&mut a, "take", take_a, "iso", json!(800));
    set(&mut b, "take", take_b, "fps", json!(25));
    let splat_a = a.add_splat(day_a).unwrap();
    let splat_b = b.add_splat(day_b).unwrap();
    rename(&mut a, "Mythos");
    hand_over(&a, &dir_a, &dir_b, "from-a.json");
    hand_over(&b, &dir_b, &dir_a, "from-b.json");

    a.import("from-b.json", "merge").unwrap();
    b.import("from-a.json", "merge").unwrap();

    assert_eq!(a.sheet(), b.sheet());
    assert_eq!(stored(&dir_a), stored(&dir_b));
    let sheet = a.sheet();
    assert_eq!(sheet.live_days().len(), 1);
    assert_eq!(sheet.takes.len(), 2);
    assert_eq!(sheet.splats.len(), 2);
    assert_eq!(a.project_name(), "Mythos");
    assert_eq!(b.project_name(), "Mythos");
    assert_eq!(sheet.splat(splat_a).unwrap().number, 1);
    assert_eq!(sheet.splat(splat_b).unwrap().number, 1);
    // Both splats are S1: warned, and the export has both.
    let gaps = a.open_view(day_a).unwrap();
    assert!(gaps
        .items
        .iter()
        .any(|i| i.id == splat_a && !i.missing.is_empty()));
    // And it is the same after a restart and a second merge.
    let before = stored(&dir_a);
    assert!(a.import("from-b.json", "merge").unwrap().off.is_empty());
    assert_eq!(stored(&dir_a), before);
    assert_eq!(open(&dir_a).sheet(), a.sheet());
}

#[test]
fn after_a_merge_the_next_edit_wins_over_what_was_merged() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open(&dir_a), open_bare(dir_b.path(), NOW));
    let day = a.add_day("DT05").unwrap().id();
    let take = a.open_first(day, "1", "1", &json!({})).unwrap();
    set(&mut a, "take", take, "iso", json!(400));
    hand_over(&a, &dir_a, &dir_b, "from-a.json");
    b.import("from-a.json", "merge").unwrap();

    // The clock of B does not matter: its edit goes above all it merged.
    set(&mut b, "take", take, "iso", Json::Null);
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", "merge").unwrap();

    assert_eq!(a.take_view(take).unwrap().fields[0].value, None);
}

#[test]
fn a_merge_keeps_deleted_things_deleted_and_a_replace_does_not() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let backup = session.backup().unwrap();
    let name = backup.file_name().unwrap().to_str().unwrap().to_string();

    session.delete("day", day).unwrap();
    session.import(&name, "merge").unwrap();
    assert!(session.day_list().is_empty());

    session.import(&name, "replace").unwrap();
    assert_eq!(session.day_list().len(), 1);
}

#[test]
fn an_import_names_the_fields_switched_off_by_a_key_clash() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    // B gets A's project first: the key clash is within one project.
    let (mut a, mut b) = (open(&dir_a), open_bare(dir_b.path(), NOW));
    hand_over(&a, &dir_a, &dir_b, "base.json");
    b.import("base.json", "merge").unwrap();
    let keyed = |session: &mut Session, label: &str| {
        let field = session.add_field("take", label, "text").unwrap();
        session
            .patch_field(&field, &json!({"export_key": "notiz"}))
            .unwrap();

        field
    };
    let (field_a, field_b) = (keyed(&mut a, "Notiz"), keyed(&mut b, "Anmerkung"));
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    hand_over(&a, &dir_a, &dir_b, "from-a.json");

    let imported = a.import("from-b.json", "merge").unwrap();
    let off_b = b.import("from-a.json", "merge").unwrap().off;

    let view = a.template_view("take").unwrap();
    let marked: Vec<_> = view.fields.iter().filter(|f| f.key_clash).collect();
    assert_eq!(marked.len(), 1);
    let off = marked[0].id.clone();
    assert!(off == field_a || off == field_b);
    // The answer names the field, as the page shows it.
    assert_eq!(
        serde_json::to_value(&imported).unwrap(),
        json!({"off": [marked[0].label], "offers": []})
    );
    assert_eq!(imported.off, off_b);
    // Its row on the take screen is gone: the other one stays.
    let day = a.add_day("DT05").unwrap().id();
    let take = a.open_first(day, "1", "1", &json!({})).unwrap();
    let shown = a.take_view(take).unwrap();
    assert!(shown.fields.iter().all(|f| f.id != off));
    assert_eq!(
        shown
            .fields
            .iter()
            .filter(|f| f.label == labels_other(&a, std::slice::from_ref(&off)))
            .count(),
        1
    );
}

/// The label of the field of the clash that is not in `off`.
fn labels_other(session: &Session, off: &[String]) -> String {
    let view = session.template_view("take").unwrap();
    let other = view.fields.iter().find(|f| f.user && !off.contains(&f.id));

    other.map(|f| f.label.clone()).unwrap_or_default()
}

#[test]
fn the_zip_is_named_after_project_and_day_so_equal_days_do_not_collide() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.add_day("DT05").unwrap().id();
    let other = session.add_project("Zweites: Projekt").unwrap().id();
    let second = session.add_day("DT05").unwrap().id();
    session.open_project(other).unwrap();

    let a = session.export_day(second).unwrap().path;
    session.open_project(session.view()[0].id).unwrap();
    let b = session.export_day(first).unwrap().path;

    assert_eq!(a, dir.path().join("out/Zweites_ Projekt_DT05_2130.zip"));
    assert_eq!(b, dir.path().join("out/P_DT05_2130.zip"));
}

#[test]
fn a_second_backup_in_the_same_minute_does_not_overwrite_the_first() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    let first = session.backup().unwrap();
    std::fs::write(&first, "first").unwrap();
    let second = session.backup().unwrap();

    assert_ne!(first, second);
    assert_eq!(std::fs::read_to_string(&first).unwrap(), "first");
    assert!(second.exists());
}

/// A device whose document of the backup's project is unreadable; returns its bytes.
fn with_broken_twin() -> (TempDir, Session, &'static str, String) {
    let from_dir = TempDir::new().unwrap();
    let (from, _, _) = with_take(&from_dir);
    let to_dir = TempDir::new().unwrap();
    let broken = "schema: [unclosed";
    let doc = format!("vfx-{}", from.sheet().id);
    std::fs::create_dir_all(to_dir.path().join("data")).unwrap();
    std::fs::write(
        to_dir.path().join("data").join(format!("{doc}.yaml")),
        broken,
    )
    .unwrap();
    let to = open_bare(to_dir.path(), NOW);
    assert_eq!(to.home_view().unreadable, std::slice::from_ref(&doc));
    hand_over(&from, &from_dir, &to_dir, "in.json");

    (to_dir, to, broken, doc)
}

// Audit 16.12.2026: the stills and LUTs were left out of a backup and only the log said so.
#[test]
fn unreadable_stills_and_luts_are_named_until_a_backup_replaces_them() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    super::light_material::load_lut(&mut session);
    session.sucher_set_format("Mini LF", 36.7, 25.54).unwrap();
    let project = session.current().unwrap();
    std::fs::write(
        dir.path().join("out/b.json"),
        session.backup_text().unwrap(),
    )
    .unwrap();
    drop(session);
    let docs = ["sucher", "material"].map(|module| format!("{module}-{project}"));
    for doc in &docs {
        let file = dir.path().join(format!("data/{doc}.yaml"));
        std::fs::write(file, "schema: [unclosed").unwrap();
    }

    let mut session = open(&dir);
    let mut named = session.home_view().unreadable;
    named.sort();
    assert_eq!(named, [docs[1].as_str(), docs[0].as_str()]);

    // Review of #225: a write that fails leaves the file as it is, and named.
    let tmp = dir.path().join(format!("data/{}.yaml.tmp", docs[0]));
    std::fs::create_dir(&tmp).unwrap();
    assert!(session.import("b.json", "merge").is_err());
    assert!(session.home_view().unreadable.contains(&docs[0]));
    std::fs::remove_dir(tmp).unwrap();

    session.import("b.json", "merge").unwrap();
    assert_eq!(session.home_view().unreadable, Vec::<String>::new());
    assert_eq!(session.sucher_format().unwrap().name, "Mini LF");
}

#[test]
fn an_import_keeps_the_unreadable_document_it_overwrites() {
    for mode in ["merge", "replace"] {
        let (dir, mut session, broken, doc) = with_broken_twin();

        session.import("in.json", mode).unwrap();

        let kept = std::fs::read_dir(dir.path().join("data/auto"))
            .unwrap()
            .map(|e| e.unwrap())
            .find(|e| {
                let name = e.file_name().into_string().unwrap();
                name.starts_with(&format!("unreadable-{doc}-")) && name.ends_with(".yaml")
            })
            .unwrap_or_else(|| panic!("{mode:?}: no copy"));
        assert_eq!(std::fs::read_to_string(kept.path()).unwrap(), broken);
        assert!(session.home_view().unreadable.is_empty());
        assert_eq!(session.home_view().projects.len(), 1);
    }
}

#[test]
fn equal_zip_names_never_overwrite_each_other() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let mut paths = Vec::new();

    for project in ["Film:A", "Film/A"] {
        session.add_project(project).unwrap();
        let day = session.add_day("DT05").unwrap().id();
        paths.push(session.export_day(day).unwrap().path);
    }

    assert_ne!(paths[0], paths[1]);
    assert!(paths[0].exists() && paths[1].exists());
}

#[test]
fn the_zip_name_carries_the_time_and_a_second_one_in_the_minute_is_kept_apart() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    let first = session.export_day(day).unwrap().path;
    let second = session.export_day(day).unwrap().path;

    assert_eq!(first, dir.path().join("out/P_DT05_2130.zip"));
    assert_ne!(first, second);
    assert!(first.exists() && second.exists());
}

#[test]
fn the_backup_says_what_it_holds_and_what_it_lacks() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);

    let one = session.backup_contents();
    assert_eq!(one.has, "1 Projekt, 1 Drehtag, 1 Take");
    assert_eq!(
        one.without,
        [
            "Ohne die Dateien der Fotos, Sucherbilder und Sprachnotizen",
            "Ohne Lichtmessungen"
        ]
    );

    session.add_project("Zweites").unwrap();
    let day = session.add_day("DT01").unwrap().id();
    let first = session.open_first(day, "1", "1", &json!({})).unwrap();
    session.next_take(first).unwrap();
    session.add_splat(day).unwrap();

    assert_eq!(
        session.backup_contents().has,
        "2 Projekte, 2 Drehtage, 3 Takes, 1 Splat"
    );
}

#[test]
fn the_zip_says_what_it_holds_and_what_it_lacks() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    std::fs::write(dir.path().join("out/a.jpg"), b"x").unwrap();
    std::fs::write(dir.path().join("out/b.m4a"), b"y").unwrap();
    session
        .attach_media(take, klappe_datenblatt::MediaKind::Photo, "a.jpg")
        .unwrap();
    session
        .attach_media(take, klappe_datenblatt::MediaKind::Voice, "b.m4a")
        .unwrap();

    let contents = session.day_view(day).unwrap().contents;

    assert_eq!(contents.has, "1 Take, 1 Foto, 1 Sprachnotiz");
    assert_eq!(contents.without, ["Ohne Lichtmessungen"]);
}

/// Review of #155: another device's photo, not fetched yet, is not in the ZIP.
#[test]
fn the_zip_does_not_promise_a_photo_this_device_lacks() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    std::fs::write(dir.path().join("out/a.jpg"), b"x").unwrap();
    session
        .attach_media(take, klappe_datenblatt::MediaKind::Photo, "a.jpg")
        .unwrap();
    let file = session.take_view(take).unwrap().media[0]
        .file
        .clone()
        .unwrap();
    std::fs::remove_file(file).unwrap();

    let contents = session.day_view(day).unwrap().contents;

    assert_eq!(contents.has, "1 Take");
    assert_eq!(
        contents.without,
        [
            "Ohne Lichtmessungen",
            "Fotos und Sprachnotizen, die auf diesem Gerät fehlen: 1"
        ]
    );
}

// A folder that cannot be listed gave a backup without the stills, and "Replace" went on.
#[test]
fn a_backup_that_cannot_see_the_files_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.add_project("A").unwrap();
    std::fs::rename(dir.path().join("data"), dir.path().join("away")).unwrap();

    assert!(session.backup_text().is_err());
}

// Review of #213: the own projects were gone from the app before the backup's were written.
#[test]
fn a_replacing_import_that_breaks_off_keeps_the_own_projects() {
    let (from_dir, dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut from = open_bare(from_dir.path(), NOW);
    let other = from.add_project("B").unwrap().id();
    from.add_day("DT09").unwrap();
    let mut session = open_bare(dir.path(), NOW);
    hand_over(&from, &from_dir, &dir, "b.json");
    let own = session.add_project("Mine").unwrap().id();
    session.add_day("DT01").unwrap();
    session.sucher_set_format("Full frame", 36.0, 24.0).unwrap();
    let names =
        |s: &Session| -> Vec<Uuid> { s.home_view().projects.iter().map(|p| p.id).collect() };

    for doc in ["vfx", "kopf"] {
        let tmp = dir.path().join(format!("data/{doc}-{other}.yaml.tmp"));
        std::fs::create_dir(&tmp).unwrap();

        assert!(session.import("b.json", "replace").is_err());

        assert_eq!(names(&session), [own], "{doc}");
        session = open_bare(dir.path(), NOW);
        assert_eq!(names(&session), [own], "{doc}, after a restart");
        assert_eq!(session.day_list().len(), 1);
        assert_eq!(session.sucher_format().unwrap().name, "Full frame");
        std::fs::remove_dir(tmp).unwrap();
    }

    session.import("b.json", "replace").unwrap();
    assert_eq!(names(&session), [other]);
    assert_eq!(project_files(&dir).len(), 1);
}
