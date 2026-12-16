//! A deleted project leaves the phone once its 14 days in the trash are over (LF-63).

use std::path::PathBuf;

use klappe_datenblatt::MediaKind;
use klappe_remote::Fetched;

use super::light_material::CUBE;
use super::sucher::keep;
use super::sync::{fetch, job, with_account};
use super::sync_media::Memory;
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
    session.sucher_set_look(r#"{"frame_ratio":1.85}"#).unwrap();

    (session, project, medium)
}

fn photo(dir: &TempDir, session: &mut Session, take: Uuid) -> Uuid {
    std::fs::write(dir.path().join("out/p.jpg"), b"PHOTO").unwrap();

    session
        .attach_media(take, MediaKind::Photo, "p.jpg")
        .unwrap()
}

/// The files of the data folder, the safety copies too, that name the project or hold its id.
fn traces(dir: &TempDir, project: Uuid) -> Vec<PathBuf> {
    let id = project.to_string();
    let data = dir.path().join("data");
    let files = [data.clone(), data.join("klappe"), data.join("auto")]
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

/// The start a day later, after which the keystore let the passwords go.
fn goes(dir: &TempDir) -> Session {
    let mut session = open_bare(dir.path(), GOES);
    for key in session.gone_secrets() {
        session.secret_gone(&key).unwrap();
    }

    session
}

fn goes_after_due(dir: &TempDir) -> Session {
    drop(open_bare(dir.path(), DUE));

    goes(dir)
}

/// What the sync puts on the server, after it took these sheets and this material.
fn upload(session: &mut Session, sheets: Vec<Fetched>, light: Vec<Fetched>) -> Box<crate::SyncPut> {
    let job = job(session);
    let connection = session.connect("secret", b"").unwrap();
    let fetched = fetch(&job, super::klappe::example(), sheets).with_material(light);
    let taken = session.sync_take(crate::SyncFetched::new(connection, Ok(fetched)));
    let crate::SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };

    put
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
    let session = goes(&dir);

    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
    assert_eq!(media(&dir), 1);
    assert!(dir.path().join(format!("data/medien/{stays}.jpg")).exists());
    let home = session.home_view();
    assert_eq!((home.projects.len(), home.projects[0].id), (1, other));
}

// Review of #222: an app closed before the keystore answered left the password for good.
#[test]
fn the_password_is_named_until_the_keystore_let_it_go() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    session.remove_project(project).unwrap();
    drop(session);
    let secrets = wait(&dir).gone_secrets();
    assert!(secrets.len() == 1 && secrets[0].contains(&project.to_string()));

    let mut session = open_bare(dir.path(), GOES);
    assert_eq!(session.gone_secrets(), secrets, "after a restart too");
    session.secret_gone(&secrets[0]).unwrap();

    assert!(session.gone_secrets().is_empty());
    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
}

// Review of #222: what cannot be read is not empty.
#[test]
fn nothing_goes_while_the_accounts_cannot_be_read() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    session.remove_project(project).unwrap();
    drop(session);
    let file = dir.path().join("data/konten.yaml");
    let newer = "schema: 99\nprojects: {}\n";
    std::fs::write(&file, newer).unwrap();

    let session = wait(&dir);

    assert!(session.heads().of(project).is_some());
    assert_eq!(std::fs::read_to_string(file).unwrap(), newer);
    assert!(dir
        .path()
        .join(format!("data/medien/{medium}.jpg"))
        .exists());
}

#[test]
fn a_joined_project_never_comes_back_when_the_removal_breaks_off() {
    let dir = TempDir::new().unwrap();
    let (mut session, older, _) = filled(&dir);
    let younger = session.add_project("Q").unwrap().id();
    session.join_projects(older, younger).unwrap();
    session.remove_project(older).unwrap();
    drop(session);
    // The head of the younger one cannot go.
    let head = dir.path().join(format!("data/kopf-{younger}.yaml"));
    drop(open_bare(dir.path(), DUE));
    let mut session = open_bare(dir.path(), DUE);
    let text = std::fs::read(&head).unwrap();
    std::fs::remove_file(&head).unwrap();
    std::fs::create_dir(&head).unwrap();

    session.drop_projects(&[older]);
    drop(session);
    std::fs::remove_dir(&head).unwrap();
    std::fs::write(&head, text).unwrap();

    assert!(goes(&dir).home_view().projects.is_empty());
    assert_eq!(traces(&dir, older), Vec::<PathBuf>::new());
    assert!(!head.exists());
}

#[test]
fn a_backup_brings_a_project_back_that_left_the_phone() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    let kept = session.backup_text().unwrap();
    session.remove_project(project).unwrap();
    drop(session);
    let mut session = wait(&dir);
    assert!(session.home_view().projects.is_empty());

    std::fs::write(dir.path().join("out/kept.json"), kept).unwrap();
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
    let out = dir.path().join("out/day.zip");
    std::fs::write(&out, b"ZIP").unwrap();
    session
        .close_day(session.sheet().days[0].id, &out, &out)
        .unwrap();
    // The server holds it, so the trash may let the file go.
    let held = format!("schema: 1\nfiles:\n- {medium}.jpg\n");
    std::fs::write(dir.path().join("data/medienserver.yaml"), held).unwrap();
    drop(session);

    let session = wait(&dir);

    assert_eq!(session.heads().stored().len(), 1);
    let sheet = session.sheet();
    let close = session.close_of(&session.close_record(), sheet, sheet.days[0].id);
    assert_eq!(
        close.state,
        crate::CloseState::Unshared,
        "its day is still closed"
    );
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
    drop(goes(&dir));

    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
}

#[test]
fn nothing_goes_while_a_project_cannot_be_read() {
    for what in ["vfx-", "kopf-", "project-", "sucher-", "material-"] {
        let dir = TempDir::new().unwrap();
        let (mut session, project, medium) = filled(&dir);
        let other = session.add_project("Q").unwrap().id();
        session.remove_project(project).unwrap();
        drop(session);
        let file = dir.path().join(format!("data/{what}{other}.yaml"));
        std::fs::write(file, "schema: [unclosed").unwrap();

        let session = wait(&dir);

        assert!(session.heads().of(project).is_some(), "{what}");
        let photo = dir.path().join(format!("data/medien/{medium}.jpg"));
        assert!(photo.exists(), "{what}");
    }
}

// Review of #222: Licht's measurements are on this phone only. They are no project's, so the removal
// leaves their file alone, also one it could not read.
#[test]
fn a_project_goes_without_the_measurements() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    session.remove_project(project).unwrap();
    drop(session);
    let file = dir.path().join("data/licht.yaml");
    let newer = "schema: 99\nmeasurements: []\n";
    std::fs::write(&file, newer).unwrap();

    let session = wait(&dir);

    assert!(session.heads().of(project).is_none());
    assert_eq!(std::fs::read_to_string(file).unwrap(), newer);
}

// Review of #222: the copies of `auto/` kept the project, for good when it was the last one.
#[test]
fn the_safety_copies_keep_the_other_projects_only() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    let other = session.add_project("Q").unwrap().id();
    session.remove_project(project).unwrap();
    drop(session);
    let auto = dir.path().join("data/auto");
    std::fs::create_dir_all(&auto).unwrap();
    std::fs::write(auto.join(format!("schema-8-project-{project}.yaml")), "P").unwrap();
    std::fs::write(auto.join("auto-2026-12-04-080000.json"), "half {").unwrap();

    let mut session = goes_after_due(&dir);

    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
    let copies = session.safety_copies();
    assert!(copies.len() >= 2, "{copies:?}");
    session.remove_project(other).unwrap();
    session.merge_copy(&copies[0].name).unwrap();
    assert!(session
        .heads()
        .of(other)
        .is_some_and(|p| p.deleted.v.is_none()));
    assert!(session.heads().of(project).is_none());
}

#[test]
fn a_copy_of_the_last_project_goes_whole() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    session.remove_project(project).unwrap();
    drop(session);
    drop(open_bare(dir.path(), "2026-12-05T08:00:00+01:00"));

    let session = goes_after_due(&dir);

    assert!(session.safety_copies().is_empty());
}

// Review of #222: the photo came back from the folder, the LUT loaded here did not.
#[test]
fn files_made_here_come_back_from_the_folder() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    let server = Memory::default();
    let job = job(&session);
    let fetched = fetch(&job, super::klappe::example(), vec![]);
    let own = session.take_sync(fetched).unwrap().1.unwrap();
    let file = |bytes: &[u8]| Fetched {
        path: klappe_datenblatt::device_file(session.device()),
        bytes: bytes.to_vec(),
    };
    let sheet = file(&session.own_bytes(project).unwrap());
    let light = file(own.material().unwrap());
    upload(&mut session, vec![], vec![]).finished(&server);
    session.remove_project(project).unwrap();
    drop(session);
    let mut session = goes_after_due(&dir);
    assert_eq!(media(&dir), 0);

    session.add_project("P").unwrap();
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();
    session.set_certificates("off").unwrap();
    upload(&mut session, vec![sheet], vec![light]).finished(&server);

    let photo = dir.path().join(format!("data/medien/{medium}.jpg"));
    assert!(photo.exists());
    let here: Vec<bool> = session.light_luts().iter().map(|l| l.here).collect();
    assert_eq!(here, [true]);
}

// Review of #222: single media went by what could be read, so a photo another project shows too.
#[test]
fn no_medium_goes_while_a_project_cannot_be_read() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    let other = session.add_project("Q").unwrap().id();
    session.remove_project(project).unwrap();
    drop(session);
    let held = format!("schema: 1\nfiles:\n- {medium}.jpg\n");
    std::fs::write(dir.path().join("data/medienserver.yaml"), held).unwrap();
    let file = dir.path().join(format!("data/vfx-{other}.yaml"));
    std::fs::write(file, "schema: 99\n").unwrap();

    drop(wait(&dir));

    let photo = dir.path().join(format!("data/medien/{medium}.jpg"));
    assert!(photo.exists());
}

// Review of #225: the photo deleted alone, its project still there.
#[test]
fn no_medium_goes_while_stills_or_luts_cannot_be_read() {
    for (what, stays) in [("none-", false), ("sucher-", true), ("material-", true)] {
        let dir = TempDir::new().unwrap();
        let (mut session, project, medium) = filled(&dir);
        let other = session.add_project("Q").unwrap().id();
        session.open_project(project).unwrap();
        session.remove_media(medium).unwrap();
        drop(session);
        let held = format!("schema: 1\nfiles:\n- {medium}.jpg\n");
        std::fs::write(dir.path().join("data/medienserver.yaml"), held).unwrap();
        let file = dir.path().join(format!("data/{what}{other}.yaml"));
        std::fs::write(file, "schema: 99\n").unwrap();

        drop(wait(&dir));

        let photo = dir.path().join(format!("data/medien/{medium}.jpg"));
        assert_eq!(photo.exists(), stays, "{what}");
    }
}

#[test]
fn a_backup_right_after_does_not_name_the_project() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    session.add_project("Q").unwrap();
    session.remove_project(project).unwrap();
    drop(session);
    let held = format!("schema: 1\nfiles:\n- {medium}.jpg\n");
    let record = dir.path().join("data/medienserver.yaml");
    std::fs::write(&record, held).unwrap();

    let text = wait(&dir).backup_text().unwrap();

    assert!(!text.contains(&project.to_string()));
    let held = std::fs::read_to_string(record).unwrap();
    assert!(!held.contains(&medium.to_string()), "{held}");
}

/// Two projects of `schema8/`; the third is joined into the first.
const OLD: Uuid = Uuid::from_u128(0x4154f89b_9ba1_46c8_9aff_30e06eb3568d);
const OLD_APART: Uuid = Uuid::from_u128(0x7795aa9e_bd96_4525_b338_3929bf26701b);

/// A safety copy as the app of schema 8 wrote it: whole projects, no other part.
fn old_copy(auto: &std::path::Path) {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/tests/schema8");
    let files = std::fs::read_dir(folder)
        .unwrap()
        .map(|f| f.unwrap().path());
    let projects: Vec<serde_json::Value> = files
        .filter(|f| f.to_string_lossy().contains("project-"))
        .map(|f| serde_norway::from_str(&std::fs::read_to_string(f).unwrap()).unwrap())
        .collect();
    let copy = json!({ "schema": 8, "projects": projects }).to_string();
    std::fs::create_dir_all(auto).unwrap();
    std::fs::write(auto.join("auto-2026-12-04-080000.json"), copy).unwrap();
}

// Second review of #222: a copy of an older schema was written anew with empty parts, which no
// reader takes.
#[test]
fn a_copy_of_schema_8_can_still_be_joined() {
    let dir = TempDir::new().unwrap();
    let auto = dir.path().join("data/auto");
    old_copy(&auto);
    let (mut session, project, _) = filled(&dir);
    session.remove_project(project).unwrap();
    session.forget_copies(&[project]).unwrap();
    session.forget_copies(&[OLD_APART]).unwrap();

    session.merge_copy("auto-2026-12-04-080000.json").unwrap();

    assert!(session.heads().of(OLD).is_some());
    assert!(session.heads().of(OLD_APART).is_none());
}

#[test]
fn a_copy_this_app_does_not_know_stays_as_it_is() {
    let dir = TempDir::new().unwrap();
    let (session, project, _) = filled(&dir);
    let auto = dir.path().join("data/auto");
    std::fs::create_dir_all(&auto).unwrap();
    let copies = [
        json!([]),
        json!({ "backup": 1, "heads": {} }),
        json!({ "backup": 99, "projects": [{ "id": project }] }),
        json!({ "schema": 99, "projects": [{ "id": project }] }),
    ];
    for (n, copy) in copies.iter().enumerate() {
        let file = auto.join(format!("auto-2026-12-04-08000{n}.json"));
        std::fs::write(&file, copy.to_string()).unwrap();

        session.forget_copies(&[project]).unwrap();

        assert_eq!(std::fs::read_to_string(file).unwrap(), copy.to_string());
    }
}

// Second review of #222: an export and a backup lay there for good.
#[test]
fn what_was_handed_on_goes_too() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, _) = filled(&dir);
    session.export_day(session.sheet().days[0].id).unwrap();
    session.backup().unwrap();
    session.remove_project(project).unwrap();
    drop(session);

    drop(goes_after_due(&dir));

    let left = std::fs::read_dir(dir.path().join("out")).unwrap().count();
    assert_eq!(left, 0);
}

// A crash in the middle of a write leaves the half file beside the whole one.
#[test]
fn half_written_files_go_too() {
    let dir = TempDir::new().unwrap();
    let (mut session, project, medium) = filled(&dir);
    session.remove_project(project).unwrap();
    drop(session);
    let data = dir.path().join("data");
    std::fs::create_dir_all(data.join("auto")).unwrap();
    for file in [
        format!("vfx-{project}.yaml.tmp"),
        format!("kopf-{project}.yaml.tmp"),
        format!("medien/{medium}.jpg.tmp"),
        "auto/half.tmp".to_string(),
    ] {
        std::fs::write(data.join(file), project.to_string()).unwrap();
    }
    // That day has its copy: none is written over the half one.
    std::fs::write(data.join("auto/auto-2026-12-18-070000.json"), "{}").unwrap();
    std::fs::write(data.join("auto/auto-2026-12-19-070000.json"), "{}").unwrap();

    drop(goes_after_due(&dir));

    assert_eq!(traces(&dir, project), Vec::<PathBuf>::new());
    assert_eq!(media(&dir), 0);
}
