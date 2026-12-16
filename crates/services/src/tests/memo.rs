//! The app's small files (`memo`): schema number, an unreadable one, what stays on the phone.

use std::path::Path;

use super::*;
use crate::Theme;

const XML: &str = "../../app/android/res/xml";

/// The person's own files, which go along to a new phone.
const MOVING: [&str; 2] = ["einstellungen", "sucher"];

/// The name of every file with an `impl Memo for` in the crate.
fn memos(dir: &Path, found: &mut Vec<String>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            if !path.ends_with("tests") {
                memos(&path, found);
            }
            continue;
        }

        let text = std::fs::read_to_string(&path).unwrap();
        for part in text.split("\nimpl Memo for ").skip(1) {
            found.push(part.split('"').nth(1).unwrap().to_string());
        }
    }
}

// Audit 15.12.2026: the lens of the old phone could move to a new one with the settings.
#[test]
fn the_files_of_this_phone_stay_out_of_every_backup() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found = Vec::new();
    memos(&root.join("src"), &mut found);
    assert_eq!(found.len(), 12, "{found:?}");

    // Cloud backup and device transfer in the first file, the one block of the second.
    for (file, blocks) in [("data_extraction_rules.xml", 2), ("backup_rules.xml", 1)] {
        let rules = std::fs::read_to_string(root.join(XML).join(file)).unwrap();
        let count = |path: &str| rules.matches(&format!("path=\"data/{path}\"")).count();
        for doc in &found {
            let moves = MOVING.contains(&doc.as_str());
            let wanted = if moves { 0 } else { blocks };
            assert_eq!(count(&format!("{doc}.yaml")), wanted, "{file}: {doc}");
        }
        for folder in ["klappe/", "medien/", "beiseite/"] {
            assert_eq!(count(folder), blocks, "{file}: {folder}");
        }
    }
}

#[test]
fn a_small_file_names_its_schema() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.set_prefs("light", "de").unwrap();

    let text = std::fs::read_to_string(dir.path().join("data/einstellungen.yaml")).unwrap();
    assert!(text.starts_with("schema: 1\ntheme: light\n"), "{text}");
}

// Audit 15.12.2026: the next save overwrote a file that could not be read.
#[test]
fn an_unreadable_small_file_is_copied_before_it_is_written_anew() {
    let dir = TempDir::new().unwrap();
    let file = dir.path().join("data/einstellungen.yaml");
    std::fs::create_dir_all(dir.path().join("data")).unwrap();
    for (n, broken) in ["theme: {", "schema: 99\ntheme: light\n"]
        .iter()
        .enumerate()
    {
        std::fs::write(&file, broken).unwrap();
        let mut session = open(&dir);
        assert_eq!(session.prefs().theme, Theme::Dark);

        session.set_prefs("light", "de").unwrap();

        let copy = dir
            .path()
            .join(format!("data/beiseite/einstellungen-{}.yaml", n + 1));
        assert_eq!(std::fs::read_to_string(copy).unwrap(), *broken);
        assert_eq!(open(&dir).prefs().theme, Theme::Light);
    }
}

// Review of #207: account, link and id could not be read and so never be given anew: no sync, no
// start, but by deleting all the app's data.
#[test]
fn what_cannot_be_read_can_be_given_anew() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.set_account("https://old.example/", "anna").unwrap();
    session.link_klappe("Alt").unwrap();
    drop(session);
    let docs = ["konten", "klappe", "geraet-id"];
    for doc in docs {
        std::fs::write(dir.path().join(format!("data/{doc}.yaml")), "a: [b\n").unwrap();
    }

    let mut session = open(&dir);
    assert_eq!(session.account_view().unwrap().url, "");
    assert_eq!(session.klappe_link().unwrap(), None);
    session.set_account("https://new.example/", "anna").unwrap();
    session.link_klappe("Neu").unwrap();

    let session = open(&dir);
    assert_eq!(session.account().unwrap().url, "https://new.example/");
    assert_eq!(session.klappe_link().unwrap().unwrap().folder, "Neu");
    for doc in docs {
        let copy = dir.path().join(format!("data/beiseite/{doc}-1.yaml"));
        assert_eq!(std::fs::read_to_string(copy).unwrap(), "a: [b\n", "{doc}");
    }
}
