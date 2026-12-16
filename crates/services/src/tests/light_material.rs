//! The monitor's material of a project (E-29): LUTs, frames, false colour templates.

use super::light::even_wall;
use super::*;

pub(super) const CUBE: &str =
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

// CodeRabbit, #210: the files of a LUT whose entry cannot be saved stayed behind.
#[test]
fn a_lut_that_cannot_be_saved_leaves_no_file() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let project = session.add_project("Eins").unwrap().id();
    let doc = format!("data/material-{project}.yaml.tmp");
    std::fs::create_dir(dir.path().join(doc)).unwrap();
    let file = session
        .store()
        .put_outbox_new("import.cube", CUBE.as_bytes())
        .unwrap();
    let file = file.file_name().unwrap().to_string_lossy().into_owned();

    assert!(session.light_add_lut(&file, "x.cube").is_err());

    let left = std::fs::read_dir(dir.path().join("data/medien")).unwrap();
    assert_eq!(left.count(), 0);
    assert!(session.store().read_outbox(&file).is_ok());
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

    // A LUT from another phone has no strip before it is shown first; it is copied all the same.
    let strip = session.light_chain().unwrap().unwrap().strip;
    std::fs::remove_file(strip).unwrap();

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

    // The page types back what it was given: nothing is rounded away.
    let bands = json!([{ "from": "38,51", "to": "38,52", "color": "green" }]);
    let fine = serde_json::from_value(json!({ "name": "Fein", "bands": bands })).unwrap();
    assert!(session.light_set_template(id, fine).unwrap());
    let shown = &session.light_own_template(id).unwrap().bands[0];
    assert_eq!((shown.from.as_str(), shown.to.as_str()), ("38,51", "38,52"));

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
}

// Owner, 15.12.2026: each project may change the checks before the shoot.
#[test]
fn a_projects_checks_are_its_own_and_copied() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    let first = session.add_project("Wartburg").unwrap();
    assert!(!session.light_checks().own);
    session.add_light_check("Marker geklebt").unwrap();
    session.remove_light_check("folds").unwrap();

    let list = session.light_checks();
    assert!(list.own);
    assert_eq!(
        (list.checks.len(), list.checks[6].name.as_str()),
        (7, "Marker geklebt")
    );
    session.toggle_light_check(&list.checks[6].id).unwrap();
    assert_eq!(session.light_home().done, 1);
    assert!(session.toggle_light_check("folds").is_err(), "off the list");

    session.add_project("Zweites").unwrap();
    assert!(
        !session.light_checks().own,
        "the other project keeps the standard"
    );
    assert_eq!(session.light_home().done, 0);
    session.copy_light_look(first.id()).unwrap();
    assert_eq!(session.light_checks().checks[6].name, "Marker geklebt");

    session.reset_light_checks().unwrap();
    assert!(!session.light_checks().own);
}

// Audit 15.12.2026: an empty list was stored as "the standard one", so a wall kept without any
// check showed the standard ones.
#[test]
fn a_wall_kept_without_checks_shows_none() {
    let dir = TempDir::new().unwrap();
    let mut session = open_bare(dir.path(), NOW);
    for check in session.light_checks().checks {
        session.remove_light_check(&check.id).unwrap();
    }
    session.light_frame(&even_wall()).unwrap();

    let id = session.light_keep("").unwrap();

    assert!(session.light_measurement(id).unwrap().checks.is_empty());
}
