//! The finished texts beside the names: no page builds a catalogue key.

use klappe_datenblatt::TrashKind;

use super::*;

#[test]
fn a_trash_entry_carries_the_text_of_its_kind() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    session.delete(EntityKind::Take, take).unwrap();

    assert_eq!(session.trash_view().items[0].kind_text, "Take");
    assert_eq!(session.trash_kind_text(TrashKind::Lens), "Objektiv");
}

#[test]
fn an_open_item_carries_the_text_of_its_kind() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    let items = session.open_view(day).unwrap().items;

    assert!(items
        .iter()
        .any(|i| i.kind == EntityKind::Take && i.kind_text == "Take"));
}

#[test]
fn the_template_lists_its_levels_with_their_texts() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    let levels = session.template_view(Level::Take).levels;

    let seen: Vec<_> = levels
        .iter()
        .map(|l| (l.value.as_str(), l.text.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            ("day", "Drehtag"),
            ("take", "Take"),
            ("new_setup", "Neue Einstellung"),
            ("splat", "Splat")
        ]
    );
}

#[test]
fn the_settings_list_the_languages_by_their_own_names() {
    let dir = TempDir::new().unwrap();
    let session = open(&dir);

    let seen: Vec<_> = session
        .settings_view()
        .languages
        .into_iter()
        .map(|l| (l.value, l.text))
        .collect();

    assert_eq!(
        seen,
        [
            ("de".to_string(), "Deutsch".to_string()),
            ("en".to_string(), "English".to_string())
        ]
    );
}

#[test]
fn a_distance_and_its_kind_carry_the_text_of_the_unit() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    set(
        &mut session,
        EntityKind::Take,
        take,
        "focus_start",
        json!(2.4),
    );

    let view = session.take_view(take).unwrap();
    let start = view.fields.iter().find(|f| f.id == "focus_start").unwrap();

    assert_eq!(start.kind.unit_text.as_deref(), Some("m"));
    assert_eq!(start.value.as_ref().unwrap()["unit_text"], json!("m"));
}
