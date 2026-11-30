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

#[test]
fn the_catalogue_holds_no_key_vfx_does_not_use() {
    let used = companion_vfx::all_keys();
    let used: BTreeSet<&str> = used.iter().map(String::as_str).collect();
    let de = Catalogue::new(Language::German).unwrap();

    assert_eq!(de.keys(), used);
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

    assert_ne!(en.text("vfx.take.useful"), "vfx.take.useful");
}
