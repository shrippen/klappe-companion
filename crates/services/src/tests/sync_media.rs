//! The media step of the sync (LF-79): upload of own files, download of the others', against
//! a server kept in memory.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use klappe_datenblatt::{device_file, device_yaml, MediaKind};
use klappe_remote::{Entry, EntryKind, Fetched, RemoteError};

use super::sync::{fetched, job, with_account};
use super::*;
use crate::sync_media::MediaRemote;
use crate::{SyncOutcome, SyncPut, SyncStep};

const PHOTO: &[u8] = b"PHOTO-BYTES";
const EARLIER: &str = "2026-12-01T08:00:00+01:00";

/// A WebDAV server in memory: files by path, folders, and a count of the PUTs.
#[derive(Default)]
pub(super) struct Memory {
    pub(super) files: RefCell<BTreeMap<String, Vec<u8>>>,
    folders: RefCell<Vec<String>>,
    puts: Cell<usize>,
    down: Cell<bool>,
    /// Paths with this in them are refused by PUT and GET (a full quota, a broken file).
    refuse: RefCell<String>,
    /// Refused requests end as a lost connection (the login error ends a phase like it).
    lost: Cell<bool>,
    /// Requests PUT and GET refused.
    tried: Cell<usize>,
}

impl Memory {
    fn refused(&self, path: &str) -> bool {
        let part = self.refuse.borrow();
        let refused = !part.is_empty() && path.contains(part.as_str());
        if refused {
            self.tried.set(self.tried.get() + 1);
        }

        refused
    }

    fn failure(&self, path: &str) -> RemoteError {
        if self.lost.get() {
            return RemoteError::Login;
        }

        RemoteError::Status {
            method: "TEST",
            path: path.to_string(),
            status: 500,
        }
    }
}

impl MediaRemote for Memory {
    fn list(&self, folder: &str) -> Result<Option<Vec<Entry>>, RemoteError> {
        if self.down.get() {
            return Err(self.failure(folder));
        }
        if !self.folders.borrow().contains(&folder.to_string()) {
            return Ok(None);
        }

        let prefix = format!("{folder}/");
        let files = self.files.borrow();
        let entries = files
            .keys()
            .filter_map(|path| path.strip_prefix(&prefix))
            .map(|name| Entry {
                name: name.to_string(),
                kind: EntryKind::File,
                etag: String::new(),
                size: None,
                modified: String::new(),
            })
            .collect();

        Ok(Some(entries))
    }

    fn get(&self, path: &str) -> Result<Option<Vec<u8>>, RemoteError> {
        if self.down.get() || self.refused(path) {
            return Err(self.failure(path));
        }

        Ok(self.files.borrow().get(path).cloned())
    }

    fn put(&self, path: &str, bytes: &[u8]) -> Result<(), RemoteError> {
        if self.down.get() || self.refused(path) {
            return Err(self.failure(path));
        }
        self.puts.set(self.puts.get() + 1);
        self.files
            .borrow_mut()
            .insert(path.to_string(), bytes.to_vec());

        Ok(())
    }

    fn make_folder(&self, folder: &str) -> Result<(), RemoteError> {
        self.folders.borrow_mut().push(folder.to_string());

        Ok(())
    }
}

/// Attaches a photo to a take of the session's project.
fn photo(dir: &TempDir, session: &mut Session, take: Uuid, name: &str) -> Uuid {
    std::fs::create_dir_all(dir.path().join("out")).unwrap();
    std::fs::write(dir.path().join("out").join(name), PHOTO).unwrap();

    session.attach_media(take, MediaKind::Photo, name).unwrap()
}

/// The session's own file, as another device would fetch it.
fn device_fetched(session: &Session) -> Fetched {
    Fetched {
        path: device_file(session.device()),
        bytes: device_yaml(&session.stored()).unwrap().into_bytes(),
    }
}

/// The sync of `session` up to the media step, with the device files of the others.
fn put_of(session: &mut Session, others: Vec<Fetched>) -> SyncPut {
    let job = job(session);
    let taken = session.sync_take(fetched(session, &job, others));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };

    *put
}

fn report(outcome: &SyncOutcome) -> (usize, usize) {
    let report = outcome.report.as_ref().unwrap();

    (report.media_up, report.media_down)
}

/// A linked session with a take, and a medium of its own.
fn own(dir: &TempDir) -> (Session, Uuid) {
    let mut session = with_account(dir);
    let day = session.add_day("DT01").unwrap().id();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();
    let medium = photo(dir, &mut session, take, "a.jpg");

    (session, medium)
}

/// Another device that has a medium on a take; `(its session, its medium, its device file)`.
fn other(dir: &TempDir) -> (Session, Uuid, Fetched) {
    let mut other = open_bare(dir.path(), EARLIER);
    other.add_project("Q").unwrap();
    let day = other.add_day("DT02").unwrap().id();
    let take = other.open_first(day, "1", "1", &json!({})).unwrap();
    let medium = photo(dir, &mut other, take, "b.jpg");

    let file = device_fetched(&other);
    (other, medium, file)
}

#[test]
fn own_file_the_server_lacks_goes_up_once() {
    let dir = TempDir::new().unwrap();
    let (mut session, medium) = own(&dir);
    let server = Memory::default();
    let path = format!(
        "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}/{medium}.jpg",
        session.device()
    );

    let first = put_of(&mut session, vec![]).finished(&server);

    assert_eq!(server.files.borrow().get(&path), Some(&PHOTO.to_vec()));
    assert_eq!(report(&first), (0, 0));
    let second = put_of(&mut session, vec![]).finished(&server);
    assert_eq!(server.puts.get(), 1, "the second sync uploads nothing");
    assert_eq!(report(&second), (0, 0));
}

#[test]
fn an_own_medium_without_its_file_comes_back_from_the_servers_own_folder() {
    let dir = TempDir::new().unwrap();
    let (mut session, medium) = own(&dir);
    let server = Memory::default();
    put_of(&mut session, vec![]).finished(&server);
    // The purge of LF-63 removed the file; another device restored the medium since.
    let name = format!("{medium}.jpg");
    session.store().forget_media(&name).unwrap();
    assert!(session.store().media_path(&name).unwrap().is_none());

    let outcome = put_of(&mut session, vec![]).finished(&server);

    assert_eq!(report(&outcome), (0, 0));
    let kept = session.store().read_media(&name).unwrap();
    assert_eq!(kept, Some(PHOTO.to_vec()));
    assert_eq!(server.puts.get(), 1, "nothing is uploaded again");
}

#[test]
fn the_files_of_media_of_a_deleted_owner_are_not_fetched() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut session, medium) = own(&dir);
    let (mut other, other_medium, _) = other(&other_dir);
    let other_take = other.stored()[0].takes[0].id;
    other.delete("take", other_take).unwrap();
    let file = device_fetched(&other);
    let take = session.stored()[0].takes[0].id;
    session.delete("take", take).unwrap();
    let name = format!("{medium}.jpg");
    session.store().forget_media(&name).unwrap();
    let server = Memory::default();
    let own_path = format!(
        "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}/{name}",
        session.device()
    );
    let theirs = format!(
        "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}/{other_medium}.jpg",
        other.device()
    );
    server.files.borrow_mut().insert(own_path, PHOTO.to_vec());
    server.files.borrow_mut().insert(theirs, PHOTO.to_vec());

    let outcome = put_of(&mut session, vec![file]).finished(&server);

    assert_eq!(report(&outcome), (0, 0));
    assert!(session.store().media_path(&name).unwrap().is_none());
    let other_name = format!("{other_medium}.jpg");
    assert!(session.store().media_path(&other_name).unwrap().is_none());
}

#[test]
fn the_sync_records_which_own_files_the_server_holds() {
    let dir = TempDir::new().unwrap();
    let (mut session, medium) = own(&dir);
    let server = Memory::default();

    let outcome = put_of(&mut session, vec![]).finished(&server);
    session.sync_done(&outcome);

    let text = std::fs::read_to_string(dir.path().join("data/medienserver.yaml")).unwrap();
    assert!(text.contains(&format!("{medium}.jpg")), "{text}");
}

#[test]
fn an_own_medium_the_server_lacks_is_not_waiting_to_come_down() {
    let dir = TempDir::new().unwrap();
    let (mut session, medium) = own(&dir);
    session
        .store()
        .forget_media(&format!("{medium}.jpg"))
        .unwrap();
    let server = Memory::default();

    let outcome = put_of(&mut session, vec![]).finished(&server);

    assert_eq!(report(&outcome), (0, 0));
}

#[test]
fn file_of_another_device_comes_down_once_it_is_there() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = with_account(&dir);
    let (other, medium, file) = other(&other_dir);
    let server = Memory::default();
    let name = format!("{medium}.jpg");
    let path = format!(
        "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}/{name}",
        other.device()
    );

    let early = put_of(&mut session, vec![file.clone()]).finished(&server);

    assert_eq!(report(&early), (0, 1), "404 means later");
    assert_eq!(early.media_came, 0);
    assert!(session.store().media_path(&name).unwrap().is_none());

    server.files.borrow_mut().insert(path, PHOTO.to_vec());
    let late = put_of(&mut session, vec![file]).finished(&server);

    assert_eq!(report(&late), (0, 0));
    assert_eq!(late.media_came, 1, "the pages must read again");
    let kept = session.store().read_media(&name).unwrap();
    assert_eq!(kept, Some(PHOTO.to_vec()));
}

#[test]
fn deleted_media_are_neither_uploaded_nor_downloaded() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut session, medium) = own(&dir);
    let (mut other, other_medium, _) = other(&other_dir);
    other.remove_media(other_medium).unwrap();
    let file = device_fetched(&other);
    session.remove_media(medium).unwrap();
    let server = Memory::default();

    let outcome = put_of(&mut session, vec![file]).finished(&server);

    assert_eq!(report(&outcome), (0, 0));
    assert_eq!(server.puts.get(), 0);
    assert!(server.folders.borrow().is_empty());
}

#[test]
fn failing_media_step_leaves_the_sync_done_and_the_files_waiting() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut session, _) = own(&dir);
    let (_other, _, file) = other(&other_dir);
    let server = Memory::default();
    server.down.set(true);

    let outcome = put_of(&mut session, vec![file]).finished(&server);

    assert_eq!(outcome.key, "");
    assert!(outcome.done.is_some());
    assert_eq!(report(&outcome), (1, 1));
}

#[test]
fn status_waits_until_the_own_media_are_up() {
    let dir = TempDir::new().unwrap();
    let (mut session, _) = own(&dir);
    let server = Memory::default();

    server.down.set(true);
    let outcome = put_of(&mut session, vec![]).finished(&server);
    session.sync_done(&outcome);
    assert!(session.sync_status().unwrap().waiting);

    server.down.set(false);
    let outcome = put_of(&mut session, vec![]).finished(&server);
    session.sync_done(&outcome);
    assert!(!session.sync_status().unwrap().waiting);
}

#[test]
fn refused_upload_does_not_skip_the_downloads() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut session, medium) = own(&dir);
    let (other, other_medium, file) = other(&other_dir);
    let server = Memory::default();
    server.files.borrow_mut().insert(
        format!(
            "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}/{other_medium}.jpg",
            other.device()
        ),
        PHOTO.to_vec(),
    );
    *server.refuse.borrow_mut() = format!("{medium}.jpg");

    let outcome = put_of(&mut session, vec![file]).finished(&server);

    assert_eq!(report(&outcome), (1, 0));
    let name = format!("{other_medium}.jpg");
    assert!(session.store().media_path(&name).unwrap().is_some());
}

#[test]
fn one_refused_upload_does_not_stop_the_other_files() {
    let dir = TempDir::new().unwrap();
    let (mut session, first) = own(&dir);
    let take = session.stored()[0].takes[0].id;
    let second = photo(&dir, &mut session, take, "c.jpg");
    let server = Memory::default();
    *server.refuse.borrow_mut() = format!("{first}.jpg");

    let outcome = put_of(&mut session, vec![]).finished(&server);

    assert_eq!(report(&outcome), (1, 0));
    assert_eq!(server.puts.get(), 1);
    let up = server
        .files
        .borrow()
        .keys()
        .any(|k| k.contains(&second.to_string()));
    assert!(up);
}

#[test]
fn one_refused_download_does_not_stop_the_other_files() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = with_account(&dir);
    let (mut other, early, _) = other(&other_dir);
    let take = other.stored()[0].takes[0].id;
    let late = photo(&other_dir, &mut other, take, "d.jpg");
    let server = Memory::default();
    let theirs = format!(
        "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}",
        other.device()
    );
    for id in [early, late] {
        let path = format!("{theirs}/{id}.jpg");
        server.files.borrow_mut().insert(path, PHOTO.to_vec());
    }
    *server.refuse.borrow_mut() = format!("{early}.jpg");

    let outcome = put_of(&mut session, vec![device_fetched(&other)]).finished(&server);

    assert_eq!(report(&outcome), (0, 1));
    assert!(session
        .store()
        .media_path(&format!("{late}.jpg"))
        .unwrap()
        .is_some());
}

#[test]
fn lost_connection_ends_the_phase_and_counts_the_rest_as_waiting() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut session, _) = own(&dir);
    let take = session.stored()[0].takes[0].id;
    photo(&dir, &mut session, take, "c.jpg");
    let (mut other, _, _) = other(&other_dir);
    let take = other.stored()[0].takes[0].id;
    photo(&other_dir, &mut other, take, "d.jpg");
    let server = Memory::default();
    *server.refuse.borrow_mut() = ".jpg".to_string();
    server.lost.set(true);
    for id in other.stored()[0].media.iter().map(|m| m.id) {
        let path = format!(
            "Filme/Wartburg.klappe/unterwegs/vfx/medien/{}/{id}.jpg",
            other.device()
        );
        server.files.borrow_mut().insert(path, PHOTO.to_vec());
    }

    let outcome = put_of(&mut session, vec![device_fetched(&other)]).finished(&server);

    assert_eq!(report(&outcome), (2, 2));
    assert_eq!(
        server.tried.get(),
        2,
        "one request per phase, then it stops"
    );
}

#[test]
fn an_unreadable_record_of_held_files_is_written_anew_by_the_sync() {
    let dir = TempDir::new().unwrap();
    let (mut session, medium) = own(&dir);
    std::fs::write(dir.path().join("data/medienserver.yaml"), "{{{ not yaml: [").unwrap();
    let server = Memory::default();

    let outcome = put_of(&mut session, vec![]).finished(&server);
    session.sync_done(&outcome);

    let text = std::fs::read_to_string(dir.path().join("data/medienserver.yaml")).unwrap();
    assert!(text.contains(&format!("{medium}.jpg")), "{text}");
}
