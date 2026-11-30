//! Backup, restore and merge.

use super::export::acceptance_day;
use super::*;

#[test]
fn sheet_survives_a_yaml_round_trip() {
    let (fx, _) = acceptance_day_with_user_field();

    let text = serde_yaml_ng::to_string(&fx.sheet).unwrap();
    let again: Sheet = serde_yaml_ng::from_value(serde_yaml_ng::from_str(&text).unwrap()).unwrap();

    assert_eq!(again, fx.sheet);
}

fn acceptance_day_with_user_field() -> (Fx, FieldId) {
    let mut fx = acceptance_day();
    let field = fx
        .sheet
        .add_field(
            Level::Take,
            "Filter",
            Kind::Choice {
                options: vec![ChoiceOption {
                    value: "nd".to_string(),
                    label: Label::Text("ND".to_string()),
                }],
            },
            at(STAMP_A),
        )
        .unwrap();
    let take = fx.sheet.takes[0].id;
    set(&mut fx.sheet, EntityKind::Take, take, &field.0, json!("nd"));
    let splat = fx.sheet.splats[0].id;
    set(
        &mut fx.sheet,
        EntityKind::Splat,
        splat,
        "splat_pattern",
        json!(true),
    );
    let day = fx.day;
    set(
        &mut fx.sheet,
        EntityKind::Day,
        day,
        "after_backup",
        json!(true),
    );

    (fx, field)
}

#[test]
fn backup_round_trip_and_schema_check() {
    let (fx, _) = acceptance_day_with_user_field();

    let back = restore(&backup_json(&fx.sheet).unwrap()).unwrap();

    assert_eq!(back, fx.sheet);
    let newer = r#"{"schema": 3}"#;
    assert!(matches!(
        restore(newer),
        Err(VfxError::SchemaTooNew { found: 3, max: 2 })
    ));
    let older = r#"{"schema": 1}"#;
    assert!(matches!(
        restore(older),
        Err(VfxError::SchemaTooOld { found: 1, min: 2 })
    ));
    assert!(matches!(restore("{}"), Err(VfxError::NoSchema)));
}

#[test]
fn merge_adds_new_ids_and_newer_changes_win() {
    let (mut mine, take) = spec_sheet();
    let mut theirs = mine.sheet.clone();
    let later = at("2026-12-03T23:00:00+01:00");

    // Theirs: take changed later, a new take, a new lens.
    theirs
        .set_value(EntityKind::Take, take, &id("fps"), &json!(24), later)
        .unwrap();
    let added = theirs
        .add_take(mine.day, slate("12", "9", 1), later)
        .unwrap();
    let lens = theirs.add_lens("Zeiss", later);
    // Mine: the same take changed even later.
    mine.sheet
        .set_value(
            EntityKind::Take,
            take,
            &id("iso"),
            &json!(1600),
            at("2026-12-04T00:00:00+01:00"),
        )
        .unwrap();
    let mut older = theirs.clone();
    older
        .set_value(EntityKind::Take, take, &id("iso"), &json!(100), later)
        .unwrap();

    merge(&mut mine.sheet, older);

    // Mine is newer for that take: kept as it is.
    let kept = mine.sheet.take(take).unwrap();
    assert_eq!(kept.values.get(&id("iso")), Some(&Value::Number(1600.0)));
    assert_eq!(kept.values.get(&id("fps")), Some(&Value::Number(25.0)));
    assert!(mine.sheet.take(added).is_ok());
    assert!(mine.sheet.lens(lens).is_ok());
    assert_eq!(mine.sheet.takes.len(), 2);

    // Merging the other way, theirs is newer for the take.
    let mut base = fixture().sheet;
    base.days = mine.sheet.days.clone();
    merge(&mut base, theirs);
    assert_eq!(base.takes.len(), 2);
    assert_eq!(
        base.takes
            .iter()
            .find(|t| t.id == take)
            .unwrap()
            .values
            .get(&id("fps")),
        Some(&Value::Number(24.0))
    );
}

#[test]
fn merge_takes_the_newer_template() {
    let mut mine = fixture().sheet;
    let mut theirs = mine.clone();
    let later = at("2026-12-03T23:00:00+01:00");
    let edit = FieldEdit {
        required: Some(false),
        ..FieldEdit::default()
    };
    theirs.edit_field(&id("iso"), edit, later).unwrap();
    let extra = theirs
        .add_field(Level::Splat, "Notiz", Kind::Text, later)
        .unwrap();
    // Mine has the field of its own and was never edited (`changed` None).
    let own = mine
        .add_field(Level::Day, "Wetter", Kind::Text, at(STAMP_A))
        .unwrap();
    mine.template.changed = None;

    merge(&mut mine, theirs.clone());

    assert!(!mine.template.field(&id("iso")).unwrap().required);
    assert!(mine.template.field(&extra).is_some() && mine.template.field(&own).is_some());
    assert_eq!(mine.template.changed, Some(later));

    // An older template of theirs changes no known field, but its new ones come.
    let mut stale = fixture().sheet;
    stale
        .add_field(
            Level::Day,
            "Alt",
            Kind::Text,
            at("2020-01-01T00:00:00+01:00"),
        )
        .unwrap();
    let before = mine.template.field(&id("iso")).unwrap().clone();
    merge(&mut mine, stale);
    assert_eq!(mine.template.field(&id("iso")), Some(&before));
    assert_eq!(mine.template.fields.len(), theirs.template.fields.len() + 2);
}

/// Two devices that started from the same backup, `a` and `b`.
fn two_devices() -> (Sheet, Sheet, Uuid) {
    let base = fixture();

    (base.sheet.clone(), base.sheet, base.day)
}

const EARLY: &str = "2026-12-03T22:00:00+01:00";
const LATE: &str = "2026-12-03T23:00:00+01:00";

#[test]
fn merge_keeps_one_answers_record_per_setup_and_combines_the_values() {
    let (mut a, mut b, day) = two_devices();
    let ta = a.add_take(day, slate("12", "4", 1), at(EARLY)).unwrap();
    let tb = b.add_take(day, slate("12", "4", 1), at(EARLY)).unwrap();
    let (sa, sb) = (
        a.answers_of(a.take(ta).unwrap()).unwrap().id,
        b.answers_of(b.take(tb).unwrap()).unwrap().id,
    );
    assert_ne!(sa, sb);
    let put = |sheet: &mut Sheet, setup, field: &str, value: Json, when: &str| {
        let kind = EntityKind::Setup;
        sheet
            .set_value(kind, setup, &id(field), &value, at(when))
            .unwrap();
    };
    put(&mut a, sa, "hdri", json!(true), EARLY);
    put(&mut a, sa, "hdri_position", json!("Tisch"), EARLY);
    put(&mut b, sb, "hdri", json!(false), LATE);
    put(&mut b, sb, "resolution", json!("4K"), LATE);

    merge(&mut a, b);

    assert_eq!(a.setups.len(), 1);
    let values = &a.setups[0].values;
    assert_eq!(
        values.get(&id("hdri")),
        Some(&Value::Bool(false)),
        "newer record wins"
    );
    assert_eq!(
        values.get(&id("hdri_position")),
        Some(&Value::Text("Tisch".into()))
    );
    assert_eq!(
        values.get(&id("resolution")),
        Some(&Value::Text("4K".into()))
    );
    assert_eq!(a.setups[0].changed, at(LATE));
}

#[test]
fn merge_gives_a_colliding_splat_the_next_free_number() {
    let (mut a, mut b, day) = two_devices();
    let own = a.add_splat(day, at(EARLY)).unwrap();
    let incoming = b.add_splat(day, at(EARLY)).unwrap();
    let again = b.add_splat(day, at(EARLY)).unwrap();

    merge(&mut a, b);

    assert_eq!(a.splats.len(), 3);
    assert_eq!(a.splat(own).unwrap().number, 1);
    assert_eq!(a.splat(incoming).unwrap().number, 2);
    assert_eq!(a.splat(again).unwrap().number, 3);
}

#[test]
fn merge_keeps_an_incoming_field_with_a_clashing_key_but_disables_it() {
    let (mut a, mut b, _) = two_devices();
    let key = |k: &str| FieldEdit {
        export_key: Some(k.to_string()),
        ..FieldEdit::default()
    };
    let mine = a
        .add_field(Level::Take, "Filter", Kind::Text, at(EARLY))
        .unwrap();
    a.edit_field(&mine, key("filter.nd"), at(EARLY)).unwrap();
    let theirs = b
        .add_field(Level::Take, "ND", Kind::Text, at(LATE))
        .unwrap();
    b.edit_field(&theirs, key("filter.nd"), at(LATE)).unwrap();
    let day = b.days[0].id;
    let take = b.add_take(day, slate("1", "1", 1), at(LATE)).unwrap();
    b.set_value(EntityKind::Take, take, &theirs, &json!("0.6"), at(LATE))
        .unwrap();

    let off = merge(&mut a, b);

    assert_eq!(off, std::slice::from_ref(&theirs));
    a.template.check().unwrap();
    assert!(a.template.field(&mine).unwrap().enabled);
    let kept = a.template.field(&theirs).unwrap();
    assert!(!kept.enabled);
    assert_eq!(
        a.take(take).unwrap().values.get(&theirs),
        Some(&Value::Text("0.6".into()))
    );
}

#[test]
fn settings_need_a_span_of_zero_or_more_hours() {
    let ok = Settings::default();
    assert!(ok.validate().is_ok());

    for bad in [-1.0, f64::NAN, f64::INFINITY] {
        let settings = Settings {
            scan_gap_h: bad,
            ..Settings::default()
        };
        assert!(
            matches!(settings.validate(), Err(VfxError::BadSpan)),
            "{bad}"
        );
    }
}

#[test]
fn a_backup_with_a_bad_span_is_refused_and_one_check_serves_both_readers() {
    let mut sheet = fixture().sheet;
    sheet.settings.scan_gap_h = -2.0;
    let json = backup_json(&sheet).unwrap();

    assert!(matches!(restore(&json), Err(VfxError::BadSpan)));
    assert!(check_schema(Some(2)).is_ok());
    assert!(matches!(
        check_schema(Some(3)),
        Err(VfxError::SchemaTooNew { .. })
    ));
    assert!(matches!(
        check_schema(Some(1)),
        Err(VfxError::SchemaTooOld { .. })
    ));
    assert!(matches!(check_schema(None), Err(VfxError::NoSchema)));
}

const NIGHT: &str = "2026-12-03T22:00:00+01:00";
const EVENING: &str = "2026-12-03T21:00:00+01:00";

#[test]
fn merge_does_not_bring_back_a_value_cleared_since_the_backup() {
    let (mut a, _, day) = two_devices();
    let take = a.add_take(day, slate("12", "4", 1), at(EVENING)).unwrap();
    let setup = a.answers_of(a.take(take).unwrap()).unwrap().id;
    a.set_value(
        EntityKind::Setup,
        setup,
        &id("hdri"),
        &json!(true),
        at(EVENING),
    )
    .unwrap();
    let backup = a.clone();
    a.set_value(
        EntityKind::Setup,
        setup,
        &id("hdri"),
        &Json::Null,
        at(NIGHT),
    )
    .unwrap();

    merge(&mut a, backup);

    assert!(!a.setup(setup).unwrap().values.contains_key(&id("hdri")));
}

#[test]
fn merge_keeps_the_number_of_a_known_splat() {
    let (mut a, mut b, day) = two_devices();
    let own = a.add_splat(day, at(EARLY)).unwrap();
    let incoming = b.add_splat(day, at(EARLY)).unwrap();
    merge(&mut a, b.clone());
    assert_eq!(a.splat(incoming).unwrap().number, 2);

    let edit = SplatEdit {
        room: Some("Salon".to_string()),
        ..SplatEdit::default()
    };
    b.edit_splat(incoming, edit, at(LATE)).unwrap();
    merge(&mut a, b);

    assert_eq!(a.splat(own).unwrap().number, 1);
    assert_eq!(a.splat(incoming).unwrap().number, 2);
    assert_eq!(a.splat(incoming).unwrap().room, "Salon");
}

#[test]
fn merged_takes_are_in_the_order_they_were_created() {
    let (a, mut b, day) = two_devices();
    let mut a = a;
    let early = a.add_take(day, slate("12", "4", 1), at(EVENING)).unwrap();
    set(&mut a, EntityKind::Take, early, "aperture", json!(2.8));
    let late = b.add_take(day, slate("12", "5", 1), at(LATE)).unwrap();
    set(&mut b, EntityKind::Take, late, "aperture", json!(8));

    // B merges A's backup: A's older take is appended after B's own.
    merge(&mut b, a);

    let order: Vec<_> = b.takes.iter().map(|t| t.id).collect();
    assert_eq!(order, [early, late]);
    assert_eq!(b.previous_take(late).unwrap().unwrap().id, early);
    let next = b.next_take(early, at(LATE)).unwrap();
    let carried = b.take(next).unwrap().values.get(&id("aperture")).cloned();
    assert_eq!(carried, Some(Value::Number(8.0)));
}

#[test]
fn merge_drops_a_condition_whose_field_is_no_longer_a_check() {
    let (mut a, mut b, _) = two_devices();
    let x = a
        .add_field(Level::Take, "X", Kind::Check, at(EARLY))
        .unwrap();
    b.template = a.template.clone();
    let y = a
        .add_field(Level::Take, "Y", Kind::Text, at(EARLY))
        .unwrap();
    let cond = FieldEdit {
        condition: Some(Some(x.clone())),
        export_key: Some("y.key".to_string()),
        ..FieldEdit::default()
    };
    a.edit_field(&y, cond, at(EARLY)).unwrap();
    let retype = FieldEdit {
        kind: Some(Kind::Text),
        export_key: Some("x.key".to_string()),
        ..FieldEdit::default()
    };
    b.edit_field(&x, retype, at(LATE)).unwrap();

    let off = merge(&mut a, b);

    assert!(off.is_empty(), "{off:?}");
    a.template.check().unwrap();
    assert!(a.template.field(&y).unwrap().condition.is_none());
    assert!(a.template.field(&x).unwrap().enabled);
    assert!(a.template.fields.iter().filter(|f| f.enabled).count() > 15);
}
