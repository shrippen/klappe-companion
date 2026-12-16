//! The sync with the linked Klappe project, from the fetched files on: what is kept, merged,
//! joined and written.

use klappe_datenblatt::{device_file, device_yaml, read_device};
use klappe_remote::Fetched;

use super::klappe::{example, linked};
use super::*;
use crate::{KlappeFiles, ServiceError};
use crate::{SyncFetch, SyncFetched, SyncJob, SyncStep};

/// Earlier than `NOW`: the other device's project is the older one.
const EARLIER: &str = "2026-12-01T08:00:00+01:00";

/// Another device with project "Q" and day "DT01", and its device file.
fn other_device(dir: &TempDir) -> (Session, Fetched) {
    let mut other = open_bare(dir.path(), EARLIER);
    other.add_project("Q").unwrap();
    other.add_day("DT01").unwrap();
    let file = Fetched {
        path: device_file(other.device()),
        bytes: device_yaml(&other.stored()).unwrap().into_bytes(),
    };

    (other, file)
}

pub(super) fn job(session: &Session) -> SyncJob {
    session.sync_job().unwrap().unwrap()
}

pub(super) fn fetch(job: &SyncJob, klappe: Vec<Fetched>, devices: Vec<Fetched>) -> SyncFetch {
    SyncFetch::new(job.clone(), KlappeFiles::new(job.link(), klappe), devices)
}

fn day_names(session: &Session) -> Vec<String> {
    session.view()[0]
        .days
        .iter()
        .map(|d| d.name.v.clone())
        .collect()
}

#[test]
fn project_without_link_has_no_sync() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    assert!(session.sync_job().unwrap().is_none());
}

#[test]
fn other_devices_project_is_joined_into_the_linked_one() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = linked(&dir);
    let (_other, file) = other_device(&other_dir);
    let job = job(&session);
    assert!(job.own().ends_with(".yaml"));

    let (report, upload) = session
        .take_sync(fetch(&job, example(), vec![file]))
        .unwrap();

    assert_eq!(report.devices, 1);
    assert!(report.refused.is_empty());
    assert_eq!(report.klappe, "");
    assert_eq!(report.key(), "", "a sync that wrote its file went well");
    assert_eq!(serde_json::to_value(&report).unwrap()["partly"], false);
    assert_eq!(session.view().len(), 1, "one project, the other joined in");
    assert_eq!(day_names(&session), ["DT01"]);
    // The folder is the project: it keeps its id and name, whoever began first.
    assert_eq!(session.view()[0].id, job.link().project);
    assert_eq!(session.project_name(), "P");
    assert_eq!(session.klappe_link().unwrap().as_ref(), Some(job.link()));
    assert_eq!(session.shot_choices().unwrap().len(), 5);
    let written = read_device(std::str::from_utf8(upload.unwrap().bytes()).unwrap()).unwrap();
    assert_eq!(written.len(), 2, "both sheets go into this device's file");
}

#[test]
fn second_sync_with_the_same_files_changes_nothing() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = linked(&dir);
    let (_other, file) = other_device(&other_dir);
    session
        .take_sync(fetch(&job(&session), example(), vec![file.clone()]))
        .unwrap();
    let stored = session.stored();

    session
        .take_sync(fetch(&job(&session), example(), vec![file]))
        .unwrap();

    assert_eq!(session.stored(), stored);
}

#[test]
fn own_file_with_conflict_markers_is_neither_read_nor_written() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let job = job(&session);
    let own = Fetched {
        path: job.own().to_string(),
        bytes: b"schema: 4\n<<<<<<< HEAD\nprojects: []\n".to_vec(),
    };

    let (report, upload) = session
        .take_sync(fetch(&job, example(), vec![own]))
        .unwrap();

    assert!(upload.is_none());
    assert!(!report.upload);
    assert_eq!(report.refused, [job.own()]);
    assert_eq!(report.key(), "ui.error.klappe_not_uploaded");
}

#[test]
fn newer_file_of_another_device_is_named_and_left_out() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let job = job(&session);
    let newer = Fetched {
        path: "0000beef.yaml".into(),
        bytes: b"schema: 99\nprojects: []\n".to_vec(),
    };

    let (report, upload) = session
        .take_sync(fetch(&job, example(), vec![newer]))
        .unwrap();

    assert_eq!(report.refused, ["0000beef.yaml"]);
    assert_eq!(report.devices, 0);
    assert!(
        upload.is_some(),
        "another device's file does not stop this one's"
    );
    assert_eq!(
        serde_json::to_value(&report).unwrap()["partly"],
        true,
        "went up, but a file was left out"
    );
}

#[test]
fn unreadable_klappe_project_is_named_and_the_files_still_merged() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = linked(&dir);
    let (_other, file) = other_device(&other_dir);
    let mut broken = example();
    for f in &mut broken {
        if f.path == "szenen.toml" {
            f.bytes = b"[[szene]\n".to_vec();
        }
    }

    let (report, upload) = session
        .take_sync(fetch(&job(&session), broken, vec![file]))
        .unwrap();

    assert_eq!(report.klappe, "ui.error.klappe");
    assert_eq!(report.devices, 1);
    assert_eq!(day_names(&session), ["DT01"]);
    assert_eq!(
        session.shot_choices().unwrap().len(),
        5,
        "the last copy stays"
    );
    assert!(
        upload.is_some(),
        "the folder was read as a Klappe project before"
    );
}

#[test]
fn folder_never_read_as_klappe_project_gets_no_device_file() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = open(&dir);
    session.link_klappe("Filme").unwrap();
    let (_other, file) = other_device(&other_dir);
    let not_klappe = vec![Fetched {
        path: "Notizen.txt".to_string(),
        bytes: b"kein Projekt".to_vec(),
    }];

    let (report, upload) = session
        .take_sync(fetch(&job(&session), not_klappe, vec![file]))
        .unwrap();

    assert_eq!(report.klappe, "ui.error.klappe");
    assert!(
        upload.is_none(),
        "nothing is written into a folder that is no Klappe project"
    );
    assert_eq!(report.key(), "ui.error.klappe_no_copy");
    assert_eq!(day_names(&session), ["DT01"]);
}

#[test]
fn sync_of_a_link_changed_meanwhile_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let job = job(&session);
    session.link_klappe("Filme/Anderes.klappe").unwrap();

    let taken = session.take_sync(fetch(&job, example(), Vec::new()));

    assert!(matches!(taken, Err(ServiceError::LinkChanged)));
}

#[test]
fn relink_after_a_join_changes_the_one_link() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = linked(&dir);
    let (_other, file) = other_device(&other_dir);
    let first = job(&session);
    session
        .take_sync(fetch(&first, example(), vec![file]))
        .unwrap();

    session.link_klappe("Filme/Anderes.klappe").unwrap();

    let link = session.klappe_link().unwrap().unwrap();
    assert_eq!(link.folder, "Filme/Anderes.klappe");
    assert_eq!(
        link.project,
        first.link().project,
        "the same link, not a second one"
    );
    assert!(
        session.shot_choices().unwrap().is_empty(),
        "the old folder's copy is gone"
    );
}

#[test]
fn a_third_device_after_the_first_join_is_joined_too() {
    let dirs = [
        TempDir::new().unwrap(),
        TempDir::new().unwrap(),
        TempDir::new().unwrap(),
    ];
    let mut session = linked(&dirs[0]);
    let (_b, b_file) = other_device(&dirs[1]);
    session
        .take_sync(fetch(&job(&session), example(), vec![b_file.clone()]))
        .unwrap();
    // A new installation the next day, with a project of its own.
    let mut c = open_bare(dirs[2].path(), "2026-12-04T08:00:00+01:00");
    c.add_project("R").unwrap();
    c.add_day("DT02").unwrap();
    let c_file = Fetched {
        path: device_file(c.device()),
        bytes: device_yaml(&c.stored()).unwrap().into_bytes(),
    };

    let (report, _) = session
        .take_sync(fetch(&job(&session), example(), vec![b_file, c_file]))
        .unwrap();

    assert_eq!(report.devices, 2);
    assert_eq!(session.view().len(), 1);
    let mut days = day_names(&session);
    days.sort();
    assert_eq!(days, ["DT01", "DT02"]);
}

/// A session whose project is linked and which has an account; its server is never asked.
pub(super) fn with_account(dir: &TempDir) -> Session {
    let mut session = linked(dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();
    session.set_certificates("off").unwrap();

    session
}

/// What another device syncs of the project "Q", older than any here, which `session` knows from
/// its backup: the sync then joins its own linked project into that one.
pub(super) fn older_of_both(session: &mut Session, dir: &TempDir) -> Fetched {
    let other_dir = TempDir::new().unwrap();
    let mut other = open_bare(other_dir.path(), "2026-12-01T08:00:00+01:00");
    other.add_project("Q").unwrap();
    super::transfer::hand_over(&other, &other_dir, dir, "q.json");
    session.import("q.json", "merge").unwrap();

    Fetched {
        path: device_file(other.device()),
        bytes: device_yaml(&other.stored()).unwrap().into_bytes(),
    }
}

pub(super) fn fetched(session: &Session, job: &SyncJob, files: Vec<Fetched>) -> SyncFetched {
    let connection = session.connect("secret", b"").unwrap();

    SyncFetched::new(connection, Ok(fetch(job, example(), files)))
}

#[test]
fn start_without_link_names_the_missing_klappe_project() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session
        .set_account("https://cloud.example/dav/", "anna")
        .unwrap();

    let started = session.sync_start("secret", b"");

    assert_eq!(started.unwrap_err().key, "ui.error.klappe_missing");
}

#[test]
fn start_without_account_names_the_address() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let started = session.sync_start("secret", b"");
    let outcome = started.unwrap_err();

    assert_eq!(outcome.key, "ui.error.account_address");
    assert!(outcome.report.is_none());
}

#[test]
fn start_with_link_and_account_is_ready_to_fetch() {
    let dir = TempDir::new().unwrap();
    let session = with_account(&dir);

    assert!(session.sync_start("secret", b"").is_ok());
}

#[test]
fn take_of_a_fetch_goes_on_to_upload_and_the_pages_read_again() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = with_account(&dir);
    let (_other, file) = other_device(&other_dir);
    let job = job(&session);

    let taken = session.sync_take(fetched(&session, &job, vec![file]));

    assert!(taken.changed);
    assert!(matches!(taken.step, SyncStep::Upload(_)));
    assert_eq!(day_names(&session), ["DT01"]);
}

#[test]
fn take_without_upload_ends_with_the_reports_key() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let job = job(&session);
    let own = Fetched {
        path: job.own().to_string(),
        bytes: b"schema: 4\n<<<<<<< HEAD\nprojects: []\n".to_vec(),
    };

    let taken = session.sync_take(fetched(&session, &job, vec![own]));

    assert!(taken.changed, "the copy and merge may have been saved");
    let SyncStep::Done(outcome) = taken.step else {
        panic!("no upload expected");
    };
    assert_eq!(outcome.key, "ui.error.klappe_not_uploaded");
    assert_eq!(outcome.report.unwrap().refused, [job.own()]);
}

#[test]
fn take_of_a_failed_fetch_ends_with_its_key_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let connection = session.connect("secret", b"").unwrap();
    let stored = session.stored();
    let failed = SyncFetched::new(connection, Err(ServiceError::NoFolder));

    let taken = session.sync_take(failed);

    assert!(!taken.changed);
    let SyncStep::Done(outcome) = taken.step else {
        panic!("a failed fetch ends the sync");
    };
    assert_eq!(outcome.key, "ui.error.account_address");
    assert!(outcome.report.is_none());
    assert_eq!(session.stored(), stored);
}

#[test]
fn take_of_a_link_changed_meanwhile_leaves_the_pages_alone() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let job = job(&session);
    let stale = fetched(&session, &job, Vec::new());
    session.link_klappe("Filme/Anderes.klappe").unwrap();

    let taken = session.sync_take(stale);

    assert!(!taken.changed);
    let SyncStep::Done(outcome) = taken.step else {
        panic!("a refused fetch ends the sync");
    };
    assert_eq!(outcome.key, "ui.error.gone");
}
