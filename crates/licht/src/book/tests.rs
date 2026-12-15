use super::*;
use crate::frame::Frame;
use crate::wall::{wall, Response};

fn at(secs: i64) -> Timestamp {
    Timestamp::from_second(secs).unwrap()
}

fn lit() -> Wall {
    let frame = Frame {
        columns: 4,
        exposure: 1000.0,
        // Y, Cb, Cr of a green.
        cells: [57.3, 111.5, 104.3].repeat(16),
    };

    wall(&frame, Response::PLAIN).unwrap()
}

#[test]
fn a_kept_measurement_holds_the_setup_of_its_moment() {
    let mut book = Book::default();
    let wall = lit();
    book.set_card(wall.level + 0.7, at(10));
    book.set_distance(Some(240)).unwrap();
    book.toggle("folds").unwrap();
    let id = Uuid::from_u128(1);
    book.keep(id, "Setup 1", at(20), &wall, Some("a.jpg".into()));

    book.next_setup();
    let kept = book.measurement(id).unwrap();
    assert_eq!(kept.key, Some(wall.level - (wall.level + 0.7)));
    assert_eq!(kept.distance_cm, Some(240));
    assert_eq!(kept.checks, ["folds"]);
    assert_eq!(kept.screen, Some(Screen::Green));
    assert_eq!(book.setup, Setup::default());
}

#[test]
fn without_a_card_the_key_is_unknown() {
    let mut book = Book::default();
    book.keep(Uuid::from_u128(1), "Setup 1", at(20), &lit(), None);

    assert_eq!(book.measurements[0].key, None);
}

#[test]
fn a_check_is_ticked_and_unticked() {
    let mut book = Book::default();
    book.toggle("floor").unwrap();
    book.toggle("folds").unwrap();
    book.toggle("floor").unwrap();

    assert_eq!(book.setup.checks, ["folds"]);
    assert_eq!(book.toggle("x"), Err(LightError::NoCheck("x".into())));
}

#[test]
fn a_distance_must_make_sense() {
    let mut book = Book::default();
    assert_eq!(book.set_distance(Some(0)), Err(LightError::Distance(0)));
    assert!(book.set_distance(Some(10_001)).is_err());
    book.set_distance(Some(150)).unwrap();
    book.set_distance(None).unwrap();

    assert_eq!(book.setup.distance_cm, None);
}

#[test]
fn a_measurement_is_renamed_and_removed() {
    let mut book = Book::default();
    let id = Uuid::from_u128(1);
    book.keep(id, "Setup 1", at(20), &lit(), None);

    book.rename(id, "  Küche ").unwrap();
    assert_eq!(book.measurement(id).unwrap().name, "Küche");
    assert_eq!(book.rename(id, "  "), Err(LightError::NoName));

    assert_eq!(book.remove(id), Ok(None));
    assert_eq!(book.remove(id), Err(LightError::NoMeasurement(id)));
    assert_eq!(book.rename(id, "x"), Err(LightError::NoMeasurement(id)));
}

#[test]
fn a_later_document_is_refused() {
    let book = Book {
        schema: SCHEMA + 1,
        ..Book::default()
    };

    assert_eq!(book.check(), Err(LightError::Newer(SCHEMA + 1)));
    assert!(Book::default().check().is_ok());
}

#[test]
fn two_metres_are_far_enough() {
    assert!(!too_near(200));
    assert!(too_near(199));
}

#[test]
fn the_key_is_the_wall_less_the_card() {
    let wall = lit();
    let card = Card {
        level: wall.level + 1.0,
        at: at(0),
    };

    assert!((card.key(&wall) + 1.0).abs() < 1e-9);
}

#[test]
fn a_kept_wall_keeps_the_numbers_it_showed() {
    // Each was rounded to a hundredth once kept, onto the good side of its limit: 89.58 % read
    // good against 90 %, a wall 1.054 stops under the card good against 1.05.
    let mut book = Book::default();
    let mut wall = lit();
    wall.even = 0.8958;
    book.set_card(wall.level + 1.054, at(10));
    let id = Uuid::from_u128(1);
    book.keep(id, "Setup 1", at(20), &wall, None);

    let kept = book.measurement(id).unwrap();
    assert_eq!(kept.even, 0.8958);
    assert_eq!(kept.key, Some(wall.level - (wall.level + 1.054)));
}

fn lut(name: &str) -> LutEntry {
    LutEntry {
        id: Uuid::new_v4(),
        name: name.into(),
        input: LutInput::LogC3,
        size: 33,
    }
}

#[test]
fn a_shown_luts_removal_takes_it_off() {
    let mut book = Book::default();
    let show = lut("Show");
    book.add_lut(show.clone());
    assert_eq!(book.look(None).lut, None, "whoever loaded it shows it");
    let look = Look {
        lut: Some(show.id),
        lut_on: true,
        ..Look::default()
    };
    book.set_look(None, look).unwrap();

    book.set_lut_input(show.id, LutInput::AcesCct).unwrap();
    assert_eq!(book.luts[0].input, LutInput::AcesCct);

    assert_eq!(book.remove_lut(show.id).unwrap().name, "Show");
    assert_eq!(book.look(None).lut, None);
    assert_eq!(book.remove_lut(show.id), Err(LightError::NoLut(show.id)));
}

#[test]
fn a_look_names_only_a_loaded_lut() {
    let mut book = Book::default();
    let other = Uuid::new_v4();
    let look = Look {
        lut: Some(other),
        ..Look::default()
    };
    assert_eq!(book.set_look(None, look), Err(LightError::NoLut(other)));
    assert_eq!(book.look(None).lut, None);
}

// Owner, 15.12.2026: the checks are asked once a setup, after its wall is kept; what is ticked then
// is that wall's too. Ticked later, on the list, it changes no wall kept (review of #189).
#[test]
fn the_checks_are_asked_once_and_belong_to_the_wall_kept() {
    let mut book = Book::default();
    let (first, second) = (Uuid::from_u128(1), Uuid::from_u128(2));
    book.keep(first, "Setup 1", at(20), &lit(), None);
    book.keep(second, "Setup 2", at(30), &lit(), None);
    assert!(book.setup.asks(), "kept, not asked yet");
    book.ask();
    assert!(!book.setup.asks());

    book.toggle_kept("folds").unwrap();
    book.toggle_kept("shadows").unwrap();
    book.toggle("shadows").unwrap();
    assert_eq!(book.setup.checks, ["folds"]);
    assert!(book.measurement(first).unwrap().checks.is_empty());
    assert_eq!(
        book.measurement(second).unwrap().checks,
        ["folds", "shadows"]
    );

    book.next_setup();
    assert!(book.setup.asks());
    for check in CHECKS {
        book.toggle(check).unwrap();
    }
    assert!(!book.setup.asks(), "all done already");
}
