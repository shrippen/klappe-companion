//! The sync status of the project shown (LF-75): last upload, edits that wait.

use super::klappe::linked;
use super::sync::{fetched, job, with_account};
use super::*;
use crate::{SyncOutcome, SyncStatus, SyncStep};

/// A sync whose upload worked: the take, then what `SyncPut::run` hands back.
fn synced(session: &mut Session) {
    let job = job(session);
    let taken = session.sync_take(fetched(session, &job, vec![]));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };

    session.sync_done(&put.uploaded());
}

#[test]
fn project_without_link_shows_nothing() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    assert_eq!(session.sync_status().unwrap(), SyncStatus::default());
}

#[test]
fn linked_project_never_synced_has_no_time_and_all_of_it_waits() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let status = session.sync_status().unwrap();

    assert_eq!(
        status,
        SyncStatus {
            linked: true,
            last: String::new(),
            waiting: true
        }
    );
}

#[test]
fn synced_project_shows_the_time() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);

    synced(&mut session);

    let status = session.sync_status().unwrap();
    assert!(status.linked);
    assert_eq!(status.last, "21:30");
    assert!(!status.waiting);
}

#[test]
fn edit_after_the_sync_waits_until_the_next_sync() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    synced(&mut session);

    session.add_day("DT07").unwrap();

    assert!(session.sync_status().unwrap().waiting);
    synced(&mut session);
    assert!(!session.sync_status().unwrap().waiting);
}

#[test]
fn another_day_shows_the_date_too() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    synced(&mut session);
    drop(session);

    let again = open_at(dir.path(), "2026-12-04T09:00:00+01:00");

    assert_eq!(again.sync_status().unwrap().last, "3.12. 21:30");
}

#[test]
fn failed_sync_records_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let job = job(&session);
    let taken = session.sync_take(fetched(&session, &job, vec![]));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };
    let up = put.uploaded();

    session.sync_done(&SyncOutcome {
        key: "ui.error.account_address",
        ..up
    });

    assert_eq!(session.sync_status().unwrap().last, "");
}

#[test]
fn status_is_kept_out_of_the_backup() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    synced(&mut session);
    let record = dir.path().join("data/abgleich.yaml");
    assert!(record.is_file());

    let backup = std::fs::read_to_string(session.backup().unwrap()).unwrap();

    let recorded = std::fs::read_to_string(record).unwrap();
    assert!(recorded.contains(NOW));
    assert!(!backup.contains(NOW));
}

#[test]
fn relinking_to_another_folder_starts_the_status_over() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    synced(&mut session);

    session.link_klappe("Filme/Anderes.klappe").unwrap();

    let status = session.sync_status().unwrap();
    assert_eq!(status.last, "");
    assert!(status.waiting);
}

#[test]
fn upload_finished_after_a_relink_is_not_recorded() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let job = job(&session);
    let taken = session.sync_take(fetched(&session, &job, vec![]));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };
    session.link_klappe("Filme/Anderes.klappe").unwrap();

    session.sync_done(&put.uploaded());

    assert_eq!(session.sync_status().unwrap().last, "");
}

#[test]
fn upload_of_an_old_link_is_not_recorded_when_it_comes_back() {
    // The old upload ends while another folder is linked; linking the first folder again must
    // not show that upload as this link's.
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let folder = job(&session).link().folder.clone();
    let job = job(&session);
    let taken = session.sync_take(fetched(&session, &job, vec![]));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };
    session.link_klappe("Filme/Anderes.klappe").unwrap();
    session.sync_done(&put.uploaded());

    session.link_klappe(&folder).unwrap();

    assert_eq!(session.sync_status().unwrap().last, "");
}

#[test]
fn unreadable_status_counts_as_never_synced_and_is_written_anew() {
    // An earlier form of the record (no folder) is only a hint lost, not a failure.
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let project = job(&session).link().project;
    let old: serde_norway::Value = serde_norway::from_str(&format!(
        "projects:\n  {project}:\n    at: x\n    high: 0\n"
    ))
    .unwrap();
    session.store().save("abgleich", &old).unwrap();

    assert_eq!(session.sync_status().unwrap().last, "");
    synced(&mut session);
    assert_eq!(session.sync_status().unwrap().last, "21:30");
}

#[test]
fn record_from_before_the_media_count_is_still_read() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    synced(&mut session);
    let project = job(&session).link().project;
    let folder = job(&session).link().folder.clone();
    let high = session.group_high(project);
    let old = format!(
        "projects:\n  {project}:\n    folder: {folder}\n    at: '{NOW}'\n    high: {}\n",
        serde_norway::to_string(&high).unwrap().trim()
    );
    std::fs::write(dir.path().join("data/abgleich.yaml"), old).unwrap();

    let status = session.sync_status().unwrap();

    assert_eq!(status.last, "21:30");
    assert!(!status.waiting);
}

/// The files of the data folder that stay on the device (ARCHITECTURE.md): none may go into
/// Android's backup or device transfer.
#[test]
fn android_rules_keep_the_device_files_out() {
    let xml = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/android/res/xml");
    for file in ["data_extraction_rules.xml", "backup_rules.xml"] {
        let text = std::fs::read_to_string(xml.join(file)).unwrap();
        for kept in [
            "device",
            "konto",
            "konten",
            "klappe",
            "abgleich",
            "tagesabschluss",
            "geraet",
            "geraete",
        ] {
            let path = format!("data/{kept}.yaml");
            let excluded = text.matches(&format!("path=\"{path}\"")).count();
            let wanted = if file == "backup_rules.xml" { 1 } else { 2 };
            assert_eq!(excluded, wanted, "{file}: {path}");
        }
        for folder in ["klappe", "medien"] {
            let path = format!("data/{folder}/");
            let excluded = text.matches(&format!("path=\"{path}\"")).count();
            let wanted = if file == "backup_rules.xml" { 1 } else { 2 };
            assert_eq!(excluded, wanted, "{file}: {path}");
        }
    }
}
