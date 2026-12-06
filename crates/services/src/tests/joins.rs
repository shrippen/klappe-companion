//! Joining two projects or two days of one name through the session (LF-05): the offer
//! after an import, the join and what it writes, reading as one, and the other device.

use super::transfer::hand_over;
use super::*;
use crate::vfx::{ImportMode, OfferKind};

/// Device A with project "Mythos" and a day DT05 with a take; device B has the same
/// project from A's backup and made its own DT05 with a take; A has merged B's backup.
fn two_days() -> (TempDir, TempDir, Session, Session) {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    a.add_project("Mythos").unwrap();
    let mut b = open_bare(dir_b.path(), NOW);
    hand_over(&a, &dir_a, &dir_b, "base.json");
    b.import("base.json", ImportMode::Merge).unwrap();

    let day = a.add_day("DT05").unwrap().id();
    a.open_first(day, "12", "4", &json!({})).unwrap();
    let day = b.add_day("dt05").unwrap().id();
    b.open_first(day, "12", "5", &json!({})).unwrap();
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", ImportMode::Merge).unwrap();

    (dir_a, dir_b, a, b)
}

/// Two devices that each made the project "Mythos" with a day.
fn two_projects() -> (TempDir, TempDir, Session, Session) {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    let mut b = open_bare(dir_b.path(), NOW);
    a.add_project("Mythos").unwrap();
    let day = a.add_day("DT01").unwrap().id();
    a.open_first(day, "1", "1", &json!({})).unwrap();
    b.add_project("mythos").unwrap();
    let day = b.add_day("DT02").unwrap().id();
    b.open_first(day, "2", "1", &json!({})).unwrap();
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", ImportMode::Merge).unwrap();

    (dir_a, dir_b, a, b)
}

#[test]
fn two_days_of_a_name_are_offered_after_the_import() {
    let (_da, _db, a, _b) = two_days();

    let offers = a.join_offers();

    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].kind, OfferKind::Day);
    assert_eq!(offers[0].project, a.sheet().id);
    assert_eq!(offers[0].name.to_lowercase(), "dt05");
    assert_eq!(a.day_list().len(), 2);
}

#[test]
fn joining_days_shows_one_day_with_the_takes_of_both_and_exports_them() {
    let (_da, _db, mut a, _b) = two_days();
    let offer = a.join_offers().remove(0);

    a.join_days(offer.project, offer.younger, offer.older)
        .unwrap();

    assert!(a.join_offers().is_empty());
    let days = a.day_list();
    assert_eq!(days.len(), 1);
    assert_eq!(days[0].id, offer.older);
    assert_eq!(a.day_view(offer.older).unwrap().takes.len(), 2);
    let zip = std::fs::read(a.export_day(offer.older).unwrap().path).unwrap();
    assert_eq!(
        zip.windows(9).filter(|w| *w == b"take.yaml").count() / 2,
        2,
        "two takes in the ZIP"
    );
}

#[test]
fn a_join_is_saved_and_nothing_is_copied() {
    let (da, _db, mut a, _b) = two_days();
    let offer = a.join_offers().remove(0);

    a.join_days(offer.project, offer.younger, offer.older)
        .unwrap();
    let older = a.day_view(offer.older).unwrap().takes[0].id;
    let day = a.open_setup(older, "13", "1", &json!({})).unwrap();

    // The stored project still holds both days, the new take is in the older.
    let stored = &a.stored()[0];
    assert_eq!(stored.days.len(), 2);
    assert_eq!(stored.take(day).unwrap().day_id, offer.older);
    // A new session reads the same.
    let again = open_at(da.path(), NOW);
    assert_eq!(again.day_list().len(), 1);
    assert_eq!(again.day_view(offer.older).unwrap().takes.len(), 3);
    assert_eq!(again.stored(), a.stored());
}

#[test]
fn joining_reaches_the_other_device_on_the_next_merge() {
    let (da, db, mut a, mut b) = two_days();
    hand_over(&a, &da, &db, "base2.json");
    b.import("base2.json", ImportMode::Merge).unwrap();
    assert_eq!(b.join_offers().len(), 1);
    let offer = a.join_offers().remove(0);

    a.join_days(offer.project, offer.younger, offer.older)
        .unwrap();
    hand_over(&a, &da, &db, "joined.json");
    b.import("joined.json", ImportMode::Merge).unwrap();

    assert!(b.join_offers().is_empty());
    assert_eq!(b.day_list().len(), 1);
    assert_eq!(b.day_view(offer.older).unwrap().takes.len(), 2);
}

#[test]
fn a_day_cannot_be_joined_into_itself() {
    let (_da, _db, mut a, _b) = two_days();
    let offer = a.join_offers().remove(0);

    assert!(a
        .join_days(offer.project, offer.older, offer.older)
        .is_err());
    assert_eq!(a.day_list().len(), 2);
}

#[test]
fn two_projects_of_a_name_are_offered_after_the_import() {
    let (_da, _db, a, _b) = two_projects();

    let offers = a.join_offers();

    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].kind, OfferKind::Project);
    assert_eq!(offers[0].project, offers[0].older);
    assert_eq!(a.home_view().projects.len(), 2);
}

#[test]
fn joining_projects_shows_one_project_and_leaves_the_files_of_the_older_alone() {
    let (da, _db, mut a, _b) = two_projects();
    let offer = a.join_offers().remove(0);
    let old_file = da
        .path()
        .join("data")
        .join(format!("project-{}.yaml", offer.older));
    let before = std::fs::read(&old_file).unwrap();

    let notes = a.join_projects(offer.younger, offer.older).unwrap();

    assert!(notes.off.is_empty() && notes.lenses.is_empty());
    let home = a.home_view();
    assert_eq!(home.projects.len(), 1);
    assert_eq!(home.projects[0].id, offer.older);
    assert_eq!(home.projects[0].days.len(), 2);
    assert_eq!(a.sheet().id, offer.older);
    assert!(a.join_offers().is_empty());
    assert_eq!(std::fs::read(&old_file).unwrap(), before);
    assert_eq!(project_files(&da).len(), 2);
    // The backup keeps both projects apart.
    let text = std::fs::read_to_string(a.backup().unwrap()).unwrap();
    assert!(text.matches("\"belongs\"").count() >= 2);
    let reopened = open_at(da.path(), NOW);
    assert_eq!(reopened.home_view().projects.len(), 1);
}

#[test]
fn a_new_day_in_a_joined_project_is_stored_in_the_older() {
    let (_da, _db, mut a, _b) = two_projects();
    let offer = a.join_offers().remove(0);
    a.join_projects(offer.older, offer.younger).unwrap();

    let day = a.add_day("DT09").unwrap().id();

    let old = a.stored().iter().find(|s| s.id == offer.older).unwrap();
    let young = a.stored().iter().find(|s| s.id == offer.younger).unwrap();
    assert!(old.days.iter().any(|d| d.id == day));
    assert_eq!(young.days.len(), 1);
}

#[test]
fn a_deleted_project_cannot_be_joined() {
    let (_da, _db, mut a, _b) = two_projects();
    let offer = a.join_offers().remove(0);
    a.remove_project(offer.younger).unwrap();

    assert!(a.join_projects(offer.older, offer.younger).is_err());
}

#[test]
fn what_joining_projects_leaves_apart_is_reported() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open_bare(dir_a.path(), NOW), open_bare(dir_b.path(), NOW));
    a.add_project("Mythos").unwrap();
    b.add_project("Mythos").unwrap();
    let keyed = |s: &mut Session, kind: Kind| {
        let field = s.add_field(Level::Take, "Wert", kind).unwrap();
        s.patch_field(&field, &json!({"export_key": "wert"}))
            .unwrap();

        field
    };
    let text = keyed(&mut a, Kind::Text);
    let number = keyed(&mut b, Kind::Number { unit: None });
    let lens = a.make_lens("Nikkor", &json!({})).unwrap();
    a.patch_lens(lens, &json!({"focal_mm": 35})).unwrap();
    let lens = b.make_lens("Nikkor", &json!({})).unwrap();
    b.patch_lens(lens, &json!({"focal_mm": 50})).unwrap();
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", ImportMode::Merge).unwrap();
    let offer = a.join_offers().remove(0);

    let notes = a.join_projects(offer.older, offer.younger).unwrap();

    // The later made of the two is off; the clock was the same, so which one is not fixed.
    let view = a.template_view(Level::Take);
    let marked: Vec<_> = view.fields.iter().filter(|f| f.key_clash).collect();
    assert_eq!(marked.len(), 1);
    assert!(marked[0].id == text || marked[0].id == number);
    // The answer names the field, as the page shows it.
    assert_eq!(
        serde_json::to_value(&notes).unwrap(),
        json!({"off": ["Wert"], "lenses": ["Nikkor"]})
    );
}

#[test]
fn an_import_answers_with_what_can_be_joined() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open_bare(dir_a.path(), NOW), open_bare(dir_b.path(), NOW));
    a.add_project("Mythos").unwrap();
    b.add_project("mythos").unwrap();
    hand_over(&b, &dir_b, &dir_a, "from-b.json");

    let imported = a.import("from-b.json", ImportMode::Merge).unwrap();

    assert!(imported.off.is_empty());
    assert_eq!(imported.offers.len(), 1);
    assert_eq!(imported.offers[0].kind, OfferKind::Project);
    assert_eq!(imported.offers, a.join_offers());
}

#[test]
fn joining_reports_only_what_the_join_left_apart() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open_bare(dir_a.path(), NOW), open_bare(dir_b.path(), NOW));
    a.add_project("Mythos").unwrap();
    hand_over(&a, &dir_a, &dir_b, "base.json");
    b.import("base.json", ImportMode::Merge).unwrap();
    let keyed = |s: &mut Session, kind: Kind| {
        let field = s.add_field(Level::Take, "Wert", kind).unwrap();
        s.patch_field(&field, &json!({"export_key": "wert"}))
            .unwrap();
    };
    keyed(&mut a, Kind::Text);
    keyed(&mut b, Kind::Number { unit: None });
    let lens = a.make_lens("Nikkor", &json!({})).unwrap();
    a.patch_lens(lens, &json!({"focal_mm": 35})).unwrap();
    let lens = b.make_lens("Nikkor", &json!({})).unwrap();
    b.patch_lens(lens, &json!({"focal_mm": 50})).unwrap();
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", ImportMode::Merge).unwrap();
    // The clash and the two lenses are in one project already; now a second one of the name.
    let dir_c = TempDir::new().unwrap();
    let mut c = open_bare(dir_c.path(), NOW);
    c.add_project("mythos").unwrap();
    hand_over(&c, &dir_c, &dir_a, "from-c.json");
    a.import("from-c.json", ImportMode::Merge).unwrap();
    let offer = a.join_offers().remove(0);

    let notes = a.join_projects(offer.older, offer.younger).unwrap();

    assert!(notes.off.is_empty(), "{notes:?}");
    assert!(notes.lenses.is_empty(), "{notes:?}");
}

#[test]
fn a_project_that_gains_an_older_member_stays_the_current_one() {
    let at = |hour: u32| format!("2026-12-03T{hour}:00:00+01:00");
    let (dir_c, dir_a, dir_d) = (
        TempDir::new().unwrap(),
        TempDir::new().unwrap(),
        TempDir::new().unwrap(),
    );
    let mut c = open_bare(dir_c.path(), &at(20));
    let p0 = c.add_project("Mythos").unwrap().id();
    let mut a = open_bare(dir_a.path(), &at(21));
    a.add_project("Anderes").unwrap();
    let p1 = a.add_project("Mythos").unwrap().id();
    let day = a.add_day("DT01").unwrap().id();
    a.open_day(p1, day).unwrap();
    let mut d = open_bare(dir_d.path(), &at(22));
    hand_over(&c, &dir_c, &dir_d, "c.json");
    hand_over(&a, &dir_a, &dir_d, "a.json");
    d.import("c.json", ImportMode::Merge).unwrap();
    d.import("a.json", ImportMode::Merge).unwrap();
    d.join_projects(p0, p1).unwrap();
    hand_over(&d, &dir_d, &dir_a, "d.json");

    a.import("d.json", ImportMode::Merge).unwrap();

    assert_eq!(a.sheet().id, p0);
    assert_eq!(a.sheet().project.v, "Mythos");
    assert_eq!(a.prefs().recent[0], p0);
    assert_eq!(a.prefs().days.get(&p0), Some(&day));
    assert!(!a.prefs().recent.contains(&p1));
}

#[test]
fn an_offer_tells_the_two_projects_apart_by_days_and_takes() {
    let (_da, _db, a, _b) = two_projects();

    let offer = a.join_offers().remove(0);

    assert_eq!((offer.older_size.days, offer.older_size.takes), (1, 1));
    assert_eq!((offer.younger_size.days, offer.younger_size.takes), (1, 1));
    assert!(a.home_view().projects.iter().all(|p| p.takes == 1));
}

#[test]
fn a_day_offer_counts_its_takes() {
    let (_da, _db, a, _b) = two_days();

    let offer = a.join_offers().remove(0);

    assert_eq!((offer.older_size.days, offer.older_size.takes), (1, 1));
    assert_eq!((offer.younger_size.days, offer.younger_size.takes), (1, 1));
}

#[test]
fn days_of_one_name_are_offered_after_the_projects_are_joined() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let mut a = open_bare(dir_a.path(), NOW);
    let mut b = open_bare(dir_b.path(), NOW);
    a.add_project("Mythos").unwrap();
    a.add_day("DT01").unwrap();
    b.add_project("mythos").unwrap();
    b.add_day("DT01").unwrap();
    hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", ImportMode::Merge).unwrap();
    let offer = a.join_offers().remove(0);

    a.join_projects(offer.older, offer.younger).unwrap();

    let offers = a.join_offers();
    assert_eq!(offers.len(), 1);
    assert_eq!(offers[0].kind, OfferKind::Day);
}
