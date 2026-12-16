//! The trash: "Rückgängig", the page, restoring, and the
//! trash area of a replacing import (LF-63).

use klappe_datenblatt::{Entity, TrashKind};

use super::*;
use crate::Removed;

fn removed(session: &Session, kind: TrashKind, key: impl ToString) -> Removed {
    Removed {
        project: session.sheet().id,
        kind: kind.into(),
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

    let what = session.delete("take", take).unwrap().unwrap();

    assert_eq!(what, removed(&session, TrashKind::Take, take));
    let view = session.trash_view();
    assert_eq!(view.items.len(), 1);
    let item = &view.items[0];
    assert_eq!(
        (item.kind, item.label.as_str()),
        (TrashKind::Take.into(), "12/4 T1")
    );
    assert_eq!(item.day.as_deref(), Some("DT05"));
    assert_eq!(item.project, "P");
    assert_eq!(item.deleted, NOW);
    assert_eq!(item.deleted_text, "21:30");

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
    let lens = session.make_lens("Nikkor", &json!({})).unwrap();
    let filter = session.add_filter("Mist").unwrap();
    let field = session.add_field("take", "Notiz", "text").unwrap();
    let before = session.sheet().clone();

    let gone = [
        session.delete("splat", splat).unwrap().unwrap(),
        session.delete("lens", lens).unwrap().unwrap(),
        session.delete("filter", filter).unwrap().unwrap(),
        session.remove_field(&field).unwrap(),
        session.delete("day", day).unwrap().unwrap(),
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
            kind: crate::head::Kind::Project.into(),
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
    let field = session.add_field("take", "Notiz", "text").unwrap();
    set(&mut session, "take", take, &field, json!("alt"));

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
    let (mut session, _, first) = with_take(&dir);
    let second = session.next_take(first).unwrap();

    session.delete("take", second).unwrap();
    session.delete("take", first).unwrap();

    let keys: Vec<_> = session
        .trash_view()
        .items
        .into_iter()
        .map(|i| i.key)
        .collect();
    assert_eq!(keys, [first.to_string(), second.to_string()]);
}

/// B holds "Nur B" and a deleted "Weg"; A's backup holds "Nur A".
fn replaced() -> (TempDir, Session) {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    a.add_project("Nur A").unwrap();
    let backup = a.backup().unwrap();
    std::fs::create_dir_all(dir_b.path().join("out")).unwrap();
    std::fs::copy(&backup, dir_b.path().join("out").join("a.json")).unwrap();

    let mut b = open_bare(dir_b.path(), NOW);
    b.add_project("Nur B").unwrap();
    let gone = b.add_project("Weg").unwrap().id();
    b.remove_project(gone).unwrap();
    b.import("a.json", "replace").unwrap();

    (dir_b, b)
}

#[test]
fn a_replace_keeps_the_deleted_projects_of_the_device() {
    let (_dir, b) = replaced();

    let names: Vec<_> = b.home_view().projects.into_iter().map(|p| p.name).collect();
    assert_eq!(names, ["Nur A"]);
    assert_eq!(b.trash_view().items.len(), 1);
    assert_eq!(b.trash_view().items[0].label, "Weg");
}

#[test]
fn the_page_lists_the_safety_copies_newest_first_with_their_time() {
    let (dir, b) = replaced();
    let auto = dir.path().join("data/auto");
    std::fs::write(auto.join("auto-2026-12-01-081500.json"), "{}").unwrap();
    std::fs::write(
        auto.join("unreadable-project-x-2026-12-01-081500.yaml"),
        "x",
    )
    .unwrap();

    let copies = b.trash_view().copies;

    // The one made before the replace (NOW), the old one; the unreadable file is no backup.
    assert_eq!(copies.len(), 2, "{copies:?}");
    assert_eq!(copies[0].name, "auto-2026-12-03-213000.json");
    assert_eq!(copies[0].at, "2026-12-03 21:30:00");
    assert_eq!(copies[1].at, "2026-12-01 08:15:00");
}

#[test]
fn merging_the_safety_copy_brings_the_replaced_project_back() {
    let (dir, mut b) = replaced();
    let name = b.trash_view().copies[0].name.clone();

    let merged = b.merge_copy(&name).unwrap();

    assert_eq!(serde_json::to_value(&merged).unwrap(), json!({"off": []}));

    let mut names: Vec<_> = b.home_view().projects.into_iter().map(|p| p.name).collect();
    names.sort();
    assert_eq!(names, ["Nur A", "Nur B"]);
    // The device's deleted project stays deleted.
    assert_eq!(b.trash_view().items.len(), 1);
    assert_eq!(open_at(dir.path(), NOW).home_view().projects.len(), 2);
}

#[test]
fn only_a_listed_safety_copy_can_be_merged() {
    let (_dir, mut b) = replaced();

    assert!(b.merge_copy("../data/geraet-id.yaml").is_err());
    assert!(b.merge_copy("auto-1999-01-01-000000.json").is_err());
}

/// A delete made in summer time shows its own clock time after the clocks went back.
#[test]
fn the_time_of_a_delete_is_read_in_the_offset_of_that_moment() {
    let dir = TempDir::new().unwrap();
    let mut summer = super::media::open_zone(&dir, "2026-10-24T21:40:00+02:00");
    summer.add_project("P").unwrap();
    let day = summer.add_day("DT05").unwrap().id();
    let take = summer.open_first(day, "12", "4", &json!({})).unwrap();
    summer.delete("take", take).unwrap();
    drop(summer);

    let winter = super::media::open_zone(&dir, "2026-10-26T09:00:00+01:00");

    assert_eq!(winter.trash_view().items[0].deleted_text, "24.10. 21:40");
}
