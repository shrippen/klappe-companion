//! The stills between the devices of a project (E-30): `unterwegs/sucher/`, against a server kept
//! in memory.

use klappe_datenblatt::{device_file, device_yaml};
use klappe_remote::Fetched;

use super::klappe::example;
use super::sucher::{keep, PICTURE};
use super::sync::{fetch, job, with_account};
use super::sync_media::Memory;
use super::*;
use crate::sync::SyncUpload;
use crate::sync_media::Held;
use crate::{SyncFetched, SyncOutcome, SyncStep};

const FOLDER: &str = "Filme/Wartburg.klappe/unterwegs/sucher";

/// Takes the device files as fetched; this device's upload.
fn take(session: &mut Session, sheets: Vec<Fetched>, stills: Vec<Fetched>) -> SyncUpload {
    let job = job(session);
    let fetched = fetch(&job, example(), sheets).with_stills(stills);

    session.take_sync(fetched).unwrap().1.unwrap()
}

/// The whole sync with `server` for the media.
fn sync(session: &mut Session, stills: Vec<Fetched>, server: &Memory) -> SyncOutcome {
    let job = job(session);
    let connection = session.connect("secret", b"").unwrap();
    let fetched = fetch(&job, example(), vec![]).with_stills(stills);
    let taken = session.sync_take(SyncFetched::new(connection, Ok(fetched)));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };
    let outcome = put.finished(server);
    session.sync_done(&outcome);

    outcome
}

/// This device's file, as another one would fetch it.
fn file(session: &mut Session) -> Fetched {
    let upload = take(session, vec![], vec![]);

    Fetched {
        path: device_file(session.device()),
        bytes: upload.stills().unwrap().to_vec(),
    }
}

/// The names of the stills, and whether their picture is here.
fn shown(session: &Session) -> Vec<(String, bool)> {
    let stills = session.sucher_stills(None).unwrap();

    stills
        .into_iter()
        .map(|s| (s.name, !s.file.is_empty()))
        .collect()
}

#[test]
fn a_still_and_the_format_reach_the_other_phone() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut one, mut two) = (with_account(&dir), with_account(&other_dir));
    let server = Memory::default();
    let id = keep(&mut one, &dir, None);
    one.sucher_set_name(id, "Tor").unwrap();
    one.sucher_set_format("Full frame", 36.0, 24.0).unwrap();
    sync(&mut one, vec![], &server);
    let path = format!("{FOLDER}/medien/{}/{id}.jpg", one.device());
    assert_eq!(server.files.borrow().get(&path).unwrap(), PICTURE);
    let from_one = file(&mut one);

    // Its entry comes first, the picture after it.
    take(&mut two, vec![], vec![from_one.clone()]);
    assert_eq!(shown(&two), [("Tor".to_string(), false)]);
    assert_eq!(two.sucher_format().unwrap().name, "Full frame");
    let outcome = sync(&mut two, vec![from_one], &server);
    assert_eq!(outcome.media_came, 1);
    assert_eq!(shown(&two), [("Tor".to_string(), true)]);

    // Edited and removed there, it is so here; its picture stays for a restore.
    two.sucher_set_name(id, "Burgtor").unwrap();
    let from_two = file(&mut two);
    take(&mut one, vec![], vec![from_two]);
    assert_eq!(shown(&one), [("Burgtor".to_string(), true)]);
    two.sucher_remove(id).unwrap();
    let from_two = file(&mut two);
    take(&mut one, vec![], vec![from_two]);
    assert!(shown(&one).is_empty());
    assert_eq!(
        one.trash_view().items[0].kind,
        crate::sucher::Kind::Still.into()
    );
    one.restore(
        one.current().unwrap(),
        crate::sucher::Kind::Still.into(),
        &id.to_string(),
    )
    .unwrap();
    assert_eq!(shown(&one), [("Burgtor".to_string(), true)]);
}

// Review of #212: the 14 days of a deletion from another phone began only with the next save.
#[test]
fn a_deletion_the_sync_brings_is_seen_at_once() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut one, mut two) = (with_account(&dir), with_account(&other_dir));
    let id = keep(&mut one, &dir, None);
    let from_one = file(&mut one);
    take(&mut two, vec![], vec![from_one]);
    two.sucher_remove(id).unwrap();
    let from_two = file(&mut two);

    take(&mut one, vec![], vec![from_two]);

    let seen = std::fs::read_to_string(dir.path().join("data/papierkorb.yaml"));
    assert!(seen.unwrap_or_default().contains(&id.to_string()));
}

#[test]
fn a_picture_the_server_holds_comes_back_to_its_own_phone() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let server = Memory::default();
    let id = keep(&mut session, &dir, None);
    sync(&mut session, vec![], &server);
    let name = format!("{id}.jpg");
    assert!(Held::load(session.store()).has(&name));

    session.store().forget_media(&name).unwrap();
    sync(&mut session, vec![], &server);

    assert_eq!(shown(&session), [(String::new(), true)]);
}

#[test]
fn without_stills_no_file_is_written() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);

    assert!(take(&mut session, vec![], vec![]).stills().is_none());
}

#[test]
fn a_newer_own_file_of_the_sucher_is_named_and_not_written_over() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    keep(&mut session, &dir, None);
    let newer = Fetched {
        path: device_file(session.device()),
        bytes: b"schema: 2\n".to_vec(),
    };
    let job = job(&session);

    let (report, upload) = session
        .take_sync(fetch(&job, example(), vec![]).with_stills(vec![newer.clone()]))
        .unwrap();

    assert_eq!(report.refused, [format!("sucher/{}", newer.path)]);
    assert!(report.upload, "the data sheet goes up all the same");
    assert!(upload.unwrap().stills().is_none());
}

// The project of another phone may be the older one: the stills follow it.
#[test]
fn stills_stay_when_the_sync_joins_the_project_into_an_older_one() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = with_account(&dir);
    let id = keep(&mut session, &dir, None);
    let mut other = open_bare(other_dir.path(), "2026-12-01T08:00:00+01:00");
    other.add_project("Q").unwrap();
    let sheet = Fetched {
        path: device_file(other.device()),
        bytes: device_yaml(&other.stored()).unwrap().into_bytes(),
    };

    let upload = take(&mut session, vec![sheet], vec![]);

    assert_eq!(shown(&session), [(String::new(), true)]);
    let text = String::from_utf8(upload.stills().unwrap().to_vec()).unwrap();
    assert!(text.contains(&id.to_string()), "{text}");
}

#[test]
fn a_new_still_waits_for_the_next_sync() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    sync(&mut session, vec![], &Memory::default());
    assert!(!session.sync_status().unwrap().waiting);

    keep(&mut session, &dir, None);

    assert!(session.sync_status().unwrap().waiting);
}
