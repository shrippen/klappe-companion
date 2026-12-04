//! The link to a Klappe project and its copy, with Klappe's example project as fetched.

use std::path::{Path, PathBuf};

use companion_remote::Fetched;

use super::*;
use crate::{KlappeFiles, ServiceError};

const EXAMPLE: &str = "testdata/beispiel.klappe";

/// Every file of a folder, as `fetch_tree` hands them over.
fn fetched(dir: &Path) -> Vec<Fetched> {
    let mut files = Vec::new();
    let mut folders: Vec<PathBuf> = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let below = path.strip_prefix(dir).unwrap().to_str().unwrap();
            files.push(Fetched {
                path: below.replace('\\', "/"),
                bytes: std::fs::read(&path).unwrap(),
            });
        }
    }

    files
}

fn example() -> Vec<Fetched> {
    fetched(&Path::new(env!("CARGO_MANIFEST_DIR")).join(EXAMPLE))
}

/// A session whose project is linked and has the example as its copy.
fn linked(dir: &TempDir) -> Session {
    let mut session = open(dir);
    session.link_klappe(" /Filme/Wartburg.klappe/ ").unwrap();
    let project = session.klappe_link().unwrap().unwrap().project;
    session
        .keep_klappe(KlappeFiles::new(project, example()))
        .unwrap();

    session
}

#[test]
fn project_has_no_link_until_linked() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    assert_eq!(session.klappe_link().unwrap(), None);
    assert!(session.shot_choices().unwrap().is_empty());
}

#[test]
fn link_is_kept_with_the_folder_trimmed() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    session.link_klappe(" /Filme/Wartburg.klappe/ ").unwrap();
    let again = open(&dir);

    let link = again.klappe_link().unwrap().unwrap();
    assert_eq!(link.folder, "Filme/Wartburg.klappe");
    assert_eq!(Some(link.project), again.view().first().map(|s| s.id));
}

#[test]
fn empty_folder_is_no_link() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let error = session.link_klappe(" / ").unwrap_err();

    assert_eq!(error.key(), "ui.error.klappe_missing");
}

#[test]
fn shots_come_from_the_kept_copy_in_cut_order() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let shots = session.shot_choices().unwrap();

    let numbers: Vec<&str> = shots.iter().map(|s| s.number.as_str()).collect();
    assert_eq!(numbers, ["12.1", "12.2", "12.3", "12.4", "12.5"]);
    assert_eq!(shots[0].id, "s12-1");
    assert_eq!(shots[0].scene, "12");
}

#[test]
fn unreadable_fetch_keeps_the_last_copy() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);
    let project = session.klappe_link().unwrap().unwrap().project;
    let mut broken = example();
    for file in &mut broken {
        if file.path == "szenen.toml" {
            file.bytes = b"[[szene]\n".to_vec();
        }
    }

    let error = session
        .keep_klappe(KlappeFiles::new(project, broken))
        .unwrap_err();

    assert_eq!(error.key(), "ui.error.klappe");
    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

#[test]
fn newer_klappe_project_is_named_and_refused() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);
    let project = session.klappe_link().unwrap().unwrap().project;
    let mut newer = example();
    for file in &mut newer {
        if file.path == "projekt.toml" {
            file.bytes = b"format_version = 99\ntitle = \"x\"\n".to_vec();
        }
    }

    let error = session
        .keep_klappe(KlappeFiles::new(project, newer))
        .unwrap_err();

    assert!(matches!(error, ServiceError::Klappe(_)));
    assert_eq!(error.key(), "ui.error.klappe_newer");
    assert_eq!(session.shot_choices().unwrap().len(), 5);
}
