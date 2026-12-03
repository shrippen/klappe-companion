//! The texts: every key in both languages, nothing in only one, nothing unused.

use std::collections::BTreeSet;

use crate::i18n::{Catalogue, Language};

#[test]
fn every_key_of_vfx_is_in_both_catalogues() {
    for lang in [Language::German, Language::English] {
        let catalogue = Catalogue::new(lang).unwrap();
        for key in companion_vfx::all_keys() {
            assert!(catalogue.has(&key), "{lang:?} lacks {key}");
        }
    }
}

#[test]
fn both_catalogues_have_the_same_keys() {
    let de = Catalogue::new(Language::German).unwrap();
    let en = Catalogue::new(Language::English).unwrap();

    assert_eq!(de.keys(), en.keys());
}

/// The keys of the pages (`ui.*`) are the app's own; every other key is vfx's.
const PAGE_PREFIX: &str = "ui.";
const ERROR_PREFIX: &str = "ui.error.";
const SHORT_SUFFIX: &str = ".short";

#[test]
fn the_catalogue_holds_no_key_vfx_does_not_use() {
    let used = companion_vfx::all_keys();
    let used: BTreeSet<&str> = used.iter().map(String::as_str).collect();
    let de = Catalogue::new(Language::German).unwrap();
    let theirs: BTreeSet<&str> = de
        .keys()
        .into_iter()
        .filter(|k| !k.starts_with(PAGE_PREFIX) && !k.ends_with(SHORT_SUFFIX))
        .collect();

    assert_eq!(theirs, used);
}

/// A short name belongs to a key vfx uses, and both languages have it (the same-keys test).
#[test]
fn every_short_name_belongs_to_a_label_vfx_uses() {
    let used = companion_vfx::all_keys();
    let de = Catalogue::new(Language::German).unwrap();

    for key in de.keys().into_iter().filter(|k| k.ends_with(SHORT_SUFFIX)) {
        let base = key.trim_end_matches(SHORT_SUFFIX);
        assert!(used.iter().any(|u| u == base), "{key} has no label");
    }
}

/// Every `"ui.…"` string literal of the QML files; one ending in a dot is the start of a key
/// the page builds (`"ui.kind." + kind`).
fn page_keys() -> BTreeSet<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../app/qml");
    let mut keys = BTreeSet::new();
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() && path.file_name().is_some_and(|n| n != "Kante") {
                dirs.push(path);
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap_or_default();
            for part in text.split('"').skip(1).step_by(2) {
                if part.starts_with(PAGE_PREFIX) && !part.contains(' ') {
                    keys.insert(part.to_string());
                }
            }
        }
    }

    keys
}

#[test]
fn every_key_the_pages_use_is_in_the_catalogue() {
    let de = Catalogue::new(Language::German).unwrap();

    for key in page_keys().iter().filter(|k| !k.ends_with('.')) {
        assert!(de.has(key), "the pages use {key}");
    }
}

#[test]
fn the_catalogue_holds_no_page_key_the_pages_do_not_use() {
    let used = page_keys();
    let de = Catalogue::new(Language::German).unwrap();

    // The `ui.error.*` texts are named by `ServiceError::key`, not by a page.
    let pages = de
        .keys()
        .into_iter()
        .filter(|k| k.starts_with(PAGE_PREFIX) && !k.starts_with(ERROR_PREFIX));
    for key in pages {
        let built = used
            .iter()
            .any(|u| u.ends_with('.') && key.starts_with(u.as_str()));
        assert!(used.contains(key) || built, "no page uses {key}");
    }
}

#[test]
fn a_missing_key_shows_as_itself() {
    let de = Catalogue::new(Language::German).unwrap();
    let en = Catalogue::new(Language::English).unwrap();

    assert_eq!(de.text("vfx.unknown"), "vfx.unknown");
    assert_eq!(de.text("vfx.field.aperture"), "Blende");
    assert_eq!(en.text("vfx.field.aperture"), "Aperture");
}

#[test]
fn the_catalogue_is_usable_without_a_session() {
    let en = crate::Catalogue::new(crate::Language::English).unwrap();

    assert_ne!(en.text("vfx.field.useful"), "vfx.field.useful");
}

/// The pages write a slate from `ui.slate`, trash and open points from `Slate::label`.
#[test]
fn the_pages_write_a_slate_as_its_label() {
    let slate = companion_vfx::Slate {
        picture: "12A".into(),
        setup: "4".into(),
        take: 3,
    };
    for lang in [Language::German, Language::English] {
        let form = Catalogue::new(lang).unwrap().text("ui.slate").to_string();
        let filled = form
            .replace("%1", &slate.picture)
            .replace("%2", &slate.setup)
            .replace("%3", &slate.take.to_string());

        assert_eq!(filled, slate.label(), "{lang:?}");
    }
    assert_eq!(slate.label(), "12A/4 T3");
}
