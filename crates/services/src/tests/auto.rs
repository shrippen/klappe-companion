//! The automatic local safety copies in `<data>/auto/`.

use super::*;
use crate::vfx::ImportMode;

fn copies(dir: &TempDir) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir.path().join("data/auto")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();

    names
}

#[test]
fn opening_makes_one_copy_per_day() {
    let dir = TempDir::new().unwrap();
    drop(open_at(dir.path(), "2026-12-03T08:00:00+01:00"));

    drop(open_at(dir.path(), "2026-12-03T09:00:00+01:00"));
    assert_eq!(copies(&dir).len(), 1);
    drop(open_at(dir.path(), "2026-12-04T09:00:00+01:00"));

    let names = copies(&dir);
    assert_eq!(names.len(), 2);
    assert!(names[0].starts_with("auto-2026-12-03"));
    assert!(names[1].starts_with("auto-2026-12-04"));
    // Same format as the manual backup: restorable.
    let text = std::fs::read_to_string(dir.path().join("data/auto").join(&names[1])).unwrap();
    assert!(klappe_datenblatt::restore(&text).is_ok());
}

#[test]
fn only_the_newest_seven_are_kept() {
    let dir = TempDir::new().unwrap();

    for day in 1..=10 {
        drop(open_at(
            dir.path(),
            &format!("2026-12-{day:02}T08:00:00+01:00"),
        ));
    }

    let names = copies(&dir);
    assert_eq!(names.len(), 7);
    assert!(names[0].starts_with("auto-2026-12-04"));
    assert!(names[6].starts_with("auto-2026-12-10"));
}

#[test]
fn a_fresh_device_makes_no_copy() {
    let dir = TempDir::new().unwrap();

    drop(open_bare(dir.path(), NOW));

    assert!(!dir.path().join("data/auto").exists());
}

#[test]
fn a_replacing_import_keeps_the_data_it_replaces() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let name = session.backup().unwrap();
    let name = name.file_name().unwrap().to_str().unwrap().to_string();
    session.set_project("Neu").unwrap();
    let before = copies(&dir).len();

    session.import(&name, ImportMode::Replace).unwrap();

    let names = copies(&dir);
    assert_eq!(names.len(), before + 1);
    let newest =
        std::fs::read_to_string(dir.path().join("data/auto").join(names.last().unwrap())).unwrap();
    assert!(newest.contains("Neu"));
}

#[test]
fn the_copy_just_written_is_never_the_one_rotated_out() {
    let dir = TempDir::new().unwrap();
    for day in 9..=16 {
        drop(open_at(
            dir.path(),
            &format!("2026-12-{day:02}T08:00:00+01:00"),
        ));
    }

    // The clock was set back: the new copy sorts before all others.
    drop(open_at(dir.path(), "2026-12-01T08:00:00+01:00"));

    let names = copies(&dir);
    assert_eq!(names.len(), 7);
    assert!(names[0].starts_with("auto-2026-12-01"));
    assert!(names[1].starts_with("auto-2026-12-11"));
}
