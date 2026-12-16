//! The monitor's material between the devices of a project (E-29): `unterwegs/material/`, against a
//! server kept in memory.

use klappe_datenblatt::{device_file, device_yaml};
use klappe_remote::Fetched;

use super::klappe::example;
use super::light_material::load_lut;
use super::sync::{fetch, job, with_account};
use super::sync_media::Memory;
use super::*;
use crate::sync::SyncUpload;
use crate::{SyncFetched, SyncOutcome, SyncStep};

const FOLDER: &str = "Filme/Wartburg.klappe/unterwegs/material";

/// Takes the device files as fetched; this device's upload.
fn take(session: &mut Session, sheets: Vec<Fetched>, light: Vec<Fetched>) -> SyncUpload {
    let job = job(session);
    let fetched = fetch(&job, example(), sheets).with_material(light);

    session.take_sync(fetched).unwrap().1.unwrap()
}

/// The whole sync with `server` for the media.
fn sync(session: &mut Session, light: Vec<Fetched>, server: &Memory) -> SyncOutcome {
    let job = job(session);
    let connection = session.connect("secret", b"").unwrap();
    let fetched = fetch(&job, example(), vec![]).with_material(light);
    let taken = session.sync_take(SyncFetched::new(connection, Ok(fetched)));
    let SyncStep::Upload(put) = taken.step else {
        panic!("an upload was expected");
    };

    put.finished(server)
}

fn file(session: &Session, upload: &SyncUpload) -> Fetched {
    Fetched {
        path: device_file(session.device()),
        bytes: upload.material().unwrap().to_vec(),
    }
}

fn own_frames(session: &Session) -> Vec<String> {
    let frames = session.light_frames();

    frames
        .into_iter()
        .filter(|f| !f.id.is_empty())
        .map(|f| f.text)
        .collect()
}

#[test]
fn a_lut_and_a_frame_reach_the_other_phone() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut one, mut two) = (with_account(&dir), with_account(&other_dir));
    let server = Memory::default();
    let lut = load_lut(&mut one);
    one.light_add_frame("2", "1").unwrap();
    sync(&mut one, vec![], &server);
    let path = format!("{FOLDER}/medien/{}/{lut}.cube", one.device());
    assert!(server.files.borrow().contains_key(&path), "the LUT's file");
    let upload = take(&mut one, vec![], vec![]);
    let from_one = file(&one, &upload);

    // Its entry comes first, the file after it.
    take(&mut two, vec![], vec![from_one.clone()]);
    assert_eq!(own_frames(&two), ["2 : 1"]);
    let seen = |s: &Session| -> Vec<bool> { s.light_luts().iter().map(|l| l.here).collect() };
    assert_eq!(seen(&two), [false]);
    assert!(two.light_chain_of(lut).unwrap().is_none());

    let outcome = sync(&mut two, vec![from_one], &server);
    assert_eq!(outcome.media_came, 1);
    assert_eq!(seen(&two), [true]);
    let chain = two.light_chain_of(lut).unwrap().unwrap();
    assert!(Path::new(&chain.strip).exists(), "its strip is made here");

    // Removed there, it is gone here, with its files.
    two.remove_light_lut(lut).unwrap();
    let upload = take(&mut two, vec![], vec![]);
    let from_two = file(&two, &upload);
    take(&mut one, vec![], vec![from_two]);
    assert!(one.light_luts().is_empty());
    let name = format!("{lut}.cube");
    assert!(one.store().media_path(&name).unwrap().is_none());
    assert_eq!(own_frames(&one), ["2 : 1"]);
}

#[test]
fn nothing_to_share_writes_no_file() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);

    assert!(take(&mut session, vec![], vec![]).material().is_none());
}

#[test]
fn a_newer_own_file_is_named_and_not_written_over() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    session.light_add_frame("2", "1").unwrap();
    let newer = Fetched {
        path: device_file(session.device()),
        bytes: b"schema: 2\n".to_vec(),
    };
    let job = job(&session);

    let (report, upload) = session
        .take_sync(fetch(&job, example(), vec![]).with_material(vec![newer.clone()]))
        .unwrap();

    assert_eq!(report.refused, [format!("material/{}", newer.path)]);
    assert!(report.upload, "the data sheet goes up all the same");
    assert!(upload.unwrap().material().is_none());
}

// CodeRabbit, #202: the sheet went up, the frame did not, and the status said all was synced.
#[test]
fn material_left_out_still_waits() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    session.light_add_frame("2", "1").unwrap();
    let server = Memory::default();
    let newer = Fetched {
        path: device_file(session.device()),
        bytes: b"schema: 2\n".to_vec(),
    };

    let outcome = sync(&mut session, vec![newer], &server);
    session.sync_done(&outcome);
    assert!(session.sync_status().unwrap().waiting);

    let outcome = sync(&mut session, vec![], &server);
    session.sync_done(&outcome);
    assert!(!session.sync_status().unwrap().waiting);
}

// A document that cannot be read is no reason to call the sync done.
#[test]
fn material_that_cannot_be_read_is_named() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let job = job(&session);
    let doc = dir
        .path()
        .join(format!("data/material-{}.yaml", job.link().project));
    std::fs::write(&doc, "luts: [").unwrap();

    let fetched = fetch(&job, example(), vec![]);
    let (report, upload) = session.take_sync(fetched).unwrap();

    assert_eq!(report.refused.len(), 1, "{:?}", report.refused);
    assert!(upload.unwrap().material().is_none());
}

// The project of another phone may be the older one: the material follows it.
#[test]
fn material_stays_when_the_project_joins_an_older_one() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut session = with_account(&dir);
    session.light_add_frame("2", "1").unwrap();
    let mut other = open_bare(other_dir.path(), "2026-12-01T08:00:00+01:00");
    other.add_project("Q").unwrap();
    let sheet = Fetched {
        path: device_file(other.device()),
        bytes: device_yaml(&other.stored()).unwrap().into_bytes(),
    };

    let upload = take(&mut session, vec![sheet], vec![]);

    assert_eq!(own_frames(&session), ["2 : 1"]);
    let text = String::from_utf8(upload.material().unwrap().to_vec()).unwrap();
    assert!(text.contains("width: 2.0"), "{text}");
}

#[test]
fn a_new_frame_waits_for_the_next_sync() {
    let dir = TempDir::new().unwrap();
    let mut session = with_account(&dir);
    let project = job(&session).link().project;
    let before = session.group_high(project);

    session.light_add_frame("2", "1").unwrap();

    assert!(session.group_high(project) > before);
}

// Review of #202: after a restart the next mark was made from the data sheet alone. With material
// from a phone ahead of time a new day got a mark below the last sync's, and nothing waited.
#[test]
fn a_new_day_waits_after_material_from_a_phone_ahead() {
    let (dir, other_dir) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut ahead = open_bare(other_dir.path(), "2099-01-01T08:00:00+01:00");
    ahead.add_project("Q").unwrap();
    ahead.light_add_frame("2", "1").unwrap();
    let from_ahead = Fetched {
        path: device_file(ahead.device()),
        bytes: companion_licht::device_yaml(&ahead.material())
            .unwrap()
            .into_bytes(),
    };
    let mut session = with_account(&dir);
    let outcome = sync(&mut session, vec![from_ahead], &Memory::default());
    session.sync_done(&outcome);
    assert!(!session.sync_status().unwrap().waiting);
    drop(session);

    let mut session = open(&dir);
    session.add_day("DT05").unwrap();

    assert!(session.sync_status().unwrap().waiting);
}
