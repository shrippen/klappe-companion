//! The Sucher through the session: keeping stills, their locations, the bands, the format.

use klappe_remote::Fetched;
use klappe_sucher::Format;

use super::klappe::example;
use super::*;
use klappe_sucher::Sheet;

use crate::project_file::ProjectFile;
use crate::{KlappeFiles, ServiceError, Shot};

pub(super) const PICTURE: &[u8] = b"JPEG-BYTES";
const LATER: &str = "2026-12-04T09:41:00+01:00";
const BURGHOF: &str = "Burghof";
const TURM: &str = "Bergfried";

fn shot() -> Shot {
    Shot::from_parts(50.0, (0.0, 0.0), "", "", (f64::NAN, f64::NAN))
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

pub(super) fn keep(session: &mut Session, dir: &TempDir, place: Option<&str>) -> Uuid {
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

    let gallery = session.sucher_gallery().unwrap();
    let count = |id: &str| gallery.iter().find(|p| p.id == id).map(|p| p.count);
    assert_eq!(
        (gallery[0].id.as_str(), gallery[0].name.as_str()),
        ("", "Ohne Drehort")
    );
    assert_eq!(
        (count(""), count(hof), count(saal)),
        (Some(1), Some(2), Some(0))
    );
    let at_hof = gallery.iter().find(|p| p.id == hof).unwrap();
    assert_eq!(at_hof.newest[0].id, second, "the newest first");
}

// Owner, 15.12.2026: one picture or a location's as a ZIP to hand on, under names that say what they
// are.
#[test]
fn a_still_and_a_location_are_handed_out() {
    let dir = TempDir::new().unwrap();
    let (mut session, hof, saal) = with_places(&dir);
    let first = keep(&mut session, &dir, Some(hof));
    session.sucher_set_name(first, "Tor: Süd").unwrap();
    drop(session);
    let mut session = open_at(dir.path(), LATER);
    let second = keep(&mut session, &dir, Some(hof));

    let one = session.sucher_share(first).unwrap();
    let name = one.file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.ends_with("_Burghof_Tor-Süd-50-mm.jpg"), "{name}");
    let kept = session.sucher_stills(Some(hof)).unwrap();
    let file = &kept.iter().find(|s| s.id == first).unwrap().file;
    assert_eq!(std::fs::read(&one).unwrap(), std::fs::read(file).unwrap());

    let all = session.sucher_share_place(Some(hof)).unwrap();
    assert!(all.to_string_lossy().ends_with("_Burghof.zip"));
    let bytes = std::fs::read(&all).unwrap();
    assert!(bytes.starts_with(b"PK"));
    let holds = |text: &str| bytes.windows(text.len()).any(|w| w == text.as_bytes());
    assert!(holds("01_Tor-Süd-50-mm.jpg"), "the oldest first");
    assert!(holds("02_2"), "without a name by its time");

    // A file this device lacks is left out; without any there is nothing to hand on.
    std::fs::remove_file(file).unwrap();
    assert!(session.sucher_share(first).is_err());
    assert!(session.sucher_share_place(Some(hof)).is_ok());
    session.sucher_remove(second).unwrap();
    let none = session.sucher_share_place(Some(hof)).unwrap_err();
    assert_eq!(none.key(), "ui.error.no_picture");
    assert!(session.sucher_share_place(Some(saal)).is_err());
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
fn the_last_location_is_that_of_the_newest_still_with_one() {
    let dir = TempDir::new().unwrap();
    let (mut session, hof, saal) = with_places(&dir);
    assert!(session.sucher_last_place().unwrap().is_none());
    keep(&mut session, &dir, Some(saal));
    drop(session);

    let mut session = open_at(dir.path(), LATER);
    let newest = keep(&mut session, &dir, Some(hof));
    keep(&mut session, &dir, None);
    assert_eq!(session.sucher_last_place().unwrap().unwrap().id, hof);

    session.sucher_remove(newest).unwrap();
    assert_eq!(session.sucher_last_place().unwrap().unwrap().id, saal);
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
fn a_removed_still_is_hidden_and_keeps_its_picture() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let id = keep(&mut session, &dir, None);

    session.sucher_remove(id).unwrap();
    assert!(session.sucher_stills(None).unwrap().is_empty());
    assert!(dir.path().join(format!("data/medien/{id}.jpg")).exists());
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

// Owner, 15.12.2026: the Sucher's LUT and frame are its own, apart from Licht's.
#[test]
fn the_look_is_the_suchers_own() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let lut = super::light_material::load_lut(&mut session);
    let json = format!(
        r#"{{"frame_on":false,"frame_ratio":1.85,"lut":"{lut}","lut_on":true,"fill":true}}"#
    );
    let light = session.light_look();

    session.sucher_set_look(&json).unwrap();
    assert_eq!(session.light_look(), light);
    assert!(session.sucher_set_look(r#"{"frame_ratio":0}"#).is_err());
    drop(session);

    let session = open_at(dir.path(), LATER);
    let look = session.sucher_look();
    assert_eq!(
        (look.lut, look.lut_on, look.frame_ratio),
        (Some(lut), true, 1.85)
    );
}

// Owner, 15.12.2026: every setting belongs to one project.
#[test]
fn the_settings_belong_to_the_open_project() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    session.sucher_set_look(r#"{"frame_ratio":1.85}"#).unwrap();
    session.sucher_set_foot(r#"["date"]"#).unwrap();
    let mut light = session.light_look();
    light.frame_ratio = 1.85;
    session.set_light_look(light).unwrap();
    let set = |session: &crate::Session| {
        let fields = session.sucher_foot_fields();

        (
            session.sucher_look().frame_ratio,
            session.light_look().frame_ratio,
            fields.iter().filter(|f| f.shown).count(),
        )
    };
    assert_eq!(set(&session), (1.85, 1.85, 1));

    session.add_project("Zweiter Film").unwrap();
    let second = session.current().unwrap();
    assert_eq!(set(&session), (2.39, 2.39, 7), "a new project has its own");
    session.close_project();
    assert_eq!(session.light_look().frame_ratio, 2.39, "Kein Projekt too");

    drop(session);
    let mut session = open_at(dir.path(), LATER);
    session.open_project(first).unwrap();
    assert_eq!(set(&session), (1.85, 1.85, 1));

    // The older project keeps its own when a younger one is joined into it.
    session.join_projects(second, first).unwrap();
    assert_eq!(set(&session), (1.85, 1.85, 1));
}

// Owner, 15.12.2026: own focal lengths per project; the match of the phone's lens holds for all.
#[test]
fn the_lenses_are_the_projects_and_the_match_the_phones() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let json = r#"{"kind":"zoom","set":[32,21],"zoom_min":24,"zoom_max":70}"#;
    session.sucher_set_lenses(json).unwrap();
    session.sucher_set_scale(1.03).unwrap();
    assert!(session.sucher_set_lenses(r#"{"set":[]}"#).is_err());
    assert!(session.sucher_set_scale(0.0).is_err());
    drop(session);

    let mut session = open_at(dir.path(), LATER);
    assert_eq!(session.sucher_lenses().set, [21.0, 32.0]);
    assert_eq!(session.sucher_scale(), 1.03);
    let first = session.current();
    session.add_project("Zweiter Film").unwrap();
    assert_eq!(session.sucher_lenses(), crate::FinderLenses::default());
    assert_eq!(session.sucher_scale(), 1.03);
    session.add_project_like("Teil 2", first).unwrap();
    assert_eq!(session.sucher_lenses().zoom_max, 70.0);
}

// Owner, 15.12.2026: a new project may take the settings of another, as a copy.
#[test]
fn a_new_project_takes_the_settings_of_another_as_a_copy() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let first = session.current().unwrap();
    let lenses = session.sheet().live_lenses().len();
    session
        .make_lens("Zeiss 50", &serde_json::json!({}))
        .unwrap();
    session.add_field("take", "Nebel", "text").unwrap();
    let gone = session.add_field("take", "Rauch", "text").unwrap();
    session.remove_field(&gone).unwrap();
    let fields = session.sheet().template.fields.len();
    session.sucher_set_look(r#"{"frame_ratio":1.85}"#).unwrap();
    session.sucher_set_format("Mini LF", 36.7, 25.54).unwrap();
    let mut light = session.light_look();
    light.frame_ratio = 1.33;
    session.set_light_look(light).unwrap();

    session.add_project_like("Teil 2", Some(first)).unwrap();
    assert_ne!(session.current(), Some(first));
    assert_eq!(session.sheet().live_lenses().len(), lenses + 1);
    assert_eq!(session.sheet().template.fields.len(), fields - 1);
    assert!(session
        .sheet()
        .template
        .fields
        .iter()
        .all(|f| f.id.0 != gone));
    assert!(session.sheet().takes.is_empty() && session.sheet().days.is_empty());
    assert_eq!(session.sucher_look().frame_ratio, 1.85);
    assert_eq!(session.sucher_format().unwrap().name, "Mini LF");
    assert_eq!(session.light_look().frame_ratio, 1.33);

    // A copy: what changes here stays here.
    session.add_field("take", "Regen", "text").unwrap();
    session.sucher_set_look(r#"{"frame_ratio":2.0}"#).unwrap();
    session.open_project(first).unwrap();
    assert_eq!(session.sheet().template.fields.len(), fields);
    assert_eq!(session.sucher_look().frame_ratio, 1.85);

    session.add_project("Teil 3").unwrap();
    assert_eq!(session.sucher_look().frame_ratio, 2.39, "without a choice");
    let nobody = session.add_project_like("Teil 4", Some(Uuid::new_v4()));
    assert!(nobody.is_err());
}

// Review of #226: settings put back to the defaults counted as none.
#[test]
fn settings_put_back_to_the_defaults_are_the_projects_own() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let older = session.current().unwrap();
    session.sucher_set_look(r#"{"frame_ratio":1.85}"#).unwrap();
    session.sucher_set_look(r#"{"frame_ratio":2.39}"#).unwrap();
    session.add_project("Zweiter Film").unwrap();
    let younger = session.current().unwrap();
    session.sucher_set_look(r#"{"frame_ratio":1.33}"#).unwrap();

    session.join_projects(older, younger).unwrap();

    assert_eq!(session.current(), Some(older));
    assert_eq!(session.sucher_look().frame_ratio, 2.39);
}

#[test]
fn a_joined_project_leaves_its_settings_to_one_without() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let older = session.current().unwrap();
    session.add_project("Zweiter Film").unwrap();
    let younger = session.current().unwrap();
    session.sucher_set_look(r#"{"frame_ratio":1.85}"#).unwrap();
    let mut light = session.light_look();
    light.frame_ratio = 1.85;
    session.set_light_look(light).unwrap();

    session.join_projects(older, younger).unwrap();
    assert_eq!(session.current(), Some(older));
    assert_eq!(session.sucher_look().frame_ratio, 1.85);
    assert_eq!(session.light_look().frame_ratio, 1.85);
}

#[test]
fn the_line_under_a_still_follows_the_setting() {
    let dir = TempDir::new().unwrap();
    let (mut session, hof, _) = with_places(&dir);
    let shot = Shot::from_parts(35.5, (2.39, 1.0), "Rec709", hof, (50.97, -10.3));

    let foot = session.sucher_foot(&shot).unwrap();
    assert_eq!(foot.title, "35,5 mm");
    assert_eq!(
        (foot.sub.as_str(), foot.more.as_str()),
        ("Super 35", "2,39 : 1 · Rec709")
    );
    assert_eq!(
        (foot.place.as_str(), foot.when.as_str()),
        ("Burghof · P", "3.12.2026 · 21:30")
    );

    session
        .sucher_set_foot(r#"["frame", "position", "device"]"#)
        .unwrap();
    let foot = session.sucher_foot(&shot).unwrap();
    assert_eq!(foot.title, "35,5 mm", "always");
    // No device name is set: that part falls away.
    assert_eq!((foot.sub.as_str(), foot.more.as_str()), ("", "2,39 : 1"));
    assert_eq!(
        (foot.place.as_str(), foot.when.as_str()),
        ("", "50,97° N 10,30° W")
    );

    // 16 / 9 has no end: the line rounds it.
    let wide = Shot::from_parts(35.5, (16.0 / 9.0, 1.0), "", "", (f64::NAN, f64::NAN));
    assert_eq!(session.sucher_foot(&wide).unwrap().more, "1,78 : 1");

    let none = session.sucher_foot(&self::shot()).unwrap();
    assert_eq!((none.more.as_str(), none.when.as_str()), ("", ""));
}

#[test]
fn the_choice_of_fields_is_listed_and_kept() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let shown = |session: &crate::Session| -> Vec<&'static str> {
        let fields = session.sucher_foot_fields();
        fields.iter().filter(|f| f.shown).map(|f| f.key).collect()
    };
    let standard = ["format", "frame", "lut", "place", "project", "date", "time"];

    let fields = session.sucher_foot_fields();
    assert_eq!((fields.len(), fields[0].name.as_str()), (9, "Kameraformat"));
    assert_eq!(shown(&session), standard);

    assert!(session.sucher_set_foot(r#"["colour"]"#).is_err());
    assert_eq!(shown(&session), standard, "an unknown one is refused");

    session.sucher_set_foot(r#"["date"]"#).unwrap();
    drop(session);
    assert_eq!(shown(&open(&dir)), ["date"]);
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
    let wide = Shot::from_parts(50.0, (100.0, 1.0), "", "", (f64::NAN, 0.0));
    let zero = Shot::from_parts(0.0, (0.0, 0.0), "", "", (0.0, 0.0));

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

// Found 15.12.2026: after two projects became one, the stills of the younger were in no list.
#[test]
fn a_joined_projects_stills_come_along() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let older = session.add_project("Eins").unwrap().id();
    let first = keep(&mut session, &dir, None);
    let younger = session.add_project("Zwei").unwrap().id();
    let second = keep(&mut session, &dir, None);

    session.join_projects(older, younger).unwrap();
    session.set_current(Some(older));
    let mut stills: Vec<Uuid> = session
        .sucher_stills(None)
        .unwrap()
        .iter()
        .map(|s| s.id)
        .collect();
    stills.sort();
    let mut both = vec![first, second];
    both.sort();
    assert_eq!(stills, both);
    assert!(!dir
        .path()
        .join(format!("data/sucher-{younger}.yaml"))
        .exists());
}

// The stills go to the project's other devices: the place they were taken at only if chosen.
#[test]
fn the_position_is_kept_only_where_it_is_shown() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let here = || Shot::from_parts(35.0, (0.0, 0.0), "", "", (50.97, 10.3));
    let file = |session: &crate::Session| {
        let name = format!("data/sucher-{}.yaml", session.current().unwrap());

        std::fs::read_to_string(dir.path().join(name)).unwrap()
    };

    pick(&dir, "a.jpg");
    session.sucher_keep("a.jpg", here()).unwrap();
    assert!(!file(&session).contains("50.97"));

    session.sucher_set_foot(r#"["position"]"#).unwrap();
    pick(&dir, "b.jpg");
    session.sucher_keep("b.jpg", here()).unwrap();
    assert!(file(&session).contains("50.97"));
}

// Audit 15.12.2026: Licht kept its edits above what its file already held, the Sucher did not.
#[test]
fn an_edit_with_the_clock_set_back_is_still_the_newer_one() {
    let dir = TempDir::new().unwrap();
    let mut session = open_at(dir.path(), LATER);
    let id = keep(&mut session, &dir, None);
    session.sucher_set_name(id, "Tor").unwrap();
    let project = session.current().unwrap();
    let high = |session: &Session| session.project_file::<Sheet>(project).unwrap().high();
    let before = high(&session);
    drop(session);

    let mut session = open_at(dir.path(), NOW);
    session.sucher_set_name(id, "Turm").unwrap();

    assert!(high(&session) > before);
}

// CodeRabbit, #209: "Rückgängig" names the project as it was, and looked into an empty sheet.
#[test]
fn a_still_comes_back_after_its_project_was_joined() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let older = session.add_project("Eins").unwrap().id();
    let younger = session.add_project("Zwei").unwrap().id();
    let id = keep(&mut session, &dir, None);
    let removed = session.sucher_remove(id).unwrap();

    session.join_projects(older, younger).unwrap();
    session
        .restore(removed.project, removed.kind, &removed.key)
        .unwrap();

    assert_eq!(session.sucher_stills(None).unwrap()[0].id, id);
}

// CodeRabbit, #204: projects joined before the stills followed get theirs at the next start.
#[test]
fn stills_left_behind_come_at_the_next_start() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let older = session.add_project("Eins").unwrap().id();
    let younger = session.add_project("Zwei").unwrap().id();
    keep(&mut session, &dir, None);
    let left = dir.path().join(format!("data/sucher-{younger}.yaml"));
    let stills = std::fs::read(&left).unwrap();
    session.join_projects(older, younger).unwrap();
    let here = dir.path().join(format!("data/sucher-{older}.yaml"));
    std::fs::remove_file(here).unwrap();
    std::fs::write(&left, stills).unwrap();
    drop(session);

    let mut session = open_bare(dir.path(), NOW);
    session.set_current(Some(older));

    assert_eq!(session.sucher_stills(None).unwrap().len(), 1);
}

// CodeRabbit, #204: what a later app wrote was read without what this one does not know, and the
// next edit wrote it back like that.
#[test]
fn a_document_of_a_later_app_is_left_alone() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let id = keep(&mut session, &dir, None);
    let name = format!("data/sucher-{}.yaml", session.current().unwrap());
    let path = dir.path().join(name);
    let later = std::fs::read_to_string(&path)
        .unwrap()
        .replace("schema: 1", "schema: 2\nweather: rain");
    std::fs::write(&path, &later).unwrap();

    let refused = session.sucher_set_name(id, "Tor").unwrap_err();

    assert_eq!(refused.key(), "ui.error.save");
    assert_eq!(std::fs::read_to_string(&path).unwrap(), later);
}
