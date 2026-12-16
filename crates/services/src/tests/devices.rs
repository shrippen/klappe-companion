//! The names of the devices and who changed a take last (LF-78).

use klappe_datenblatt::{device_file, device_yaml, DeviceId};
use klappe_remote::Fetched;

use super::klappe::{example, linked};
use super::sync::{fetch, job};
use super::*;

/// Earlier than `NOW`, on another day.
const EARLIER: &str = "2026-12-01T08:00:00+01:00";

fn name_file(device: DeviceId, text: &str) -> Fetched {
    Fetched {
        path: format!("{device}.yaml"),
        bytes: text.as_bytes().to_vec(),
    }
}

/// A sync that brings `devices` and `names`; the take of it.
fn sync_with(session: &mut Session, devices: Vec<Fetched>, names: Vec<Fetched>) {
    let job = job(session);
    let fetch = fetch(&job, example(), devices).with_names(names);

    session
        .take_sync(fetch)
        .map(|_| ())
        .unwrap_or_else(|e| panic!("{e}"));
}

/// Another device that made a take on `EARLIER`: its device file and its id.
fn other_with_take(dir: &TempDir) -> (Fetched, DeviceId, Uuid) {
    let mut other = open_bare(dir.path(), EARLIER);
    other.add_project("Q").unwrap();
    let day = other.add_day("DT01").unwrap().id();
    let take = other.open_first(day, "12", "4", &json!({})).unwrap();
    let file = Fetched {
        path: device_file(other.device()),
        bytes: device_yaml(&other.stored()).unwrap().into_bytes(),
    };

    (file, other.device(), take)
}

#[test]
fn name_is_empty_by_default_and_kept_trimmed() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);
    assert_eq!(session.device_name(), "");

    session.set_device_name("  VFX-Assistenz ").unwrap();

    assert_eq!(session.device_name(), "VFX-Assistenz");
    assert_eq!(open(&dir).device_name(), "VFX-Assistenz", "kept on disk");
}

#[test]
fn name_is_not_in_a_backup() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);
    session.set_device_name("VFX-Assistenz").unwrap();

    let backup = std::fs::read_to_string(session.backup().unwrap()).unwrap();

    assert!(!backup.contains("VFX-Assistenz"));
}

#[test]
fn sync_puts_the_own_name_in_a_file_of_schema_1() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    session.set_device_name("Kamera A").unwrap();
    let job = job(&session);

    let (_, upload) = session.take_sync(fetch(&job, example(), vec![])).unwrap();

    let text = String::from_utf8(upload.unwrap().name().to_vec()).unwrap();
    assert!(text.contains("schema: 1"), "{text}");
    assert!(text.contains("name: Kamera A"), "{text}");
}

#[test]
fn sync_reads_the_names_of_the_others_and_skips_bad_files() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let (anna, ben, cora) = (DeviceId::new(1), DeviceId::new(2), DeviceId::new(3));
    let names = vec![
        name_file(anna, "schema: 1\nname: Anna\n"),
        name_file(ben, "schema: 2\nname: Neuer\n"),
        name_file(cora, "<<<<<<< HEAD\nname: Cora\n"),
        Fetched {
            path: "notiz.yaml".into(),
            bytes: b"schema: 1\nname: X\n".to_vec(),
        },
    ];

    sync_with(&mut session, vec![], names);

    assert_eq!(session.name_of(anna), "Anna");
    assert_eq!(session.name_of(ben), "", "newer schema left alone");
    assert_eq!(session.name_of(cora), "", "conflict markers left alone");
}

#[test]
fn names_stay_when_a_later_sync_brings_none() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let anna = DeviceId::new(1);
    sync_with(
        &mut session,
        vec![],
        vec![name_file(anna, "schema: 1\nname: Anna\n")],
    );

    sync_with(&mut session, vec![], vec![]);

    assert_eq!(session.name_of(anna), "Anna");
}

#[test]
fn names_are_not_in_a_backup_and_not_in_the_data_of_projects() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    sync_with(
        &mut session,
        vec![],
        vec![name_file(DeviceId::new(1), "schema: 1\nname: Anna\n")],
    );

    let backup = std::fs::read_to_string(session.backup().unwrap()).unwrap();

    assert!(!backup.contains("Anna"));
}

#[test]
fn a_take_of_this_device_says_so() {
    let dir = TempDir::new().unwrap();
    let (session, _, take) = with_take(&dir);

    let view = session.take_view(take).unwrap();

    assert_eq!(view.changed_by, "Zuletzt: dieses Gerät · 21:30");
}

#[test]
fn a_take_of_a_named_device_shows_its_name_and_the_date() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = linked(&dir);
    let (file, device, take) = other_with_take(&other_dir);
    sync_with(
        &mut session,
        vec![file],
        vec![name_file(device, "schema: 1\nname: VFX-Assistenz\n")],
    );

    let view = session.take_view(take).unwrap();

    assert_eq!(view.changed_by, "Zuletzt: VFX-Assistenz · 1.12. 08:00");
}

#[test]
fn a_take_of_an_unnamed_device_says_another_device() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = linked(&dir);
    let (file, _, take) = other_with_take(&other_dir);
    sync_with(&mut session, vec![file], vec![]);

    let view = session.take_view(take).unwrap();

    assert_eq!(view.changed_by, "Zuletzt: anderes Gerät · 1.12. 08:00");
}

#[test]
fn a_splat_shows_who_changed_it_last() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    session.set_splat_room(splat, "Küche").unwrap();

    let view = session.splat_view(splat).unwrap();

    assert_eq!(view.changed_by, "Zuletzt: dieses Gerät · 21:30");
}

/// The moment another device edits one part later on.
const LATER: &str = "2026-12-02T10:15:00+01:00";
const LATER_LINE: &str = "Zuletzt: anderes Gerät · 2.12. 10:15";

/// Another device makes a take and a splat at `EARLIER`, then `edit` changes one part of them
/// at `LATER`; this device syncs the result and shows the take's and the splat's lines.
fn after_edit(edit: impl FnOnce(&mut Session, Uuid, Uuid)) -> (String, String) {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut other = open_bare(other_dir.path(), EARLIER);
    other.add_project("Q").unwrap();
    let day = other.add_day("DT01").unwrap().id();
    let take = other.open_first(day, "12", "4", &json!({})).unwrap();
    let splat = other.add_splat(day).unwrap();
    drop(other);

    let mut other = open_bare(other_dir.path(), LATER);
    edit(&mut other, take, splat);
    let file = Fetched {
        path: device_file(other.device()),
        bytes: device_yaml(&other.stored()).unwrap().into_bytes(),
    };
    let mut session = linked(&dir);
    sync_with(&mut session, vec![file], vec![]);

    (
        session.take_view(take).unwrap().changed_by,
        session.splat_view(splat).unwrap().changed_by,
    )
}

#[test]
fn a_later_change_of_a_take_value_alone_is_the_latest() {
    let (take, _) = after_edit(|other, take, _| {
        set(other, "take", take, "iso", json!(800));
        set(other, "take", take, "focus_start", json!(2.4));
    });

    assert_eq!(take, LATER_LINE);
}

#[test]
fn a_later_change_of_a_setup_answer_alone_is_the_latest() {
    let (take, _) = after_edit(|other, take, _| {
        let setup = other.take_view(take).unwrap().setup_id.unwrap();
        set(other, "setup", setup, "hdri", json!(true));
    });

    assert_eq!(take, LATER_LINE);
}

#[test]
fn a_later_change_of_the_shot_alone_is_the_latest() {
    let (take, _) = after_edit(|other, take, _| other.set_shot(take, "Freier Shot").unwrap());

    assert_eq!(take, LATER_LINE);
}

#[test]
fn a_later_change_of_a_splat_value_alone_is_the_latest() {
    let (_, splat) = after_edit(|other, _, splat| {
        set(other, "splat", splat, "splat_pattern", json!(true));
    });

    assert_eq!(splat, LATER_LINE);
}

/// A change made in summer time shows its own clock time after the clocks went back.
#[test]
fn the_time_of_a_change_is_read_in_the_offset_of_that_moment() {
    let dir = TempDir::new().unwrap();
    let mut summer = super::media::open_zone(&dir, "2026-10-24T11:42:00+02:00");
    summer.add_project("P").unwrap();
    let day = summer.add_day("DT05").unwrap().id();
    let take = summer.open_first(day, "12", "4", &json!({})).unwrap();
    drop(summer);

    let winter = super::media::open_zone(&dir, "2026-10-26T09:00:00+01:00");

    assert_eq!(
        winter.take_view(take).unwrap().changed_by,
        "Zuletzt: dieses Gerät · 24.10. 11:42"
    );
}

#[test]
fn the_own_name_file_is_not_taken_as_a_name() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let own = session.device();

    sync_with(
        &mut session,
        vec![],
        vec![name_file(own, "schema: 1\nname: Alt\n")],
    );

    assert_eq!(session.name_of(own), "");
}

#[test]
fn an_unreadable_own_name_is_empty_and_written_anew() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);
    std::fs::write(dir.path().join("data/geraet-name.yaml"), "{{{ not yaml: [").unwrap();

    assert_eq!(session.device_name(), "");
    session.set_device_name("Kamera A").unwrap();

    assert_eq!(open(&dir).device_name(), "Kamera A");
}

#[test]
fn unreadable_names_of_the_others_are_empty_and_read_anew_by_the_sync() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let anna = DeviceId::new(1);
    std::fs::write(
        dir.path().join("data/andere-geraete.yaml"),
        "{{{ not yaml: [",
    )
    .unwrap();

    assert_eq!(session.name_of(anna), "");
    sync_with(
        &mut session,
        vec![],
        vec![name_file(anna, "schema: 1\nname: Anna\n")],
    );

    assert_eq!(session.name_of(anna), "Anna");
}
