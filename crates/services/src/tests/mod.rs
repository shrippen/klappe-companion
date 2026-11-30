//! The session through its public calls, on a temporary data folder.

use std::path::Path;

use companion_vfx::Stamp;
use tempfile::TempDir;

use crate::{Clock, Language, Session};

mod catalogue;
mod session;
mod transfer;
mod views;

const NOW: &str = "2026-12-03T21:30:00+01:00";

#[derive(Debug)]
struct Fixed(Stamp);

impl Clock for Fixed {
    fn now(&self) -> Stamp {
        self.0
    }
}

fn at(text: &str) -> Stamp {
    text.parse().unwrap()
}

fn open_at(dir: &Path, now: &str) -> Session {
    let clock = Box::new(Fixed(at(now)));

    Session::open(&dir.join("data"), &dir.join("out"), clock, Language::German).unwrap()
}

fn open(dir: &TempDir) -> Session {
    open_at(dir.path(), NOW)
}

/// A session with one day, run and setup.
fn with_setup(dir: &TempDir) -> (Session, uuid::Uuid, uuid::Uuid, uuid::Uuid) {
    let mut session = open(dir);
    let day = session.add_day("DT05").unwrap();
    let run = session.add_run(day).unwrap();
    let setup = session.add_setup(run).unwrap();

    (session, day, run, setup)
}
