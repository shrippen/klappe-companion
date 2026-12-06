//! The filter list and the filter field as the pages get them (LF-48).

use super::*;

/// The id of the filter of this name in the list.
fn filter_of(session: &Session, name: &str) -> Uuid {
    session
        .filter_list()
        .into_iter()
        .find(|f| f.name == name)
        .unwrap()
        .id
}

fn use_of(session: &Session, name: &str, strength: Option<&str>) -> Json {
    json!({"filter": filter_of(session, name).to_string(), "strength": strength})
}

#[test]
fn the_filter_list_has_the_standard_filters_with_their_strengths() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    let list = session.filter_list();

    let names: Vec<_> = list.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["ND", "Black Pro-Mist", "Pol"]);
    assert_eq!(
        list[0].strengths,
        ["0.3", "0.6", "0.9", "1.2", "1.5", "1.8"]
    );
    assert_eq!(list[1].strengths, ["1/8", "1/4", "1/2", "1"]);
    assert!(list[2].strengths.is_empty());
}

#[test]
fn a_filter_patch_changes_the_named_parts_only() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let pol = filter_of(&session, "Pol");

    session
        .patch_filter(pol, &json!({"strengths": ["a", "b"]}))
        .unwrap();
    session.patch_filter(pol, &json!({"name": "Pola"})).unwrap();

    let row = session
        .filter_list()
        .into_iter()
        .find(|f| f.id == pol)
        .unwrap();
    assert_eq!((row.name.as_str(), row.strengths.len()), ("Pola", 2));
}

#[test]
fn a_bad_filter_text_is_refused_with_its_own_message() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let nd = filter_of(&session, "ND");

    let name = session.add_filter("A|B").unwrap_err();
    let part = session
        .patch_filter(nd, &json!({"strengths": ["0.3", "1=2"]}))
        .unwrap_err();
    let wrong = session
        .patch_filter(nd, &json!({"strengths": "0.3"}))
        .unwrap_err();
    let unknown = session
        .patch_filter(nd, &json!({"colour": "red"}))
        .unwrap_err();

    assert_eq!(name.key(), "ui.error.filter");
    assert_eq!(part.key(), "ui.error.filter");
    assert_eq!(wrong.key(), "ui.error.input");
    assert_eq!(unknown.key(), "ui.error.input");
    assert_eq!(session.filter_list()[0].strengths.len(), 6);
    assert_eq!(session.filter_list().len(), 3);
}

#[test]
fn a_take_view_offers_the_filters_and_shows_the_chosen_ones_with_names() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, first) = with_take(&dir);
    let value = json!([
        use_of(&session, "ND", Some("0.6")),
        use_of(&session, "Pol", None)
    ]);
    set(&mut session, "take", first, "filter", value);
    let second = session.next_take(first).unwrap();
    let value = json!([
        use_of(&session, "ND", Some("0.9")),
        use_of(&session, "Pol", None)
    ]);
    set(&mut session, "take", second, "filter", value);

    let view = session.take_view(second).unwrap();

    let row = view.fields.iter().find(|f| f.id == "filter").unwrap();
    assert_eq!(row.kind.name, "filter");
    assert_eq!(row.kind.text, "Filter");
    assert_eq!(row.kind.filters.len(), 3);
    assert_eq!(row.kind.filters[2].name, "Pol");
    assert_eq!(row.kind.filters[0].strengths.len(), 6);
    assert_eq!(row.value.as_ref().unwrap()[0]["name"], json!("ND"));
    assert_eq!(row.value.as_ref().unwrap()[0]["strength"], json!("0.9"));
    assert_eq!(row.value.as_ref().unwrap()[1]["strength"], Json::Null);
    assert!(row.changed);
}

#[test]
fn no_filters_shows_as_an_empty_list_and_not_recorded_as_none() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let shown = |s: &Session| {
        let view = s.take_view(take).unwrap();

        view.fields
            .into_iter()
            .find(|f| f.id == "filter")
            .unwrap()
            .value
    };

    assert_eq!(shown(&session), None);
    set(&mut session, "take", take, "filter", json!([]));
    assert_eq!(shown(&session), Some(json!([])));
}

#[test]
fn a_deleted_filter_leaves_the_list_but_not_the_values() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let value = json!([use_of(&session, "ND", Some("0.6"))]);
    set(&mut session, "take", take, "filter", value);
    let nd = filter_of(&session, "ND");

    session.delete("filter", nd).unwrap();

    assert!(session.filter_list().iter().all(|f| f.id != nd));
    let view = session.take_view(take).unwrap();
    let row = view.fields.iter().find(|f| f.id == "filter").unwrap();
    assert_eq!(row.kind.filters.len(), 2);
    assert_eq!(row.value.as_ref().unwrap()[0]["name"], json!("ND"));
    assert_eq!(row.value.as_ref().unwrap()[0]["strength"], json!("0.6"));
}

#[test]
fn the_filter_list_and_values_are_saved_at_once() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let streak = session.add_filter("Streak").unwrap();
    session
        .patch_filter(streak, &json!({"strengths": ["1"]}))
        .unwrap();
    let value = json!([use_of(&session, "Streak", Some("1"))]);
    set(&mut session, "take", take, "filter", value);
    drop(session);

    let again = open_at(dir.path(), NOW);

    assert_eq!(filter_of(&again, "Streak"), streak);
    assert_eq!(again.filter_list().len(), 4);
    assert!(again
        .sheet()
        .take(take)
        .unwrap()
        .values
        .contains_key(&klappe_datenblatt::FieldId::new("filter")));
}

#[test]
fn a_user_field_can_be_of_the_kind_filter() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);

    let kind = "filter";
    let id = session.add_field("take", "Vorsatz", kind).unwrap();

    assert_eq!(session.field_view(&id).unwrap().kind.name, "filter");
}

/// Review of #86: the list of takes names a filter's strength and "no filters", as the take
/// page does.
#[test]
fn a_take_row_shows_the_filters_with_strengths() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, first) = with_take(&dir);
    let value = json!([use_of(&session, "ND", Some("0.6"))]);
    set(&mut session, "take", first, "filter", value);
    let second = session.next_take(first).unwrap();
    let value = json!([
        use_of(&session, "ND", Some("0.9")),
        use_of(&session, "Pol", None)
    ]);
    set(&mut session, "take", second, "filter", value);
    let third = session.next_take(second).unwrap();
    set(&mut session, "take", third, "filter", json!([]));

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[1].changes, "Filter ND 0.9, Pol");
    assert_eq!(rows[2].changes, "Filter Keine Filter");
}

/// AUDIT.md 7: the take page shows each filter as the session names it, as the list does.
#[test]
fn a_filter_of_the_take_page_carries_its_text() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    let value = json!([
        use_of(&session, "ND", Some("0.9")),
        use_of(&session, "Pol", None)
    ]);
    set(&mut session, "take", take, "filter", value);

    let view = session.take_view(take).unwrap();
    let row = view.fields.iter().find(|f| f.id == "filter").unwrap();
    let value = row.value.as_ref().unwrap();

    assert_eq!(value[0]["text"], json!("ND 0.9"));
    assert_eq!(value[1]["text"], json!("Pol"));
}

#[test]
fn a_setup_row_with_a_filter_value_names_the_filter() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    let field = session.add_field("new_setup", "Vorsatz", "filter").unwrap();
    let value = json!([use_of(&session, "ND", Some("0.6"))]);

    let row = session.setup_row(day, &field, &value).unwrap();

    let first = &row.value.unwrap()[0];
    assert_eq!(first["name"], json!("ND"));
    assert_eq!(first["strength"], json!("0.6"));
    assert_eq!(first["text"], json!("ND 0.6"));
}
