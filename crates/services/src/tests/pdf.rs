//! The day's PDF (LF-62): its tables and its place in the ZIP.

use super::*;
use crate::vfx::FieldEdit;

const PDF_MAGIC: &[u8] = b"%PDF";
const PDF_NAME: &str = "datenblatt.pdf";

fn contains(haystack: &[u8], needle: &[u8]) -> bool {
    haystack.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn the_zip_holds_the_pdf() {
    let dir = TempDir::new().unwrap();
    let (session, day, _) = with_take(&dir);

    let zip = std::fs::read(session.export_day(day).unwrap().path).unwrap();

    assert!(contains(&zip, PDF_NAME.as_bytes()));
    assert!(contains(&zip, PDF_MAGIC));
}

#[test]
fn the_takes_have_a_column_per_enabled_field() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    session.add_field("take", "Regen", "text").unwrap();
    session
        .edit_field(
            "iso",
            FieldEdit {
                enabled: Some(false),
                ..FieldEdit::default()
            },
        )
        .unwrap();

    let tables = session.day_tables(day).unwrap();
    let takes = &tables[0];

    assert_eq!(tables.len(), 1);
    assert!(takes.head.iter().any(|h| h == "Regen"));
    assert!(!takes.head.iter().any(|h| h == "ISO"));
    assert!(takes.head.iter().any(|h| h == "Blende"));
    assert_eq!(takes.rows.len(), 1);
    assert_eq!(takes.rows[0].len(), takes.head.len());
    assert_eq!(
        takes.rows[0][0],
        session.take_view(take).unwrap().slate.label
    );
}

#[test]
fn the_splats_follow_the_takes() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, _) = with_take(&dir);
    session.add_splat(day).unwrap();

    let tables = session.day_tables(day).unwrap();
    let splats = &tables[1];

    assert_eq!(tables.len(), 2);
    assert_eq!(splats.rows.len(), 1);
    assert_eq!(splats.rows[0][0], "S1");
    assert_eq!(splats.rows[0].len(), splats.head.len());
}

#[test]
fn an_unknown_day_has_no_pdf() {
    let dir = TempDir::new().unwrap();
    let (session, _, _) = with_take(&dir);

    assert!(session.export_day(Uuid::new_v4()).is_err());
}

#[test]
fn a_hidden_field_is_empty_like_in_take_yaml() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    set(&mut session, "take", take, "tripod", json!(true));
    set(&mut session, "take", take, "height", json!(120));
    set(&mut session, "take", take, "tripod", json!(false));

    let tables = session.day_tables(day).unwrap();
    let takes = &tables[0];
    let column = takes.head.iter().position(|h| h.starts_with("Kamerahöhe"));

    assert_eq!(takes.rows[0][column.unwrap()], "");
}

/// The cell of a take's field in the takes' table.
fn cell(session: &Session, day: Uuid, head: &str) -> String {
    let tables = session.day_tables(day).unwrap();
    let column = tables[0].head.iter().position(|h| h == head).unwrap();

    tables[0].rows[0][column].clone()
}

#[test]
fn infinity_is_a_word_in_the_pdf() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    set(&mut session, "take", take, "focus_start", json!("inf"));
    set(&mut session, "take", take, "focus_end", json!(3));
    let start = session.text("ui.focus.infinite").to_string();

    let from = cell(&session, day, "Fokus Start");
    let to = cell(&session, day, "Fokus Ende");

    assert_eq!(from, start);
    assert!(!from.contains('∞'));
    assert!(to.contains('3'), "{to}");
    assert!(!to.contains(&start), "{to}");
}

#[test]
fn infinity_as_the_second_half_is_a_word_too() {
    let dir = TempDir::new().unwrap();
    let (mut session, day, take) = with_take(&dir);
    set(&mut session, "take", take, "focus_start", json!(2.4));
    set(&mut session, "take", take, "focus_end", json!("inf"));

    let to = cell(&session, day, "Fokus Ende");

    assert_eq!(to, session.text("ui.focus.infinite"));
}
