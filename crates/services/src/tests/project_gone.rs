//! A deleted project leaves the phone once its 14 days in the trash are over (LF-63).

use std::path::PathBuf;

use klappe_datenblatt::MediaKind;
use klappe_remote::Fetched;

use super::light_material::CUBE;
use super::sucher::keep;
use super::sync::{fetch, job, with_account};
use super::transfer::hand_over;
use super::*;

/// 14 days after `NOW`, and the start a day later that removes.
const DUE: &str = "2026-12-18T08:00:00+01:00";
const GOES: &str = "2026-12-19T09:00:00+01:00";

/// The project "P" linked, with an account, a take with a photo, a still, a LUT and settings of its
/// own.
fn filled(dir: &TempDir) -> (Session, Uuid, Uuid) {
    let mut session = with_account(dir);
    let project = session.current().unwrap();
    let day = session.add_day("DT09").unwrap().id();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();
    let medium = photo(dir, &mut session, take);
    keep(&mut session, dir, None);
    std::fs::write(dir.path().join("out/show.cube"), CUBE).unwrap();
    session.light_add_lut("show.cube", "show.cube").unwrap();
    let look = session.light_look();
    session.set_light_look(look).unwrap();

    (session, project, medium)
}

fn photo(dir: &TempDir, session: &mut Session, take: Uuid) -> Uuid {
    std::fs::write(dir.path().join("out/p.jpg"), b"PHOTO").unwrap();

    session
        .attach_media(take, MediaKind::Photo, "p.jpg")
        .unwrap()
}

/// The files of the data folder that name the project or hold its id, without the safety copies.
fn traces(dir: &TempDir, project: Uuid) -> Vec<PathBuf> {
    let id = project.to_string();
    let data = dir.path().join("data");
    let files = [data.clone(), data.join("klappe")]
        .into_iter()
        .filter_map(|d| std::fs::read_dir(d).ok())
        .flatten()
        .map(|f| f.unwrap().path());

    files
        .filter(|f| {
            let holds = || std::fs::read_to_string(f).is_ok_and(|text| text.contains(&id));
            f.to_string_lossy().contains(&id) || holds()
        })
        .collect()
}

fn media(dir: &TempDir) -> usize {
    std::fs::read_dir(dir.path().join("data/medien"))
        .unwrap()
        .count()
}

/// Starts the app when the project is due, then a day later.
fn wait(dir: &TempDir) -> Session {
    drop(open_bare(dir.path(), DUE));

    open_bare(dir.path(), GOES)
}

#[test]
fn a_deleted_project_leaves_the_phone_with_all_that_is_its_own() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    let other = session.add_project("Q").unwrap().id();
    let day = session.add_day("DT01").unwrap().id();
    let take = session.open_first(day, "1", "1", &json!({})).unwrap();
    let stays = photo(&dir, &mut session, take);
    assert!(media(&dir) >= 4);
    session.remove_project(project).unwrap();
    drop(session);

    let due = open_bare(dir.path(), DUE);
    assert!(due.heads().of(project).is_some(), "only noted");
    drop(due);
    let session = open_bare(dir.path(), GOES);

    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
    assert_eq!(media(&dir), 1);
    assert!(dir.path().join(format!("data/medien/{stays}.jpg")).exists());
    assert_eq!(session.gone_secrets().len(), 1);
    assert!(session.gone_secrets()[0].contains(&project.to_string()));
    let home = session.home_view();
    assert_eq!((home.projects.len(), home.projects[0].id), (1, other));
    drop(session);
    assert!(open_bare(dir.path(), GOES).gone_secrets().is_empty());
}

#[test]
fn a_backup_brings_a_project_back_that_left_the_phone() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    hand_over(&session, &dir, &dir, "kept.json");
    session.remove_project(project).unwrap();
    drop(session);
    let mut session = wait(&dir);
    assert!(session.home_view().projects.is_empty());

    session.import("kept.json", "merge").unwrap();

    session.open_project(project).unwrap();
    assert!(session.day_list().iter().any(|d| d.name == "DT09"));
    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);
}

// Deleted, then linked to its folder again as a new project: both hold the same photo.
#[test]
fn a_photo_another_project_shows_stays() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    let file = Fetched {
        path: "0000beef.yaml".into(),
        bytes: session.own_bytes(project).unwrap(),
    };
    session.remove_project(project).unwrap();
    session.add_project("P").unwrap();
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    let job = job(&session);
    session
        .take_sync(fetch(&job, super::klappe::example(), vec![file]))
        .unwrap();
    // The server holds it, so the trash may let the file go.
    let held = format!("schema: 1\nfiles:\n- {medium}.jpg\n");
    std::fs::write(dir.path().join("data/medienserver.yaml"), held).unwrap();
    drop(session);

    let session = wait(&dir);

    assert_eq!(session.heads().stored().len(), 1);
    assert!(dir
        .path()
        .join(format!("data/medien/{medium}.jpg"))
        .exists());
}

#[test]
fn a_removal_that_broke_off_goes_on_at_the_next_start() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    session.remove_project(project).unwrap();
    drop(session);
    let tmp = dir.path().join("data/abgleich.yaml.tmp");
    std::fs::create_dir(&tmp).unwrap();
    assert!(wait(&dir).heads().of(project).is_some());

    std::fs::remove_dir(tmp).unwrap();
    drop(open_bare(dir.path(), GOES));

    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
}

#[test]
fn nothing_goes_while_a_project_cannot_be_read() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    let other = session.add_project("Q").unwrap().id();
    session.remove_project(project).unwrap();
    drop(session);
    let file = dir.path().join(format!("data/vfx-{other}.yaml"));
    std::fs::write(file, "schema: [unclosed").unwrap();

    let session = wait(&dir);

    assert!(session.heads().of(project).is_some());
    assert!(dir
        .path()
        .join(format!("data/medien/{medium}.jpg"))
        .exists());
}
