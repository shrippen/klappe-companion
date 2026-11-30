//! The session through its public calls, on a temporary data folder.

use std::path::Path;

use companion_vfx::Stamp;
use serde_json::{json, Value as Json};
use tempfile::TempDir;
use uuid::Uuid;

use crate::vfx::{EntityKind, Kind, Level};
use crate::{Clock, Language, Session};

mod catalogue;
mod pages;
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

/// A session with one day and one take 12 / 4 / 1.
fn with_take(dir: &TempDir) -> (Session, Uuid, Uuid) {
    let mut session = open(dir);
    let day = session.add_day("DT05").unwrap();
    let take = session.add_take(day, "12", "4", 1).unwrap();

    (session, day, take)
}

fn set(session: &mut Session, kind: EntityKind, id: Uuid, field: &str, value: serde_json::Value) {
    session.set_value(kind, id, field, value).unwrap();
}
