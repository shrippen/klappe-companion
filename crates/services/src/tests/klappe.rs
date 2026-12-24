//! The link to a Klappe project and its copy, with Klappe's example project as fetched.

use std::path::{Path, PathBuf};

use klappe_datenblatt::ShotRef;
use klappe_remote::Fetched;

use super::*;
use crate::{KlappeFiles, KlappeView, ServiceError};

/// Of format 5, as 0.1.0 kept it.
const EXAMPLE: &str = "testdata/beispiel.klappe";

const AGENCY_PEOPLE: &str = "[[person]]\nid = \"p1\"\nname = \"Ada\"\nagency = \"Nordlicht\"\n";

/// `AGENCY_PEOPLE`'s text as the conversion writes it.
const AGENCY_CONTACTS: &str = "[[kontakt]]\nperson = \"p1\"\nagency = \"a1\"\n\n\
    [[agentur]]\nid = \"a1\"\nname = \"Nordlicht\"\n";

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

pub(super) fn example() -> Vec<Fetched> {
    fetched(&Path::new(env!("CARGO_MANIFEST_DIR")).join(EXAMPLE))
}

/// A session whose project is linked and has the example as its copy.
pub(super) fn linked(dir: &TempDir) -> Session {
    let mut session = open(dir);
    session.link_klappe(" /Filme/Wartburg.klappe/ ").unwrap();
    let link = session.klappe_link().unwrap().unwrap();
    session
        .keep_klappe(KlappeFiles::new(&link, example()))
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

    assert_eq!(error.key(), "ui.error.input");
}

#[test]
fn link_to_another_folder_drops_the_old_copy() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);

    session.link_klappe("Filme/Anderes.klappe").unwrap();

    assert!(session.shot_choices().unwrap().is_empty());
}

// Review of #207: with the link file unreadable, the folder before is not known.
#[test]
fn link_after_an_unreadable_one_drops_the_old_copy() {
    let dir = TempDir::new().unwrap();
    drop(linked(&dir));
    std::fs::write(dir.path().join("data/klappe.yaml"), "projects: [kaputt\n").unwrap();
    let mut session = open(&dir);

    session.link_klappe("Filme/Anderes.klappe").unwrap();

    assert!(session.shot_choices().unwrap().is_empty());
}

#[test]
fn same_link_again_keeps_the_copy() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);

    session.link_klappe("Filme/Wartburg.klappe/").unwrap();

    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

#[test]
fn fetch_of_a_link_changed_meanwhile_is_not_kept() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    let old = session.klappe_link().unwrap().unwrap();

    session.link_klappe("Filme/Anderes.klappe").unwrap();
    let kept = session.keep_klappe(KlappeFiles::new(&old, example()));

    assert!(kept.is_err());
    assert!(session.shot_choices().unwrap().is_empty());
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
    let link = session.klappe_link().unwrap().unwrap();
    let mut broken = example();
    for file in &mut broken {
        if file.path == "szenen.toml" {
            file.bytes = b"[[szene]\n".to_vec();
        }
    }

    let error = session
        .keep_klappe(KlappeFiles::new(&link, broken))
        .unwrap_err();

    assert_eq!(error.key(), "ui.error.klappe");
    assert_eq!(session.shot_choices().unwrap().len(), 5);
    let staged = dir.path().join(format!("data/klappe/{}.neu", link.project));
    assert!(!staged.exists(), "the refused fetch is not left behind");
}

#[test]
fn newer_klappe_project_is_named_and_refused() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);
    let link = session.klappe_link().unwrap().unwrap();
    let mut newer = example();
    for file in &mut newer {
        if file.path == "projekt.toml" {
            file.bytes = b"format_version = 99\ntitle = \"x\"\n".to_vec();
        }
    }

    let error = session
        .keep_klappe(KlappeFiles::new(&link, newer))
        .unwrap_err();

    assert!(matches!(error, ServiceError::Klappe(_)));
    assert_eq!(error.key(), "ui.error.klappe_newer");
    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

/// The example with `projekt.toml` saying `version`.
fn example_of(version: u32) -> Vec<Fetched> {
    let mut files = example();
    let header = format!("format_version = {version}\ntitle = \"x\"\n");
    for file in &mut files {
        if file.path == "projekt.toml" {
            file.bytes = header.clone().into_bytes();
        }
    }

    files
}

fn with_file(mut files: Vec<Fetched>, path: &str, text: &str) -> Vec<Fetched> {
    files.push(Fetched {
        path: path.to_string(),
        bytes: text.as_bytes().to_vec(),
    });

    files
}

/// A linked session whose copy on the device is `files` as they are: kept by an earlier app.
fn lying(dir: &TempDir, files: &[Fetched]) -> (Session, PathBuf) {
    let mut session = open(dir);
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    let project = session.klappe_link().unwrap().unwrap().project;
    let copy = dir.path().join("data/klappe").join(project.to_string());
    for file in files {
        let target = copy.join(&file.path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, &file.bytes).unwrap();
    }

    (session, copy)
}

#[test]
fn project_of_format_6_is_kept() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    let link = session.klappe_link().unwrap().unwrap();

    session
        .keep_klappe(KlappeFiles::new(&link, example_of(6)))
        .unwrap();

    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

#[test]
fn copy_of_format_5_from_before_the_update_is_read() {
    let dir = TempDir::new().unwrap();

    let (session, _) = lying(&dir, &example());

    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

/// Reads the lying copy and checks that it is of format 6 now, with the one agency.
fn assert_converted(session: &Session, copy: &Path) {
    assert_eq!(session.shot_choices().unwrap().len(), 5);
    let read = |file: &str| std::fs::read_to_string(copy.join(file)).unwrap();
    assert!(read("projekt.toml").contains("format_version = 6"));
    assert_eq!(read("kontakte.toml").matches("[[agentur]]").count(), 1);
    assert!(read("kontakte.toml").contains("Nordlicht"));
}

#[test]
fn copy_with_an_agency_text_is_converted() {
    let dir = TempDir::new().unwrap();
    let files = with_file(example(), "personen.toml", AGENCY_PEOPLE);

    let (session, copy) = lying(&dir, &files);

    assert_converted(&session, &copy);
}

// Cut off after `kontakte.toml`: the text and `projekt.toml` are still of format 5.
#[test]
fn conversion_cut_short_adds_no_second_agency() {
    let dir = TempDir::new().unwrap();
    let files = with_file(example(), "personen.toml", AGENCY_PEOPLE);
    let files = with_file(files, "kontakte.toml", AGENCY_CONTACTS);

    let (session, copy) = lying(&dir, &files);

    assert_converted(&session, &copy);
}

#[test]
fn failed_conversion_keeps_the_last_copy() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);
    let link = session.klappe_link().unwrap().unwrap();
    let mut files = example();
    for file in &mut files {
        if file.path == "projekt.toml" {
            file.bytes = b"format_version = 5\n".to_vec();
        }
    }

    let error = session
        .keep_klappe(KlappeFiles::new(&link, files))
        .unwrap_err();

    assert_eq!(error.key(), "ui.error.klappe");
    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

#[test]
fn klappe_project_of_format_4_is_refused() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);
    let link = session.klappe_link().unwrap().unwrap();

    let error = session
        .keep_klappe(KlappeFiles::new(&link, example_of(4)))
        .unwrap_err();

    assert_eq!(error.key(), "ui.error.klappe");
    assert_eq!(session.shot_choices().unwrap().len(), 5);
}

#[test]
fn joined_projects_with_two_links_take_the_link_of_the_one_shown() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let older = session.view()[0].id;
    session.link_klappe("Filme/A.klappe").unwrap();
    let younger = session.add_project("Q").unwrap().id();
    session.open_project(younger).unwrap();
    session.link_klappe("Filme/B.klappe").unwrap();

    session.join_projects(older, younger).unwrap();

    let link = session.klappe_link().unwrap().unwrap();
    assert_eq!(session.view()[0].id, older);
    assert_eq!(link.project, older);
    assert_eq!(link.folder, "Filme/A.klappe");
}

#[test]
fn shown_project_without_own_link_takes_the_link_of_the_oldest_joined() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let shown = session.view()[0].id;
    let first = session.add_project("P1").unwrap().id();
    session.open_project(first).unwrap();
    session.link_klappe("Filme/A.klappe").unwrap();
    let second = session.add_project("P2").unwrap().id();
    session.open_project(second).unwrap();
    session.link_klappe("Filme/B.klappe").unwrap();

    session.join_projects(shown, first).unwrap();
    session.join_projects(shown, second).unwrap();

    assert_eq!(session.view()[0].id, shown);
    let link = session.klappe_link().unwrap().unwrap();
    assert_eq!(link.folder, "Filme/A.klappe");
}

#[test]
fn view_without_link_is_empty() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    assert_eq!(session.klappe_view().unwrap(), KlappeView::default());
}

#[test]
fn view_names_the_folder_and_the_shots_of_the_copy() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let view = session.klappe_view().unwrap();

    assert_eq!(view.folder, "Filme/Wartburg.klappe");
    assert_eq!(view.shots, 5);
}

#[test]
fn view_follows_the_link_of_a_joined_project() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let shown = session.view()[0].id;
    let joined = session.add_project("Q").unwrap().id();
    session.open_project(joined).unwrap();
    session.link_klappe("Filme/Wartburg.klappe").unwrap();
    let link = session.klappe_link().unwrap().unwrap();
    session
        .keep_klappe(KlappeFiles::new(&link, example()))
        .unwrap();

    session.join_projects(shown, joined).unwrap();

    assert_eq!(session.view()[0].id, shown);
    let view = session.klappe_view().unwrap();
    assert_eq!(view.folder, "Filme/Wartburg.klappe");
    assert_eq!(view.shots, 5);
}

/// A linked session with a take 12 / 3 / 1.
fn shot_take(dir: &TempDir) -> (Session, Uuid) {
    let mut session = linked(dir);
    let day = session.add_day("DT05").unwrap().id();
    let take = session.open_first(day, "12", "3", &json!({})).unwrap();

    (session, take)
}

#[test]
fn shot_row_needs_a_link() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    assert!(session.shot_row("12", "3", None).unwrap().is_none());
}

#[test]
fn shot_row_suggests_the_shots_of_the_scene_only() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let row = session.shot_row("12", "3", None).unwrap().unwrap();
    let none = session.shot_row("99", "1", None).unwrap().unwrap();

    assert_eq!(row.id, "shot");
    assert_eq!(row.suggestions.len(), 5);
    assert_eq!(row.suggestions[0].value, json!("12.1"));
    assert!(row.suggestions[0].text.starts_with("12.1"));
    assert!(none.suggestions.is_empty());
}

#[test]
fn shot_row_proposes_picture_dot_setup() {
    let dir = TempDir::new().unwrap();
    let session = linked(&dir);

    let found = session.shot_row("12", "3", None).unwrap().unwrap();
    let missing = session.shot_row("12", "9", None).unwrap().unwrap();

    assert_eq!(found.value, Some(json!("12.3")));
    assert_eq!(missing.value, None);
}

#[test]
fn set_shot_keeps_the_id_of_a_planned_shot() {
    let dir = TempDir::new().unwrap();
    let (mut session, take) = shot_take(&dir);

    session.set_shot(take, " 12.2 ").unwrap();

    let sheet = session.sheet();
    let shot = sheet
        .answers_of(sheet.take(take).unwrap())
        .unwrap()
        .shot
        .v
        .clone();
    assert_eq!(
        shot,
        Some(ShotRef {
            id: Some("s12-2".to_string()),
            number: "12.2".to_string()
        })
    );
}

#[test]
fn set_shot_takes_free_text_without_an_id() {
    let dir = TempDir::new().unwrap();
    let (mut session, take) = shot_take(&dir);

    session.set_shot(take, "12.9").unwrap();

    let sheet = session.sheet();
    let shot = sheet
        .answers_of(sheet.take(take).unwrap())
        .unwrap()
        .shot
        .v
        .clone();
    assert_eq!(
        shot,
        Some(ShotRef {
            id: None,
            number: "12.9".to_string()
        })
    );
}

#[test]
fn set_shot_with_empty_text_clears_it() {
    let dir = TempDir::new().unwrap();
    let (mut session, take) = shot_take(&dir);
    session.set_shot(take, "12.2").unwrap();

    session.set_shot(take, "").unwrap();

    let sheet = session.sheet();
    assert_eq!(
        sheet.answers_of(sheet.take(take).unwrap()).unwrap().shot.v,
        None
    );
}

#[test]
fn shot_choice_holds_for_every_take_of_the_setup() {
    let dir = TempDir::new().unwrap();
    let (mut session, take) = shot_take(&dir);
    session.set_shot(take, "12.5").unwrap();

    let second = session.next_take(take).unwrap();

    let view = session.take_view(second).unwrap();
    assert_eq!(view.shot.unwrap().value, Some(json!("12.5")));
}

/// The shot stored for the setup of `take`.
fn stored_shot(session: &Session, take: Uuid) -> Option<ShotRef> {
    let sheet = session.sheet();
    let answers = sheet.answers_of(sheet.take(take).unwrap()).unwrap();

    answers.shot.v.clone()
}

#[test]
fn take_view_survives_an_unreadable_copy() {
    let dir = TempDir::new().unwrap();
    let (session, take) = shot_take(&dir);
    let project = session.klappe_link().unwrap().unwrap().project;
    let copy = dir.path().join("data/klappe").join(project.to_string());
    std::fs::write(copy.join("projekt.toml"), "[[kaputt\n").unwrap();

    let view = session.take_view(take).unwrap();

    let row = view.shot.expect("the row stays, as free text");
    assert!(row.suggestions.is_empty());
}

#[test]
fn new_setup_keeps_the_proposed_shot_in_the_same_call() {
    let dir = TempDir::new().unwrap();
    let (mut session, first) = shot_take(&dir);

    let next = session.open_setup(first, "12", "4", &json!({})).unwrap();

    assert_eq!(
        stored_shot(&session, first).unwrap().id.as_deref(),
        Some("s12-3")
    );
    assert_eq!(
        stored_shot(&session, next).unwrap().id.as_deref(),
        Some("s12-4")
    );
}

#[test]
fn typed_shot_goes_with_the_first_take() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let day = session.add_day("DT05").unwrap().id();

    let take = session
        .open_first(day, "12", "3", &json!({ "shot": " 12.9 " }))
        .unwrap();

    assert_eq!(
        stored_shot(&session, take),
        Some(ShotRef {
            id: None,
            number: "12.9".to_string()
        })
    );
}

#[test]
fn take_shows_only_the_stored_shot_not_the_proposal() {
    let dir = TempDir::new().unwrap();
    let (mut session, take) = shot_take(&dir);

    session.set_shot(take, "").unwrap();

    let row = session.take_view(take).unwrap().shot.unwrap();
    assert_eq!(row.value, None, "a cleared shot shows empty");
}

#[test]
fn take_view_survives_an_unreadable_link_file() {
    let dir = TempDir::new().unwrap();
    let (session, take) = shot_take(&dir);
    std::fs::write(dir.path().join("data/klappe.yaml"), "projects: [kaputt\n").unwrap();

    let view = session.take_view(take).unwrap();

    assert!(view.shot.is_none());
}

#[test]
fn proposal_reads_the_slate_as_it_is_stored() {
    let dir = TempDir::new().unwrap();
    let (mut session, first) = shot_take(&dir);

    let next = session.open_setup(first, " 12 ", "04", &json!({})).unwrap();
    let row = session.shot_row(" 12 ", "04", None).unwrap().unwrap();

    assert_eq!(
        stored_shot(&session, next).unwrap().id.as_deref(),
        Some("s12-4")
    );
    assert_eq!(row.value, Some(json!("12.4")));
    assert_eq!(row.suggestions.len(), 5);
}

#[test]
fn splat_room_suggests_the_locations_of_the_copy() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();

    let view = session.splat_view(splat).unwrap();

    assert_eq!(view.room_suggestions, vec!["Sängersaal"]);
}

#[test]
fn splat_room_has_no_suggestions_without_a_link() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();

    assert!(session
        .splat_view(splat)
        .unwrap()
        .room_suggestions
        .is_empty());
}

#[test]
fn splat_room_has_no_suggestions_before_the_first_fetch() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("/Filme/Wartburg.klappe/").unwrap();
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();

    assert!(session
        .splat_view(splat)
        .unwrap()
        .room_suggestions
        .is_empty());
}

#[test]
fn splat_room_has_no_suggestions_for_a_copy_without_locations() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    session.link_klappe("/Filme/Wartburg.klappe/").unwrap();
    let link = session.klappe_link().unwrap().unwrap();
    let files = example()
        .into_iter()
        .filter(|f| !f.path.starts_with("drehorte/"))
        .collect();
    session.keep_klappe(KlappeFiles::new(&link, files)).unwrap();
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();

    assert!(session
        .splat_view(splat)
        .unwrap()
        .room_suggestions
        .is_empty());
}

/// A session whose copy has the example plus these location files (`drehorte/<id>.toml`).
fn with_locations(dir: &TempDir, locations: &[(&str, &str)]) -> (Session, Uuid) {
    let mut session = open(dir);
    session.link_klappe("/Filme/Wartburg.klappe/").unwrap();
    let link = session.klappe_link().unwrap().unwrap();
    let mut files = example();
    for (id, name) in locations {
        files.push(Fetched {
            path: format!("drehorte/{id}.toml"),
            bytes: format!("id = \"{id}\"\nname = \"{name}\"\n").into_bytes(),
        });
    }
    session.keep_klappe(KlappeFiles::new(&link, files)).unwrap();
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();

    (session, splat)
}

#[test]
// Klappe lists locations by id, so "saengersaal" comes last.
fn room_suggestions_are_trimmed_unique_and_not_empty() {
    let dir = TempDir::new().unwrap();
    let locations = [
        ("a-hof", "  Burghof "),
        ("b-leer", "   "),
        ("c-hof", "Burghof"),
        ("d-turm", "Bergfried"),
    ];
    let (session, splat) = with_locations(&dir, &locations);

    let view = session.splat_view(splat).unwrap();

    assert_eq!(
        view.room_suggestions,
        vec!["Burghof", "Bergfried", "Sängersaal"]
    );
}

#[test]
fn room_suggestions_are_empty_for_an_unreadable_copy() {
    let dir = TempDir::new().unwrap();
    let mut session = linked(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();
    let project = session.klappe_link().unwrap().unwrap().project;
    let copy = dir.path().join("data/klappe").join(project.to_string());
    std::fs::write(copy.join("projekt.toml"), "[[kaputt\n").unwrap();

    let view = session.splat_view(splat).unwrap();

    assert!(view.room_suggestions.is_empty());
}
