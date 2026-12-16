//! What schema 8 and older wrote, where a project's name, deletion and joins sat in its VFX
//! sheet: `schema8/` is a data folder as that app left it.
//!
//! ```text
//! Nachtwache    DT05 (take 12/4/1, a splat, a lens, a filter), DT06 deleted
//! Nachtwache 2  DT07, joined into Nachtwache
//! Alt           deleted: DT01 with it, DT02 before it
//! ```

use std::path::{Path, PathBuf};

use klappe_remote::Fetched;
use klappe_unterwegs::Entity;
use serde_norway::Value as Yaml;

use super::sucher::keep;
use super::sync::{fetch, job, with_account};
use super::*;
use crate::head::Project;
use crate::ServiceError;

const OLDER: &str = "4154f89b-9ba1-46c8-9aff-30e06eb3568d";
/// Joined into it.
const YOUNGER: &str = "68322be0-e181-4b28-8e38-979aeca8de34";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/schema8")
}

/// Puts the files of the fixture into the data folder of `dir`.
fn put_old(dir: &TempDir) {
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    for file in std::fs::read_dir(fixture()).unwrap() {
        let file = file.unwrap();
        std::fs::copy(file.path(), data.join(file.file_name())).unwrap();
    }
}

/// The old projects, each as its document held it.
fn old_projects() -> Vec<Yaml> {
    let files = std::fs::read_dir(fixture()).unwrap();
    let files = files.map(|f| f.unwrap().path());

    files
        .filter(|p| p.to_string_lossy().contains("project-"))
        .map(|p| serde_norway::from_str(&std::fs::read_to_string(p).unwrap()).unwrap())
        .collect()
}

/// `{schema: 8, projects: [ … ]}`, as a backup and a device file were.
fn old_file() -> Json {
    json!({"schema": 8, "projects": old_projects()})
}

/// Makes the one project of `dir` a document of `schema`, as that app wrote it.
pub(super) fn as_old(dir: &TempDir, schema: u32, change: impl FnOnce(&mut Yaml)) {
    let data = dir.path().join("data");
    let doc = project_file(dir);
    let id = doc.file_stem().unwrap().to_str().unwrap();
    let id = id.strip_prefix("vfx-").unwrap();
    let head = data.join(format!("kopf-{id}.yaml"));
    let read = |path: &Path| -> Yaml {
        serde_norway::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    };
    let name = read(&head)["name"].clone();

    let mut sheet = read(&doc)["sheets"][0].clone();
    sheet["schema"] = schema.into();
    sheet["id"] = id.into();
    sheet["project"] = name;
    sheet["deleted"] = serde_norway::from_str("{v: null, at: 0-0-00000000}").unwrap();
    change(&mut sheet);
    std::fs::write(
        data.join(format!("project-{id}.yaml")),
        serde_norway::to_string(&sheet).unwrap(),
    )
    .unwrap();
    std::fs::remove_file(doc).unwrap();
    std::fs::remove_file(head).unwrap();
}

/// Names of the files in the data folder, sorted.
fn files(dir: &TempDir, folder: &str) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir.path().join(folder))
        .unwrap()
        .map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();

    names
}

fn days(session: &Session) -> Vec<String> {
    let mut names: Vec<String> = session.day_list().into_iter().map(|d| d.name).collect();
    names.sort();

    names
}

/// How many takes and splats the open project shows.
fn held(session: &Session) -> (usize, usize) {
    let sheet = session.sheet();
    let takes = sheet.takes.iter().filter(|t| !t.is_deleted());
    let splats = sheet.splats.iter().filter(|s| !s.is_deleted());

    (takes.count(), splats.count())
}

/// The project deleted at `mark`, as that app wrote it: with all it held.
fn delete_old(doc: &mut Yaml, mark: &Yaml) {
    for list in ["days", "takes", "splats"] {
        for entry in doc[list].as_sequence_mut().unwrap() {
            if entry["deleted"]["v"].is_null() {
                entry["deleted"] = mark.clone();
            }
        }
    }
    doc["deleted"] = mark.clone();
}

fn same_data(a: &Session, b: &Session) {
    assert_eq!(a.heads().stored(), b.heads().stored());
    assert_eq!(a.sheet_docs(), b.sheet_docs());
}

#[test]
fn old_projects_come_over_with_everything_in_them() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);

    let mut session = open_bare(dir.path(), NOW);

    let home = session.home_view();
    assert!(home.unreadable.is_empty(), "{:?}", home.unreadable);
    assert_eq!(home.projects.len(), 1);
    assert_eq!(home.projects[0].id.to_string(), OLDER);
    session.open_project(home.projects[0].id).unwrap();
    assert_eq!(session.project_name(), "Nachtwache 2", "the later name");
    assert_eq!(days(&session), ["DT05", "DT07"]);
    let sheet = session.sheet();
    assert_eq!((sheet.takes.len(), sheet.splats.len()), (2, 1));
    // The three filters every project starts with, and one of its own.
    assert_eq!((sheet.lenses.len(), sheet.filters.len()), (1, 4));
    // The old documents are gone from the data, each copied aside as it was.
    let left = files(&dir, "data");
    assert!(left.iter().all(|f| !f.starts_with("project-")), "{left:?}");
    for project in old_projects() {
        let name = format!("project-{}.yaml", project["id"].as_str().unwrap());
        let aside = dir
            .path()
            .join("data/auto")
            .join(format!("schema-8-{name}"));
        let was = std::fs::read(fixture().join(&name)).unwrap();
        assert_eq!(std::fs::read(aside).unwrap(), was, "{name}");
    }
}

#[test]
fn a_project_deleted_before_comes_back_with_the_days_deleted_with_it() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    let mut session = open_bare(dir.path(), NOW);
    let trash = session.trash_view().items;
    let listed: Vec<&str> = trash.iter().map(|i| i.label.as_str()).collect();
    assert_eq!(listed.len(), 2, "the project and DT06: {listed:?}");
    let item = trash.iter().find(|i| i.label == "Alt").unwrap();

    let kind = crate::trash_kind("project").unwrap();
    session
        .restore(item.key.parse().unwrap(), kind, &item.key)
        .unwrap();

    assert_eq!(session.project_name(), "Alt");
    assert_eq!(days(&session), ["DT01"], "DT02 was deleted on its own");
    assert_eq!(held(&session), (1, 0));
    assert_eq!(session.home_view().projects.len(), 2);
}

#[test]
fn a_move_that_broke_off_is_finished_at_the_next_start() {
    let done = TempDir::new().unwrap();
    put_old(&done);
    let want = open_bare(done.path(), NOW);

    // What a start leaves that broke off: after the copy, after the sheets, after a head.
    for written in [&[] as &[&str], &["vfx-"], &["vfx-", "kopf-"]] {
        let dir = TempDir::new().unwrap();
        put_old(&dir);
        for file in files(&done, "data") {
            if written.iter().any(|w| file.starts_with(w)) {
                std::fs::copy(
                    done.path().join("data").join(&file),
                    dir.path().join("data").join(&file),
                )
                .unwrap();
            }
        }

        let session = open_bare(dir.path(), NOW);

        same_data(&session, &want);
        // And a start after that changes nothing more.
        same_data(&open_bare(dir.path(), NOW), &want);
    }
}

#[test]
fn an_old_project_that_cannot_be_read_stays_and_is_named() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    let broken = [("garbage", "schema: [unclosed"), ("older", "schema: 1\n")];
    for (name, text) in broken {
        let file = dir.path().join(format!("data/project-{name}.yaml"));
        std::fs::write(file, text).unwrap();
    }

    let session = open_bare(dir.path(), NOW);

    let home = session.home_view();
    assert_eq!(home.projects.len(), 1);
    assert_eq!(home.unreadable, ["project-garbage", "project-older"]);
    for (name, text) in broken {
        let file = dir.path().join(format!("data/project-{name}.yaml"));
        assert_eq!(std::fs::read_to_string(file).unwrap(), text, "{name}");
    }
}

#[test]
fn an_old_backup_is_merged_and_replaces() {
    let moved = TempDir::new().unwrap();
    put_old(&moved);
    let want = open_bare(moved.path(), NOW);

    for mode in ["merge", "replace"] {
        let dir = TempDir::new().unwrap();
        let mut session = open(&dir);
        keep(&mut session, &dir, None);
        let own = session.current().unwrap();
        std::fs::write(dir.path().join("out/old.json"), old_file().to_string()).unwrap();

        session.import("old.json", mode).unwrap();

        let mut heads = session.heads().stored().clone();
        assert_eq!(heads.remove(&own).is_some(), mode == "merge");
        assert_eq!(&heads, want.heads().stored(), "{mode}");
        for (id, doc) in want.sheet_docs() {
            assert_eq!(session.sheet_docs().get(id), Some(doc), "{mode}");
        }
        // It knows no stills: those here are left alone.
        assert_eq!(
            session
                .project_files::<klappe_sucher::Sheet>()
                .unwrap()
                .len(),
            1
        );
    }
}

// Deleting a project marked its days deleted too up to schema 8: merged, those marks emptied a
// project that is in sight here.
#[test]
fn an_old_backup_deletes_no_days_with_its_project() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    let mut alt = old_projects()
        .into_iter()
        .find(|p| p["project"]["v"] == "Alt")
        .unwrap();
    let mark = alt["deleted"]["v"].clone();
    let never: Yaml = serde_norway::from_str("{v: null, at: 0-0-00000000}").unwrap();
    alt["deleted"] = never.clone();
    for list in ["days", "takes", "splats"] {
        for entry in alt[list].as_sequence_mut().unwrap() {
            if entry["deleted"]["v"] == mark {
                entry["deleted"] = never.clone();
            }
        }
    }
    let file = format!("data/project-{}.yaml", alt["id"].as_str().unwrap());
    std::fs::write(
        dir.path().join(file),
        serde_norway::to_string(&alt).unwrap(),
    )
    .unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let id = alt["id"].as_str().unwrap().parse().unwrap();
    session.open_project(id).unwrap();
    assert_eq!(
        (days(&session), held(&session)),
        (vec!["DT01".to_string()], (1, 0))
    );

    std::fs::write(dir.path().join("out/old.json"), old_file().to_string()).unwrap();
    session.import("old.json", "merge").unwrap();

    session.open_project(id).unwrap();
    assert_eq!(
        (days(&session), held(&session)),
        (vec!["DT01".to_string()], (1, 0))
    );
}

// Review of #213: the next start no longer found the mark of the older project, moved before.
#[test]
fn a_deleted_group_comes_back_whole_after_a_move_that_broke_off() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    // Its own mark: no other document that is still to be moved holds it.
    let mark: Yaml =
        serde_norway::from_str("{v: 1796330500-0-cf48f740, at: 1796330500-0-cf48f740}").unwrap();
    for (id, whole) in [(OLDER, true), (YOUNGER, false)] {
        let mut doc = read_yaml(&old_doc(&dir, id));
        delete_old(&mut doc, &mark);
        if !whole {
            doc["deleted"] = serde_norway::from_str("{v: null, at: 0-0-00000000}").unwrap();
        }
        write_yaml(&old_doc(&dir, id), &doc);
    }
    let tmp = dir.path().join(format!("data/vfx-{YOUNGER}.yaml.tmp"));
    std::fs::create_dir(&tmp).unwrap();
    let home = open_bare(dir.path(), NOW).home_view();
    assert!(!old_doc(&dir, OLDER).exists() && old_doc(&dir, YOUNGER).exists());
    assert!(home.projects.is_empty());
    std::fs::remove_dir(tmp).unwrap();

    let mut session = open_bare(dir.path(), NOW);
    let kind = crate::trash_kind("project").unwrap();
    session
        .restore(OLDER.parse().unwrap(), kind, OLDER)
        .unwrap();

    assert_eq!(days(&session), ["DT05", "DT07"]);
    assert_eq!(held(&session), (2, 1));
}

#[test]
fn the_device_file_of_an_old_app_is_read_into_the_linked_project() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let file = Fetched {
        path: "0000beef.yaml".into(),
        bytes: serde_norway::to_string(&old_file()).unwrap().into_bytes(),
    };
    let own = session.current().unwrap();
    let name = session.project_name().to_string();
    let job = job(&session);

    let (report, _) = session
        .take_sync(fetch(&job, super::klappe::example(), vec![file]))
        .unwrap();

    assert!(report.refused.is_empty(), "{:?}", report.refused);
    assert_eq!(session.home_view().projects.len(), 1);
    assert_eq!(
        (session.current(), session.project_name()),
        (Some(own), name.as_str())
    );
    let days = days(&session);
    assert!(
        days.contains(&"DT05".into()) && days.contains(&"DT07".into()),
        "{days:?}"
    );
}

#[test]
fn a_backup_holds_the_stills_and_the_material() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let still = keep(&mut session, &dir, None);
    super::light_material::load_lut(&mut session);
    let project = session.current().unwrap();
    let text = session.backup_text().unwrap();
    std::fs::write(dir.path().join("out/b.json"), &text).unwrap();
    assert_eq!(session.backup_contents().has, "1 Projekt, 1 Sucherbild");
    session.sucher_remove(still).unwrap();

    // Merged, a deletion holds; replaced, the backup does.
    session.import("b.json", "merge").unwrap();
    assert!(session.sucher_stills(None).unwrap().is_empty());
    session.import("b.json", "replace").unwrap();
    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);

    // On another device all of it comes back, under the same project.
    let other_dir = TempDir::new().unwrap();
    let mut other = open_bare(other_dir.path(), NOW);
    std::fs::write(other_dir.path().join("out/b.json"), &text).unwrap();
    other.import("b.json", "merge").unwrap();
    other.open_project(project).unwrap();
    assert_eq!(other.sucher_stills(None).unwrap().len(), 1);
    assert_eq!(other.light_luts().len(), 1);
}

#[test]
fn a_backup_with_one_part_from_a_later_app_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    keep(&mut session, &dir, None);
    let text = session.backup_text().unwrap();
    let mut doc: Json = serde_json::from_str(&text).unwrap();
    let project = session.current().unwrap().to_string();
    doc["sucher"][&project]["schema"] = 99.into();
    std::fs::write(dir.path().join("out/b.json"), doc.to_string()).unwrap();
    session.add_day("DT01").unwrap();
    let before = session.backup_text().unwrap();

    let refused = session.import("b.json", "replace").unwrap_err();

    assert!(matches!(refused, ServiceError::Sucher(_)), "{refused}");
    assert_eq!(session.backup_text().unwrap(), before);
}

#[test]
fn a_rename_with_the_clock_set_back_holds() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    rename(&mut session, "Mythos");
    drop(session);

    let mut session = open_bare(dir.path(), "2026-01-01T08:00:00+01:00");
    rename(&mut session, "Wartburg");
    drop(session);

    let session = open(&dir);
    assert_eq!(session.project_name(), "Wartburg");
}

/// However often and in whatever order the copies of a head meet, they say the same.
#[test]
fn heads_merge_the_same_in_any_order() {
    use klappe_datenblatt::{DeviceId, Mark, Now, Reg};
    let now = |secs| Now {
        stamp: at(NOW),
        mark: Mark::new(secs, 0, DeviceId::new(7)),
    };
    let base = Project::new("A", now(1)).unwrap();
    let mut renamed = base.clone();
    renamed.name = Reg::new("B".into(), now(3).mark);
    let mut deleted = base.clone();
    deleted.deleted = Reg::new(Some(now(2).mark), now(2).mark);
    let mut joined = base.clone();
    joined.belongs.add(Uuid::from_u128(1), now(4).mark);

    let copies = [&renamed, &deleted, &joined];
    let mut results = Vec::new();
    for order in [
        [0, 1, 2],
        [0, 2, 1],
        [1, 0, 2],
        [1, 2, 0],
        [2, 0, 1],
        [2, 1, 0],
    ] {
        let all = order.iter().chain(&order).map(|i| copies[*i]);
        results.push(all.fold(base.clone(), |head, copy| head.merge(copy)));
    }

    assert!(results.windows(2).all(|pair| pair[0] == pair[1]));
    assert_eq!(results[0].name.v, "B");
    assert!(results[0].deleted.v.is_some() && results[0].belongs.links().len() == 1);
}

#[test]
fn a_restore_that_failed_can_be_done_again() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    let mut session = open_bare(dir.path(), NOW);
    let mut trash = session.trash_view().items.into_iter();
    let key = trash.find(|i| i.label == "Alt").unwrap().key;
    let project: Uuid = key.parse().unwrap();
    let kind = crate::trash_kind("project").unwrap();
    let tmp = dir.path().join(format!("data/kopf-{project}.yaml.tmp"));
    std::fs::create_dir(&tmp).unwrap();
    assert!(session.restore(project, kind, &key).is_err());

    std::fs::remove_dir(tmp).unwrap();
    session.restore(project, kind, &key).unwrap();

    assert_eq!(session.project_name(), "Alt");
    assert_eq!(days(&session), ["DT01"]);
}

const DELETED: &str = "7795aa9e-bd96-4525-b338-3929bf26701b";

fn read_yaml(path: &Path) -> Yaml {
    serde_norway::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn write_yaml(path: &Path, doc: &Yaml) {
    std::fs::write(path, serde_norway::to_string(doc).unwrap()).unwrap();
}

fn old_doc(dir: &TempDir, id: &str) -> PathBuf {
    dir.path().join(format!("data/project-{id}.yaml"))
}

/// A day another phone made after the project was deleted here: that app showed the project then.
fn live_day(doc: &mut Yaml) {
    doc["days"][0]["deleted"] = serde_norway::from_str("{v: null, at: 0-0-00000000}").unwrap();
}

// Review of #213: the move hid a project that was in sight, and after 14 days for good.
#[test]
fn a_deleted_project_with_a_later_day_stays_in_sight() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    let mut doc = read_yaml(&old_doc(&dir, DELETED));
    live_day(&mut doc);
    write_yaml(&old_doc(&dir, DELETED), &doc);

    let mut session = open_bare(dir.path(), NOW);

    assert_eq!(session.home_view().projects.len(), 2);
    session.open_project(DELETED.parse().unwrap()).unwrap();
    assert_eq!(days(&session), ["DT01"]);
}

#[test]
fn a_later_day_in_a_project_joined_into_a_deleted_one_keeps_both_in_sight() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    // The older one is deleted; DT07 of the one joined into it came later.
    let mut doc = read_yaml(&old_doc(&dir, OLDER));
    let mark = read_yaml(&old_doc(&dir, DELETED))["deleted"].clone();
    delete_old(&mut doc, &mark);
    write_yaml(&old_doc(&dir, OLDER), &doc);

    let mut session = open_bare(dir.path(), NOW);

    session.open_project(OLDER.parse().unwrap()).unwrap();
    // All of it: only deleting the project had hidden DT05, and its mark would travel on.
    assert_eq!(days(&session), ["DT05", "DT07"]);
}

#[test]
fn a_full_phone_starts_and_names_what_is_not_moved_yet() {
    let dir = TempDir::new().unwrap();
    put_old(&dir);
    let tmp = dir.path().join(format!("data/vfx-{OLDER}.yaml.tmp"));
    std::fs::create_dir(&tmp).unwrap();

    let home = open_bare(dir.path(), NOW).home_view();
    assert!(home.unmoved.contains(&format!("project-{OLDER}")));
    assert!(home.unreadable.is_empty(), "{:?}", home.unreadable);

    std::fs::remove_dir(tmp).unwrap();
    let done = TempDir::new().unwrap();
    put_old(&done);
    same_data(&open_bare(dir.path(), NOW), &open_bare(done.path(), NOW));
}
