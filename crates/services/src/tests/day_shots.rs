//! LF-77: the VFX shots of the scenes with takes on a day.

use klappe_remote::Fetched;

use super::klappe::{example, linked};
use super::*;
use crate::vfx::ShotState;
use crate::KlappeFiles;

const SCENE_FILE: &str = "szenen/m4djbtj6.json";
const SCENES_FILE: &str = "szenen.toml";
const SECOND_SCENE_FILE: &str = "szenen/m5.json";
const SECOND_SCENE: &str =
    "\n[[szene]]\nid = \"m5\"\nart = \"scene\"\nnumber = \"13\"\nheading = \"INT. FLUR\"\n";

fn file<'a>(files: &'a mut [Fetched], path: &str) -> &'a mut Fetched {
    files.iter_mut().find(|f| f.path == path).unwrap()
}

/// The example with VFX: 12.1 (effect, needs HDRI and clean plate), 12.3 (needs the screen),
/// 12.2 none; a scene 13 whose shot 13.1 has an effect.
fn with_vfx() -> Vec<Fetched> {
    let mut files = example();
    let mut scene: Json = serde_json::from_slice(&file(&mut files, SCENE_FILE).bytes).unwrap();
    scene["plans"][0]["shots"][0]["vfx"] =
        json!({"effect": "Nebel", "needs": ["hdri", "clean-plate"]});
    scene["plans"][0]["shots"][2]["vfx"] = json!({"needs": ["screen", "gone"]});

    let mut second = scene.clone();
    second["id"] = json!("m5");
    let shots = second["plans"][0]["shots"].as_array_mut().unwrap();
    shots.truncate(1);
    shots[0]["id"] = json!("s13-1");
    shots[0]["number"] = json!("13.1");
    shots[0]["vfx"] = json!({"effect": "Rauch"});

    file(&mut files, SCENE_FILE).bytes = serde_json::to_vec(&scene).unwrap();
    file(&mut files, SCENES_FILE)
        .bytes
        .extend(SECOND_SCENE.bytes());
    files.push(Fetched {
        path: SECOND_SCENE_FILE.to_string(),
        bytes: serde_json::to_vec(&second).unwrap(),
    });

    files
}

fn keep(session: &Session, files: Vec<Fetched>) {
    let link = session.klappe_link().unwrap().unwrap();
    session.keep_klappe(KlappeFiles::new(&link, files)).unwrap();
}

/// A linked session on the VFX example with a day.
fn vfx_day(dir: &TempDir) -> (Session, Uuid) {
    let mut session = linked(dir);
    keep(&session, with_vfx());
    let day = session.add_day("DT05").unwrap().id();

    (session, day)
}

#[test]
fn only_scenes_with_takes_of_the_day_count() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    session.open_first(day, "12", "1", &json!({})).unwrap();

    let view = session.day_shots(day);

    let numbers: Vec<&str> = view.shots.iter().map(|s| s.number.as_str()).collect();
    assert_eq!(numbers, ["12.1", "12.3"]);
    assert_eq!(view.note, None);
}

#[test]
fn the_list_grows_with_a_take_in_another_scene() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    let take = session.open_first(day, "12", "1", &json!({})).unwrap();

    session.open_setup(take, "13", "1", &json!({})).unwrap();

    let view = session.day_shots(day);
    let numbers: Vec<&str> = view.shots.iter().map(|s| s.number.as_str()).collect();
    assert_eq!(numbers, ["12.1", "12.3", "13.1"]);
}

#[test]
fn a_shot_shows_effect_points_and_its_state() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    session.open_first(day, "12", "1", &json!({})).unwrap();

    let view = session.day_shots(day);

    let first = &view.shots[0];
    assert_eq!(first.id, "s12-1");
    assert_eq!(first.effect, "Nebel");
    assert_eq!(first.points, ["Clean Plate", "HDRI"]);
    assert_eq!((first.takes_today, first.takes_total), (1, 1));
    assert_eq!(first.state, ShotState::Shot);
    assert_eq!(first.state_text, "gedreht");
    assert_eq!(first.takes_text, "1 heute · 1 gesamt");
    let second = &view.shots[1];
    assert_eq!(second.effect, "");
    assert_eq!(second.points, ["Green-/Bluescreen"]);
    assert_eq!(second.state, ShotState::Open);
    assert_eq!(second.state_text, "offen");
    assert_eq!((second.takes_today, second.takes_total), (0, 0));
}

#[test]
fn takes_count_today_and_in_total() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    let take = session.open_first(day, "12", "1", &json!({})).unwrap();
    session.next_take(take).unwrap();
    let later = session.add_day("DT06").unwrap().id();
    session.open_first(later, "12", "1", &json!({})).unwrap();

    let view = session.day_shots(day);

    assert_eq!(view.shots[0].takes_today, 2);
    assert_eq!(view.shots[0].takes_total, 3);
}

#[test]
fn hdri_is_marked_by_a_new_setup_answered_yes() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    let take = session.open_first(day, "12", "1", &json!({})).unwrap();
    assert!(!session.day_shots(day).shots[0].hdri);

    let setup = session.take_view(take).unwrap().setup_id.unwrap();
    set(&mut session, "setup", setup, "hdri", json!(true));

    assert!(session.day_shots(day).shots[0].hdri);
}

#[test]
fn a_shot_of_a_scene_without_takes_today_stays_out_though_shot_before() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    let earlier = session.add_day("DT04").unwrap().id();
    session.open_first(earlier, "13", "1", &json!({})).unwrap();
    session.open_first(day, "12", "1", &json!({})).unwrap();

    let view = session.day_shots(day);

    assert!(view.shots.iter().all(|s| s.number != "13.1"));
}

#[test]
fn the_projects_own_checklist_names_its_points() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let mut files = with_vfx();
    let projekt = file(&mut files, "projekt.toml");
    projekt.bytes.extend(
        b"\n[[vfx]]\nid = \"hdri\"\nname = \"Lichtprobe\"\n\n[[vfx]]\nid = \"screen\"\nname = \"Screen\"\n",
    );
    keep(&session, files);
    let day = session.add_day("DT05").unwrap().id();
    session.open_first(day, "12", "1", &json!({})).unwrap();

    let view = session.day_shots(day);

    // `clean-plate` is no point of the own list: only the effect asks for VFX of 12.1.
    assert_eq!(view.shots[0].points, ["Lichtprobe"]);
    assert_eq!(view.shots[1].points, ["Screen"]);
}

#[test]
fn a_session_in_english_names_the_standard_points() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    session.open_first(day, "12", "1", &json!({})).unwrap();
    session.set_prefs("dark", "en").unwrap();

    let view = session.day_shots(day);

    assert_eq!(view.shots[0].points, ["Clean plate", "HDRI"]);
    assert_eq!(view.shots[0].state_text, "shot");
}

#[test]
fn without_a_link_the_list_says_it_needs_one() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    let view = session.day_shots(day);

    assert!(view.shots.is_empty());
    assert_eq!(
        view.note.as_deref(),
        Some(session.text("ui.shots.note.no_link"))
    );
    assert!(view.linkable, "the page offers the link");
}

#[test]
fn before_the_first_sync_the_list_says_so() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    let day = session.add_day("DT05").unwrap().id();

    let view = session.day_shots(day);

    assert!(view.shots.is_empty());
    assert_eq!(
        view.note.as_deref(),
        Some(session.text("ui.shots.note.no_copy"))
    );
    assert!(!view.linkable);
}

#[test]
fn an_unreadable_copy_gives_an_empty_list_with_a_note() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    session.open_first(day, "12", "1", &json!({})).unwrap();
    let link = session.klappe_link().unwrap().unwrap();
    let copy = dir.path().join(format!("data/klappe/{}", link.project));
    std::fs::write(copy.join(SCENES_FILE), b"[[szene]\n").unwrap();

    let view = session.day_shots(day);

    assert!(view.shots.is_empty());
    assert_eq!(
        view.note.as_deref(),
        Some(session.text("ui.shots.note.unreadable"))
    );
}

#[test]
fn a_day_without_vfx_shots_says_so() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let day = session.add_day("DT05").unwrap().id();
    session.open_first(day, "12", "1", &json!({})).unwrap();

    let view = session.day_shots(day);

    assert!(view.shots.is_empty());
    assert_eq!(
        view.note.as_deref(),
        Some(session.text("ui.shots.note.none"))
    );
}

#[test]
fn hdri_of_a_deleted_take_does_not_count() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    let take = session.open_first(day, "12", "1", &json!({})).unwrap();
    let setup = session.take_view(take).unwrap().setup_id.unwrap();
    set(&mut session, "setup", setup, "hdri", json!(true));
    session.delete("take", take).unwrap();
    session.open_first(day, "12", "2", &json!({})).unwrap();

    let first = &session.day_shots(day).shots[0];

    assert_eq!(first.state, ShotState::Open);
    assert!(
        !first.hdri,
        "state {:?} with hdri {}",
        first.state, first.hdri
    );
}

#[test]
fn hdri_of_a_deleted_day_does_not_count() {
    let dir = TempDir::new().unwrap();
    let (mut session, day) = vfx_day(&dir);
    let old = session.add_day("DT04").unwrap().id();
    let take = session.open_first(old, "12", "1", &json!({})).unwrap();
    let setup = session.take_view(take).unwrap().setup_id.unwrap();
    set(&mut session, "setup", setup, "hdri", json!(true));
    session.delete("day", old).unwrap();
    session.open_first(day, "12", "2", &json!({})).unwrap();

    let first = &session.day_shots(day).shots[0];

    assert_eq!(first.takes_total, 0);
    assert!(!first.hdri);
}
