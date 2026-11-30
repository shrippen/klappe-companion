//! The trash: "Rückgängig", the page, restoring, the purge when the session opens, and the
//! trash area of a replacing import (LF-63).

use companion_vfx::{Entity, TrashKind};

use super::*;
use crate::vfx::{ImportMode, Removed};

const DAY_SECS: i64 = 24 * 60 * 60;
const LATER_13_DAYS: &str = "2026-12-16T21:30:00+01:00";
const LATER_15_DAYS: &str = "2026-12-18T21:30:00+01:00";

fn removed(session: &Session, kind: TrashKind, key: impl ToString) -> Removed {
    Removed {
        project: session.sheet().id,
        kind,
        key: key.to_string(),
    }
}

fn undo(session: &mut Session, what: &Removed) {
    session.restore(what.project, what.kind, &what.key).unwrap();
}

#[test]
fn a_delete_says_what_it_took_and_the_page_lists_it_until_restored() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);

    let what = session.delete(EntityKind::Take, take).unwrap().unwrap();

    assert_eq!(what, removed(&session, TrashKind::Take, take));
    let view = session.trash_view();
    assert_eq!(view.items.len(), 1);
    let item = &view.items[0];
    assert_eq!(
        (item.kind, item.label.as_str()),
        (TrashKind::Take, "12/4 T1")
    );
    assert_eq!(item.day.as_deref(), Some("DT05"));
    assert_eq!(item.project, "P");
    assert_eq!(item.deleted, NOW);

    undo(&mut session, &what);

    assert!(session.trash_view().items.is_empty());
    assert_eq!(session.day_view(day).unwrap().takes.len(), 1);
    // Saved at once.
    assert_eq!(open(&dir).day_view(day).unwrap().takes.len(), 1);
}

#[test]
fn every_kind_of_delete_can_be_undone() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    let lens = session.add_lens("Nikkor").unwrap();
    let filter = session.add_filter("Mist").unwrap();
    let field = session.add_field(Level::Take, "Notiz", Kind::Text).unwrap();
    let before = session.sheet().clone();

    let gone = [
        session.delete(EntityKind::Splat, splat).unwrap().unwrap(),
        session.delete(EntityKind::Lens, lens).unwrap().unwrap(),
        session.delete(EntityKind::Filter, filter).unwrap().unwrap(),
        session.remove_field(&field).unwrap(),
        session.delete(EntityKind::Day, day).unwrap().unwrap(),
    ];
    assert_ne!(
        session
            .sheet()
            .days
            .iter()
            .filter(|d| d.is_deleted())
            .count(),
        0
    );
    // The last delete first, as "Rückgängig" does. The splat was deleted before the day, so
    // it is an entry of its own and brings the day's other entries no more than itself.
    for what in gone.iter().rev() {
        session.restore(what.project, what.kind, &what.key).unwrap();
    }

    let left = session.trash_view().items;
    assert!(left.is_empty(), "{left:?}");
    assert_eq!(session.day_list().len(), 1);
    assert_eq!(session.lens_list().len(), 1);
    assert_eq!(session.filter_list().len(), before.live_filters().len());
    assert!(session.field_view(&field).is_ok());
}

#[test]
fn a_deleted_project_is_listed_and_comes_back_with_its_days_and_becomes_current() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let project = session.sheet().id;

    let what = session.remove_project(project).unwrap();
    assert_eq!(
        what,
        Removed {
            project,
            kind: TrashKind::Project,
            key: project.to_string()
        }
    );
    assert_eq!(session.trash_view().items.len(), 1);
    assert!(session.home_view().projects.is_empty());

    undo(&mut session, &what);

    assert_eq!(session.home_view().projects.len(), 1);
    assert_eq!(session.sheet().id, project);
    assert_eq!(session.day_view(day).unwrap().takes.len(), 1);
}

#[test]
fn restoring_a_field_brings_its_values_back_in_all_takes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let field = session.add_field(Level::Take, "Notiz", Kind::Text).unwrap();
    set(&mut session, EntityKind::Take, take, &field, json!("alt"));

    let what = session.remove_field(&field).unwrap();
    assert!(session
        .take_view(take)
        .unwrap()
        .fields
        .iter()
        .all(|r| r.id != field));
    undo(&mut session, &what);

    let row = session.take_view(take).unwrap();
    let row = row.fields.iter().find(|r| r.id == field).unwrap();
    assert_eq!(row.value, Some(json!("alt")));
}

#[test]
fn the_page_lists_the_newest_deletion_first() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first) = with_take(&dir);
    let second = session.add_take(day, "12", "4", 2).unwrap();

    session.delete(EntityKind::Take, second).unwrap();
    session.delete(EntityKind::Take, first).unwrap();

    let keys: Vec<_> = session
        .trash_view()
        .items
        .into_iter()
        .map(|i| i.key)
        .collect();
    assert_eq!(keys, [first.to_string(), second.to_string()]);
}

#[test]
fn the_session_purges_what_was_deleted_14_days_ago_when_it_opens() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    set(&mut session, EntityKind::Take, take, "iso", json!(800));
    session.delete(EntityKind::Take, take).unwrap();
    drop(session);

    // 13 days later it is still there, 15 days later the data are gone and the id is not.
    let early = open_at(dir.path(), LATER_13_DAYS);
    assert_eq!(early.trash_view().items.len(), 1);
    assert!(!early.stored()[0].takes[0].values.is_empty());
    drop(early);

    let late = open_at(dir.path(), LATER_15_DAYS);
    assert!(late.trash_view().items.is_empty());
    let purged = &late.stored()[0].takes[0];
    assert!(purged.is_deleted());
    assert!(purged.values.is_empty());
    drop(late);
    // Written: a reopen finds it purged.
    assert!(open_at(dir.path(), LATER_15_DAYS).stored()[0].takes[0]
        .values
        .is_empty());
    assert_eq!(DAY_SECS * 14, companion_vfx::TRASH_KEEP_SECS);
}

#[test]
fn a_replace_puts_the_old_data_into_the_outbox_and_keeps_deleted_projects() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    a.add_project("Nur A").unwrap();
    let backup = a.backup().unwrap();
    std::fs::copy(&backup, dir_b.path().join("out").join("a.json")).unwrap_or_else(|_| {
        std::fs::create_dir_all(dir_b.path().join("out")).unwrap();
        std::fs::copy(&backup, dir_b.path().join("out").join("a.json")).unwrap()
    });

    let mut b = open_bare(dir_b.path(), NOW);
    b.add_project("Nur B").unwrap();
    let gone = b.add_project("Weg").unwrap().id();
    b.remove_project(gone).unwrap();

    b.import("a.json", ImportMode::Replace).unwrap();

    let names: Vec<_> = b.home_view().projects.into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["Nur A"]);
    // The deleted project stays in the trash of the device.
    assert_eq!(b.trash_view().items.len(), 1);
    assert_eq!(b.trash_view().items[0].label, "Weg");

    // What was replaced is in the outbox, as a backup that an import reads again.
    let saved: Vec<_> = std::fs::read_dir(dir_b.path().join("out"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_str().unwrap().to_string())
        .filter(|n| n.starts_with("klappe-companion-vor-ersetzen-"))
        .collect();
    assert_eq!(saved.len(), 1, "{saved:?}");
    b.import(&saved[0], ImportMode::Merge).unwrap();
    let mut names: Vec<_> = b.home_view().projects.into_iter().map(|p| p.name).collect();
    names.sort();
    assert_eq!(names, ["Nur A", "Nur B"]);
}
