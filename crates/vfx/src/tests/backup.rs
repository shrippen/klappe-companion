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
