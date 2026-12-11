//! The day close (LF-76): closed, edited after it, never closed, kept off the backup.

use super::*;
use crate::CloseState;

/// A ZIP and a backup in the outbox, as the page has them after both calls.
fn files(session: &Session, day: Uuid) -> (std::path::PathBuf, std::path::PathBuf) {
    (
        session.export_day(day).unwrap().path,
        session.backup().unwrap(),
    )
}

#[test]
fn a_day_never_closed_shows_nothing() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    let close = session.day_close(day).unwrap();

    assert_eq!(close.state, CloseState::Never);
    assert_eq!(close.text, "");
}

#[test]
fn a_closed_day_shows_the_time_in_its_view_and_in_the_day_list() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    let (zip, backup) = files(&session, day);
    let close = session.close_day(day, &zip, &backup).unwrap();

    assert_eq!(close.state, CloseState::Unshared);
    assert_eq!(
        close.text,
        "Tag abgeschlossen 21:30, ZIP noch nicht geteilt"
    );
    assert_eq!(session.day_view(day).unwrap().close, close);
    assert_eq!(session.day_list()[0].close, close);
}

// The recheck of QA round 4: a green "closed" read as "everything is out" with the ZIP still here.
#[test]
fn a_closed_day_says_that_its_zip_was_not_shared() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);

    let close = session.close_day(day, &zip, &backup).unwrap();
    assert_eq!(close.state, CloseState::Unshared);
    assert_eq!(
        close.text,
        "Tag abgeschlossen 21:30, ZIP noch nicht geteilt"
    );

    let shared = session.day_shared(day).unwrap();
    assert_eq!(shared.state, CloseState::Closed);
    assert_eq!(shared.text, "Tag abgeschlossen 21:30");
    assert_eq!(session.day_close(day).unwrap(), shared);

    let again = session.close_day(day, &zip, &backup).unwrap();
    assert_eq!(again.state, CloseState::Unshared, "a new ZIP");
}

#[test]
fn sharing_a_day_never_closed_marks_nothing() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    assert_eq!(session.day_shared(day).unwrap().state, CloseState::Never);
}

/// A close from before the ZIP's sharing was noted says nothing of it: nobody knows.
#[test]
fn an_older_close_says_nothing_of_sharing() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();
    let record = dir.path().join("data/tagesabschluss.yaml");
    let kept = std::fs::read_to_string(&record).unwrap();
    let older: String = kept
        .lines()
        .filter(|l| !l.contains("shared"))
        .map(|l| format!("{l}\n"))
        .collect();
    std::fs::write(&record, older).unwrap();

    assert_eq!(session.day_close(day).unwrap().state, CloseState::Closed);
}

#[test]
fn a_close_of_another_day_shows_the_date_too() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();
    drop(session);

    let again = open_at(dir.path(), "2026-12-04T09:00:00+01:00");

    assert_eq!(
        again.day_close(day).unwrap().text,
        "Tag abgeschlossen 3.12. 21:30, ZIP noch nicht geteilt"
    );
}

#[test]
fn the_close_survives_a_restart() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();
    drop(session);

    let again = open(&dir);

    assert_eq!(again.day_close(day).unwrap().state, CloseState::Unshared);
}

#[test]
fn an_edit_of_the_day_after_the_close_shows_it() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();

    set(&mut session, "take", take, "iso", json!(800));

    let close = session.day_close(day).unwrap();
    assert_eq!(close.state, CloseState::Changed);
    assert_eq!(close.text, "Tag abgeschlossen 21:30, danach geändert");
}

#[test]
fn closing_again_takes_the_edit_in() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();
    set(&mut session, "take", take, "iso", json!(800));

    session.close_day(day, &zip, &backup).unwrap();

    assert_eq!(session.day_close(day).unwrap().state, CloseState::Unshared);
}

#[test]
fn an_edit_of_another_day_leaves_the_close_alone() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();

    let other = session.add_day("DT06").unwrap().id();
    session.open_first(other, "13", "1", &json!({})).unwrap();

    assert_eq!(session.day_close(day).unwrap().state, CloseState::Unshared);
    assert_eq!(session.day_close(other).unwrap().state, CloseState::Never);
}

#[test]
fn an_unknown_day_cannot_be_closed_or_asked() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);

    assert!(session.close_day(Uuid::new_v4(), &zip, &backup).is_err());
    assert!(session.day_close(Uuid::new_v4()).is_err());
}

#[test]
fn the_close_is_not_in_a_backup_nor_an_export() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();

    let backup = std::fs::read_to_string(session.backup().unwrap()).unwrap();
    let zip = std::fs::read(session.export_day(day).unwrap().path).unwrap();

    assert!(!backup.contains("tagesabschluss"));
    assert!(!backup.contains("abgeschlossen"));
    assert!(!String::from_utf8_lossy(&zip).contains("abgeschlossen"));
    assert!(dir.path().join("data/tagesabschluss.yaml").exists());
}

/// An entry another device made before the close, merged in after it, has a lower mark than
/// the day's highest: the close must still read as changed.
#[test]
fn an_older_entry_merged_in_after_the_close_shows_it() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open(&dir_a), open_bare(dir_b.path(), NOW));
    let day = a.add_day("DT05").unwrap().id();
    super::transfer::hand_over(&a, &dir_a, &dir_b, "first.json");
    b.import("first.json", "merge").unwrap();
    let take = b.open_first(day, "12", "5", &json!({})).unwrap();
    for (field, value) in [("iso", 800), ("fps", 25), ("aperture", 4)] {
        let _ = b.set_value("take", take, field, json!(value));
    }
    let (zip, backup) = files(&b, day);
    b.close_day(day, &zip, &backup).unwrap();
    a.open_first(day, "13", "1", &json!({})).unwrap();
    super::transfer::hand_over(&a, &dir_a, &dir_b, "from-a.json");

    b.import("from-a.json", "merge").unwrap();

    assert_eq!(b.day_close(day).unwrap().state, CloseState::Changed);
}

#[test]
fn a_day_is_not_closed_without_zip_or_backup() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    let (zip, backup) = files(&session, day);
    let missing = dir.path().join("out/missing.zip");
    let no_path = std::path::PathBuf::new();
    let empty = dir.path().join("out/empty.zip");
    std::fs::write(&empty, b"").unwrap();

    for (z, b) in [
        (&missing, &backup),
        (&zip, &missing),
        (&zip, &no_path),
        (&empty, &backup),
    ] {
        assert!(session.close_day(day, z, b).is_err());
    }
    assert_eq!(session.day_close(day).unwrap().state, CloseState::Never);
}

#[test]
fn an_unreadable_close_record_shows_nothing_and_is_written_anew() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);
    std::fs::write(
        dir.path().join("data/tagesabschluss.yaml"),
        "{{{ not yaml: [",
    )
    .unwrap();

    assert_eq!(session.day_close(day).unwrap().state, CloseState::Never);
    let (zip, backup) = files(&session, day);
    session.close_day(day, &zip, &backup).unwrap();

    assert_eq!(session.day_close(day).unwrap().state, CloseState::Unshared);
}
