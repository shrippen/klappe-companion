//! What the pages need beyond the views: preferences, names and JSON edits, times typed
//! with their dates, the sheet of a day's first take.

use klappe_datenblatt::{Kind, VfxError};

use super::*;
use crate::vfx::{entity_kind, field_kind, level, Level};
use crate::{ServiceError, Session, Theme};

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
fn every_kind_is_read_back_by_its_name() {
    for kind in Kind::ALL {
        assert_eq!(field_kind(kind.name()).unwrap(), kind);
    }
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
fn the_session_reads_the_names_of_an_edit_itself() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert!(session.add_field("splats", "X", "text").is_err());
    assert!(session.add_field("take", "X", "clipname").is_err());
    assert!(session.move_field("nope", "sideways").is_err());
    assert!(session.import("x.json", "append").is_err());
    assert!(session.set_settings(1.0, "06:00", "20:00", "yd").is_err());
}

#[test]
fn a_lens_patch_changes_the_named_parts_only() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let lens = session.make_lens("Sirui", &json!({})).unwrap();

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
    let lens = session.make_lens("Sirui", &json!({})).unwrap();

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
fn a_lens_is_made_with_its_details_or_not_at_all() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let lens = session
        .make_lens("Sirui", &json!({"focal_mm": 50, "optics": "anamorphic2"}))
        .unwrap();
    assert!(session
        .make_lens("Laowa", &json!({"focal_mm": "long"}))
        .is_err());

    let list = session.lens_list();
    assert_eq!(list.len(), 1, "a wrong detail makes no lens");
    assert_eq!(list[0].id, lens);
    assert_eq!(list[0].focal_mm, Some(50.0));
    assert_eq!(list[0].optics, "anamorphic2");
}

#[test]
fn a_field_patch_switches_a_standard_field_off_and_keeps_its_value() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    set(&mut session, "take", take, "iso", json!(800));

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
    let number = session.add_field("take", "Gewicht", "number").unwrap();
    let choice = session.add_field("take", "Wetter", "choice").unwrap();

    session
        .patch_field(&number, &json!({"unit": "kg"}))
        .unwrap();
    session
        .patch_field(&choice, &json!({"choices": ["Regen", "Sonne"]}))
        .unwrap();

    let template = session.template_view("take").unwrap();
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
fn the_first_setup_view_asks_for_picture_and_setup_of_a_day_without_takes() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT01").unwrap().id();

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
    let lens = session.make_lens("Sirui", &json!({})).unwrap();
    let answers = json!({"hdri": true, "lens": lens.to_string()});

    let made = session.open_setup(take, "12", "2", &answers).unwrap();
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

    let made = session.open_setup(take, "12", "2", &json!({"hdri": "maybe"}));

    assert!(made.is_err());
    assert_eq!(session.sheet(), &before);
}

#[test]
fn the_first_take_of_a_day_takes_its_answers_too() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT01").unwrap().id();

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
    use klappe_datenblatt::VfxError;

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
    let other = ServiceError::Yaml(serde_norway::from_str::<u8>("[").unwrap_err());
    assert_eq!(other.key(), "ui.error.save");
    for error in [&gone, &input, &store, &other] {
        assert!(de.has(error.key()), "{}", error.key());
    }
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
fn preferences_that_cannot_be_read_give_the_defaults_not_a_failed_start() {
    for text in [
        "schema: 1\ntheme: neon\nlanguage: de\n",
        "schema: 1\ntheme: light\n",
        "- not a map\n",
    ] {
        let dir = TempDir::new().unwrap();
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        std::fs::write(dir.path().join("data/einstellungen.yaml"), text).unwrap();

        let session = open(&dir);

        let kept = if text.contains("theme: light") {
            Theme::Light
        } else {
            Theme::Dark
        };
        assert_eq!(session.prefs().theme, kept, "{text}");
    }
}

#[test]
fn a_time_is_typed_with_its_date_in_either_full_form() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    for text in [
        "2026-12-04 01:10",
        "04.12.2026 01:10",
        "2026-12-04T01:10:00+01:00",
    ] {
        session.set_time(take, "now").unwrap();
        session.set_time(take, text).unwrap();

        assert_eq!(
            session.take_view(take).unwrap().time,
            "2026-12-04T01:10:00+01:00",
            "{text}"
        );
    }
}

#[test]
fn a_time_without_its_date_is_an_input_error() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let field = session.add_field("take", "Ende", "time").unwrap();
    let splat = session.add_splat(day).unwrap();
    let before = session.sheet().clone();

    for bare in [
        "22:15",
        "9:05",
        "soon",
        "25:99",
        "2026-12-04 25:00",
        "31.02.2026 10:00",
    ] {
        assert!(session.set_time(take, bare).is_err(), "{bare}");
        assert!(session.set_splat_time(splat, bare).is_err(), "{bare}");
        assert!(session
            .set_value("take", take, &field, json!(bare))
            .is_err());
    }
    let made = session.open_setup(take, "12", "2", &json!({ field.clone(): "21:45" }));
    assert!(made.is_err());
    assert_eq!(session.sheet(), &before);
}

#[test]
fn a_correction_of_more_than_half_a_day_stays_on_the_date_typed() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    session.set_time(take, "2026-12-03 08:00").unwrap();

    session.set_time(take, "2026-12-04 22:00").unwrap();

    assert_eq!(
        session.take_view(take).unwrap().time,
        "2026-12-04T22:00:00+01:00"
    );
}

#[test]
fn the_night_after_a_shooting_day_keeps_its_own_date_in_every_place() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let take_field = session.add_field("take", "Ende", "time").unwrap();
    let setup_field = session.add_field("new_setup", "Zeit", "time").unwrap();
    let splat = session.add_splat(day).unwrap();

    set(
        &mut session,
        "take",
        take,
        &take_field,
        json!("04.12.2026 01:10"),
    );
    session.set_splat_time(splat, "04.12.2026 01:20").unwrap();
    let made = session
        .open_setup(
            take,
            "12",
            "2",
            &json!({ setup_field.clone(): "04.12.2026 01:30" }),
        )
        .unwrap();

    let view = session.take_view(take).unwrap();
    assert_eq!(
        row(&view.fields, &take_field).value,
        Some(json!("2026-12-04T01:10:00+01:00"))
    );
    assert_eq!(
        session.splat_view(splat).unwrap().time.unwrap(),
        "2026-12-04T01:20:00+01:00"
    );
    let setup = session.take_view(made).unwrap();
    assert_eq!(
        row(&setup.setup_fields, &setup_field).value,
        Some(json!("2026-12-04T01:30:00+01:00"))
    );
}

#[test]
fn a_time_is_read_in_the_offset_of_the_days_first_take() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let field = session.add_field("day", "Ende", "time").unwrap();
    drop(session);

    // The clock now reads another offset (daylight saving, a trip); the day's takes were +01:00.
    let mut later = open_at(dir.path(), "2026-12-03T22:00:00+02:00");
    set(&mut later, "day", day, &field, json!("2026-12-03 21:00"));

    let fields = later.day_fields(day).unwrap();
    assert_eq!(
        row(&fields, &field).value,
        Some(json!("2026-12-03T21:00:00+01:00"))
    );
}

#[test]
fn now_is_the_clock_and_a_splat_time_can_be_set_and_cleared() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    session.set_time(take, "2026-12-03 08:00").unwrap();

    session.set_time(take, "now").unwrap();
    session.set_splat_time(splat, "03.12.2026 20:45").unwrap();

    assert_eq!(session.take_view(take).unwrap().time, NOW);
    assert_eq!(
        session.splat_view(splat).unwrap().time.unwrap(),
        "2026-12-03T20:45:00+01:00"
    );
    session.set_splat_time(splat, "").unwrap();
    assert_eq!(session.splat_view(splat).unwrap().time, None);
}

/// A session whose clock is at 00:35 on the 4th, the night after the shooting day 03.12.
fn night_after(dir: &TempDir) -> (Session, Uuid, Uuid) {
    let (session, day, take) = with_take(dir);
    drop(session);

    (open_at(dir.path(), "2026-12-04T00:35:00+01:00"), day, take)
}

fn default_of<'a>(rows: &'a [crate::vfx::FieldRow], id: &str) -> Option<&'a str> {
    row(rows, id).default_date.as_deref()
}

#[test]
fn a_time_on_the_new_setup_sheet_starts_with_the_date_of_now() {
    let dir = TempDir::new().unwrap();
    let (session, day, take) = with_take(&dir);
    drop(session);
    let mut night = open_at(dir.path(), "2026-12-04T00:35:00+01:00");
    let field = night.add_field("new_setup", "Zeit", "time").unwrap();

    let view = night.new_setup_view(take).unwrap();
    assert_eq!(default_of(&view.fields, &field), Some("2026-12-04"));
    let first = night.first_setup_view(day).unwrap();
    assert_eq!(default_of(&first.fields, &field), Some("2026-12-04"));
    assert_eq!(default_of(&view.fields, "hdri"), None);
}

#[test]
fn a_time_field_of_a_take_starts_with_the_takes_date_and_its_answers_with_the_nights() {
    let dir = TempDir::new().unwrap();
    let (mut night, _, take) = night_after(&dir);
    let take_field = night.add_field("take", "Ende", "time").unwrap();
    let setup_field = night.add_field("new_setup", "Zeit", "time").unwrap();

    let view = night.take_view(take).unwrap();

    // The take is from 03.12. 21:30; the answers of its setup belong to the shooting night.
    assert_eq!(default_of(&view.fields, &take_field), Some("2026-12-03"));
    assert_eq!(
        default_of(&view.setup_fields, &setup_field),
        Some("2026-12-04")
    );
}

#[test]
fn a_time_field_of_a_day_and_the_time_of_a_splat_follow_the_rule() {
    let dir = TempDir::new().unwrap();
    let (mut night, day, _) = night_after(&dir);
    let field = night.add_field("day", "Ende", "time").unwrap();
    let splat = night.add_splat(day).unwrap();
    night.set_splat_time(splat, "").unwrap();

    assert_eq!(
        default_of(&night.day_fields(day).unwrap(), &field),
        Some("2026-12-04")
    );
    assert_eq!(night.splat_view(splat).unwrap().default_date, "2026-12-04");

    night.set_splat_time(splat, "2026-12-03 20:00").unwrap();
    assert_eq!(night.splat_view(splat).unwrap().default_date, "2026-12-03");

    night.edit_day(day, "DT05", "2026-11-20").unwrap();
    night.set_splat_time(splat, "").unwrap();
    assert_eq!(night.splat_view(splat).unwrap().default_date, "2026-11-20");
}

#[test]
fn the_first_take_of_a_day_is_refused_when_the_day_has_takes() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let before = session.sheet().clone();

    let made = session.open_first(day, "13", "1", &json!({}));

    assert!(
        matches!(made, Err(ServiceError::Vfx(VfxError::DayHasTakes))),
        "{made:?}"
    );
    assert_eq!(session.sheet(), &before);
}

#[test]
fn a_new_setup_in_a_new_picture_starts_at_take_1() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    let made = session.open_setup(take, "13a", "7", &json!({})).unwrap();

    let slate = session.take_view(made).unwrap().slate;
    assert_eq!(
        (slate.picture.as_str(), slate.setup.as_str(), slate.take),
        ("13A", "7", 1)
    );
}

#[test]
fn the_setup_proposal_follows_the_typed_picture() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    assert_eq!(session.setup_proposal(day, "12").unwrap(), "5");
    assert_eq!(session.setup_proposal(day, " 12 ").unwrap(), "5");
    assert_eq!(session.setup_proposal(day, "13").unwrap(), "1");
    assert!(session.setup_proposal(Uuid::new_v4(), "12").is_err());
}

/// QA Q3-05: FPS filled in on take 1 afterwards goes into takes 2 and 3, which copied the gap.
#[test]
fn a_value_filled_in_later_goes_into_the_takes_that_copied_the_gap() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    set(&mut session, "take", first, "fps", Json::Null);
    let second = session.next_take(first).unwrap();
    let third = session.next_take(second).unwrap();
    set(&mut session, "take", first, "fps", json!(25));

    assert_eq!(
        session.gap_followers(first, "fps").unwrap(),
        [second, third]
    );
    assert_eq!(
        session.fill_followers(first, "fps").unwrap().takes,
        [second, third]
    );

    let fps = |take| {
        row(&session.take_view(take).unwrap().fields, "fps")
            .value
            .clone()
    };
    assert_eq!(fps(third), Some(json!(25.0)));
    assert!(session.gap_followers(first, "fps").unwrap().is_empty());
}

/// Review of #78: a field cleared again offers nothing to the takes after.
#[test]
fn a_cleared_value_offers_nothing_to_the_takes_after() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    set(&mut session, "take", first, "fps", Json::Null);
    session.next_take(first).unwrap();

    assert!(session.gap_followers(first, "fps").unwrap().is_empty());
}

/// Review of #78: a tick set and taken back on take 1 offers nothing to the takes after.
#[test]
fn an_unticked_box_offers_nothing_to_the_takes_after() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    session.next_take(first).unwrap();

    set(&mut session, "take", first, "tripod", json!(true));
    set(&mut session, "take", first, "tripod", json!(false));

    assert!(session.gap_followers(first, "tripod").unwrap().is_empty());
}

/// QA Q4-06: "Rückgängig" empties the takes the fill reached, but not one changed since.
#[test]
fn a_fill_is_taken_back_where_its_value_still_stands() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    set(&mut session, "take", first, "fps", Json::Null);
    let second = session.next_take(first).unwrap();
    let third = session.next_take(second).unwrap();
    set(&mut session, "take", first, "fps", json!(25));
    let filled = session.fill_followers(first, "fps").unwrap();
    set(&mut session, "take", third, "fps", json!(50));

    session.unfill("fps", &filled).unwrap();

    let fps = |take| {
        row(&session.take_view(take).unwrap().fields, "fps")
            .value
            .clone()
    };
    assert_eq!(fps(first), Some(json!(25.0)));
    assert_eq!(fps(second), None);
    assert_eq!(fps(third), Some(json!(50.0)));
}

/// Review of #155: the typo on the first take was corrected before "Rückgängig".
#[test]
fn a_fill_is_taken_back_after_its_source_was_corrected() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    set(&mut session, "take", first, "fps", Json::Null);
    let second = session.next_take(first).unwrap();
    set(&mut session, "take", first, "fps", json!(2));
    let filled = session.fill_followers(first, "fps").unwrap();
    set(&mut session, "take", first, "fps", json!(25));

    session.unfill("fps", &filled).unwrap();

    let view = session.take_view(second).unwrap();
    assert_eq!(row(&view.fields, "fps").value, None);
}

/// QA Q4-15: "35mm" in a lens name proposes its focal length; a zoom has none.
#[test]
fn a_lens_name_proposes_its_focal_length() {
    let cases = [
        ("35mm", Some(35.0)),
        ("Master Prime 50 mm T1.3", Some(50.0)),
        ("12,5MM", Some(12.5)),
        ("Planar T* 1,4/50mm", Some(50.0)),
        ("24/70 mm", None),
        ("50mm Anamorphic 2x", Some(50.0)),
        ("24-70mm", None),
        ("24 – 70 mm", None),
        ("24mm-70mm", None),
        ("Summicron 35mm", Some(35.0)),
        ("24—70mm", None),
        ("24 bis 70 mm", None),
        ("24 to 70 mm", None),
        ("Cooke S4", None),
        ("0mm", None),
        ("", None),
    ];

    for (name, focal) in cases {
        assert_eq!(crate::vfx::focal_in(name), focal, "{name}");
    }
}

#[test]
fn a_take_names_where_its_values_come_from() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    let same = session.next_take(first).unwrap();
    let other = session.open_setup(same, "14", "1", &json!({})).unwrap();

    assert_eq!(session.take_view(first).unwrap().like, "");
    assert_eq!(session.take_view(same).unwrap().like, "Wie Take 1");
    assert_eq!(session.take_view(other).unwrap().like, "Wie 12/4 T2");
}

#[test]
fn carried_numbers_of_a_new_picture_are_marked_until_typed() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    set(&mut session, "take", first, "iso", json!(800));
    let same = session.next_take(first).unwrap();
    let other = session.open_setup(same, "14", "1", &json!({})).unwrap();

    // Not the first take of a picture: the value is carried but not marked.
    assert!(!row(&session.take_view(same).unwrap().fields, "iso").carried);
    let setup = session.open_setup(other, "14", "2", &json!({})).unwrap();
    assert!(!row(&session.take_view(setup).unwrap().fields, "iso").carried);
    let view = session.take_view(other).unwrap();
    assert_eq!(row(&view.fields, "iso").value, Some(json!(800.0)));
    assert!(row(&view.fields, "iso").carried);
    // Empty values and fields other than numbers are not marked.
    assert!(!row(&view.fields, "kelvin").carried);
    assert!(view
        .fields
        .iter()
        .filter(|f| f.carried)
        .all(|f| f.value.is_some()));

    set(&mut session, "take", other, "iso", json!(400));

    assert!(!row(&session.take_view(other).unwrap().fields, "iso").carried);
}
