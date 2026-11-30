//! Creating and deleting entities.

use std::collections::HashSet;

use super::*;

#[test]
fn new_setup_takes_scene_and_next_number() {
    let mut fx = fixture();
    let now = at(STAMP_A);

    let id = fx.sheet.new_setup(fx.runs[0], now).unwrap();
    let setup = fx.sheet.setup(id).unwrap();

    assert_eq!((setup.scene.as_str(), setup.number.as_str()), ("12", "6"));
    assert!(fx.sheet.new_setup(Uuid::new_v4(), now).is_err());
}

#[test]
fn add_take_counts_from_one() {
    let mut fx = fixture();
    let now = at(STAMP_A);
    let setup = fx.sheet.new_setup(fx.runs[1], now).unwrap();

    let first = fx.sheet.add_take(setup, now).unwrap();
    let second = fx.sheet.add_take(setup, now).unwrap();

    assert_eq!(fx.sheet.take(first).unwrap().number, 1);
    assert_eq!(fx.sheet.take(second).unwrap().number, 2);
    assert_eq!(fx.sheet.take(second).unwrap().name, "Take2");
}

#[test]
fn removing_a_run_takes_setups_and_takes_with_it() {
    let mut fx = fixture();

    fx.sheet.remove(Kind::Run, fx.runs[0]).unwrap();

    assert_eq!(fx.sheet.runs.len(), 1);
    assert_eq!(fx.sheet.setups.len(), 1);
    assert_eq!(fx.sheet.takes.len(), 2);
    let setups: HashSet<_> = fx.sheet.setups.iter().map(|s| s.id).collect();
    assert!(fx.sheet.takes.iter().all(|t| setups.contains(&t.setup_id)));
}

#[test]
fn removing_a_day_empties_the_sheet_below_it() {
    let mut fx = fixture();

    fx.sheet.remove(Kind::Day, fx.day).unwrap();

    assert!(fx.sheet.days.is_empty() && fx.sheet.runs.is_empty());
    assert!(fx.sheet.setups.is_empty() && fx.sheet.takes.is_empty());
    assert!(fx.sheet.remove(Kind::Day, fx.day).is_err());
}

#[test]
fn removing_a_lens_unlinks_its_setups() {
    let mut fx = fixture();

    fx.sheet.remove_lens(fx.lenses[0], at(STAMP_A)).unwrap();

    assert_eq!(fx.sheet.lenses.len(), 1);
    assert_eq!(fx.sheet.setup(fx.setups[0]).unwrap().lens_id, None);
    assert_eq!(fx.sheet.setup(fx.setups[0]).unwrap().focal_mm, Some(75.0));
    assert!(fx.sheet.setup(fx.setups[1]).unwrap().lens_id.is_some());
}
