//! The 14 days of the trash (LF-63): when a deletion leaves the list, when the files of media
//! that are gone leave the device, and that the data of the sheet is never touched.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::Arc;

use klappe_datenblatt::{device_yaml, MediaKind, TrashKind};

use super::transfer::hand_over;
use super::*;
use crate::clock::stamp_at;
use crate::vfx::VfxDoc;

const DAY: i64 = 24 * 60 * 60;
const HOUR: i64 = 60 * 60;
const KEEP_DAYS: i64 = 14;
const OFFSET_SECS: i32 = 3600;
const PHOTO: &[u8] = b"PHOTO-BYTES";

/// A clock the test moves.
#[derive(Debug)]
struct Moving(Arc<AtomicI64>);

impl Clock for Moving {
    fn now(&self) -> Stamp {
        stamp_at(self.0.load(Ordering::Relaxed), OFFSET_SECS)
    }
}

type Hands = Arc<AtomicI64>;

/// Unix seconds of `NOW`.
fn t0() -> i64 {
    at(NOW).timestamp().as_second()
}

fn set_clock(clock: &Hands, secs: i64) {
    clock.store(secs, Ordering::Relaxed);
}

/// The session on a folder without a project, its clock at `secs`.
fn start(dir: &Path, secs: i64) -> (Session, Hands) {
    let clock = Arc::new(AtomicI64::new(secs));
    let moving = Box::new(Moving(clock.clone()));
    let session = Session::open(
        &dir.join("data"),
        &dir.join("out"),
        moving,
        Language::German,
    )
    .unwrap();

    (session, clock)
}

/// The session with one project (a reopen finds it).
fn start_p(dir: &Path, secs: i64) -> (Session, Hands) {
    let (mut session, clock) = start(dir, secs);
    if session.view().is_empty() {
        session.add_project("P").unwrap();
    }

    (session, clock)
}

/// A session with a take that has a photo.
struct Fx {
    session: Session,
    clock: Hands,
    day: Uuid,
    take: Uuid,
    medium: Uuid,
}

fn photo(dir: &TempDir, session: &mut Session, take: Uuid, name: &str) -> Uuid {
    std::fs::write(dir.path().join("out").join(name), PHOTO).unwrap();

    session.attach_media(take, MediaKind::Photo, name).unwrap()
}

fn with_photo(dir: &TempDir, secs: i64) -> Fx {
    let (mut session, clock) = start_p(dir.path(), secs);
    let day = session.add_day("DT05").unwrap().id();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();
    let medium = photo(dir, &mut session, take, "a.jpg");

    Fx {
        session,
        clock,
        day,
        take,
        medium,
    }
}

fn file_of(dir: &TempDir, medium: Uuid) -> PathBuf {
    dir.path().join(format!("data/medien/{medium}.jpg"))
}

/// Tells the session the server holds the file of `medium` (the sync's record).
fn hold(dir: &TempDir, medium: Uuid) {
    let text = format!("schema: 1\nfiles:\n- {medium}.jpg\n");
    std::fs::write(dir.path().join("data/medienserver.yaml"), text).unwrap();
}

fn record_path(dir: &TempDir) -> PathBuf {
    dir.path().join("data/papierkorb.yaml")
}

/// The text of `papierkorb.yaml`; empty while there is none.
fn record(dir: &TempDir) -> String {
    std::fs::read_to_string(record_path(dir)).unwrap_or_default()
}

fn listed(session: &Session) -> usize {
    session.trash_view().items.len()
}

/// The session, reopened on the folder with the clock `days` after `NOW` and `extra` seconds.
fn reopen(dir: &TempDir, old: Session, days: i64, extra: i64) -> (Session, Hands) {
    drop(old);

    start(dir.path(), t0() + days * DAY + extra)
}

#[test]
fn an_old_deletion_merged_in_is_listed_14_days_from_today() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, _) = start_p(dir_a.path(), t0() - 30 * DAY);
    let (b, clock) = start(dir_b.path(), t0());
    hand_over(&a, &dir_a, &dir_b, "base.json");
    let mut b = b;
    b.import("base.json", "merge").unwrap();
    let day = a.add_day("DT05").unwrap().id();
    let take = a.open_first(day, "12", "4", &json!({})).unwrap();
    a.delete("take", take).unwrap();
    hand_over(&a, &dir_a, &dir_b, "deleted.json");

    b.import("deleted.json", "merge").unwrap();

    assert_eq!(listed(&b), 1, "listed today");
    set_clock(&clock, t0() + (KEEP_DAYS - 1) * DAY);
    assert_eq!(listed(&b), 1, "listed on day 13");
    set_clock(&clock, t0() + KEEP_DAYS * DAY);
    assert_eq!(listed(&b), 0, "hidden on day 14");
    // The record is on disk: a start on day 14 hides it too.
    let (again, _) = reopen(&dir_b, b, KEEP_DAYS, 0);
    assert_eq!(listed(&again), 0);
    let (again, _) = reopen(&dir_b, again, 1, 0);
    assert_eq!(listed(&again), 1, "a corrected clock shows it again");
}

#[test]
fn a_local_delete_is_listed_13_days_and_hidden_at_14() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());

    fx.session.delete("take", fx.take).unwrap();

    assert_eq!(listed(&fx.session), 1);
    set_clock(&fx.clock, t0() + (KEEP_DAYS - 1) * DAY);
    assert_eq!(listed(&fx.session), 1);
    set_clock(&fx.clock, t0() + KEEP_DAYS * DAY);
    assert_eq!(listed(&fx.session), 0);
}

#[test]
fn a_restore_drops_the_record_and_a_second_delete_starts_14_new_days() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    let project = fx.session.sheet().id;
    fx.session.delete("take", fx.take).unwrap();
    assert!(record(&dir).contains(&fx.take.to_string()));

    set_clock(&fx.clock, t0() + 5 * DAY);
    let key = fx.take.to_string();
    fx.session
        .restore(project, TrashKind::Take.into(), &key)
        .unwrap();
    assert!(!record(&dir).contains(&key), "{}", record(&dir));

    set_clock(&fx.clock, t0() + 6 * DAY);
    fx.session.delete("take", fx.take).unwrap();
    // Past the first window, inside the second.
    set_clock(&fx.clock, t0() + 6 * DAY + (KEEP_DAYS - 1) * DAY);
    assert_eq!(listed(&fx.session), 1);
    set_clock(&fx.clock, t0() + 6 * DAY + KEEP_DAYS * DAY);
    assert_eq!(listed(&fx.session), 0);
}

#[test]
fn a_deletion_seen_with_the_clock_behind_the_high_mark_counts_from_the_high_mark() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let ahead = t0() + 20 * DAY;
    let (mut a, _) = start_p(dir_a.path(), ahead);
    let (mut b, clock) = start(dir_b.path(), t0());
    hand_over(&a, &dir_a, &dir_b, "base.json");
    b.import("base.json", "merge").unwrap();
    let day = a.add_day("DT05").unwrap().id();
    let take = a.open_first(day, "12", "4", &json!({})).unwrap();
    a.delete("take", take).unwrap();
    hand_over(&a, &dir_a, &dir_b, "deleted.json");

    b.import("deleted.json", "merge").unwrap();

    let high = b.high_secs();
    assert!(high >= ahead);
    // Nothing is due early: 14 days after the high mark, not after the clock.
    set_clock(&clock, high + KEEP_DAYS * DAY - 1);
    assert_eq!(listed(&b), 1);
    set_clock(&clock, high + KEEP_DAYS * DAY);
    assert_eq!(listed(&b), 0);
}

#[test]
fn nothing_is_purged_while_the_clock_is_behind_the_high_mark() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    fx.session.delete("take", fx.take).unwrap();
    // An edit 100 days ahead lifts the high mark.
    set_clock(&fx.clock, t0() + 100 * DAY);
    fx.session.add_day("DT06").unwrap();

    // Two starts 20 days after the deletion, 80 behind the high mark: no due, no removal.
    let (s, _) = reopen(&dir, fx.session, 20, 0);
    let (s, _) = reopen(&dir, s, 20, 2 * DAY);
    drop(s);

    assert!(file_of(&dir, fx.medium).exists());
    assert!(!record(&dir).contains("due:"));
}

#[test]
fn a_start_with_the_clock_30_days_ahead_hides_but_keeps_the_file_and_a_right_clock_undoes_it() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    hold(&dir, fx.medium);
    fx.session.delete("take", fx.take).unwrap();

    let (s, _) = reopen(&dir, fx.session, 30, 0);

    assert_eq!(listed(&s), 0);
    assert!(file_of(&dir, fx.medium).exists());
    assert!(record(&dir).contains("due:"));

    let (s, _) = reopen(&dir, s, 1, 0);

    assert_eq!(listed(&s), 1);
    assert!(file_of(&dir, fx.medium).exists());
    assert!(!record(&dir).contains("due:"), "{}", record(&dir));
}

#[test]
fn the_file_goes_at_a_second_start_a_day_after_due_and_the_data_stays_byte_identical() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    hold(&dir, fx.medium);
    fx.session.delete("take", fx.take).unwrap();
    let device = device_yaml(&fx.session.stored()).unwrap();
    let backup = fx.session.backup_text().unwrap();

    let (s, _) = reopen(&dir, fx.session, KEEP_DAYS, 0);
    assert!(
        file_of(&dir, fx.medium).exists(),
        "the first start only notes it"
    );
    assert!(record(&dir).contains("due:"));

    let (s, _) = reopen(&dir, s, KEEP_DAYS, 23 * HOUR);
    assert!(file_of(&dir, fx.medium).exists(), "23 hours are too early");

    let (s, _) = reopen(&dir, s, KEEP_DAYS, 24 * HOUR);
    assert!(!file_of(&dir, fx.medium).exists());
    assert_eq!(device_yaml(&s.stored()).unwrap(), device);
    assert_eq!(s.backup_text().unwrap(), backup);
    // The entry stays in the sheet: only the file left.
    assert_eq!(s.stored()[0].media.len(), 1);
}

#[test]
fn a_medium_of_a_living_take_is_never_due_even_when_its_project_is_joined() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, _) = start_p(dir_a.path(), t0());
    let day = a.add_day("DT05").unwrap().id();
    let take = a.open_first(day, "12", "4", &json!({})).unwrap();
    let (mut b, _) = start_p(dir_b.path(), t0());
    let day_b = b.add_day("DT05").unwrap().id();
    let take_b = b.open_first(day_b, "12", "5", &json!({})).unwrap();
    let medium = photo(&dir_b, &mut b, take_b, "a.jpg");
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", "merge").unwrap();
    hand_over(&a, &dir_a, &dir_b, "from-a.json");
    b.import("from-a.json", "merge").unwrap();
    let _ = take;

    // Both projects become one. Move the medium into the other stored sheet: its owner lives in
    // the first, and only the view knows both.
    let offer = b.join_offers().remove(0);
    b.join_projects(offer.older, offer.younger).unwrap();
    let mut sheets = b.parts(offer.older).to_vec();
    assert_eq!(sheets.len(), 2);
    let from = sheets.iter().position(|s| !s.media.is_empty()).unwrap();
    let moved = sheets[from].media.remove(0);
    sheets[1 - from].media.push(moved);
    let doc = VfxDoc::new(sheets);
    let high = doc.high();
    b.save_sheets(offer.older, doc, high).unwrap();

    let (s, _) = reopen(&dir_b, b, 40, 0);
    let (s, _) = reopen(&dir_b, s, 41, 0);
    drop(s);

    assert!(file_of(&dir_b, medium).exists());
    assert!(!record(&dir_b).contains(&format!("media/{medium}")));
}

#[test]
fn a_medium_deleted_here_and_restored_by_another_device_keeps_its_file() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut fx = with_photo(&dir_b, t0());
    let (mut a, _) = start(dir_a.path(), t0());
    hand_over(&fx.session, &dir_b, &dir_a, "one.json");
    a.import("one.json", "merge").unwrap();
    fx.session.remove_media(fx.medium).unwrap();
    assert!(record(&dir_b).contains(&format!("media/{}", fx.medium)));
    hand_over(&fx.session, &dir_b, &dir_a, "two.json");
    a.import("two.json", "merge").unwrap();
    a.restore_media(fx.medium).unwrap();
    hand_over(&a, &dir_a, &dir_b, "three.json");

    fx.session.import("three.json", "merge").unwrap();

    assert!(!record(&dir_b).contains(&format!("media/{}", fx.medium)));
    let (s, _) = reopen(&dir_b, fx.session, 40, 0);
    let (s, _) = reopen(&dir_b, s, 41, 0);
    drop(s);
    assert!(file_of(&dir_b, fx.medium).exists());
}

/// What deletes the owner of the photo; the medium itself stays undeleted.
#[derive(Debug, Clone, Copy)]
enum Owner {
    Take,
    Day,
    Project,
}

fn delete_owner(fx: &mut Fx, owner: Owner) {
    match owner {
        Owner::Take => fx.session.delete("take", fx.take).unwrap(),
        Owner::Day => fx.session.delete("day", fx.day).unwrap(),
        Owner::Project => {
            let id = fx.session.sheet().id;
            fx.session.remove_project(id).unwrap();
            None
        }
    };
}

#[test]
fn the_file_of_a_medium_of_a_deleted_owner_goes_like_that_of_a_deleted_medium() {
    for owner in [Owner::Take, Owner::Day, Owner::Project] {
        let dir = TempDir::new().unwrap();
        let mut fx = with_photo(&dir, t0());
        hold(&dir, fx.medium);
        delete_owner(&mut fx, owner);
        assert!(!fx.session.stored()[0].media[0].deleted.v.is_some());

        let (s, _) = reopen(&dir, fx.session, KEEP_DAYS, 0);
        let (s, _) = reopen(&dir, s, KEEP_DAYS, DAY);
        drop(s);

        assert!(!file_of(&dir, fx.medium).exists(), "{owner:?}");
    }
}

#[test]
fn restoring_the_day_before_the_purge_keeps_the_file() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    hold(&dir, fx.medium);
    let project = fx.session.sheet().id;
    delete_owner(&mut fx, Owner::Day);

    let (mut s, _) = reopen(&dir, fx.session, KEEP_DAYS, 0);
    assert!(record(&dir).contains("due:"));
    s.restore(project, TrashKind::Day.into(), &fx.day.to_string())
        .unwrap();
    assert!(!record(&dir).contains(&format!("media/{}", fx.medium)));

    let (s, _) = reopen(&dir, s, KEEP_DAYS, 2 * DAY);
    drop(s);

    assert!(file_of(&dir, fx.medium).exists());
}

#[test]
fn a_filter_deleted_long_ago_is_still_named_by_a_living_take() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = start_p(dir.path(), t0());
    let day = session.add_day("DT05").unwrap().id();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();
    let nd = session
        .filter_list()
        .into_iter()
        .find(|f| f.name == "ND")
        .unwrap()
        .id;
    let value = json!([{"filter": nd.to_string(), "strength": "0.6"}]);
    set(&mut session, "take", take, "filter", value);
    session.delete("filter", nd).unwrap();
    let device = device_yaml(&session.stored()).unwrap();

    let (s, _) = reopen(&dir, session, 30, 0);
    let (s, _) = reopen(&dir, s, 31, 0);

    assert_eq!(device_yaml(&s.stored()).unwrap(), device);
    let view = s.take_view(take).unwrap();
    let row = view.fields.iter().find(|f| f.id == "filter").unwrap();
    assert_eq!(row.value.as_ref().unwrap()[0]["name"], json!("ND"));
    let zip = s.export_day(day).unwrap();
    let bytes = std::fs::read(zip.path).unwrap();
    assert!(bytes.windows(2).any(|w| w == b"ND"));
}

#[test]
fn a_missing_or_unreadable_record_counts_everything_as_seen_now_and_removes_nothing() {
    for garbage in [false, true] {
        let dir = TempDir::new().unwrap();
        let mut fx = with_photo(&dir, t0());
        fx.session.delete("take", fx.take).unwrap();
        drop(fx.session);
        match garbage {
            true => std::fs::write(record_path(&dir), "{{{ not yaml: [").unwrap(),
            false => std::fs::remove_file(record_path(&dir)).unwrap(),
        }

        let (s, _) = start(dir.path(), t0() + 30 * DAY);
        assert_eq!(listed(&s), 1, "garbage: {garbage}");
        let (s, _) = reopen(&dir, s, 30, 2 * DAY);

        assert_eq!(listed(&s), 1);
        assert!(file_of(&dir, fx.medium).exists());
    }
}

#[test]
fn the_record_is_in_no_backup_safety_copy_or_device_file() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    fx.session.delete("take", fx.take).unwrap();
    assert!(record(&dir).contains("seen:"));
    let (s, _) = reopen(&dir, fx.session, 1, 0);

    let mut texts = vec![s.backup_text().unwrap(), device_yaml(&s.stored()).unwrap()];
    for name in s.store().auto_names().unwrap() {
        let bytes = s.store().read_auto(&name).unwrap();
        texts.push(String::from_utf8(bytes).unwrap());
    }

    assert!(texts.len() > 2, "a safety copy exists");
    for text in texts {
        assert!(!text.contains("seen:") && !text.contains("papierkorb"));
    }
    let key = format!("media/{}", fx.medium);
    assert!(
        record(&dir).contains(&key),
        "the record names the gone medium"
    );
}

#[test]
fn a_store_error_in_the_record_or_the_purge_fails_neither_open_nor_a_save() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    hold(&dir, fx.medium);
    fx.session.delete("take", fx.take).unwrap();
    drop(fx.session);
    // A directory where the record's temporary file goes makes every write of it fail.
    std::fs::create_dir_all(dir.path().join("data/papierkorb.yaml.tmp")).unwrap();

    let (mut s, _) = start(dir.path(), t0() + KEEP_DAYS * DAY);
    s.add_day("DT06").unwrap();
    let take = s
        .open_first(s.sheet().days[1].id, "1", "1", &json!({}))
        .unwrap();
    s.delete("take", take).unwrap();
    drop(s);
    std::fs::remove_dir(dir.path().join("data/papierkorb.yaml.tmp")).unwrap();

    // The purge: the due mark is there, the file cannot be removed (a directory is in its place).
    let (s, _) = start(dir.path(), t0() + KEEP_DAYS * DAY);
    drop(s);
    let file = file_of(&dir, fx.medium);
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir(&file).unwrap();

    let (mut s, _) = start(dir.path(), t0() + KEEP_DAYS * DAY + 2 * DAY);
    s.add_day("DT07").unwrap();
    assert!(file.is_dir());
}

#[test]
fn a_replacing_import_keeps_the_records_of_what_is_still_deleted() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    fx.session.delete("take", fx.take).unwrap();

    set_clock(&fx.clock, t0() + 10 * DAY);
    let backup = fx.session.backup().unwrap();
    std::fs::copy(backup, dir.path().join("out/self.json")).unwrap();
    fx.session.import("self.json", "replace").unwrap();

    set_clock(&fx.clock, t0() + (KEEP_DAYS - 1) * DAY);
    assert_eq!(listed(&fx.session), 1);
    set_clock(&fx.clock, t0() + KEEP_DAYS * DAY);
    assert_eq!(
        listed(&fx.session),
        0,
        "counted from the first sight, not the import"
    );
}

#[test]
fn the_file_of_an_own_medium_the_server_may_lack_is_never_removed() {
    let dir = TempDir::new().unwrap();
    let mut fx = with_photo(&dir, t0());
    // Never uploaded: no account, or the media step did not get there.
    fx.session.delete("take", fx.take).unwrap();

    let (s, _) = reopen(&dir, fx.session, KEEP_DAYS, 0);
    let (s, _) = reopen(&dir, s, KEEP_DAYS, 2 * DAY);
    drop(s);

    assert!(file_of(&dir, fx.medium).exists());
}

#[test]
fn the_file_of_another_devices_medium_goes_as_it_came_from_the_server() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = with_photo(&dir_a, t0());
    let (mut b, _) = start(dir_b.path(), t0());
    hand_over(&a.session, &dir_a, &dir_b, "one.json");
    b.import("one.json", "merge").unwrap();
    // The file came down from the server.
    b.store()
        .put_media(&format!("{}.jpg", a.medium), PHOTO)
        .unwrap();
    a.session.remove_media(a.medium).unwrap();
    hand_over(&a.session, &dir_a, &dir_b, "two.json");
    b.import("two.json", "merge").unwrap();

    let (b, _) = reopen(&dir_b, b, KEEP_DAYS, 0);
    let (b, _) = reopen(&dir_b, b, KEEP_DAYS, DAY);
    drop(b);

    assert!(!file_of(&dir_b, a.medium).exists());
}

// Licht is on this phone only: once the 14 days are over, the file and the entry go.
#[test]
fn a_deleted_wall_comes_back_and_goes_after_14_days() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = start(dir.path(), t0());
    std::fs::write(dir.path().join("out/a.jpg"), PHOTO).unwrap();
    session.light_frame(&super::light::even_wall()).unwrap();
    let id = session.light_keep("a.jpg").unwrap();

    let gone = session.remove_light(id).unwrap();
    let item = &session.trash_view().items[0];
    assert_eq!(
        (item.kind_text.as_str(), item.label.as_str()),
        ("Messung", "Setup 1")
    );
    session.restore(gone.project, gone.kind, &gone.key).unwrap();
    assert_eq!(listed(&session), 0);
    assert!(session.light_measurement(id).unwrap().picture.is_some());

    session.remove_light(id).unwrap();
    let (session, _) = reopen(&dir, session, KEEP_DAYS, 0);
    assert_eq!(listed(&session), 0);
    assert!(file_of(&dir, id).exists(), "the first start only notes it");
    let (session, _) = reopen(&dir, session, KEEP_DAYS + 1, 0);
    assert!(!file_of(&dir, id).exists());
    drop(session);
    let text = std::fs::read_to_string(dir.path().join("data/licht.yaml")).unwrap();
    assert!(!text.contains(&id.to_string()));
}

// A still is in the trash of its project; its file is the only copy, so it stays.
#[test]
fn a_deleted_still_comes_back_to_its_project() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = start_p(dir.path(), t0());
    std::fs::write(dir.path().join("out/a.jpg"), PHOTO).unwrap();
    let nowhere = (f64::NAN, f64::NAN);
    let shot = crate::Shot::from_parts(50.0, (0.0, 0.0), "", "", nowhere);
    let id = session.sucher_keep("a.jpg", shot).unwrap();

    let gone = session.sucher_remove(id).unwrap();
    session.add_project("Q").unwrap();
    let item = &session.trash_view().items[0];
    assert_eq!((item.project.as_str(), item.label.as_str()), ("P", "50 mm"));
    let (session, _) = reopen(&dir, session, KEEP_DAYS, 0);
    assert_eq!(listed(&session), 0);
    let (mut session, _) = reopen(&dir, session, KEEP_DAYS + 1, 0);
    assert!(file_of(&dir, id).exists());

    session.restore(gone.project, gone.kind, &gone.key).unwrap();
    session.open_project(gone.project).unwrap();
    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);
}

// Once the server holds its file it need not stay: a restore fetches it again.
#[test]
fn the_file_of_a_still_the_server_holds_goes_after_14_days() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = start_p(dir.path(), t0());
    std::fs::write(dir.path().join("out/a.jpg"), PHOTO).unwrap();
    let nowhere = (f64::NAN, f64::NAN);
    let shot = crate::Shot::from_parts(50.0, (0.0, 0.0), "", "", nowhere);
    let id = session.sucher_keep("a.jpg", shot).unwrap();
    hold(&dir, id);
    session.sucher_remove(id).unwrap();

    let (session, _) = reopen(&dir, session, KEEP_DAYS, 0);
    assert!(file_of(&dir, id).exists(), "the first start only notes it");
    let (_session, _) = reopen(&dir, session, KEEP_DAYS + 1, 0);

    assert!(!file_of(&dir, id).exists());
}

#[test]
fn the_file_of_another_devices_still_goes_as_it_came_from_the_server() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, _) = start_p(dir_a.path(), t0());
    std::fs::write(dir_a.path().join("out/a.jpg"), PHOTO).unwrap();
    let nowhere = (f64::NAN, f64::NAN);
    let shot = crate::Shot::from_parts(50.0, (0.0, 0.0), "", "", nowhere);
    let id = a.sucher_keep("a.jpg", shot).unwrap();
    a.sucher_remove(id).unwrap();
    let project = a.current().unwrap();
    let stills: klappe_sucher::Sheet = a.project_file(project).unwrap();
    let (mut b, _) = start(dir_b.path(), t0());
    hand_over(&a, &dir_a, &dir_b, "one.json");
    b.import("one.json", "merge").unwrap();
    b.save_project_file(project, &stills).unwrap();
    b.store().put_media(&format!("{id}.jpg"), PHOTO).unwrap();
    b.record_deletions();

    let (b, _) = reopen(&dir_b, b, KEEP_DAYS, 0);
    let (_b, _) = reopen(&dir_b, b, KEEP_DAYS + 1, 0);

    assert!(!file_of(&dir_b, id).exists());
}

#[test]
fn every_kind_is_found_by_its_name() {
    for name in ["project", "take", "field", "still", "wall", "picture"] {
        assert_eq!(crate::trash_kind(name).unwrap().name(), name);
    }
    assert!(crate::trash_kind("colour").is_err());
}
