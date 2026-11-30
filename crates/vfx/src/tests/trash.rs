//! Deleting, restoring and purging (LF-63), and what a merge does with them (LF-61).

use super::replicas::*;
use super::*;

#[test]
fn a_deletes_an_empty_day_b_made_takes_on_it_the_day_stays() {
    let mut a0 = Rep::new(9, Sheet::new("P"));
    let day = a0.edit(10, |s, now| s.add_day("DT05", now));
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    let take = b.take(40, day, slate("1", "1", 1));
    let merged = join(&a.sheet, &b.sheet);

    assert!(a.sheet.day(day).is_err());
    assert_eq!(merged.live_days().len(), 1);
    assert_eq!(merged.takes_of(day).next().unwrap().id, take);
    assert!(merged.day(day).is_ok());
}

#[test]
fn a_deletes_a_day_with_the_takes_it_knew_it_stays_deleted() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    b.put(40, EntityKind::Take, take, "iso", json!(800));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.live_days().is_empty());
    assert_eq!(merged.takes_of(day).count(), 0);
    assert!(merged.day(day).is_err());
    // Not removed: the entry is deleted, its id stays taken.
    assert!(merged.takes.iter().all(|t| t.is_deleted()));
}

#[test]
fn a_take_deleted_on_a_and_changed_on_b_is_gone() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    b.put(40, EntityKind::Take, take, "iso", json!(800));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.take(take).is_err());
    assert!(merged.day(day).is_ok());
    // An older backup that still has it does not bring it back.
    assert!(join(&merged, &b.sheet).take(take).is_err());
}

#[test]
fn a_lens_deleted_on_a_and_used_on_b_reads_as_empty_without_an_error() {
    let (mut a, _, take) = base();
    let lens = a.edit(25, |s, now| s.add_lens("Nikkor", now));
    let (mut a, mut b) = (a.fork(1), a.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Lens, lens, now).unwrap());
    b.put(40, EntityKind::Take, take, "lens", json!(lens.to_string()));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.lens(lens).is_err());
    let yaml = take_yaml(&merged, take).unwrap();
    assert!(yaml.contains("objektiv:\n  name: null\n"), "{yaml}");
    let gaps = merged.gaps(Target::Take(take)).unwrap();
    assert!(gaps.iter().any(|g| g.field == Some(id("lens"))));
    assert!(takes_csv(&merged, merged.takes[0].day_id).is_ok());
}

#[test]
fn a_deleted_field_is_hidden_with_its_values_and_a_restore_brings_them_back() {
    let (mut a, _, take) = base();
    let field = a.edit(25, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    let (mut a, mut b) = (a.fork(1), a.fork(2));

    a.edit(30, |s, now| s.remove_field(&field, now).unwrap());
    b.put(40, EntityKind::Take, take, &field.0, json!("alt"));
    let merged = join(&a.sheet, &b.sheet);

    assert!(merged.template.field(&field).is_none());
    let values = &merged.take(take).unwrap().values;
    assert_eq!(values.get(&field), Some(&Value::Text("alt".to_string())));
    assert!(take_yaml(&merged, take).unwrap().find("notiz").is_none());
    assert!(join(&merged, &b.sheet).template.field(&field).is_none());

    // Restored on one device, merged into the other: back, with the value.
    let mut back = Rep::new(1, merged);
    back.edit(50, |s, now| s.restore_field(&field, now).unwrap());
    let again = join(&back.sheet, &a.sheet);
    assert!(again.template.field(&field).is_some());
    assert_eq!(
        again.take(take).unwrap().values.get(&field),
        Some(&Value::Text("alt".to_string()))
    );
}

#[test]
fn a_restore_wins_over_an_older_delete_across_a_merge_and_a_later_delete_over_a_restore() {
    let (a0, _, take) = base();
    let (mut a, b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    let deleted = join(&a.sheet, &b.sheet);
    assert!(deleted.take(take).is_err());

    // b takes it back after a's delete came over; a's old copy does not delete it again.
    let mut b = Rep::new(2, deleted);
    b.edit(40, |s, now| s.restore(EntityKind::Take, take, now).unwrap());
    let back = join(&a.sheet, &b.sheet);
    assert!(back.take(take).is_ok());
    assert!(join(&back, &a.sheet).take(take).is_ok());

    // A delete after the restore wins again, on both devices.
    let mut a = Rep::new(1, back);
    a.edit(50, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    assert!(join(&a.sheet, &b.sheet).take(take).is_err());
}

#[test]
fn a_restored_day_brings_the_takes_deleted_with_it() {
    let (a0, day, take) = base();
    let mut a = a0.fork(1);
    let other = a.take(25, day, slate("12", "4", 2));
    a.edit(30, |s, now| s.remove(EntityKind::Take, other, now).unwrap());
    a.edit(40, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    assert!(a.sheet.live_days().is_empty());

    a.edit(50, |s, now| s.restore(EntityKind::Day, day, now).unwrap());

    // The take deleted with the day is back, the one deleted before it stays deleted.
    assert_eq!(
        a.sheet.takes_of(day).map(|t| t.id).collect::<Vec<_>>(),
        [take]
    );
    assert_eq!(a.sheet.live_days().len(), 1);
}

#[test]
fn a_deleted_day_stays_with_the_takes_the_deleting_device_did_not_know() {
    let (a0, day, take) = base();
    let (mut a, mut b) = (a0.fork(1), a0.fork(2));

    a.edit(30, |s, now| s.remove(EntityKind::Day, day, now).unwrap());
    let new_take = b.take(40, day, slate("12", "4", 2));
    let merged = join(&a.sheet, &b.sheet);

    // The day shows with the new take; the one a knew is deleted with it.
    assert_eq!(merged.live_days().len(), 1);
    assert_eq!(
        merged.takes_of(day).map(|t| t.id).collect::<Vec<_>>(),
        [new_take]
    );
    assert!(merged.take(take).is_err());
}

#[test]
fn the_purge_empties_what_was_deleted_14_days_ago_and_keeps_the_entry() {
    let (a0, day, take) = base();
    let mut a = a0.fork(1);
    a.put(25, EntityKind::Take, take, "iso", json!(800));
    let old = a.sheet.clone();
    let deleted_at = WALL + 30;
    a.edit(30, |s, now| s.remove(EntityKind::Take, take, now).unwrap());
    let day_secs = 86_400;

    // Before the 14 days: nothing changes.
    assert_eq!(a.sheet.purge(deleted_at + 13 * day_secs), 0);
    assert_eq!(a.sheet.take(take).err().map(|_| ()), Some(()));
    assert!(a.sheet.takes[0].values.contains_key(&id("iso")));

    assert_eq!(a.sheet.purge(deleted_at + 15 * day_secs), 1);
    let entry = &a.sheet.takes[0];
    assert!(entry.is_deleted() && entry.values.is_empty());
    assert_eq!(entry.slate.v.picture, "");
    assert_eq!(a.sheet.takes_of(day).count(), 0);

    // A copy that still holds the old data does not undo it, nor get the data back.
    let merged = join(&a.sheet, &old);
    assert!(merged.take(take).is_err());

    // A copy restored later brings the entry back with its data.
    let mut b = old.clone();
    let mut rep = Rep::new(2, std::mem::replace(&mut b, Sheet::new("")));
    rep.edit(60, |s, now| s.restore(EntityKind::Take, take, now).unwrap());
    let back = join(&a.sheet, &rep.sheet);
    assert_eq!(
        back.take(take).unwrap().values.get(&id("iso")),
        Some(&Value::Number(800.0))
    );
    assert_eq!(back.take(take).unwrap().slate.v, slate("12", "4", 1));
}

#[test]
fn a_restore_with_a_lagging_clock_survives_a_second_merge_for_a_lens_and_a_field() {
    let (mut base, _, _) = base();
    let lens = base.edit(21, |s, now| s.add_lens("Nikkor", now));
    let field = base.edit(22, |s, now| {
        s.add_field(Level::Take, "Notiz", Kind::Text, now).unwrap()
    });
    let (a, mut b) = (base.fork(1), base.fork(2));

    // b deletes both at 23:00 on its clock; a merges that, its own clock two minutes behind.
    b.edit(82_800, |s, now| {
        s.remove(EntityKind::Lens, lens, now).unwrap();
        s.remove_field(&field, now).unwrap();
    });
    let mut a = Rep::new(1, join(&a.sheet, &b.sheet));
    a.edit(82_680, |s, now| {
        s.restore(EntityKind::Lens, lens, now).unwrap();
        s.restore_field(&field, now).unwrap();
    });

    // Merging b's file again, or b's into the result, does not delete them again.
    let again = join(&a.sheet, &b.sheet);
    assert!(again.lens(lens).is_ok(), "lens deleted again");
    assert!(
        again.template.field(&field).is_some(),
        "field deleted again"
    );
    assert_eq!(again, a.sheet);
}
