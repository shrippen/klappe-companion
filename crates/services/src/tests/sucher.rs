//! The Sucher through the session: keeping stills, their locations, the bands, the format.

use klappe_remote::Fetched;
use klappe_sucher::Format;

use super::klappe::example;
use super::*;
use crate::sucher::{BandField, Bands};
use crate::{KlappeFiles, ServiceError, Shot};

const PICTURE: &[u8] = b"JPEG-BYTES";
const LATER: &str = "2026-12-04T09:41:00+01:00";
const BURGHOF: &str = "Burghof";
const TURM: &str = "Bergfried";

fn shot() -> Shot {
    Shot::from_parts(50.0, (0.0, 0.0), "", "", (f64::NAN, f64::NAN)).unwrap()
}

fn pick(dir: &TempDir, name: &str) {
    std::fs::write(dir.path().join("out").join(name), PICTURE).unwrap();
}

/// A session whose Klappe copy has two locations, by their ids.
fn with_places(dir: &TempDir) -> (Session, &'static str, &'static str) {
    let mut session = open(dir);
    session.link_klappe("/Filme/Wartburg.klappe/").unwrap();
    let link = session.klappe_link().unwrap().unwrap();
    let (hof, saal) = ("a-hof", "b-saal");
    let mut files = example();
    for (id, name) in [(hof, BURGHOF), (saal, TURM)] {
        files.push(Fetched {
            path: format!("drehorte/{id}.toml"),
            bytes: format!("id = \"{id}\"\nname = \"{name}\"\n").into_bytes(),
        });
    }
    session.keep_klappe(KlappeFiles::new(&link, files)).unwrap();

    (session, hof, saal)
}

fn keep(session: &mut Session, dir: &TempDir, place: Option<&str>) -> Uuid {
    pick(dir, "a.jpg");
    let shot = Shot {
        place: place.map(str::to_string),
        ..shot()
    };

    session.sucher_keep("a.jpg", shot).unwrap()
}

#[test]
fn a_still_is_kept_with_its_picture() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let id = keep(&mut session, &dir, None);

    let stills = session.sucher_stills(None).unwrap();
    assert_eq!(stills.len(), 1);
    assert_eq!(stills[0].id, id);
    assert_eq!(stills[0].focal, "50 mm");
    assert_eq!(stills[0].format, "Super 35");
    assert_eq!(stills[0].time, "21:30");
    assert_eq!(
        std::fs::read(dir.path().join(format!("data/medien/{id}.jpg"))).unwrap(),
        PICTURE
    );
    assert_eq!(
        stills[0].file,
        format!("{}/data/medien/{id}.jpg", dir.path().display())
    );
    assert!(!dir.path().join("out/a.jpg").exists());
}

#[test]
fn a_missing_picture_keeps_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert!(session.sucher_keep("nope.jpg", shot()).is_err());

    assert!(session.sucher_stills(None).unwrap().is_empty());
}

#[test]
fn stills_are_listed_by_location_newest_first() {
    let dir = TempDir::new().unwrap();
    let (mut session, hof, saal) = with_places(&dir);
    let first = keep(&mut session, &dir, Some(hof));
    keep(&mut session, &dir, None);
    drop(session);

    let mut session = open_at(dir.path(), LATER);
    let second = keep(&mut session, &dir, Some(hof));

    let at_hof: Vec<Uuid> = session
        .sucher_stills(Some(hof))
        .unwrap()
        .iter()
        .map(|s| s.id)
        .collect();
    assert_eq!(at_hof, [second, first]);
    assert_eq!(
        session.sucher_stills(Some(hof)).unwrap()[0].place_name,
        BURGHOF
    );
    assert!(session.sucher_stills(Some(saal)).unwrap().is_empty());
    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);

    let counts = session.sucher_counts().unwrap();
    assert_eq!(counts[""], 1);
    assert_eq!(counts[hof], 2);
    assert_eq!(counts[saal], 0);
}

#[test]
fn places_come_by_name() {
    let dir = TempDir::new().unwrap();
    let (session, hof, saal) = with_places(&dir);

    let places = session.sucher_places();

    let names: Vec<&str> = places.iter().map(|p| p.name.as_str()).collect();
    // The example project has the Sängersaal too.
    assert_eq!(names, [TURM, BURGHOF, "Sängersaal"]);
    assert_eq!(places[0].id, saal);
    assert_eq!(places[1].id, hof);
}

#[test]
fn a_still_moves_to_another_location_and_back() {
    let dir = TempDir::new().unwrap();
    let (mut session, hof, saal) = with_places(&dir);
    let id = keep(&mut session, &dir, Some(hof));

    session
        .sucher_set_place(id, Some(saal.to_string()))
        .unwrap();
    assert_eq!(session.sucher_stills(Some(saal)).unwrap().len(), 1);

    session.sucher_set_place(id, None).unwrap();
    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);
}

#[test]
fn name_and_note_are_kept() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let id = keep(&mut session, &dir, None);

    session.sucher_set_name(id, " Torbogen ").unwrap();
    session.sucher_set_note(id, "Gegenlicht ab 16 Uhr").unwrap();

    let still = &session.sucher_stills(None).unwrap()[0];
    assert_eq!(still.name, "Torbogen");
    assert_eq!(still.note, "Gegenlicht ab 16 Uhr");
}

#[test]
fn a_removed_still_is_hidden_and_comes_back_with_its_picture() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let id = keep(&mut session, &dir, None);

    session.sucher_remove(id).unwrap();
    assert!(session.sucher_stills(None).unwrap().is_empty());
    assert!(dir.path().join(format!("data/medien/{id}.jpg")).exists());

    session.sucher_restore(id).unwrap();
    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);
}

#[test]
fn stills_are_kept_across_a_restart_and_per_project() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    keep(&mut session, &dir, None);
    session.add_project("Zweites").unwrap();
    assert!(session.sucher_stills(None).unwrap().is_empty());
    drop(session);

    let session = open_at(dir.path(), LATER);

    // The project used last is open again: the second one, without stills.
    assert!(session.sucher_stills(None).unwrap().is_empty());
    assert_eq!(
        std::fs::read_dir(dir.path().join("data"))
            .unwrap()
            .filter(|e| e
                .as_ref()
                .unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with("sucher-"))
            .count(),
        1
    );
}

#[test]
fn the_format_is_super_35_until_one_is_set() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    assert_eq!(session.sucher_format().unwrap().name, "Super 35");
    assert!(session.sucher_formats().len() > 1);

    let format = Format {
        name: "Full frame".to_string(),
        width_mm: 36.0,
        height_mm: 24.0,
    };
    session.sucher_set_format("Full frame", 36.0, 24.0).unwrap();
    keep(&mut session, &dir, None);

    assert_eq!(session.sucher_format().unwrap(), format);
    assert_eq!(session.sucher_stills(None).unwrap()[0].format, "Full frame");

    assert!(session.sucher_set_format("Null", 0.0, 24.0).is_err());
    assert_eq!(session.sucher_format().unwrap(), format);
}

#[test]
fn the_bands_follow_the_setting() {
    let dir = TempDir::new().unwrap();
    let (mut session, hof, _) = with_places(&dir);
    let shot = Shot::from_parts(35.5, (2.39, 1.0), "Rec709", hof, (50.97, -10.3)).unwrap();

    let lines = session.sucher_bands(&shot).unwrap();
    assert_eq!(lines.top, "35,5 mm · Super 35 · 21:30");
    assert_eq!(lines.bottom, "Burghof · 3.12.");

    let bands = Bands {
        top: vec![BandField::Frame, BandField::Lut, BandField::Position],
        bottom: vec![BandField::Project, BandField::Device, BandField::Place],
    };
    session
        .sucher_set_bands(&serde_json::to_string(&bands).unwrap())
        .unwrap();
    let lines = session.sucher_bands(&shot).unwrap();
    assert_eq!(lines.top, "2,39:1 · Rec709 · 50,97° N 10,30° W");
    // No device name is set: that part falls away.
    assert_eq!(lines.bottom, "P · Burghof");

    let none = session.sucher_bands(&self::shot()).unwrap();
    assert_eq!(none.top, "");
    assert_eq!(none.bottom, "P");
}

#[test]
fn the_choice_of_bands_is_listed_and_kept() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let fields = session.sucher_band_fields();
    assert_eq!(fields.top, ["focal", "format", "time"]);
    assert_eq!(fields.bottom, ["place", "date"]);
    assert_eq!(fields.all.len(), 10);
    assert_eq!(fields.all[0].name, "Brennweite");

    session
        .sucher_set_bands(r#"{"top": ["date"], "bottom": []}"#)
        .unwrap();
    drop(session);
    let session = open(&dir);
    assert_eq!(session.sucher_band_fields().top, ["date"]);
    assert!(session.sucher_band_fields().bottom.is_empty());
}

#[test]
fn an_unknown_band_field_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let refused = session.sucher_set_bands(r#"{"top": ["colour"], "bottom": []}"#);

    assert!(refused.is_err());
    assert_eq!(
        session.sucher_band_fields().top,
        ["focal", "format", "time"]
    );
}

#[test]
fn without_a_project_there_is_no_sucher() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    pick(&dir, "a.jpg");

    assert!(!session.sucher_has_project());
    assert!(session.sucher_stills(None).unwrap().is_empty());
    assert!(session.sucher_places().is_empty());
    let refused = session.sucher_keep("a.jpg", shot()).unwrap_err();
    assert!(matches!(refused, ServiceError::NoSucherProject));
    assert_eq!(refused.key(), "ui.error.sucher_no_project");
    assert!(dir.path().join("out/a.jpg").exists());
}

#[test]
fn a_bad_frame_or_focal_length_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    pick(&dir, "a.jpg");
    let wide = Shot::from_parts(50.0, (100.0, 1.0), "", "", (f64::NAN, 0.0)).unwrap();
    let zero = Shot::from_parts(0.0, (0.0, 0.0), "", "", (0.0, 0.0)).unwrap();

    assert!(session.sucher_keep("a.jpg", wide).is_err());
    assert!(session.sucher_keep("a.jpg", zero).is_err());
    assert!(session.sucher_stills(None).unwrap().is_empty());
    assert!(
        !dir.path().join("data/medien").exists()
            || std::fs::read_dir(dir.path().join("data/medien"))
                .unwrap()
                .count()
                == 0
    );
}
