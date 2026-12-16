//! The session through its public calls, on a temporary data folder.

use std::path::Path;

use klappe_datenblatt::{Sheet, Stamp};
use serde_json::{json, Value as Json};
use tempfile::TempDir;
use uuid::Uuid;

use crate::vfx::EntityKind;
use crate::{Clock, Language, Session};

mod account;
mod android;
mod auto;
mod catalogue;
mod close;
mod day_shots;
mod devices;
mod filters;
mod focus;
mod joins;
mod klappe;
mod light;
mod light_material;
mod light_sync;
mod media;
mod memo;
mod names;
mod old;
mod pages;
mod pdf;
mod photo;
mod project_gone;
mod projects;
mod session;
mod splat_take;
mod sucher;
mod sucher_sync;
mod sync;
mod sync_media;
mod sync_status;
mod transfer;
mod trash;
mod trash_age;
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

/// The session on a folder, without a project (a fresh device).
fn open_bare(dir: &Path, now: &str) -> Session {
    let clock = Box::new(Fixed(at(now)));

    Session::open(&dir.join("data"), &dir.join("out"), clock, Language::German).unwrap()
}

/// The session with one project; a reopen finds it and makes none.
fn open_at(dir: &Path, now: &str) -> Session {
    let mut session = open_bare(dir, now);
    if session.view().is_empty() {
        session.add_project("P").unwrap();
    }

    session
}

fn open(dir: &TempDir) -> Session {
    open_at(dir.path(), NOW)
}

/// A session with one day and one take 12 / 4 / 1.
fn with_take(dir: &TempDir) -> (Session, Uuid, Uuid) {
    let mut session = open(dir);
    let day = session.add_day("DT05").unwrap().id();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();

    (session, day, take)
}

impl Session {
    /// The VFX sheets of all projects as stored.
    fn stored(&self) -> Vec<Sheet> {
        let docs = self.sheet_docs().values();

        docs.flat_map(|d| d.sheets.clone()).collect()
    }
}

/// Renames the open project.
fn rename(session: &mut Session, name: &str) {
    let id = session.current().unwrap();
    session.rename_project(id, name).unwrap();
}

/// The documents of the projects in a data folder, sorted.
fn project_files(dir: &TempDir) -> Vec<std::path::PathBuf> {
    let mut files: Vec<_> = std::fs::read_dir(dir.path().join("data"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.file_name().unwrap().to_str().unwrap().starts_with("vfx-"))
        .collect();
    files.sort();

    files
}

/// The one project document of a folder.
fn project_file(dir: &TempDir) -> std::path::PathBuf {
    let files = project_files(dir);
    assert_eq!(files.len(), 1, "{files:?}");

    files[0].clone()
}

fn set(session: &mut Session, kind: &str, id: Uuid, field: &str, value: serde_json::Value) {
    session.set_value(kind, id, field, value).unwrap();
}
