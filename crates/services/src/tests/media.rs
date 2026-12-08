//! Photos and voice notes (LF-79): attach, delete, export, backup, schema 7.

use klappe_datenblatt::MediaKind;

use super::*;
use crate::vfx::MEDIA_MAX_BYTES;

const PHOTO: &[u8] = b"PHOTO-BYTES-1234";
const VOICE: &[u8] = b"VOICE-BYTES-5678";

fn pick(dir: &TempDir, name: &str, bytes: &[u8]) {
    std::fs::write(dir.path().join("out").join(name), bytes).unwrap();
}

fn medien(dir: &TempDir) -> std::path::PathBuf {
    dir.path().join("data/medien")
}

#[test]
fn photo_and_voice_are_kept_and_listed() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    pick(&dir, "a.jpg", PHOTO);
    pick(&dir, "b.m4a", VOICE);

    let photo = session
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .unwrap();
    let voice = session
        .attach_media(take, MediaKind::Voice, "b.m4a")
        .unwrap();

    assert_eq!(
        std::fs::read(medien(&dir).join(format!("{photo}.jpg"))).unwrap(),
        PHOTO
    );
    assert_eq!(
        std::fs::read(medien(&dir).join(format!("{voice}.m4a"))).unwrap(),
        VOICE
    );
    assert!(!dir.path().join("out/a.jpg").exists());
    let media = session.take_view(take).unwrap().media;
    assert_eq!(media.len(), 2);
    assert_eq!(media[0].id, photo);
    assert_eq!(media[0].time_text, "21:30");
    assert_eq!(media[1].kind, MediaKind::Voice);
    assert!(media[0]
        .file
        .as_ref()
        .unwrap()
        .ends_with(&format!("{photo}.jpg")));

    // Entry and file survive a reopen.
    drop(session);
    let session = open(&dir);
    assert_eq!(session.take_view(take).unwrap().media.len(), 2);
}

#[test]
fn a_splat_takes_a_photo_not_a_voice_note() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();
    pick(&dir, "a.jpg", PHOTO);
    pick(&dir, "b.m4a", VOICE);

    let err = session
        .attach_media(splat, MediaKind::Voice, "b.m4a")
        .unwrap_err();
    assert_eq!(err.key(), "ui.error.voice_on_splat");
    assert!(dir.path().join("out/b.m4a").exists());

    session
        .attach_media(splat, MediaKind::Photo, "a.jpg")
        .unwrap();
    assert_eq!(session.splat_view(splat).unwrap().media.len(), 1);
}

#[test]
fn a_missing_or_too_big_file_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    assert!(session
        .attach_media(take, MediaKind::Photo, "none.jpg")
        .is_err());
    let big = vec![0u8; MEDIA_MAX_BYTES as usize + 1];
    pick(&dir, "big.jpg", &big);
    let err = session
        .attach_media(take, MediaKind::Photo, "big.jpg")
        .unwrap_err();

    assert_eq!(err.key(), "ui.error.media_big");
    assert!(session.take_view(take).unwrap().media.is_empty());
    assert!(!medien(&dir).exists());
}

#[test]
fn delete_and_undo() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    pick(&dir, "a.jpg", PHOTO);
    let id = session
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .unwrap();

    session.remove_media(id).unwrap();
    assert!(session.take_view(take).unwrap().media.is_empty());
    assert!(medien(&dir).join(format!("{id}.jpg")).exists());

    session.restore_media(id).unwrap();
    assert_eq!(session.take_view(take).unwrap().media.len(), 1);
}

#[test]
fn the_export_holds_the_file_and_names_a_missing_one() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    pick(&dir, "a.jpg", PHOTO);
    let id = session
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .unwrap();

    let export = session.export_day(day).unwrap();
    let bytes = std::fs::read(&export.path).unwrap();
    assert!(bytes.windows(PHOTO.len()).any(|w| w == PHOTO));
    assert!(export
        .gaps
        .iter()
        .all(|g| g.missing.len() != 1 || !g.missing[0].contains("Foto")));

    std::fs::remove_file(medien(&dir).join(format!("{id}.jpg"))).unwrap();
    let export = session.export_day(day).unwrap();
    let gap = export
        .gaps
        .iter()
        .find(|g| {
            g.missing
                .contains(&session.text("vfx.warn.media_missing").to_string())
        })
        .unwrap();
    assert_eq!(gap.id, take);
}

#[test]
fn two_missing_files_of_one_take_are_one_gap() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    pick(&dir, "a.jpg", PHOTO);
    pick(&dir, "b.m4a", VOICE);
    let photo = session
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .unwrap();
    let voice = session
        .attach_media(take, MediaKind::Voice, "b.m4a")
        .unwrap();
    std::fs::remove_file(medien(&dir).join(format!("{photo}.jpg"))).unwrap();
    std::fs::remove_file(medien(&dir).join(format!("{voice}.m4a"))).unwrap();

    let export = session.export_day(day).unwrap();
    let text = session.text("vfx.warn.media_missing").to_string();
    let gaps = export.gaps.iter().filter(|g| g.missing.contains(&text));

    assert_eq!(gaps.count(), 1);
}

#[test]
fn backup_and_safety_copy_hold_entries_not_files() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    pick(&dir, "a.jpg", PHOTO);
    let id = session
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .unwrap();

    let path = session.backup().unwrap();
    let text = std::fs::read_to_string(path).unwrap();
    assert!(text.contains(&id.to_string()));
    assert!(!text.contains("PHOTO-BYTES"));

    drop(session);
    drop(open_at(dir.path(), "2026-12-04T09:00:00+01:00"));
    let auto = dir.path().join("data/auto");
    for entry in std::fs::read_dir(&auto).unwrap() {
        let path = entry.unwrap().path();
        assert!(path.is_file(), "{path:?}");
        assert!(!std::fs::read_to_string(path)
            .unwrap()
            .contains("PHOTO-BYTES"));
    }
}

/// The owner's phone holds schema 7: reading it as 8 and saving loses nothing.
#[test]
fn schema_7_loses_nothing_when_saved_as_8() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    let lens = session.make_lens("35 mm", &json!({})).unwrap();
    let filter = session.add_filter("ND").unwrap();
    let before = session.sheet().clone();
    drop(session);

    let file = project_file(&dir);
    let text = std::fs::read_to_string(&file).unwrap();
    let mut doc: serde_norway::Value = serde_norway::from_str(&text).unwrap();
    doc["schema"] = 7.into();
    doc.as_mapping_mut().unwrap().remove("media");
    std::fs::write(&file, serde_norway::to_string(&doc).unwrap()).unwrap();

    let mut session = open(&dir);
    session.add_day("DT06").unwrap();

    let after = session.sheet();
    assert_eq!(after.days.len(), before.days.len() + 1);
    assert_eq!(after.takes, before.takes);
    assert_eq!(after.splats, before.splats);
    assert_eq!(after.lenses, before.lenses);
    assert_eq!(after.filters, before.filters);
    assert!(after.take(take).is_ok() && after.splat(splat).is_ok());
    assert!(after.lenses.iter().any(|l| l.id == lens));
    assert!(after.filters.iter().any(|f| f.id == filter));
    let saved = std::fs::read_to_string(&file).unwrap();
    assert!(saved.contains("schema: 8\n"), "{saved}");
}

#[test]
fn a_failed_save_keeps_the_outbox_file_and_leaves_no_orphan() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    pick(&dir, "a.jpg", PHOTO);
    // The save writes `<project>.yaml.tmp` first: a folder there makes it fail.
    let doc = project_file(&dir);
    std::fs::create_dir(doc.with_extension("yaml.tmp")).unwrap();

    assert!(session
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .is_err());

    assert!(dir.path().join("out/a.jpg").exists());
    let kept = std::fs::read_dir(medien(&dir)).map_or(0, |d| d.count());
    assert_eq!(kept, 0);
    assert!(session.take_view(take).unwrap().media.is_empty());
}

/// Switch from summer to winter time in 2026: 25.10. 01:00 UTC.
const WINTER_FROM: i64 = 1_792_890_000;
const SUMMER_SECS: i32 = 7200;
const WINTER_SECS: i32 = 3600;

/// A clock in a zone with summer and winter time.
#[derive(Debug)]
pub(super) struct Zone(Stamp);

impl Clock for Zone {
    fn now(&self) -> Stamp {
        self.0
    }

    fn offset_at(&self, unix_secs: i64) -> i32 {
        if unix_secs < WINTER_FROM {
            return SUMMER_SECS;
        }

        WINTER_SECS
    }
}

pub(super) fn open_zone(dir: &TempDir, now: &str) -> Session {
    let (data, out) = (dir.path().join("data"), dir.path().join("out"));

    Session::open(&data, &out, Box::new(Zone(at(now))), Language::German).unwrap()
}

/// A photo taken in summer time shows its own clock time after the clocks went back.
#[test]
fn the_time_of_a_medium_is_read_in_the_offset_of_that_moment() {
    let dir = TempDir::new().unwrap();
    let mut summer = open_zone(&dir, "2026-10-24T21:40:00+02:00");
    summer.add_project("P").unwrap();
    let day = summer.add_day("DT05").unwrap().id();
    let take = summer.open_first(day, "12", "4", &json!({})).unwrap();
    pick(&dir, "a.jpg", PHOTO);
    summer
        .attach_media(take, MediaKind::Photo, "a.jpg")
        .unwrap();
    drop(summer);

    let winter = open_zone(&dir, "2026-10-26T09:00:00+01:00");

    assert_eq!(
        winter.take_view(take).unwrap().media[0].time_text,
        "24.10. 21:40"
    );
}
