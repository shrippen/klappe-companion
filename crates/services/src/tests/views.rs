//! What the pages get.

use std::time::Instant;

use super::*;
use crate::vfx::{FieldEdit, Group, Kind};

/// A take with the 6.1 values; a second take of the same setup after it.
fn filled(dir: &TempDir) -> (Session, Uuid, Uuid, Uuid) {
    let (mut session, day, first) = with_take(dir);
    let lens = session.make_lens("SIRUI 75 mm 1,33x", &json!({})).unwrap();
    for (field, value) in [
        ("iso", json!(800)),
        ("kelvin", json!(3200)),
        ("fps", json!(25)),
        ("shutter", json!("180°")),
        ("lens", json!(lens.to_string())),
        ("aperture", json!(2.8)),
        ("ring", json!("band")),
    ] {
        set(&mut session, "take", first, field, value);
    }
    let second = session.next_take(first).unwrap();

    (session, day, first, second)
}

fn row<'a>(rows: &'a [crate::vfx::FieldRow], id: &str) -> &'a crate::vfx::FieldRow {
    rows.iter().find(|r| r.id == id).unwrap()
}

#[test]
fn the_times_of_a_take_come_as_texts_with_the_date_when_not_today() {
    let dir = TempDir::new().unwrap();
    let (session, day, take) = with_take(&dir);
    let today = session.take_view(take).unwrap();
    assert_eq!(today.time_text, "21:30");
    drop(session);

    let again = open_at(dir.path(), "2026-12-04T09:00:00+01:00");

    assert_eq!(again.take_view(take).unwrap().time_text, "3.12. 21:30");
    assert_eq!(
        again.day_view(day).unwrap().takes[0].time_text,
        "3.12. 21:30"
    );
}

#[test]
fn a_take_view_lists_the_visible_fields_with_texts_and_flags() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first, second) = filled(&dir);
    set(&mut session, "take", second, "aperture", json!(4));

    let view = session.take_view(second).unwrap();

    let ids: Vec<_> = view.fields.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "iso",
            "kelvin",
            "fps",
            "shutter",
            "lens",
            "aperture",
            "filter",
            "tripod",
            "osmo",
            "focus_start",
            "ring",
            "pattern"
        ]
    );
    assert_eq!(view.previous, Some(first));
    assert_eq!(view.slate.take, 2);
    let aperture = row(&view.fields, "aperture");
    assert_eq!(
        (aperture.label.as_str(), aperture.changed, aperture.gap),
        ("Blende", true, false)
    );
    assert_eq!(aperture.value, Some(json!(4.0)));
    assert!(!row(&view.fields, "iso").changed);
    // Empty and required: a gap; empty and not required: none.
    assert!(!row(&view.fields, "iso").gap);
    assert!(!row(&view.fields, "tripod").gap);
    let kelvin = row(&view.fields, "kelvin");
    assert_eq!(kelvin.kind.unit.as_deref(), Some("K"));
    assert!(kelvin.required);
    let ring = row(&view.fields, "ring");
    let options: Vec<_> = ring
        .kind
        .options
        .iter()
        .map(|o| (o.value.as_str(), o.text.as_str()))
        .collect();
    assert_eq!(options, [("band", "Band"), ("graviert", "Gravur")]);
    let lens = row(&view.fields, "lens");
    assert_eq!(lens.kind.lenses.len(), 1);
    assert_eq!(lens.kind.lenses[0].name, "SIRUI 75 mm 1,33x");
    assert!(!view.incomplete);
}

#[test]
fn a_field_view_says_where_a_field_goes_and_what_it_takes() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, second) = filled(&dir);
    session.add_field("take", "Ende", "time").unwrap();
    session.add_field("take", "Regen", "yes_no").unwrap();
    let view = session.take_view(second).unwrap();

    // (field, group, whole row, takes suggestions)
    let expected = [
        ("tripod", Group::Checks, false, false),
        ("lens", Group::Lens, true, false),
        ("filter", Group::Lens, true, false),
        ("ring", Group::Choices, true, false),
        ("iso", Group::Numbers, false, true),
        ("focus_start", Group::Numbers, false, false),
        ("shutter", Group::Texts, false, true),
    ];
    for (id, group, whole_row, suggests) in expected {
        let kind = &row(&view.fields, id).kind;
        assert_eq!(kind.group, group, "{id}");
        assert_eq!(kind.whole_row, whole_row, "{id}");
        assert_eq!(kind.takes_suggestions, suggests, "{id}");
    }

    // The two added last: time, then yes/no.
    let added = &view.fields[view.fields.len() - 2..];
    let time = &added[0].kind;
    assert_eq!(
        (time.group, time.whole_row, time.takes_suggestions),
        (Group::Texts, true, false)
    );
    let yes_no = &added[1].kind;
    assert_eq!(
        (yes_no.group, yes_no.whole_row, yes_no.takes_suggestions),
        (Group::Checks, true, false)
    );
    assert!(row(&view.fields, "iso").kind.takes_unit);
    assert!(row(&view.fields, "ring").kind.takes_choices);
    assert!(!row(&view.fields, "ring").kind.takes_unit);
}

#[test]
fn a_take_view_shows_gaps_the_height_with_the_tripod_and_the_setup_answers() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first, _) = filled(&dir);
    set(&mut session, "take", first, "iso", serde_json::Value::Null);
    assert!(session
        .take_view(first)
        .unwrap()
        .fields
        .iter()
        .all(|f| f.id != "height"));

    set(&mut session, "take", first, "tripod", json!(true));

    let view = session.take_view(first).unwrap();
    assert!(row(&view.fields, "iso").gap);
    assert!(row(&view.fields, "height").gap);
    assert_eq!(row(&view.fields, "height").kind.unit.as_deref(), Some("cm"));
    assert!(view.incomplete);
    assert_eq!(view.setup_fields.len(), 1);
    assert_eq!(view.setup_fields[0].label, "HDRI mitgenommen?");
    assert_eq!(view.setup_fields[0].kind.name, "yes_no");
}

#[test]
fn the_warnings_come_as_texts() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first, second) = filled(&dir);
    let splat = session.add_splat(day).unwrap();
    session
        .set_splat_time(splat, "2026-12-03T18:00:00+01:00")
        .unwrap();
    session
        .set_time(first, "2026-12-03T20:30:00+01:00")
        .unwrap();
    session.open_setup(second, "12", "4", &json!({})).unwrap();

    let view = session.take_view(first).unwrap();

    assert_eq!(view.warnings.len(), 3, "{:?}", view.warnings);
    assert!(view.warnings.iter().any(|w| w.contains("Tag/Nacht")));
    assert!(view.warnings.iter().any(|w| w.contains("doppelt")));
}

#[test]
fn the_new_setup_view_proposes_the_next_number_and_offers_the_lens() {
    let dir = TempDir::new().unwrap();
    let (session, _, _, second) = filled(&dir);

    let view = session.new_setup_view(second).unwrap();

    assert_eq!(view.proposed, "5");
    assert_eq!(view.fields.len(), 1);
    assert_eq!(view.fields[0].id, "hdri");
    let lens = view.lens.unwrap();
    assert_eq!(lens.id, "lens");
    assert!(lens.value.is_some());
}

#[test]
fn the_day_view_has_rows_and_counts() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first, second) = filled(&dir);
    let splat = session.add_splat(day).unwrap();
    session.set_splat_room(splat, "Salon").unwrap();
    // Take 2 lacks nothing; make it incomplete.
    set(&mut session, "take", second, "fps", serde_json::Value::Null);

    let view = session.day_view(day).unwrap();

    assert_eq!(
        (view.take_count, view.splats.len(), view.open_count),
        (2, 1, 2)
    );
    assert_eq!(view.takes[0].id, first);
    assert!(!view.takes[0].incomplete && view.takes[1].incomplete);
    assert_eq!(view.splats[0].label, "S1");
    assert!(view.splats[0].incomplete);
    assert_eq!(session.day_list().len(), 1);
}

#[test]
fn the_open_view_names_what_is_missing() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _, second) = filled(&dir);
    set(&mut session, "take", second, "fps", serde_json::Value::Null);
    session.add_splat(day).unwrap();

    let view = session.open_view(day).unwrap();

    assert_eq!(view.items.len(), 2);
    assert_eq!(view.items[0].id, second);
    assert_eq!(
        (
            view.items[0].place.as_str(),
            view.items[0].missing.as_slice()
        ),
        ("12/4 T2", ["FPS".to_string()].as_slice())
    );
    assert_eq!(view.items[1].place, "S1");
    assert_eq!(view.items[1].missing.len(), 6);
    assert_eq!(view.items[1].missing[0], "Kalibriermuster liegt im Raum");
}

#[test]
fn the_open_view_warns_of_a_double_slate_apart_from_the_gaps() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first, second) = filled(&dir);
    session.open_setup(second, "12", "4", &json!({})).unwrap();

    let view = session.open_view(day).unwrap();

    let item = view.items.iter().find(|i| i.id == first).unwrap();
    assert!(
        item.missing.iter().all(|m| !m.contains("doppelt")),
        "{:?}",
        item.missing
    );
    assert!(
        item.warnings.iter().any(|w| w.contains("doppelt")),
        "{:?}",
        item.warnings
    );
}

#[test]
fn the_splat_view_shows_the_reminders() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let splat = session.add_splat(day).unwrap();
    set(&mut session, "splat", splat, "splat_osmo", json!(true));

    let view = session.splat_view(splat).unwrap();

    assert_eq!(view.fields.len(), 6);
    assert!(view.fields.iter().all(|f| f.kind.name == "check"));
    assert!(!row(&view.fields, "splat_osmo").gap && row(&view.fields, "splat_nikon").gap);
    assert!(view.incomplete);
}

#[test]
fn the_template_and_field_views_name_everything() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let field = session.add_field("take", "Filter", "text").unwrap();
    session
        .edit_field(
            "iso",
            FieldEdit {
                enabled: Some(false),
                ..FieldEdit::default()
            },
        )
        .unwrap();

    let view = session.template_view("take").unwrap();

    assert_eq!(view.title, "Take");
    assert_eq!(view.fields.len(), 14 + 18 + 1);
    let iso = view.fields.iter().find(|f| f.id == "iso").unwrap();
    assert!(!iso.enabled && !iso.user);
    let last = view.fields.last().unwrap();
    assert_eq!(
        (last.id.as_str(), last.label.as_str(), last.user),
        (field.as_str(), "Filter", true)
    );

    let detail = session.field_view("height").unwrap();
    assert_eq!(detail.label, "Kamerahöhe Objektivmitte");
    assert_eq!(detail.condition.as_deref(), Some("tripod"));
    assert_eq!(detail.export_key, "kamera.hoehe_cm");
    assert!(detail
        .condition_choices
        .iter()
        .any(|c| c.value == "osmo" && c.text == "Osmo lief"));
    assert!(detail.condition_choices.iter().all(|c| c.value != "height"));
    assert_eq!(detail.kinds.len(), Kind::ALL.len() - 1, "no distance");
    assert!(detail.kinds.iter().all(|k| k.value != "distance"));
    assert_eq!(
        (
            detail.kinds[0].value.as_str(),
            detail.kinds[0].text.as_str()
        ),
        ("check", "Haken")
    );
    assert!(session.field_view("nope").is_err());
}

#[test]
fn the_lens_list_has_the_optics_text() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let lens = session.make_lens("SIRUI", &json!({})).unwrap();
    let edit = crate::vfx::LensEdit {
        optics: Some(crate::vfx::Optics::Anamorphic133),
        ..Default::default()
    };
    session.edit_lens(lens, edit).unwrap();

    let list = session.lens_list();

    assert_eq!(
        (list[0].optics.as_str(), list[0].optics_text.as_str()),
        ("anamorphic133", "Anamorph 1,33x")
    );
}

#[test]
fn the_day_fields_view_shows_enabled_day_fields_only() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    assert!(session.day_fields(day).unwrap().is_empty());

    session
        .edit_field(
            "after_backup",
            FieldEdit {
                enabled: Some(true),
                required: Some(true),
                ..FieldEdit::default()
            },
        )
        .unwrap();

    let rows = session.day_fields(day).unwrap();
    assert_eq!(rows.len(), 1);
    assert!(rows[0].gap);
    assert!(session.day_view(day).unwrap().incomplete);
}

/// NF-08: a take view of a big day is cheap. Release builds are 10x faster than the
/// bound, which is generous so a debug build passes and a slip to O(n²) does not.
#[test]
fn a_take_view_of_a_sheet_with_300_takes_is_cheap() {
    const DEBUG_BOUND_MS: u128 = 50;
    let dir = TempDir::new().unwrap();
    let (mut session, _, mut take) = with_take(&dir);
    let mut n = 0;
    while session.sheet().takes.len() < 300 {
        n += 1;
        take = session.next_take(take).unwrap();
        if n % 30 == 0 {
            take = session
                .open_setup(take, "12", &n.to_string(), &json!({}))
                .unwrap();
        }
    }
    assert_eq!(session.sheet().takes.len(), 300);

    let start = Instant::now();
    let view = session.take_view(take).unwrap();
    let ms = start.elapsed().as_millis();

    assert!(!view.fields.is_empty());
    assert!(ms < DEBUG_BOUND_MS, "take_view took {ms} ms");
}

/// Q1-05: the list of a day shows each take's changes; a day of 300 takes stays quick.
#[test]
fn a_day_of_300_takes_lists_quickly() {
    const DEBUG_BOUND_MS: u128 = 300;
    let dir = TempDir::new().unwrap();
    let (mut session, day, mut take) = with_take(&dir);
    while session.sheet().takes.len() < 300 {
        take = session.next_take(take).unwrap();
    }

    let start = Instant::now();
    let view = session.day_view(day).unwrap();
    let ms = start.elapsed().as_millis();

    assert_eq!(view.takes.len(), 300);
    assert!(ms < DEBUG_BOUND_MS, "day_view took {ms} ms");
}

#[test]
fn focus_is_one_row_and_numbers_come_with_chips_in_the_language() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, second) = filled(&dir);
    set(&mut session, "take", second, "shutter", json!("172,8"));

    let view = session.take_view(second).unwrap();

    let focus = row(&view.fields, "focus_start");
    assert_eq!(
        focus.pair.as_ref().map(|p| p.id.as_str()),
        Some("focus_end")
    );
    let aperture = row(&view.fields, "aperture");
    assert!(aperture.kind.unit_first);
    assert_eq!(aperture.kind.unit.as_deref(), Some("f/"));
    assert_eq!(aperture.suggestions[0].value, json!(1.4));
    assert_eq!(aperture.suggestions[0].text, "1,4");
    assert_eq!(
        row(&view.fields, "shutter").shown.as_deref(),
        Some("172,8°")
    );

    session.set_prefs("dark", "en").unwrap();
    let view = session.take_view(second).unwrap();
    assert_eq!(row(&view.fields, "aperture").suggestions[0].text, "1.4");
    assert_eq!(
        row(&view.fields, "shutter").shown.as_deref(),
        Some("172.8°")
    );
}

#[test]
fn a_slate_is_stored_in_capitals_and_without_leading_zero() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);

    session.set_slate(take, "12a", "04", 2).unwrap();

    let view = session.take_view(take).unwrap();
    assert_eq!(
        (view.slate.picture.as_str(), view.slate.setup.as_str()),
        ("12A", "4")
    );
    // The take list and the start page's tab show the label as it is.
    let rows = session.day_view(day).unwrap().takes;
    assert_eq!(rows[0].slate.label, "12A/4 T2");
    assert!(session.set_slate(take, "12", "4A", 2).is_err());
}

#[test]
fn a_twin_splat_number_is_warned_on_the_splat() {
    let (dir_a, dir_b) = (TempDir::new().unwrap(), TempDir::new().unwrap());
    let (mut a, mut b) = (open(&dir_a), open_bare(dir_b.path(), NOW));
    let day = a.add_day("DT05").unwrap().id();
    super::transfer::hand_over(&a, &dir_a, &dir_b, "first.json");
    b.import("first.json", "merge").unwrap();
    let splat_a = a.add_splat(day).unwrap();
    let splat_b = b.add_splat(day).unwrap();
    super::transfer::hand_over(&b, &dir_b, &dir_a, "from-b.json");
    a.import("from-b.json", "merge").unwrap();

    for splat in [splat_a, splat_b] {
        let view = a.splat_view(splat).unwrap();

        assert_eq!(view.warnings.len(), 1, "{:?}", view.warnings);
        assert!(view.warnings[0].contains("doppelt"));
    }
}

#[test]
fn a_field_moves_and_the_view_names_the_edges() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _) = with_take(&dir);
    let take_ids = |s: &Session| -> Vec<String> {
        let view = s.template_view("take").unwrap();

        view.fields.into_iter().map(|f| f.id).collect()
    };
    let before = take_ids(&session);

    assert!(session.field_view(&before[0]).unwrap().first);
    assert!(session.field_view(before.last().unwrap()).unwrap().last);
    assert!(!session.field_view(&before[1]).unwrap().first);

    session.move_field(&before[1], "up").unwrap();
    let after = take_ids(&session);

    assert_eq!(after[..2], [before[1].clone(), before[0].clone()]);
    assert!(session.field_view(&before[1]).unwrap().first);
    assert!(session.move_field("nope", "up").is_err());
}

/// Numbers the pages show (input fields, the lens list) are written by the session (NF-07).
#[test]
fn number_text() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    assert_eq!(session.number_text(2.8), "2,8");
    assert_eq!(session.number_text(35.0), "35");
    assert_eq!(session.number_text(-0.5), "-0,5");

    session.set_prefs("dark", "en").unwrap();
    assert_eq!(session.number_text(2.8), "2.8");
    assert_eq!(session.number_text(35.0), "35");
}

/// The slate's form comes from the catalogue of the language (owner, 03.12.2026), in every
/// place that names a take: its view, the open points and the trash.
#[test]
fn a_slate_is_written_in_the_form_of_the_language() {
    for lang in ["de", "en"] {
        let dir = TempDir::new().unwrap();
        let (mut session, day, take) = with_take(&dir);
        session.set_prefs("dark", lang).unwrap();
        assert_eq!(session.text(crate::vfx::SLATE_KEY), "%1/%2 T%3", "{lang}");
        assert_eq!(session.take_view(take).unwrap().slate.label, "12/4 T1");

        // Another form in the catalogue: every place follows it.
        let form = format!("{lang} %3 of %1-%2");
        session.put_text(crate::vfx::SLATE_KEY, &form);
        let shown = format!("{lang} 1 of 12-4");

        assert_eq!(session.take_view(take).unwrap().slate.label, shown);
        let open = session.open_view(day).unwrap();
        let place = open
            .items
            .iter()
            .find(|i| i.id == take)
            .map(|i| i.place.clone());
        assert_eq!(place, Some(shown.clone()));

        session.delete("take", take).unwrap();
        assert_eq!(session.trash_view().items[0].label, shown);
    }
}

#[test]
fn a_take_view_names_the_next_and_the_last_take_of_the_day() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first, second) = filled(&dir);
    let third = session.next_take(second).unwrap();

    let view = session.take_view(first).unwrap();
    assert_eq!(
        (view.previous, view.next, view.last),
        (None, Some(second), Some(third))
    );

    let view = session.take_view(second).unwrap();
    assert_eq!(
        (view.previous, view.next, view.last),
        (Some(first), Some(third), Some(third))
    );

    let view = session.take_view(third).unwrap();
    assert_eq!(
        (view.previous, view.next, view.last),
        (Some(second), None, None)
    );
}

#[test]
fn browsing_crosses_from_one_setup_to_the_next() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, second) = filled(&dir);
    let other = session.open_setup(second, "12", "5", &json!({})).unwrap();

    let view = session.take_view(other).unwrap();

    assert_eq!((view.previous, view.next), (Some(second), None));
    assert_eq!(session.take_view(second).unwrap().next, Some(other));
}

#[test]
fn a_template_row_names_the_check_it_waits_for() {
    let dir = TempDir::new().unwrap();
    let (session, _, _) = with_take(&dir);

    let view = session.template_view("take").unwrap();

    let row = |id: &str| view.fields.iter().find(|f| f.id == id).unwrap();
    assert_eq!(row("height").shown_with, "nur mit Stativ");
    assert_eq!(row("tripod").shown_with, "");
}

#[test]
fn a_take_row_names_what_changed_against_the_previous_take() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first, second) = filled(&dir);
    set(&mut session, "take", second, "aperture", json!(4));
    set(&mut session, "take", second, "focus_start", json!(3));
    set(&mut session, "take", second, "iso", serde_json::Value::Null);

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[0].id, first);
    assert_eq!(rows[0].changes, "", "the first take has nothing before it");
    assert_eq!(rows[1].changes, "ISO – · Blende f/4 · Fokus von 3 m");
}

#[test]
fn a_take_row_without_a_change_has_no_text() {
    let dir = TempDir::new().unwrap();
    let (session, day, _, _) = filled(&dir);

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[1].changes, "");
}

#[test]
fn the_changes_of_a_take_row_follow_the_language() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _, second) = filled(&dir);
    set(&mut session, "take", second, "aperture", json!(2.5));
    set(&mut session, "take", second, "shutter", json!("90°"));

    assert!(session.day_view(day).unwrap().takes[1]
        .changes
        .contains("2,5"));
    session.set_prefs("dark", "en").unwrap();

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[1].changes, "Shutter 90° · Aperture f/2.5");
}

/// Review of #86: a field the take page hides is not named in the list either.
#[test]
fn a_take_row_leaves_out_what_the_take_page_hides() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first, second) = filled(&dir);
    set(&mut session, "take", first, "tripod", json!(true));
    set(&mut session, "take", first, "height", json!(200));
    set(&mut session, "take", second, "tripod", json!(true));
    set(&mut session, "take", second, "height", json!(150));
    set(&mut session, "take", second, "tripod", json!(false));

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[1].changes, "Stativ Nein");
}

/// Review of #86: an unset check box reads "Nein" in the list, as the take page shows it (○).
#[test]
fn an_unset_check_box_reads_no_in_the_list() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first, second) = filled(&dir);
    set(&mut session, "take", first, "tripod", json!(true));
    set(
        &mut session,
        "take",
        second,
        "tripod",
        serde_json::Value::Null,
    );

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[1].changes, "Stativ Nein");
}

#[test]
fn the_take_view_counts_a_changed_pair_once() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, second) = filled(&dir);
    set(&mut session, "take", second, "aperture", json!(4));
    set(&mut session, "take", second, "focus_start", json!(3));
    set(&mut session, "take", second, "focus_end", json!(5));

    assert_eq!(session.take_view(second).unwrap().changed_count, 2);
}

/// AUDIT.md 7: the take page shows a time as the session writes it, "21:30", empty without one.
#[test]
fn a_time_field_of_the_take_page_carries_its_clock() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, _, second) = filled(&dir);
    let id = session.add_field("take", "Ende", "time").unwrap();
    let shown = |s: &Session| {
        let view = s.take_view(second).unwrap();

        row(&view.fields, &id).shown.clone()
    };

    assert_eq!(shown(&session), None);
    set(
        &mut session,
        "take",
        second,
        &id,
        json!("2026-12-03T21:30:00+01:00"),
    );
    assert_eq!(shown(&session), Some("21:30".to_string()));
}

#[test]
fn a_setup_row_with_now_holds_the_stamp_and_shows_its_clock() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let field = session.add_field("new_setup", "Zeit", "time").unwrap();

    let row = session.setup_row(day, &field, &json!("now")).unwrap();

    assert_eq!(row.value, Some(json!("2026-12-03T21:30:00+01:00")));
    assert_eq!(row.shown.as_deref(), Some("21:30"));
}
