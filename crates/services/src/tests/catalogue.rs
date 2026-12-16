//! The texts: every key in both languages, nothing in only one, nothing unused.

use std::collections::BTreeSet;

use crate::i18n::{Catalogue, Language};
use crate::prefs::language_keys;
use crate::vfx::{
    named_keys, NO_SPLAT_KEY, ONLY_WITH_KEY, SHOT_LABEL_KEY, SLATE_KEY, SPLAT_LABEL_KEY,
};

#[test]
fn every_key_of_vfx_is_in_both_catalogues() {
    for lang in [Language::German, Language::English] {
        let catalogue = Catalogue::new(lang).unwrap();
        for key in klappe_datenblatt::all_keys() {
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
/// "Zuletzt: %1 · %2" and the names of the devices are worded by the session.
const WHO_PREFIX: &str = "ui.who.";
/// The names of the standard VFX checklist points, looked up by the session (LF-77).
const POINT_PREFIX: &str = "ui.shots.point.";
/// The heads and titles of the day's PDF, worded by the session.
const PDF_PREFIX: &str = "ui.pdf.";
/// What the light module says about a measurement, worded by the session.
const LIGHT_PREFIX: &str = "ui.light.said.";
/// The names of the Sucher's band fields and directions, worded by the session.
const SUCHER_PREFIX: &str = "ui.sucher.said.";

#[test]
fn the_catalogue_holds_no_key_vfx_does_not_use() {
    let used = klappe_datenblatt::all_keys();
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
    let used = klappe_datenblatt::all_keys();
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

/// The groups of `ui.*` keys that the session names, not a page.
const SESSION_PREFIXES: [&str; 6] = [
    ERROR_PREFIX,
    WHO_PREFIX,
    POINT_PREFIX,
    PDF_PREFIX,
    LIGHT_PREFIX,
    SUCHER_PREFIX,
];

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

    // The `ui.error.*` texts are named by `ServiceError::key`; the slate's form, the shot
    // and splat rows' texts, "nur mit %1" and the date under a picture by the session, not by a
    // page (the lines of "who changed it", `ui.who.*`); so are the names of kinds and units (`named_keys`) and of the languages
    // (`language_keys`).
    let mut named = named_keys();
    named.extend(crate::trash::named_keys());
    named.extend(language_keys());
    let pages = de.keys().into_iter().filter(|k| {
        k.starts_with(PAGE_PREFIX)
            && !named.contains(k)
            && !SESSION_PREFIXES.iter().any(|p| k.starts_with(p))
            && *k != crate::foot::DATE_KEY
            && *k != SLATE_KEY
            && *k != SHOT_LABEL_KEY
            && *k != SPLAT_LABEL_KEY
            && *k != NO_SPLAT_KEY
            && *k != ONLY_WITH_KEY
    });
    for key in pages {
        let built = used
            .iter()
            .any(|u| u.ends_with('.') && key.starts_with(u.as_str()));
        assert!(used.contains(key) || built, "no page uses {key}");
    }
}

#[test]
fn every_key_the_session_names_is_in_both_catalogues() {
    for lang in [Language::German, Language::English] {
        let catalogue = Catalogue::new(lang).unwrap();
        for key in named_keys().into_iter().chain(language_keys()) {
            assert!(catalogue.has(key), "{lang:?} lacks {key}");
        }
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

#[test]
fn every_standard_vfx_point_has_a_name_in_both_languages() {
    for lang in [Language::German, Language::English] {
        let catalogue = Catalogue::new(lang).unwrap();
        for point in klappe_store::builtin_vfx() {
            let key = format!("{POINT_PREFIX}{}", point.id);
            assert!(catalogue.has(&key), "{lang:?} lacks {key}");
        }
    }
}

#[test]
fn what_the_light_module_says_is_in_the_catalogue_and_no_more() {
    let de = Catalogue::new(Language::German).unwrap();
    let said: BTreeSet<String> = de
        .keys()
        .into_iter()
        .filter(|k| k.starts_with(LIGHT_PREFIX))
        .map(str::to_string)
        .collect();

    assert_eq!(said, crate::licht::named_keys().into_iter().collect());
}

#[test]
fn what_the_sucher_names_is_in_the_catalogue_and_no_more() {
    let de = Catalogue::new(Language::German).unwrap();
    let named: BTreeSet<String> = de
        .keys()
        .into_iter()
        .filter(|k| k.starts_with(SUCHER_PREFIX))
        .map(str::to_string)
        .collect();

    assert_eq!(named, crate::sucher::named_keys().into_iter().collect());
}
