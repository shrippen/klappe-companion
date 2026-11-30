//! What the pages need beyond the views: preferences, names and JSON edits, times typed
//! as `HH:MM`, the sheet of a day's first take.

use companion_vfx::Kind;

use super::*;
use crate::vfx::{entity_kind, field_kind, level, Level};
use crate::{ServiceError, Theme};

#[test]
fn preferences_start_dark_and_survive_a_reopen() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    assert_eq!(session.prefs().theme, Theme::Dark);
    assert_eq!(session.prefs().language, "");

    session.set_prefs("light", "en").unwrap();
    drop(session);

    let again = open(&dir);
    assert_eq!(again.prefs().theme, Theme::Light);
    assert_eq!(again.prefs().language, "en");
}

#[test]
fn preferences_refuse_an_unknown_theme_or_language() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert!(session.set_prefs("neon", "").is_err());
    assert!(session.set_prefs("dark", "fr").is_err());
    assert_eq!(session.prefs().theme, Theme::Dark);
}

#[test]
fn names_from_a_page_become_types() {
    assert_eq!(entity_kind("setup").unwrap(), EntityKind::Setup);
    assert_eq!(level("new_setup").unwrap(), Level::NewSetup);
    assert_eq!(field_kind("yes_no").unwrap(), Kind::YesNo);
}

#[test]
fn an_unknown_name_is_an_error_not_a_default() {
    assert!(matches!(
        entity_kind("run"),
        Err(ServiceError::Unknown { what: "kind", .. })
    ));
    assert!(level("splats").is_err());
    assert!(field_kind("clipname").is_err());
}

#[test]
fn a_lens_patch_changes_the_named_parts_only() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let lens = session.add_lens("Sirui").unwrap();

    session
        .patch_lens(lens, &json!({"focal_mm": 75, "optics": "anamorphic133"}))
        .unwrap();

    let row = &session.lens_list()[0];
    assert_eq!(row.name, "Sirui");
    assert_eq!(row.focal_mm, Some(75.0));
    assert_eq!(row.optics, "anamorphic133");
}

#[test]
fn a_lens_patch_with_a_wrong_part_changes_nothing() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let lens = session.add_lens("Sirui").unwrap();

    assert!(session.patch_lens(lens, &json!({"colour": "red"})).is_err());
    assert!(session
        .patch_lens(lens, &json!({"optics": "round"}))
        .is_err());
    assert!(session
        .patch_lens(lens, &json!({"focal_mm": "long"}))
        .is_err());
    assert_eq!(session.lens_list()[0].focal_mm, None);
}

#[test]
fn a_field_patch_switches_a_standard_field_off_and_keeps_its_value() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    set(&mut session, EntityKind::Take, take, "iso", json!(800));

    session
        .patch_field("iso", &json!({"enabled": false}))
        .unwrap();

    let view = session.take_view(take).unwrap();
    assert!(view.fields.iter().all(|f| f.id != "iso"));
    session
        .patch_field("iso", &json!({"enabled": true}))
        .unwrap();
    let view = session.take_view(take).unwrap();
    assert_eq!(row(&view.fields, "iso").value, Some(json!(800.0)));
}

fn row<'a>(rows: &'a [crate::vfx::FieldRow], id: &str) -> &'a crate::vfx::FieldRow {
    rows.iter().find(|r| r.id == id).unwrap()
}

#[test]
fn a_field_patch_sets_the_unit_of_a_user_number_and_the_values_of_a_choice() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let number = session
        .add_field(Level::Take, "Gewicht", field_kind("number").unwrap())
        .unwrap();
    let choice = session
        .add_field(Level::Take, "Wetter", field_kind("choice").unwrap())
        .unwrap();

    session
        .patch_field(&number, &json!({"unit": "kg"}))
        .unwrap();
    session
        .patch_field(&choice, &json!({"choices": ["Regen", "Sonne"]}))
        .unwrap();

    let template = session.template_view(Level::Take);
    assert_eq!(template.fields.last().unwrap().kind, "choice");
    let detail = session.field_view(&number).unwrap();
    assert_eq!(detail.kind.unit.as_deref(), Some("kg"));
    let detail = session.field_view(&choice).unwrap();
    assert_eq!(detail.kind.options.len(), 2);
    assert_eq!(detail.kind.options[1].value, "Sonne");
}

#[test]
fn a_field_patch_refuses_a_new_kind_for_a_standard_field() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert!(session
        .patch_field("iso", &json!({"kind": "text"}))
        .is_err());
    assert!(session.patch_field("iso", &json!({"order": -1})).is_err());
    assert!(session.patch_field("nothing", &json!({})).is_err());
}

#[test]
fn a_take_time_typed_as_hours_and_minutes_keeps_date_and_offset() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    session.set_time(take, "22:15").unwrap();

    let view = session.take_view(take).unwrap();
    assert_eq!(view.time, "2026-12-03T22:15:00+01:00");
}

#[test]
fn a_time_of_now_is_the_clock_and_a_wrong_time_is_refused() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    session.set_time(take, "08:00").unwrap();

    session.set_time(take, "now").unwrap();

    assert_eq!(session.take_view(take).unwrap().time, NOW);
    assert!(session.set_time(take, "25:99").is_err());
    assert!(session.set_time(take, "soon").is_err());
    assert_eq!(session.take_view(take).unwrap().time, NOW);
}

#[test]
fn a_splat_time_and_a_time_field_take_hours_and_minutes() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    let field = session
        .add_field(Level::Take, "Ende", field_kind("time").unwrap())
        .unwrap();

    session.set_splat_time(splat, "20:45").unwrap();
    set(&mut session, EntityKind::Take, take, &field, json!("23:05"));

    assert_eq!(
        session.splat_view(splat).unwrap().time.unwrap(),
        "2026-12-03T20:45:00+01:00"
    );
    let view = session.take_view(take).unwrap();
    assert_eq!(
        row(&view.fields, &field).value,
        Some(json!("2026-12-03T23:05:00+01:00"))
    );
}

#[test]
fn the_first_setup_view_asks_for_picture_and_setup_of_a_day_without_takes() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT01").unwrap();

    let view = session.first_setup_view(day).unwrap();

    assert_eq!(view.take_id, None);
    assert_eq!(view.picture, "");
    assert_eq!(view.proposed, "1");
    assert_eq!(view.fields[0].id, "hdri");
    assert_eq!(view.lens.unwrap().id, "lens");
    assert!(session.first_setup_view(Uuid::new_v4()).is_err());
}

#[test]
fn the_new_setup_view_of_a_take_names_it_and_its_picture() {
    let dir = TempDir::new().unwrap();
    let (session, _, take) = with_take(&dir);

    let view = session.new_setup_view(take).unwrap();

    assert_eq!(view.take_id, Some(take));
    assert_eq!(view.picture, "12");
}

#[test]
fn a_field_patch_sets_and_clears_a_condition() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    session
        .patch_field("focus_end", &json!({"condition": "osmo"}))
        .unwrap();
    assert_eq!(
        session
            .field_view("focus_end")
            .unwrap()
            .condition
            .as_deref(),
        Some("osmo")
    );

    session
        .patch_field("focus_end", &json!({"condition": null}))
        .unwrap();
    assert_eq!(session.field_view("focus_end").unwrap().condition, None);
    assert!(session
        .patch_field("focus_end", &json!({"condition": 3}))
        .is_err());
}

#[test]
fn a_standard_field_has_a_short_name_where_the_long_one_is_long() {
    let dir = TempDir::new().unwrap();
    let (session, _, take) = with_take(&dir);

    let view = session.take_view(take).unwrap();

    assert_eq!(
        row(&view.fields, "kelvin").short.as_deref(),
        Some("Farbtemp.")
    );
    assert_eq!(row(&view.fields, "iso").short, None);
}

#[test]
fn a_new_splat_gets_the_time_of_its_creation() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);

    let splat = session.add_splat(day).unwrap();

    assert_eq!(
        session.splat_view(splat).unwrap().time.as_deref(),
        Some(NOW)
    );
}

#[test]
fn a_splat_time_typed_later_keeps_the_splats_own_date() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    session.set_splat_time(splat, "21:00").unwrap();
    drop(session);

    let mut next_day = open_at(dir.path(), "2026-12-04T09:00:00+01:00");
    next_day.set_splat_time(splat, "20:30").unwrap();

    assert_eq!(
        next_day.splat_view(splat).unwrap().time.unwrap(),
        "2026-12-03T20:30:00+01:00"
    );
}

#[test]
fn a_time_field_typed_later_keeps_the_entitys_date() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let field = session
        .add_field(Level::Take, "Ende", field_kind("time").unwrap())
        .unwrap();
    let splat = session.add_splat(day).unwrap();
    session.set_splat_time(splat, "now").unwrap();
    drop(session);

    let mut next_day = open_at(dir.path(), "2026-12-04T09:00:00+01:00");
    set(
        &mut next_day,
        EntityKind::Take,
        take,
        &field,
        json!("23:05"),
    );

    let view = next_day.take_view(take).unwrap();
    assert_eq!(
        row(&view.fields, &field).value,
        Some(json!("2026-12-03T23:05:00+01:00"))
    );
}

#[test]
fn a_splat_time_can_be_cleared() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    assert!(session.splat_view(splat).unwrap().time.is_some());

    session.set_splat_time(splat, "").unwrap();

    assert_eq!(session.splat_view(splat).unwrap().time, None);
}

#[test]
fn a_new_setup_and_its_answers_are_made_and_saved_in_one_call() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let lens = session.add_lens("Sirui").unwrap();
    let answers = json!({"hdri": true, "lens": lens.to_string()});

    let made = session.open_setup(take, "2", &answers).unwrap();
    drop(session);

    let again = open(&dir);
    let view = again.take_view(made).unwrap();
    assert_eq!(row(&view.setup_fields, "hdri").value, Some(json!(true)));
    assert_eq!(
        row(&view.fields, "lens").value,
        Some(json!(lens.to_string()))
    );
}

#[test]
fn a_bad_answer_makes_no_take() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let before = session.sheet().clone();

    let made = session.open_setup(take, "2", &json!({"hdri": "maybe"}));

    assert!(made.is_err());
    assert_eq!(session.sheet(), &before);
}

#[test]
fn the_first_take_of_a_day_takes_its_answers_too() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT01").unwrap();

    let made = session
        .open_first(day, "12", "1", &json!({"hdri": false}))
        .unwrap();

    let view = session.take_view(made).unwrap();
    assert_eq!(view.slate.take, 1);
    assert_eq!(row(&view.setup_fields, "hdri").value, Some(json!(false)));
}

#[test]
fn every_failure_has_a_page_text() {
    use crate::ServiceError;
    use companion_vfx::VfxError;

    let gone = ServiceError::Vfx(VfxError::NotFound {
        kind: "take",
        id: Uuid::nil(),
    });
    let input = ServiceError::Vfx(VfxError::BadValue("iso".into()));
    let store = ServiceError::Store(companion_store::StoreError::Name("x".into()));

    assert_eq!(gone.key(), "ui.error.gone");
    assert_eq!(input.key(), "ui.error.input");
    assert_eq!(ServiceError::NotText.key(), "ui.error.input");
    assert_eq!(store.key(), "ui.error.store");

    let de = crate::Catalogue::new(crate::Language::German).unwrap();
    let other = ServiceError::Yaml(serde_yaml_ng::from_str::<u8>("[").unwrap_err());
    assert_eq!(other.key(), "ui.error.save");
    for error in [&gone, &input, &store, &other] {
        assert!(de.has(error.key()), "{}", error.key());
    }
}

#[test]
fn a_time_typed_as_hours_and_minutes_has_no_seconds() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    session.set_time(take, "2026-12-03T21:30:47+01:00").unwrap();

    session.set_time(take, "22:15").unwrap();

    assert_eq!(
        session.take_view(take).unwrap().time,
        "2026-12-03T22:15:00+01:00"
    );
}

#[test]
fn a_time_typed_across_midnight_lands_on_the_nearer_day() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    session.set_time(take, "2026-12-04T00:10:00+01:00").unwrap();

    session.set_time(take, "23:55").unwrap();
    assert_eq!(
        session.take_view(take).unwrap().time,
        "2026-12-03T23:55:00+01:00"
    );

    session.set_time(take, "00:20").unwrap();
    assert_eq!(
        session.take_view(take).unwrap().time,
        "2026-12-04T00:20:00+01:00",
        "from 23:55 the nearer 00:20 is the next day"
    );
}

#[test]
fn a_time_field_answered_on_the_sheet_is_read_like_one_typed_later() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let field = session
        .add_field(Level::NewSetup, "Zeit", field_kind("time").unwrap())
        .unwrap();

    let made = session
        .open_setup(take, "2", &json!({ field.clone(): "21:45" }))
        .unwrap();

    let view = session.take_view(made).unwrap();
    assert_eq!(
        row(&view.setup_fields, &field).value,
        Some(json!("2026-12-03T21:45:00+01:00"))
    );
}

#[test]
fn a_time_field_of_a_morning_take_is_read_on_the_takes_day() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let field = session
        .add_field(Level::Take, "Ende", field_kind("time").unwrap())
        .unwrap();
    session.set_time(take, "2026-12-03T08:00:00+01:00").unwrap();

    set(&mut session, EntityKind::Take, take, &field, json!("21:00"));

    let view = session.take_view(take).unwrap();
    assert_eq!(
        row(&view.fields, &field).value,
        Some(json!("2026-12-03T21:00:00+01:00"))
    );
}

#[test]
fn a_take_time_field_answered_on_the_sheet_is_read_on_the_day_too() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let field = session
        .add_field(Level::Take, "Ende", field_kind("time").unwrap())
        .unwrap();

    // The new take is made at 21:30; an answer of 08:00 is that day's morning.
    let made = session
        .open_setup(take, "2", &json!({ field.clone(): "08:00" }))
        .unwrap();

    let view = session.take_view(made).unwrap();
    assert_eq!(
        row(&view.fields, &field).value,
        Some(json!("2026-12-03T08:00:00+01:00"))
    );
}

#[test]
fn a_time_field_of_a_day_is_read_in_the_offset_of_the_days_takes() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let field = session
        .add_field(Level::Day, "Ende", field_kind("time").unwrap())
        .unwrap();
    drop(session);

    // The clock now reads another offset (daylight saving, a trip); the day's takes were +01:00.
    let mut later = open_at(dir.path(), "2026-12-03T22:00:00+02:00");
    set(&mut later, EntityKind::Day, day, &field, json!("21:00"));

    let fields = later.day_fields(day).unwrap();
    assert_eq!(
        row(&fields, &field).value,
        Some(json!("2026-12-03T21:00:00+01:00"))
    );
}

#[test]
fn a_date_of_a_day_is_taken_in_the_german_form_too() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);

    session.edit_day(day, "DT05", "04.12.2026").unwrap();
    assert_eq!(session.day_view(day).unwrap().date, "2026-12-04");

    session.edit_day(day, "DT05", "2026-12-05").unwrap();
    assert_eq!(session.day_view(day).unwrap().date, "2026-12-05");
    assert!(session.edit_day(day, "DT05", "4.12.").is_err());
    assert!(session.edit_day(day, "DT05", "31.02.2026").is_err());
}

#[test]
fn a_time_field_of_a_night_take_is_read_on_the_takes_own_date() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let field = session
        .add_field(Level::Take, "Ende", field_kind("time").unwrap())
        .unwrap();
    // The shooting day is 03.12.; the take is after midnight.
    session.set_time(take, "2026-12-04T00:30:00+01:00").unwrap();

    set(&mut session, EntityKind::Take, take, &field, json!("01:10"));

    let view = session.take_view(take).unwrap();
    assert_eq!(
        row(&view.fields, &field).value,
        Some(json!("2026-12-04T01:10:00+01:00"))
    );
}

#[test]
fn a_take_time_field_answered_on_the_sheet_after_midnight_is_that_nights_date() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let field = session
        .add_field(Level::Take, "Ende", field_kind("time").unwrap())
        .unwrap();
    drop(session);

    let mut night = open_at(dir.path(), "2026-12-04T00:30:00+01:00");
    let made = night
        .open_setup(take, "2", &json!({ field.clone(): "01:10" }))
        .unwrap();

    let view = night.take_view(made).unwrap();
    assert_eq!(
        row(&view.fields, &field).value,
        Some(json!("2026-12-04T01:10:00+01:00"))
    );
}

#[test]
fn a_time_typed_beside_a_base_with_fractions_has_whole_seconds() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    session
        .set_time(take, "2026-12-03T21:30:00.750+05:45")
        .unwrap();

    session.set_time(take, "22:15").unwrap();

    assert_eq!(
        session.take_view(take).unwrap().time,
        "2026-12-03T22:15:00+05:45"
    );
}

#[test]
fn preferences_that_cannot_be_read_give_the_defaults_not_a_failed_start() {
    for text in [
        "theme: neon\nlanguage: de\n",
        "theme: light\n",
        "- not a map\n",
    ] {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        std::fs::write(dir.path().join("data/prefs.yaml"), text).unwrap();

        let session = open(&dir);

        let kept = if text.starts_with("theme: light") {
            Theme::Light
        } else {
            Theme::Dark
        };
        assert_eq!(session.prefs().theme, kept, "{text}");
    }
}
