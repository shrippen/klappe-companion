//! The light module through the session: measuring, the card, keeping, the setup.

use super::*;
use crate::licht::{Kept, Tier};
use crate::ServiceError;

/// Y, Cb, Cr of a green and a grey with the light `y`.
fn green(y: f64) -> [f64; 3] {
    [y, 128.0 - y * 0.29, 128.0 - y * 0.41]
}

fn grey(y: f64) -> [f64; 3] {
    [y, 128.0, 128.0]
}

/// A frame of 32 by 24 cells as the platform sends it.
fn frame(exposure: f64, paint: impl Fn(usize, usize) -> [f64; 3]) -> String {
    let cells: Vec<f64> = (0..32 * 24).flat_map(|i| paint(i / 32, i % 32)).collect();

    json!({ "columns": 32, "exposure": exposure, "cells": cells }).to_string()
}

fn even_wall() -> String {
    frame(2000.0, |_, _| green(60.0))
}

#[test]
fn a_frame_is_measured_and_worded() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);

    let view = session.light_frame(&even_wall()).unwrap().unwrap();
    assert_eq!(view.even, "100 %");
    assert_eq!(view.even_tier, Tier::Good);
    assert!(
        (view.tolerance - 1.0 / 3.0).abs() < 1e-9,
        "a third of a stop"
    );
    assert!(view.notes.is_empty(), "{:?}", view.notes);
    assert_eq!(view.key, "", "no card yet");

    // Bottom left a stop down.
    let uneven = frame(2000.0, |r, c| {
        green(if r > 15 && c < 10 { 30.0 } else { 60.0 })
    });
    let view = session.light_frame(&uneven).unwrap().unwrap();
    assert_eq!(view.even_tier, Tier::Check);
    assert_eq!(view.low, "−1,0");
    assert_eq!(view.high, "0,0");
    assert_eq!(view.notes, ["Unten links 1,0 Blenden zu dunkel"]);

    let plain = frame(2000.0, |_, _| grey(60.0));
    let view = session.light_frame(&plain).unwrap().unwrap();
    assert_eq!(
        view.notes,
        ["Kein Grün oder Blau erkannt: das ganze Bild zählt."]
    );

    assert!(session
        .light_frame(&frame(2000.0, |_, _| grey(0.0)))
        .unwrap()
        .is_none());
    assert!(session.light_frame("{").is_err());
}

#[test]
fn the_wall_is_compared_with_the_card() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);

    // The card has twice the wall's light; measured at half the exposure.
    session
        .light_card(&frame(1000.0, |_, _| grey(60.0)))
        .unwrap();
    let view = session.light_frame(&even_wall()).unwrap().unwrap();
    assert_eq!(view.key, "−1,0");
    assert_eq!(view.key_tier, Tier::Good);

    session
        .light_card(&frame(1000.0, |_, _| grey(20.0)))
        .unwrap();
    let view = session.light_frame(&even_wall()).unwrap().unwrap();
    assert_eq!(view.key, "+0,6");
    assert_eq!(view.key_tier, Tier::Check);
    assert_eq!(view.notes, ["Wand heller als das Licht der Person"]);

    // The card survives a restart.
    let session = open_bare(dir.path(), NOW);
    assert_eq!(session.light_home().card, "Graukarte gemessen 21:30");
}

#[test]
fn a_wrong_card_is_named_and_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);

    let key = |r: Result<(), ServiceError>| r.unwrap_err().key();
    assert_eq!(
        key(session.light_card(&even_wall())),
        "ui.error.card_screen"
    );
    let bright = frame(2000.0, |_, _| grey(252.0));
    assert_eq!(key(session.light_card(&bright)), "ui.error.card_range");
    let half = frame(2000.0, |_, c| grey(if c < 16 { 90.0 } else { 30.0 }));
    assert_eq!(key(session.light_card(&half)), "ui.error.card_uneven");
    assert_eq!(session.light_home().card, "");
}

#[test]
fn the_cameras_answer_corrects_later_frames() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let straight = session
        .light_response(&even_wall(), &frame(1000.0, |_, _| green(30.0)))
        .unwrap();
    assert!(straight.usable && straight.note.is_empty());

    // A stop reads as 0.7.
    let less = 60.0 * 0.5_f64.powf(0.7);
    let bent = session
        .light_response(&even_wall(), &frame(1000.0, |_, _| green(less)))
        .unwrap();
    assert!(bent.usable && !bent.note.is_empty());
    let uneven = frame(2000.0, |_, c| green(if c < 8 { less } else { 60.0 }));
    assert_eq!(session.light_frame(&uneven).unwrap().unwrap().low, "−1,0");

    let useless = session
        .light_response(&even_wall(), &frame(1000.0, |_, _| green(59.0)))
        .unwrap();
    assert!(!useless.usable && !useless.note.is_empty());
}

#[test]
fn a_measurement_is_kept_with_its_picture() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    assert_eq!(
        session.light_keep("").unwrap_err().key(),
        "ui.error.light_none"
    );

    let picture = dir.path().join("out/wall.jpg");
    std::fs::write(&picture, b"jpeg").unwrap();
    session.set_light_distance("2,4").unwrap();
    session.toggle_light_check("folds").unwrap();
    session.light_frame(&even_wall()).unwrap();
    let id = session.light_keep("wall.jpg").unwrap();
    assert!(!picture.exists(), "taken from the outbox");

    // All of it is there after a restart.
    let mut session = open_bare(dir.path(), NOW);
    let view = session.light_measurement(id).unwrap();
    assert_eq!(view.name, "Setup 1");
    assert_eq!(view.even, "100 %");
    assert_eq!(view.distance, "2,4 m");
    assert_eq!(view.distance_tier, Tier::Good);
    assert!((view.tolerance - 1.0 / 3.0).abs() < 1e-9);
    assert_eq!(view.stops.len(), 32 * 24);
    assert_eq!(view.checks.iter().filter(|c| c.done).count(), 1);
    let file = view.picture.unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"jpeg");

    session.rename_light(id, "Küche").unwrap();
    let home = session.light_home();
    assert_eq!(home.items.len(), 1);
    assert!(home.asks, "a wall is kept, and not all checks are done");
    session.light_checks_asked().unwrap();
    assert!(!session.light_home().asks);
    session.toggle_kept_light_check("floor").unwrap();
    let checks = session.light_measurement(id).unwrap().checks;
    assert_eq!(checks.iter().filter(|c| c.done).count(), 2);
    assert_eq!(
        (
            home.items[0].name.as_str(),
            home.items[0].time_text.as_str()
        ),
        ("Küche", "21:30")
    );

    session.remove_light(id).unwrap();
    assert!(!Path::new(&file).exists());
    assert!(session.light_home().items.is_empty());
    assert_eq!(
        session.light_measurement(id).unwrap_err().key(),
        "ui.error.gone"
    );
}

// Owner, 15.12.2026: a picture can always be kept, with how its view was set.
#[test]
fn a_picture_is_kept_with_its_settings() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let shoot = |session: &mut crate::Session, look: companion_licht::Look| {
        std::fs::write(dir.path().join("out/still.jpg"), b"jpeg").unwrap();
        session.set_light_look(look).unwrap();
        let foot = session.light_foot();
        (session.light_keep_picture("still.jpg").unwrap(), foot)
    };
    let monitor = companion_licht::Look::default();
    let (first, foot) = shoot(&mut session, monitor.clone());
    assert_eq!(
        (foot.title.as_str(), foot.sub.as_str()),
        ("Falschfarbe", "ARRI")
    );
    assert_eq!(
        (foot.place.as_str(), foot.when.as_str()),
        ("", "3.12.2026 · 21:30")
    );

    let framed = companion_licht::Look {
        view: companion_licht::View::Picture,
        ..monitor
    };
    let (second, foot) = shoot(&mut session, framed);
    assert_eq!(
        (foot.title.as_str(), foot.sub.as_str()),
        ("Bild", "2,39 : 1")
    );

    // 16 / 9 has no end: the line rounds it as the menu does.
    let wide = companion_licht::Look {
        frame_ratio: 16.0 / 9.0,
        ..session.light_look()
    };
    session.set_light_look(wide).unwrap();
    assert_eq!(session.light_foot().sub, "1,78 : 1");
    session.light_frame(&even_wall()).unwrap();
    session.light_keep("").unwrap();

    // All of it is there after a restart, each as it was set then.
    let mut session = open_bare(dir.path(), NOW);
    let items = session.light_home().items;
    let kinds: Vec<_> = items.iter().map(|i| (i.kind, i.name.as_str())).collect();
    assert_eq!(items.len(), 3);
    assert!(kinds.contains(&(Kept::Wall, "Setup 1")));
    assert!(kinds.contains(&(Kept::Picture, "Bild 2")));
    let view = session.light_picture(first).unwrap();
    assert_eq!(
        (view.name.as_str(), view.said.as_str()),
        ("Bild 1", "Falschfarbe · ARRI")
    );
    let file = view.picture.unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), b"jpeg");

    session.rename_light(second, "Küche").unwrap();
    assert_eq!(session.light_picture(second).unwrap().name, "Küche");
    session.remove_light(first).unwrap();
    assert!(!Path::new(&file).exists());
    assert!(session.light_picture(first).is_err());

    assert!(session.light_keep_picture("gone.jpg").is_err());
    assert_eq!(session.light_home().items.len(), 2);
}

// Owner, 15.12.2026: the picture of a greenscreen says its numbers too.
#[test]
fn a_greenscreens_picture_says_its_numbers() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let look = companion_licht::Look {
        greenscreen: true,
        ..companion_licht::Look::default()
    };
    session.set_light_look(look).unwrap();
    assert_eq!(session.light_foot().title, "Falschfarbe", "no wall yet");

    session.light_frame(&even_wall()).unwrap();
    session.set_light_distance("2,4").unwrap();
    let foot = session.light_foot();
    assert_eq!(
        (foot.title.as_str(), foot.more.as_str()),
        ("100 %", "Setup 1 · 2,4 m")
    );
    assert_eq!(foot.sub, "in ±⅓ Blende");

    std::fs::write(dir.path().join("out/still.jpg"), b"jpeg").unwrap();
    let id = session.light_keep("still.jpg").unwrap();
    assert!(session.light_measurement(id).unwrap().pair);
    let bare = session.light_keep("").unwrap();
    assert!(!session.light_measurement(bare).unwrap().pair);
}

#[test]
fn a_picture_that_is_not_there_keeps_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.light_frame(&even_wall()).unwrap();

    assert!(session.light_keep("gone.jpg").is_err());
    assert!(session.light_home().items.is_empty());
}

#[test]
fn a_name_is_not_given_twice() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.light_frame(&even_wall()).unwrap();
    let first = session.light_keep("").unwrap();
    session.light_keep("").unwrap();
    session.remove_light(first).unwrap();
    session.light_keep("").unwrap();

    let names: Vec<String> = session
        .light_home()
        .items
        .into_iter()
        .map(|i| i.name)
        .collect();
    assert_eq!(names, ["Setup 3", "Setup 2"], "the newest first");
}

#[test]
fn the_setup_is_saved_and_begun_anew() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.set_light_distance("1.5").unwrap();
    session.toggle_light_check("floor").unwrap();
    assert!(session.toggle_light_check("x").is_err());
    for wrong in ["0", "-2", "x", "500"] {
        let refused = session.set_light_distance(wrong).unwrap_err();
        assert_eq!(refused.key(), "ui.error.light_distance", "{wrong}");
    }

    let mut session = open_bare(dir.path(), NOW);
    let home = session.light_home();
    assert_eq!(home.distance, "1,5");
    assert!(!home.distance_note.is_empty(), "under 2 m");
    assert_eq!((home.done, home.checks.len()), (1, 7));

    session.set_light_distance("").unwrap();
    assert_eq!(session.light_home().distance, "");
    session.next_light_setup().unwrap();
    assert_eq!(session.light_home().done, 0);
}

#[test]
fn an_unreadable_book_is_set_aside() {
    for text in ["{{", "schema: 99\nmeasurements: []\n"] {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        std::fs::write(dir.path().join("data/licht.yaml"), text).unwrap();

        let mut session = open_bare(dir.path(), NOW);
        session.toggle_light_check("floor").unwrap();

        let auto: Vec<_> = std::fs::read_dir(dir.path().join("data/auto"))
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        assert_eq!(auto.len(), 1);
        assert_eq!(std::fs::read_to_string(&auto[0]).unwrap(), text);
    }
}

/// A wall reading `wall`, its corner bottom left so dark that the camera cuts it to nothing.
fn dark_corner(wall: f64) -> String {
    frame(2000.0, |r, c| {
        if r > 15 && c < 11 {
            grey(0.0)
        } else {
            green(wall)
        }
    })
}

/// A camera that cuts 2.7 off the bottom, as the Pixel 4.
fn check_pixel(session: &mut Session) {
    let full = frame(2000.0, |_, _| green(60.0 - 2.7));
    let half = frame(1000.0, |_, _| green(30.0 - 2.7));
    assert!(session.light_response(&full, &half).unwrap().usable);
}

#[test]
fn a_corner_too_dark_to_see_is_no_even_wall() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    check_pixel(&mut session);

    // 2.2 stops down at least: it may well be wall.
    let view = session.light_frame(&dark_corner(16.0)).unwrap().unwrap();
    assert_eq!(
        view.notes,
        ["Unten links: nichts messbar, mindestens 2,2 Blenden dunkler. Ist das Wand?"]
    );
    assert_eq!(view.even_tier, Tier::Check);
    let id = session.light_keep("").unwrap();
    let kept = session.light_measurement(id).unwrap();
    assert_eq!(kept.even_tier, Tier::Check, "also once it is kept");
    assert_eq!(session.light_home().items[0].tier, Tier::Check);

    // Four stops down beside a well lit wall: the studio, more likely; it is named all the same.
    let view = session.light_frame(&dark_corner(60.0)).unwrap().unwrap();
    assert_eq!(view.notes.len(), 1, "{:?}", view.notes);
    assert_eq!(view.even_tier, Tier::Good);
}

#[test]
fn a_camera_that_cannot_be_trusted_takes_no_card() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let same = frame(1000.0, |_, _| green(59.0));
    assert!(!session.light_response(&even_wall(), &same).unwrap().usable);

    let card = session.light_card(&frame(1000.0, |_, _| grey(60.0)));
    assert_eq!(card.unwrap_err().key(), "ui.error.camera_unsure");
    assert_eq!(session.light_home().card, "");

    // A measurement is kept, but never as a good one.
    let view = session.light_frame(&even_wall()).unwrap().unwrap();
    assert_eq!(view.even_tier, Tier::Check);
    let id = session.light_keep("").unwrap();
    let kept = session.light_measurement(id).unwrap();
    assert_eq!(kept.even_tier, Tier::Check);
}

#[test]
fn an_unreadable_book_that_cannot_be_set_aside_is_not_written_over() {
    let dir = TempDir::new().unwrap();
    let data = dir.path().join("data");
    std::fs::create_dir_all(&data).unwrap();
    std::fs::write(data.join("licht.yaml"), "{{").unwrap();
    // A file in the place of the folder: no copy can be made.
    std::fs::write(data.join("auto"), "").unwrap();

    let mut session = open_bare(dir.path(), NOW);
    assert!(session.toggle_light_check("floor").is_err());
    assert_eq!(
        std::fs::read_to_string(data.join("licht.yaml")).unwrap(),
        "{{"
    );

    std::fs::remove_file(data.join("auto")).unwrap();
    session.toggle_light_check("floor").unwrap();
    assert_eq!(std::fs::read_dir(data.join("auto")).unwrap().count(), 1);
}

#[test]
fn every_part_too_dark_to_see_is_named() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);

    // The studio on the right must not hide the corner of the wall on the left.
    let both = frame(2000.0, |r, c| {
        let dark = c > 20 || (r > 15 && c < 8);
        if dark {
            grey(0.0)
        } else {
            green(60.0)
        }
    });
    let view = session.light_frame(&both).unwrap().unwrap();
    assert_eq!(view.notes.len(), 1);
    for place in ["Unten links", "Oben rechts", "Rechts", "Unten rechts"] {
        assert!(view.notes[0].contains(place), "{place}: {:?}", view.notes);
    }
}

/// A wall of 100 cells in a grey picture: each is a hundredth of it. The wall loses its
/// outer cells at the grey, so it is 11 by 11 with `paint(i)` for the 10 by 10 in the corner.
fn small_wall(paint: impl Fn(usize) -> [f64; 3]) -> String {
    frame(2000.0, |r, c| match (r, c) {
        (..10, ..10) => paint(r * 10 + c),
        (..11, ..11) => green(60.0),
        _ => grey(60.0),
    })
}

#[test]
fn nine_tenths_even_is_good() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    // The first cells are a stop down: out of the tolerance.
    let off = |count: usize| small_wall(move |i| if i < count { green(30.0) } else { green(60.0) });

    let view = session.light_frame(&off(10)).unwrap().unwrap();
    assert_eq!((view.even.as_str(), view.even_tier), ("90 %", Tier::Good));

    let view = session.light_frame(&off(11)).unwrap().unwrap();
    assert_eq!((view.even.as_str(), view.even_tier), ("89 %", Tier::Check));

    // The same wall kept is just as good.
    session.light_frame(&off(10)).unwrap();
    let id = session.light_keep("").unwrap();
    let view = session.light_measurement(id).unwrap();
    assert_eq!(view.even_tier, Tier::Good);
    assert_eq!(session.light_home().items[0].tier, Tier::Good);
}

#[test]
fn a_hundredth_clipped_says_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let clipped =
        |count: usize| small_wall(move |i| if i < count { green(252.0) } else { green(60.0) });
    let says = |notes: &[String]| notes.iter().any(|n| n.contains("überbelichtet"));

    let view = session.light_frame(&clipped(1)).unwrap().unwrap();
    assert!(!says(&view.notes), "{:?}", view.notes);

    let view = session.light_frame(&clipped(2)).unwrap().unwrap();
    assert!(says(&view.notes), "{:?}", view.notes);
}

#[test]
fn two_metres_are_far_enough() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.light_frame(&even_wall()).unwrap();

    let tier_at = |session: &mut Session, metres: &str| {
        session.set_light_distance(metres).unwrap();
        let id = session.light_keep("").unwrap();
        let note = session.light_home().distance_note;
        (session.light_measurement(id).unwrap().distance_tier, note)
    };

    let (tier, note) = tier_at(&mut session, "2");
    assert_eq!((tier, note.is_empty()), (Tier::Good, true));

    let (tier, note) = tier_at(&mut session, "1,99");
    assert_eq!((tier, note.is_empty()), (Tier::Check, false));

    // Never told: nothing to check.
    let (tier, note) = tier_at(&mut session, "");
    assert_eq!((tier, note.is_empty()), (Tier::Good, true));
}

/// A wall's cells read the same while measured and once kept: rounded on one side only, a cell
/// 0.334 stops off was shown within the third of a stop on one and outside it on the other.
#[test]
fn a_kept_wall_shows_the_cells_it_showed() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let uneven = frame(2000.0, |r, c| green(50.0 + (r * 32 + c) as f64 * 0.037));
    std::fs::write(dir.path().join("out/wall.jpg"), b"jpeg").unwrap();

    let live = session.light_frame(&uneven).unwrap().unwrap().stops;
    let id = session.light_keep("wall.jpg").unwrap();

    assert_eq!(session.light_measurement(id).unwrap().stops, live);
}

#[test]
fn the_look_is_saved_and_a_wrong_one_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    assert_eq!(session.light_look(), companion_licht::Look::default());

    let mut look = session.light_look();
    look.legend = false;
    look.view = companion_licht::View::Wave;
    session.set_light_look(look.clone()).unwrap();

    let mut wrong = look.clone();
    wrong.frame_ratio = 99.0;
    let refused = session.set_light_look(wrong).unwrap_err();
    assert_eq!(refused.key(), "ui.error.light_look");
    assert_eq!(session.light_look(), look, "the stored look stays");

    let session = open_bare(dir.path(), NOW);
    assert_eq!(session.light_look(), look, "read after reopening");
}

const CUBE: &str =
    "TITLE \"Show\"\nLUT_3D_SIZE 2\n0 0 0\n1 0 0\n0 1 0\n1 1 0\n0 0 1\n1 0 1\n0 1 1\n1 1 1\n";

#[test]
fn a_lut_is_loaded_shown_and_removed() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let file = session
        .store()
        .put_outbox_new("import.cube", CUBE.as_bytes())
        .unwrap();
    let file = file.file_name().unwrap().to_string_lossy().into_owned();

    let id = session.light_add_lut(&file, "show.cube").unwrap();
    assert_eq!(session.light_luts()[0].name, "Show");
    assert!(session.light_chain().unwrap().is_none(), "not shown yet");
    let shown = companion_licht::Look {
        lut: Some(id),
        lut_on: true,
        ..session.light_look()
    };
    session.set_light_look(shown).unwrap();
    let chain = session.light_chain().unwrap().expect("the LUT is shown");
    assert_eq!((chain.size, chain.encode), (2, "logc3"));
    let strip = std::fs::read(&chain.strip).unwrap();
    assert!(strip.starts_with(b"P6\n4 2\n255\n"));

    session
        .set_light_lut_input(id, companion_licht::LutInput::AcesCct)
        .unwrap();
    assert_eq!(session.light_chain().unwrap().unwrap().encode, "acescct");

    // A picture says the LUT it was seen through, also once that LUT is gone.
    let through = companion_licht::Look {
        view: companion_licht::View::Picture,
        frame_on: false,
        ..session.light_look()
    };
    session.set_light_look(through).unwrap();
    std::fs::write(dir.path().join("out/still.jpg"), b"jpeg").unwrap();
    let kept = session.light_keep_picture("still.jpg").unwrap();
    assert_eq!(session.light_picture(kept).unwrap().said, "Bild · Show");

    session.remove_light_lut(id).unwrap();
    assert!(session.light_chain().unwrap().is_none());
    assert!(
        !std::path::Path::new(&chain.strip).exists(),
        "its files are gone"
    );
    assert_eq!(session.light_picture(kept).unwrap().said, "Bild · Show");
}

#[test]
fn a_wrong_cube_is_refused_and_named() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let file = session
        .store()
        .put_outbox_new("import.cube", b"LUT_3D_SIZE 2\n0 0 0\n")
        .unwrap();
    let file = file.file_name().unwrap().to_string_lossy().into_owned();

    let refused = session.light_add_lut(&file, "x.cube").unwrap_err();
    assert_eq!(refused.key(), "ui.error.light_lut");
    assert!(session.light_luts().is_empty());
}

pub(super) fn load_lut(session: &mut Session) -> Uuid {
    let file = session
        .store()
        .put_outbox_new("import.cube", CUBE.as_bytes())
        .unwrap();
    let file = file.file_name().unwrap().to_string_lossy().into_owned();

    session.light_add_lut(&file, "show.cube").unwrap()
}

// E-29: the material is the project's; a copy of its settings has LUTs of its own.
#[test]
fn each_project_has_its_own_luts() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let added = |a| match a {
        klappe_datenblatt::Added::New(id) => id,
        klappe_datenblatt::Added::Existing(_) => panic!("a new project"),
    };
    let first = added(session.add_project("Eins").unwrap());
    let lut = load_lut(&mut session);
    let shown = companion_licht::Look {
        lut: Some(lut),
        lut_on: true,
        ..session.light_look()
    };
    session.set_light_look(shown).unwrap();
    let finder = format!(r#"{{"lut":"{lut}","lut_on":true}}"#);
    session.sucher_set_look(&finder).unwrap();

    added(session.add_project("Zwei").unwrap());
    assert!(session.light_luts().is_empty());
    assert!(session.light_chain_of(lut).unwrap().is_none());

    added(session.add_project_like("Drei", Some(first)).unwrap());
    let copy = session.light_luts()[0].id;
    assert_ne!(copy, lut);
    assert_eq!(session.light_look().lut, Some(copy), "the copy is shown");
    assert_eq!(session.sucher_look().lut, Some(copy), "in the Sucher too");
    assert!(session.light_chain().unwrap().is_some());

    session.remove_light_lut(copy).unwrap();
    assert_eq!(session.light_look().lut, None);
    session.set_current(Some(first));
    assert!(
        session.light_chain().unwrap().is_some(),
        "the first keeps its file"
    );
}

#[test]
fn a_joined_projects_luts_come_along() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let mut project = |name: &str| match session.add_project(name).unwrap() {
        klappe_datenblatt::Added::New(id) => (id, load_lut(&mut session)),
        klappe_datenblatt::Added::Existing(_) => panic!("a new project"),
    };
    let (older, first) = project("Eins");
    let (younger, second) = project("Zwei");

    session.join_projects(older, younger).unwrap();
    session.set_current(Some(older));
    let mut luts: Vec<Uuid> = session.light_luts().iter().map(|l| l.id).collect();
    luts.sort();
    let mut both = vec![first, second];
    both.sort();
    assert_eq!(luts, both);
    assert!(session.light_chain_of(second).unwrap().is_some());
}

// Owner, 14.12.2026: a frame is typed as width and height; it stays with the project (E-29).
#[test]
fn a_typed_frame_stays_with_the_project() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.add_project("Eins").unwrap();
    let usual = session.light_frames().len();

    assert_eq!(session.light_add_frame("2,2", "1").unwrap(), Some(2.2));
    assert_eq!(session.light_add_frame("2.2", "1").unwrap(), Some(2.2));
    assert_eq!(session.light_add_frame("x", "1").unwrap(), None);
    let frames = session.light_frames();
    assert_eq!(frames.len(), usual + 1, "once");
    assert_eq!(frames[usual].text, "2,2 : 1");
    assert_eq!(
        (frames[0].text.as_str(), frames[0].id.as_str()),
        ("2,39 : 1", "")
    );

    let own = frames[usual].id.parse().unwrap();
    session.add_project("Zwei").unwrap();
    assert_eq!(session.light_frames().len(), usual);
    assert!(
        session.light_remove_frame(own).is_err(),
        "of the other project"
    );
}

// E-29: a false colour template of the project's own, made from the scale shown.
#[test]
fn an_own_template_is_made_changed_and_removed() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.add_project("Eins").unwrap();
    let makers = session.light_templates().len();

    let id = session.light_add_template().unwrap();
    assert_eq!(session.light_templates()[makers].text, "Vorlage 1");
    assert_eq!(session.light_look().false_own, Some(id));
    let page = session.light_own_template(id).unwrap();
    assert_eq!((page.bands.len(), page.bands[1].from.as_str()), (6, "2,5"));
    assert_eq!((page.colors.len(), page.room), (9, true));

    let typed = |from: &str| {
        let bands = json!([{ "from": from, "to": "42,5", "color": "green" }]);
        serde_json::from_value(json!({ "name": "Nacht", "bands": bands })).unwrap()
    };
    assert!(session.light_set_template(id, typed("38")).unwrap());
    assert!(!session.light_set_template(id, typed("50")).unwrap());
    let bands = session.light_bands();
    assert_eq!(
        (bands.len(), bands[0].from),
        (1, 0.38),
        "the last that was right"
    );
    assert_eq!(session.light_foot().sub, "Nacht");
    session.light_add_band(id).unwrap();
    assert_eq!(session.light_bands().len(), 2);

    // A greenscreen keeps its own choice; a new project may take it over.
    let green = companion_licht::Look {
        greenscreen: true,
        ..session.light_look()
    };
    session.set_light_look(green.clone()).unwrap();
    assert!(session.light_bands().is_empty());
    assert!(session.light_templates().iter().all(|t| !t.own));
    let monitor = companion_licht::Look {
        greenscreen: false,
        ..green
    };
    session.set_light_look(monitor).unwrap();

    session.light_remove_template(id).unwrap();
    assert_eq!(session.light_look().false_own, None);
    assert_eq!(session.light_bands().len(), 6, "the maker's again");
// Owner, 15.12.2026: a picture is handed on under a name that says what it is.
#[test]
fn a_kept_picture_is_handed_on_by_its_name() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    session.add_project("Wartburg").unwrap();
    let shoot = |session: &mut crate::Session, wall: bool| {
        std::fs::write(dir.path().join("out/still.jpg"), b"jpeg").unwrap();
        if wall {
            session.light_frame(&even_wall()).unwrap();
            session.light_keep("still.jpg").unwrap()
        } else {
            session.light_keep_picture("still.jpg").unwrap()
        }
    };
    let picture = shoot(&mut session, false);
    let wall = shoot(&mut session, true);
    session.rename_light(picture, "Tor Süd").unwrap();
    session.rename_light(wall, "Setup 3").unwrap();

    for (id, name) in [
        (picture, "Wartburg_Licht_Tor-Süd.jpg"),
        (wall, "Wartburg_Licht_Setup-3.jpg"),
    ] {
        let path = session.light_share(id).unwrap();
        assert_eq!(path.file_name().unwrap().to_str(), Some(name));
        assert_eq!(std::fs::read(path).unwrap(), b"jpeg");
    }

    session.light_frame(&even_wall()).unwrap();
    let bare = session.light_keep("").unwrap();
    assert_eq!(
        session.light_share(bare).unwrap_err().key(),
        ServiceError::NoPicture.key()
    );
    assert!(session.light_share(uuid::Uuid::nil()).is_err());
}
