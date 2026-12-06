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
fn linked_project_never_synced_has_no_time_and_nothing_waits() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let status = session.sync_status().unwrap();

    assert_eq!(
        status,
        SyncStatus {
            linked: true,
            last: String::new(),
            waiting: false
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
