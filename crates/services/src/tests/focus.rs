//! Focus as a distance (LF-14, LF-18): old focus text read up on open, unreadable text kept
//! and shown, a page's number in the right unit.

use klappe_datenblatt::{Distance, FieldId, Reach, Unit, Value};
use serde_norway::Value as Yaml;

use super::*;
use crate::vfx::Saved;

/// The focus fields of a project document as schema 6 wrote them: text, typed on a take.
fn as_schema_6(dir: &TempDir, take: Uuid, start: &str, end: &str) {
    let file = project_file(dir);
    let mut doc: Yaml = serde_norway::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
    doc["schema"] = 6.into();
    let text_kind: Yaml = serde_norway::from_str("{type: text}").unwrap();
    for field in doc["template"]["fields"].as_sequence_mut().unwrap() {
        if ["focus_start", "focus_end"].contains(&field["id"].as_str().unwrap()) {
            field["kind"] = text_kind.clone();
        }
    }
    let takes = doc["takes"].as_sequence_mut().unwrap();
    let held = takes
        .iter_mut()
        .find(|t| t["id"].as_str() == Some(&take.to_string()))
        .unwrap();
    // Typed when the take was made: its mark, as stored.
    let at = held["slate"]["at"].clone();
    for (field, text) in [("focus_start", start), ("focus_end", end)] {
        let mut reg: Yaml =
            serde_norway::from_str(&format!("{{v: {{type: text, value: \"{text}\"}}}}")).unwrap();
        reg["at"] = at.clone();
        held["values"][field] = reg;
    }

    std::fs::write(&file, serde_norway::to_string(&doc).unwrap()).unwrap();
}

fn held(session: &Session, take: Uuid, field: &str) -> Option<Value> {
    let take = session.sheet().takes.iter().find(|t| t.id == take).unwrap();
    take.values.get(&FieldId::new(field)).cloned()
}

fn metres(n: f64) -> Value {
    Value::Distance(Distance {
        reach: Reach::Finite(n),
        unit: Unit::M,
    })
}

#[test]
fn old_focus_is_read_up_on_open_and_unreadable_text_stays() {
    let dir = TempDir::new().unwrap();
    let (first, _, take) = with_take(&dir);
    drop(first);
    as_schema_6(&dir, take, "2,4 m", "Wand");

    let session = open(&dir);

    assert_eq!(held(&session, take, "focus_start"), Some(metres(2.4)));
    assert_eq!(
        held(&session, take, "focus_end"),
        Some(Value::Text("Wand".into())),
        "shown until a distance replaces it"
    );
    assert_eq!(held(&session, take, "note"), None, "nothing moved");
    let view = session.take_view(take).unwrap();
    let start = view.fields.iter().find(|f| f.id == "focus_start").unwrap();
    let end = start.pair.as_ref().unwrap();
    assert_eq!(end.value, Some(json!("Wand")));
    assert_eq!(start.kind.name, "distance", "the template was read up too");
}

#[test]
fn a_typed_number_is_a_distance_in_the_project_unit() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    set(&mut session, "take", take, "focus_start", json!(2.4));
    set(&mut session, "take", take, "focus_end", json!("inf"));
    assert_eq!(held(&session, take, "focus_start"), Some(metres(2.4)));
    assert_eq!(
        held(&session, take, "focus_end"),
        Some(Value::Distance(Distance {
            reach: Reach::Infinite,
            unit: Unit::M,
        }))
    );

    session.set_settings(2.0, "06:00", "20:00", "ft").unwrap();
    set(&mut session, "take", take, "focus_start", json!(3));
    let day = session.add_day("DT06").unwrap().id();
    let other = session.open_first(day, "13", "1", &json!({})).unwrap();
    set(&mut session, "take", other, "focus_start", json!(8));

    // New input counts in the project's unit, also over a value in m (LF-14).
    assert_eq!(
        held(&session, take, "focus_start"),
        Some(Value::Distance(Distance {
            reach: Reach::Finite(3.0),
            unit: Unit::Ft,
        }))
    );
    assert_eq!(
        held(&session, other, "focus_start"),
        Some(Value::Distance(Distance {
            reach: Reach::Finite(8.0),
            unit: Unit::Ft,
        })),
        "new input in ft"
    );
}

#[test]
fn a_take_shows_the_unit_of_new_focus_input() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    session.set_settings(2.0, "06:00", "20:00", "ft").unwrap();

    let view = session.take_view(take).unwrap();
    let focus = view.fields.iter().find(|f| f.id == "focus_start").unwrap();

    assert_eq!(focus.kind.name, "distance");
    assert_eq!(focus.kind.unit.as_deref(), Some("ft"));
}

#[test]
fn a_focus_answered_with_a_new_setup_is_a_distance() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();

    let take = session
        .open_first(day, "12", "1", &json!({"focus_start": 2.4}))
        .unwrap();

    assert_eq!(held(&session, take, "focus_start"), Some(metres(2.4)));
}

/// Audit finding 3: the session asks Klappe's `typed_distance`; ∞ typed over ∞ in another
/// unit is the same distance and writes nothing.
#[test]
fn infinity_typed_again_in_another_unit_stays() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);
    set(&mut session, "take", take, "focus_end", json!("inf"));
    session.set_settings(2.0, "06:00", "20:00", "ft").unwrap();

    set(&mut session, "take", take, "focus_end", json!("inf"));

    assert_eq!(
        held(&session, take, "focus_end"),
        Some(Value::Distance(Distance {
            reach: Reach::Infinite,
            unit: Unit::M,
        }))
    );
}

/// Review of #87: the same distance typed again tells the page nothing was saved, so it
/// offers no fill to the takes after.
#[test]
fn the_same_distance_again_says_nothing_was_saved() {
    let dir = TempDir::new().unwrap();
    let (mut session, _, take) = with_take(&dir);

    let first = session
        .set_value("take", take, "focus_start", json!(2.4))
        .unwrap();
    let again = session
        .set_value("take", take, "focus_start", json!(2.4))
        .unwrap();

    assert_eq!((first, again), (Saved::Written, Saved::Same));
}
