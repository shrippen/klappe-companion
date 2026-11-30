//! The views.

use serde_json::json;

use super::*;
use crate::vfx::EntityKind;

#[test]
fn the_start_view_shows_the_newest_day_and_the_last_edited_setup() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, run, setup) = with_setup(&dir);
    let other = session.add_setup(run).unwrap();
    let take = session.add_take(setup).unwrap();
    session
        .patch(EntityKind::Take, take, json!({"useful": true}))
        .unwrap();
    drop(session);
    let mut later = open_at(dir.path(), "2026-12-04T09:00:00+01:00");
    let next_day = later.add_day("DT06").unwrap();
    later
        .patch(EntityKind::Setup, other, json!({"scene": "3"}))
        .unwrap();

    let view = later.start_view().unwrap();

    let shown = view.day.unwrap();
    assert_eq!(shown.id, next_day);
    assert_ne!(shown.id, day);
    assert_eq!(view.last_setup, Some(other));
    assert_eq!(later.day_view(day).unwrap().runs[0].setups.len(), 2);
}

#[test]
fn the_start_view_of_an_empty_sheet_is_empty() {
    let dir = TempDir::new().unwrap();

    let view = open(&dir).start_view().unwrap();

    assert!(view.day.is_none() && view.last_setup.is_none());
}

#[test]
fn the_run_view_has_progress_texts_and_warnings() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, setup) = with_setup(&dir);
    session.add_take(setup).unwrap();
    session
        .patch(
            EntityKind::Run,
            run,
            json!({"scan": {"in_light": true, "time": "2026-12-03T10:00:00+01:00"}}),
        )
        .unwrap();

    let view = session.run_view(run).unwrap();

    let scan = &view.sections[0];
    assert_eq!((scan.id.as_str(), scan.title.as_str()), ("scan", "Scan"));
    assert_eq!((scan.done, scan.total, scan.complete), (1, 5, false));
    assert_eq!(scan.points[0].field, Some("scan.in_light"));
    assert_eq!(scan.points[0].text, "Scan im Licht des Drehs");
    // Scan 10:00 and take 21:30: too far apart, and day against night.
    assert_eq!(view.warnings.len(), 2);
    assert!(view.warnings[0].text.starts_with("Scan in anderem Licht"));
    assert!(view
        .labels
        .iter()
        .any(|l| l.field == "scan.time" && l.text == "Uhrzeit des Scans"));
}

#[test]
fn the_setup_view_lists_gaps_takes_and_lenses() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, setup) = with_setup(&dir);
    let take = session.add_take(setup).unwrap();
    session
        .patch(
            EntityKind::Take,
            take,
            json!({"hero_clip": "A001", "clap_audible": true}),
        )
        .unwrap();
    session.add_lens("Nikkor 35").unwrap();

    let view = session.setup_view(setup).unwrap();

    assert!(view.incomplete);
    assert!(view
        .gaps
        .iter()
        .any(|g| g.text == "Objektiv" && g.place.starts_with('/')));
    let row = &view.takes[0];
    assert!(row.hero_clip && row.clap_audible && !row.osmo_clip && !row.useful);
    assert_eq!(view.lenses.len(), 1);
    let optics = view.choices.iter().find(|c| c.field == "optics").unwrap();
    assert_eq!(optics.options[0].value, "spherical");
    assert_eq!(optics.options[0].text, "Sphärisch");
    assert_eq!(view.sections.len(), 4);
}

#[test]
fn the_take_view_shows_only_its_own_points() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, setup) = with_setup(&dir);
    let first = session.add_take(setup).unwrap();
    session.add_take(setup).unwrap();

    let view = session.take_view(first).unwrap();

    assert_eq!(view.section.total, 4);
    assert_eq!(view.setup_id, setup);
    assert_eq!(view.data["name"], "Take1");
}

#[test]
fn the_open_list_names_each_point_and_where_it_is() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, run, setup) = with_setup(&dir);
    session
        .patch(EntityKind::Run, run, json!({"name": "Saal"}))
        .unwrap();
    session
        .patch(
            EntityKind::Setup,
            setup,
            json!({"scene": "12", "number": "4"}),
        )
        .unwrap();
    let take = session.add_take(setup).unwrap();

    let list = session.open_list(day).unwrap();

    assert!(list.iter().any(|i| i.id == run && i.place == "Saal"));
    let clip = list
        .iter()
        .find(|i| i.id == take && i.text == "Hero-Clipname");
    assert_eq!(clip.unwrap().place, "12/4 Take1");
    assert_eq!(clip.unwrap().kind, EntityKind::Take);
}

#[test]
fn the_language_switches_the_texts() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, run, _) = with_setup(&dir);

    session.set_language(Language::English).unwrap();

    let view = session.run_view(run).unwrap();
    assert_eq!(
        view.sections[0].points[0].text,
        "Scan in the light of the shoot"
    );
}

#[test]
fn the_lens_view_has_labels_and_choices() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let lens = session.add_lens("SIRUI").unwrap();

    let view = session.lens_view(lens).unwrap();

    assert_eq!(view.data["name"], "SIRUI");
    assert_eq!(view.choices.len(), 3);
    assert_eq!(session.lens_list()[0].name, "SIRUI");
}
