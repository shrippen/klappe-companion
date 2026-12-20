//! Several projects on a device: the start page's list, making, renaming and deleting, what
//! was used last, what an edit and an import write (LF-01, LF-04, LF-61).

use std::time::{Duration, Instant};

use klappe_datenblatt::{Added, DeviceId, Mark, Now, Sheet, Slate};

use super::*;
use crate::head::Project;
use crate::vfx::VfxDoc;
use crate::ServiceError;

/// The start page must come up inside this (NF-08: 1.5 s on a Pixel 4; the build here is a
/// debug build on a faster machine, so a pass is a sanity check, not the measurement).
const START_BUDGET: Duration = Duration::from_millis(1500);

fn names(session: &Session) -> Vec<String> {
    session
        .home_view()
        .projects
        .into_iter()
        .map(|p| p.name)
        .collect()
}

fn project_id(session: &Session, name: &str) -> Uuid {
    session
        .home_view()
        .projects
        .into_iter()
        .find(|p| p.name == name)
        .unwrap()
        .id
}

#[test]
fn a_fresh_device_has_no_project_and_writes_none() {
    let dir = TempDir::new().unwrap();

    let mut session = open_bare(dir.path(), NOW);

    let home = session.home_view();
    assert!(home.projects.is_empty());
    assert!(home.resume.is_none());
    assert!(project_files(&dir).is_empty());
    assert!(session.day_list().is_empty());
    assert!(matches!(
        session.add_day("DT01"),
        Err(ServiceError::NoProject)
    ));
    assert_eq!(ServiceError::NoProject.key(), "ui.error.gone");
}

#[test]
fn a_new_project_is_saved_alone_and_becomes_the_current_one() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);

    let added = session.add_project("  Mythos ").unwrap();

    assert!(added.is_new());
    assert_eq!(session.sheet().id, added.id());
    assert_eq!(session.project_name(), "Mythos");
    assert_eq!(
        project_file(&dir).file_name().unwrap().to_str().unwrap(),
        format!("vfx-{}.yaml", added.id())
    );
    assert_eq!(
        session.sheet().template,
        klappe_datenblatt::Template::standard()
    );
}

#[test]
fn a_project_name_in_use_is_offered_not_added() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let first = session.add_project("Mythos").unwrap();
    session.add_project("Anderes").unwrap();

    let again = session.add_project(" MYTHOS ").unwrap();

    assert_eq!(again, Added::Existing(first.id()));
    assert_eq!(project_files(&dir).len(), 2);
    // Offering does not open it: the one made last is still current.
    assert_ne!(session.sheet().id, first.id());
}

#[test]
fn the_name_of_a_deleted_project_can_be_used_again() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let old = session.add_project("Mythos").unwrap().id();
    session.remove_project(old).unwrap();

    let again = session.add_project("Mythos").unwrap();

    assert!(again.is_new());
    assert_ne!(again.id(), old);
}

#[test]
fn a_day_name_in_use_is_offered_and_a_new_day_is_the_one_used_last() {
    let dir = TempDir::new().unwrap();
    let mut session = open_at(dir.path(), NOW);
    let first = session.add_day("DT05").unwrap();
    let second = session.add_day("DT06").unwrap();

    let again = session.add_day(" dt05").unwrap();

    assert!(first.is_new() && second.is_new());
    assert_eq!(again, Added::Existing(first.id()));
    assert_eq!(session.day_list().len(), 2);
    let resume = session.home_view().resume.unwrap();
    assert_eq!(resume.day_id, second.id());
}

#[test]
fn projects_come_last_used_first_with_their_days_newest_first() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let day_a = session.add_day("DT01").unwrap().id();
    session.edit_day(day_a, "DT01", "2026-12-01").unwrap();
    let late = session.add_day("DT02").unwrap().id();
    session.edit_day(late, "DT02", "2026-12-05").unwrap();
    let mid = session.add_day("DT03").unwrap().id();
    session.edit_day(mid, "DT03", "2026-12-03").unwrap();
    session.add_project("B").unwrap();

    assert_eq!(names(&session), ["B", "A"]);
    let home = session.home_view();
    let days: Vec<&str> = home.projects[1]
        .days
        .iter()
        .map(|d| d.name.as_str())
        .collect();
    assert_eq!(days, ["DT02", "DT03", "DT01"]);

    session.open_project(a).unwrap();

    assert_eq!(names(&session), ["A", "B"]);
}

#[test]
fn weiter_is_the_project_and_the_day_used_last() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let a1 = session.add_day("DT01").unwrap().id();
    let a2 = session.add_day("DT02").unwrap().id();
    let b = session.add_project("B").unwrap().id();
    let b1 = session.add_day("DT09").unwrap().id();

    let resume = session.home_view().resume.unwrap();
    assert_eq!((resume.project_id, resume.day_id), (b, b1));
    assert_eq!(
        (resume.project.as_str(), resume.day.as_str()),
        ("B", "DT09")
    );

    session.open_day(a, a1).unwrap();
    let resume = session.home_view().resume.unwrap();
    assert_eq!((resume.project_id, resume.day_id), (a, a1));
    assert_eq!(session.sheet().id, a);

    // The day used last is kept per project: B is not changed by A's.
    session.open_project(b).unwrap();
    assert_eq!(session.home_view().resume.unwrap().day_id, b1);
    session.open_project(a).unwrap();
    assert_eq!(session.home_view().resume.unwrap().day_id, a1);
    assert_ne!(a1, a2);
}

#[test]
fn the_tile_of_weiter_counts_as_the_day_view() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let day = session.add_day("DT01").unwrap().id();
    let take = session.open_first(day, "12", "1", &json!({})).unwrap();
    session.next_take(take).unwrap();
    session.add_splat(day).unwrap();
    let view = session.day_view(day).unwrap();

    let resume = session.home_view().resume.unwrap();

    let tile = resume.tile.unwrap();
    assert_eq!(resume.project_id, a);
    assert_eq!(tile.takes, 2);
    assert!(view.open_count > 0);
    assert_eq!(tile.open, view.open_count);
}

#[test]
fn weiter_belongs_to_the_open_project_only() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.add_project("A").unwrap();
    session.add_day("DT01").unwrap();
    let empty = session.add_project("Leer").unwrap().id();

    let home = session.home_view();

    assert_eq!(home.open, Some(empty));
    assert!(home.resume.is_none(), "A's day is not offered for Leer");
    assert_eq!(names(&session), ["Leer", "A"]);
}

#[test]
fn no_project_is_open_after_kein_projekt_also_after_a_restart() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    session.add_day("DT01").unwrap();

    session.close_project();
    let home = session.home_view();
    drop(session);
    let mut again = open_bare(dir.path(), NOW);

    assert_eq!((home.open, home.resume.is_none()), (None, true));
    assert_eq!(again.home_view().open, None);
    assert_eq!(names(&again), ["A"], "the projects stay");

    again.open_project(a).unwrap();
    drop(again);
    assert_eq!(open_bare(dir.path(), NOW).home_view().open, Some(a));
}

#[test]
fn what_was_used_last_survives_a_restart_and_is_not_in_a_backup() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let a1 = session.add_day("DT01").unwrap().id();
    session.add_project("B").unwrap();
    session.open_day(a, a1).unwrap();
    let backup = session.backup().unwrap();
    drop(session);

    let again = open_bare(dir.path(), NOW);

    assert_eq!(again.sheet().id, a);
    assert_eq!(names(&again), ["A", "B"]);
    assert_eq!(again.home_view().resume.unwrap().day_id, a1);
    assert!(!std::fs::read_to_string(backup).unwrap().contains("recent"));
}

#[test]
fn the_theme_choice_keeps_what_was_used_last() {
    let dir = TempDir::new().unwrap();
    let mut session = open_at(dir.path(), NOW);
    session.add_day("DT01").unwrap();

    session.set_prefs("light", "en").unwrap();

    let prefs = session.prefs();
    assert_eq!(prefs.recent.len(), 1);
    assert_eq!(prefs.days.len(), 1);
}

#[test]
fn a_rename_changes_the_name_only() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let id = session.add_project("Alt").unwrap().id();
    let day = session.add_day("DT01").unwrap().id();

    session.rename_project(id, " Neu ").unwrap();

    assert_eq!(names(&session), ["Neu"]);
    assert_eq!(project_id(&session, "Neu"), id);
    assert!(session.sheet().day(day).is_ok());
    assert!(session.rename_project(Uuid::new_v4(), "X").is_err());
}

#[test]
fn deleting_a_project_hides_it_and_keeps_its_file() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    session.add_day("DT01").unwrap();
    let b = session.add_project("B").unwrap().id();

    session.remove_project(b).unwrap();

    assert_eq!(names(&session), ["A"]);
    assert_eq!(session.home_view().open, None);
    assert_eq!(project_files(&dir).len(), 2);
    assert!(session.open_project(b).is_err());
    assert!(session.remove_project(b).is_err());
    assert!(!session.prefs().recent.contains(&b));

    session.remove_project(a).unwrap();

    assert!(names(&session).is_empty());
    assert!(session.sheet().days.is_empty());
    drop(session);
    let again = open_bare(dir.path(), NOW);
    assert!(names(&again).is_empty());
}

#[test]
fn deleting_the_open_project_leaves_none_open_and_undo_opens_it_again() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let b = session.add_project("B").unwrap().id();

    let gone = session.remove_project(b).unwrap();

    assert_eq!(session.home_view().open, None);
    drop(session);
    let mut again = open_bare(dir.path(), NOW);
    assert_eq!(again.home_view().open, None, "also after a restart");
    assert_eq!(names(&again), ["A"]);

    again.restore(gone.project, gone.kind, &gone.key).unwrap();
    assert_eq!(again.home_view().open, Some(b));
    assert_ne!(a, b);
}

#[test]
fn an_edit_writes_only_the_project_it_changed() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let b = session.add_project("B").unwrap().id();
    let file = |what: &str, id: Uuid| dir.path().join(format!("data/{what}-{id}.yaml"));
    let sentinel = "# not touched\n";
    for what in ["kopf", "vfx"] {
        std::fs::write(file(what, a), sentinel).unwrap();
    }

    session.add_day("DT01").unwrap();
    session.rename_project(b, "B2").unwrap();

    for what in ["kopf", "vfx"] {
        assert_eq!(std::fs::read_to_string(file(what, a)).unwrap(), sentinel);
    }
    let read = |what| std::fs::read_to_string(file(what, b)).unwrap();
    assert!(read("kopf").contains("B2"));
    assert!(read("vfx").contains("DT01") && !read("vfx").contains("B2"));
}

#[test]
fn every_call_works_on_the_current_project() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let day_a = session.add_day("DT01").unwrap().id();
    let b = session.add_project("B").unwrap().id();

    assert!(session.day_list().is_empty());
    assert!(session.open_first(day_a, "1", "1", &json!({})).is_err());

    session.open_project(a).unwrap();

    assert_eq!(session.day_list().len(), 1);
    assert!(session.open_first(day_a, "1", "1", &json!({})).is_ok());
    assert_ne!(a, b);
}

#[test]
fn an_old_single_document_is_ignored() {
    let dir = TempDir::new().unwrap();
    let store =
        companion_store::Store::open(&dir.path().join("data"), &dir.path().join("out")).unwrap();
    store.save("vfx", &json!({"schema": 3})).unwrap();

    let session = open_bare(dir.path(), NOW);

    assert!(session.home_view().projects.is_empty());
}

/// Two devices with the same project and one project each.
fn two_devices() -> (TempDir, TempDir, Session, Session) {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    let mut b = open_bare(dir_b.path(), NOW);
    a.add_project("Gemeinsam").unwrap();
    a.add_project("Nur A").unwrap();
    b.add_project("Nur B").unwrap();

    (dir_a, dir_b, a, b)
}

fn hand_over(from: &Session, to_dir: &TempDir, name: &str) {
    std::fs::copy(from.backup().unwrap(), to_dir.path().join("out").join(name)).unwrap();
}

#[test]
fn a_merge_import_keeps_all_projects_of_both() {
    let (_dir_a, dir_b, a, mut b) = two_devices();
    hand_over(&a, &dir_b, "a.json");

    b.import("a.json", "merge").unwrap();

    let mut got = names(&b);
    got.sort();
    assert_eq!(got, ["Gemeinsam", "Nur A", "Nur B"]);
    assert_eq!(project_files(&dir_b).len(), 3);
    // Joined twice, nothing changes.
    let before = b.view().to_vec();
    b.import("a.json", "merge").unwrap();
    assert_eq!(b.view(), before);
}

/// A has project P with DT01, B took it over from A's backup.
fn one_project_on_two() -> (TempDir, TempDir, Session, Session) {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    let mut b = open_bare(dir_b.path(), NOW);
    a.add_project("P").unwrap();
    a.add_day("DT01").unwrap();
    hand_over(&a, &dir_b, "a.json");
    b.import("a.json", "merge").unwrap();

    (dir_a, dir_b, a, b)
}

// Review of #213: B's deletion hid the project in which A had worked on. Deleting clears the own
// device only; a version that is in sight elsewhere may come back (owner, 16.12.2026).
#[test]
fn a_deletion_travels_nowhere_and_a_new_version_comes_back() {
    let (dir_a, dir_b, mut a, mut b) = one_project_on_two();
    let project = project_id(&a, "P");
    a.add_day("DT02").unwrap();
    b.remove_project(project).unwrap();

    hand_over(&b, &dir_a, "b.json");
    a.import("b.json", "merge").unwrap();
    assert_eq!(names(&a), ["P"]);
    assert_eq!(a.home_view().projects[0].days.len(), 2);

    hand_over(&a, &dir_b, "a2.json");
    b.import("a2.json", "merge").unwrap();
    assert_eq!(names(&b), ["P"]);
    assert_eq!(b.home_view().projects[0].days.len(), 2);
}

// Review of #213: a third device took B's deletion for its own.
#[test]
fn a_third_device_shows_the_project_in_either_order() {
    let (_dir_a, _dir_b, mut a, mut b) = one_project_on_two();
    a.add_day("DT02").unwrap();
    b.remove_project(project_id(&b, "P")).unwrap();

    let thirds = [[&a, &b], [&b, &a]].map(|order| {
        let dir = TempDir::new().unwrap();
        let mut third = open_bare(dir.path(), NOW);
        for from in order {
            hand_over(from, &dir, "from.json");
            third.import("from.json", "merge").unwrap();
        }
        assert_eq!(names(&third), ["P"]);
        assert_eq!(third.home_view().projects[0].days.len(), 2);

        (dir, third)
    });
    assert_eq!(thirds[0].1.heads().stored(), thirds[1].1.heads().stored());
}

#[test]
fn a_project_in_sight_on_neither_side_stays_in_the_trash() {
    let (dir_a, _dir_b, mut a, mut b) = one_project_on_two();
    let project = project_id(&a, "P");
    a.remove_project(project).unwrap();
    b.remove_project(project).unwrap();

    hand_over(&b, &dir_a, "b.json");
    a.import("b.json", "merge").unwrap();

    assert!(names(&a).is_empty());
    assert_eq!(a.trash_view().items.len(), 1);
}

#[test]
fn a_project_joined_into_one_deleted_elsewhere_stays_in_sight() {
    let (dir_a, _dir_b, mut a, mut b) = one_project_on_two();
    let younger = a.add_project("Q").unwrap().id();
    hand_over(&a, &_dir_b, "both.json");
    b.import("both.json", "merge").unwrap();
    let older = project_id(&b, "P");
    b.join_projects(older, younger).unwrap();
    b.remove_project(older).unwrap();
    // A knows the older one only as deleted.
    a.remove_project(older).unwrap();
    assert_eq!(names(&a), ["Q"]);

    hand_over(&b, &dir_a, "b.json");
    a.import("b.json", "merge").unwrap();

    assert_eq!(a.home_view().projects.len(), 1);
}

// Review of #176: an import does not open a project the person did not choose.
#[test]
fn an_import_keeps_kein_projekt() {
    let (_dir_a, dir_b, a, mut b) = two_devices();
    hand_over(&a, &dir_b, "a.json");
    b.close_project();

    b.import("a.json", "merge").unwrap();
    b.import("a.json", "replace").unwrap();

    assert_eq!(b.home_view().open, None);
}

#[test]
fn a_replace_import_leaves_only_the_projects_of_the_backup() {
    let (_dir_a, dir_b, a, mut b) = two_devices();
    hand_over(&a, &dir_b, "a.json");

    b.import("a.json", "replace").unwrap();

    let mut got = names(&b);
    got.sort();
    assert_eq!(got, ["Gemeinsam", "Nur A"]);
    assert_eq!(project_files(&dir_b).len(), 2);
    assert!(b.project_name() == "Gemeinsam" || b.project_name() == "Nur A");
    drop(b);
    assert_eq!(open_bare(dir_b.path(), NOW).view().len(), 2);
}

#[test]
fn a_merge_writes_only_the_projects_that_changed() {
    let (_dir_a, dir_b, a, mut b) = two_devices();
    let own = project_id(&b, "Nur B");
    let sentinel = "# not touched\n";
    let file = dir_b.path().join(format!("data/vfx-{own}.yaml"));
    std::fs::write(&file, sentinel).unwrap();
    hand_over(&a, &dir_b, "a.json");

    b.import("a.json", "merge").unwrap();

    assert_eq!(std::fs::read_to_string(file).unwrap(), sentinel);
}

#[test]
fn a_replace_that_drops_the_current_project_picks_another() {
    let (_dir_a, dir_b, a, mut b) = two_devices();
    let own = b.sheet().id;
    hand_over(&a, &dir_b, "a.json");

    b.import("a.json", "replace").unwrap();

    assert_ne!(b.sheet().id, own);
    assert!(b.day_list().is_empty());
}

#[test]
fn the_start_page_comes_up_fast_with_many_projects_and_takes() {
    let dir = TempDir::new().unwrap();
    let store =
        companion_store::Store::open(&dir.path().join("data"), &dir.path().join("out")).unwrap();
    let now = Now {
        stamp: at(NOW),
        mark: Mark::new(1, 0, DeviceId::new(1)),
    };
    for p in 0..5 {
        let head = Project::new(&format!("Projekt {p}"), now).unwrap();
        let mut sheet = Sheet::new(now);
        for d in 0..5 {
            let day = sheet.add_day(&format!("DT{d:02}"), now).unwrap().id();
            for t in 1..=40 {
                let slate = Slate {
                    picture: "1".into(),
                    setup: "1".into(),
                    take: t,
                };
                sheet.add_take(day, slate, now).unwrap();
            }
        }
        store.save(&format!("kopf-{}", head.id), &head).unwrap();
        let doc = VfxDoc::new(vec![sheet]);
        store.save(&format!("vfx-{}", head.id), &doc).unwrap();
    }

    let started = Instant::now();
    let session = open_bare(dir.path(), NOW);
    let home = session.home_view();
    let took = started.elapsed();

    assert_eq!(home.projects.len(), 5);
    assert!(home.resume.is_some());
    assert!(took < START_BUDGET, "{took:?}");
}

/// A directory where the prefs' temporary file goes makes every prefs write fail.
fn break_prefs(dir: &TempDir) {
    std::fs::create_dir_all(dir.path().join("data/einstellungen.yaml.tmp")).unwrap();
}

#[test]
fn a_failing_prefs_write_does_not_fail_what_was_saved() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    break_prefs(&dir);

    let project = session.add_project("A").unwrap();
    let day = session.add_day("DT01").unwrap();

    assert!(project.is_new() && day.is_new());
    assert_eq!(session.sheet().id, project.id());
    assert!(session.sheet().day(day.id()).is_ok());
    assert_eq!(project_files(&dir).len(), 1);
}

#[test]
fn deleting_a_project_with_a_failing_prefs_write_still_closes_it() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.add_project("A").unwrap().id();
    let b = session.add_project("B").unwrap().id();
    break_prefs(&dir);

    session.remove_project(b).unwrap();

    assert_eq!(session.home_view().open, None);
    assert_eq!(names(&session), ["A"]);
}

#[test]
fn a_failing_prefs_write_does_not_stop_opening_a_project_or_day() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let a = session.add_project("A").unwrap().id();
    let day = session.add_day("DT01").unwrap().id();
    session.add_project("B").unwrap();
    break_prefs(&dir);

    assert!(session.open_project(a).is_ok());
    assert!(session.open_day(a, day).is_ok());
    assert_eq!(session.sheet().id, a);
}

#[test]
fn the_module_used_last_is_kept_across_a_restart() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    assert_eq!(session.prefs().module, "");
    session.note_module("light");
    drop(session);

    let mut session = open_bare(dir.path(), NOW);
    assert_eq!(session.prefs().module, "light");
    break_prefs(&dir);
    session.note_module("sucher");
}

#[test]
fn a_new_day_is_offered_the_next_name() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    assert_eq!(session.day_proposal(), "DT01", "the default first name");

    session.add_day("DT05").unwrap();

    assert_eq!(session.day_proposal(), "DT06");
}

#[test]
fn the_project_names_its_first_day() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let view = session.settings_view();
    assert_eq!(view.first_day, "DT01");
    assert!(view.day_presets.contains(&"Tag 01".to_string()));

    session.set_first_day(" Tag 01 ").unwrap();
    assert_eq!(session.settings_view().first_day, "Tag 01");
    assert_eq!(session.day_proposal(), "Tag 01");

    session.add_day("Tag 01").unwrap();
    assert_eq!(session.day_proposal(), "Tag 02");
}

#[test]
fn a_first_day_without_a_number_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert!(session.set_first_day("Tag").is_err());
    assert!(session.set_first_day("").is_err());
    assert_eq!(session.settings_view().first_day, "DT01");
}

#[test]
fn other_settings_keep_the_first_day() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.set_first_day("SD01").unwrap();

    session.set_settings(2.0, "07:00", "19:00", "m").unwrap();

    assert_eq!(session.settings_view().first_day, "SD01");
}

#[test]
fn a_rename_to_a_name_in_use_is_offered_not_done() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let first = session.add_project("Nachtfalter").unwrap().id();
    let second = session.add_project("Nachtfalter 2").unwrap().id();

    session.rename_project(second, " nachtfalter ").unwrap();

    assert_eq!(project_id(&session, "Nachtfalter"), first);
    assert_eq!(project_id(&session, "Nachtfalter 2"), second);
    assert_eq!(names(&session).len(), 2);
}

#[test]
fn a_rename_may_change_the_case_of_its_own_name() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let id = session.add_project("nachtfalter").unwrap().id();

    session.rename_project(id, "Nachtfalter").unwrap();

    assert_eq!(names(&session), ["Nachtfalter"]);
}

// Review of #213: the name led to a project nobody can open.
#[test]
fn a_project_whose_data_cannot_be_read_does_not_hold_its_name() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let lost = session.add_project("P").unwrap().id();
    drop(session);
    std::fs::write(project_file(&dir), "sheets: [").unwrap();
    let mut session = open_bare(dir.path(), NOW);

    let new = session.add_project("P").unwrap();

    assert!(new.is_new() && new.id() != lost);
    assert!(session.join_offers().is_empty());
}
