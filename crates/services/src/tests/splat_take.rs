//! The scan (splat) of a take (LF-17): shown as a choice, set, cleared.

use super::*;

/// The values of the splat row's options, "no scan" first.
fn option_values(session: &Session, take: Uuid) -> Vec<String> {
    let row = session.take_view(take).unwrap().splat.unwrap();

    row.kind.options.into_iter().map(|o| o.value).collect()
}

fn shown(session: &Session, take: Uuid) -> Json {
    let row = session.take_view(take).unwrap().splat.unwrap();

    row.value.unwrap()
}

#[test]
fn a_take_after_a_splat_shows_it() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();

    assert_eq!(shown(&session, take), json!(splat.to_string()));
    let row = session.take_view(take).unwrap().splat.unwrap();
    assert_eq!(row.kind.name, "choice");
    assert_eq!(row.kind.options[1].text, "S1");
}

#[test]
fn no_scan_and_back() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();

    session.set_take_splat(take, None).unwrap();
    assert_eq!(shown(&session, take), json!(""));

    session.set_take_splat(take, Some(splat)).unwrap();
    assert_eq!(shown(&session, take), json!(splat.to_string()));
}

#[test]
fn a_splat_of_another_day_is_refused() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let other = session.add_day("DT06").unwrap().id();
    let foreign = session.add_splat(other).unwrap();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();

    assert!(session.set_take_splat(take, Some(foreign)).is_err());
}

#[test]
fn a_deleted_splat_reads_as_none() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();
    let kept = session.add_splat(day).unwrap();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();
    session.set_take_splat(take, Some(splat)).unwrap();

    session.delete("splat", splat).unwrap();

    assert_eq!(shown(&session, take), json!(""));
    assert_eq!(
        option_values(&session, take),
        vec![String::new(), kept.to_string()]
    );
}

#[test]
fn the_options_are_the_splats_of_the_day() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let other = session.add_day("DT06").unwrap().id();
    let first = session.add_splat(day).unwrap();
    let second = session.add_splat(day).unwrap();
    session.add_splat(other).unwrap();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();

    let want = vec![String::new(), first.to_string(), second.to_string()];
    assert_eq!(option_values(&session, take), want);
}

#[test]
fn a_day_without_splats_has_no_row() {
    let dir = TempDir::new().unwrap();
    let (session, _, take) = with_take(&dir);

    assert!(session.take_view(take).unwrap().splat.is_none());
}

/// QA Q2-05: the choice names the room beside the number.
#[test]
fn the_choice_names_the_room() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let splat = session.add_splat(day).unwrap();
    session.set_splat_room(splat, "Küche").unwrap();
    let take = session.open_first(day, "12", "4", &json!({})).unwrap();

    let row = session.take_view(take).unwrap().splat.unwrap();

    assert_eq!(row.kind.options[1].text, "S1 · Küche");
}

/// QA Q2-05: a take after a scan is not "unchanged" when the take before had no scan.
#[test]
fn a_splat_new_since_the_take_before_is_marked_changed() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let first = session.open_first(day, "12", "4", &json!({})).unwrap();
    session.add_splat(day).unwrap();
    let second = session.next_take(first).unwrap();

    let row = session.take_view(second).unwrap().splat.unwrap();
    let before = session.take_view(first).unwrap().splat.unwrap();

    assert!(row.changed);
    assert!(!before.changed);
}

/// AUDIT.md 1: "Alle Takes" names a scan new since the take before, as the take page counts it.
#[test]
fn a_take_row_names_a_scan_new_since_the_take_before() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let first = session.open_first(day, "12", "4", &json!({})).unwrap();
    session.add_splat(day).unwrap();
    let second = session.next_take(first).unwrap();
    session.set_take_splat(second, None).unwrap();
    let third = session.next_take(second).unwrap();
    let splat = session.add_splat(day).unwrap();
    session.set_take_splat(third, Some(splat)).unwrap();

    let rows = session.day_view(day).unwrap().takes;

    assert_eq!(rows[1].changes, "");
    assert_eq!(rows[2].changes, "Scan S2");
}

#[test]
fn a_deleted_scan_is_no_change() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let first = session.open_first(day, "12", "4", &json!({})).unwrap();
    let second = session.next_take(first).unwrap();
    let splat = session.add_splat(day).unwrap();
    session.set_take_splat(second, Some(splat)).unwrap();

    session.delete("splat", splat).unwrap();

    assert_eq!(session.take_view(second).unwrap().changed_count, 0);
    assert_eq!(session.day_view(day).unwrap().takes[1].changes, "");
}

#[test]
fn the_take_view_counts_a_new_scan_as_one_change() {
    let dir = TempDir::new().unwrap();
    let mut session = open(&dir);
    let day = session.add_day("DT05").unwrap().id();
    let first = session.open_first(day, "12", "4", &json!({})).unwrap();
    session.add_splat(day).unwrap();
    let second = session.next_take(first).unwrap();
    session.set_take_splat(second, None).unwrap();
    let third = session.next_take(second).unwrap();
    let splat = session.add_splat(day).unwrap();
    session.set_take_splat(third, Some(splat)).unwrap();

    assert_eq!(session.take_view(first).unwrap().changed_count, 0);
    assert_eq!(session.take_view(second).unwrap().changed_count, 0);
    assert_eq!(session.take_view(third).unwrap().changed_count, 1);
}
