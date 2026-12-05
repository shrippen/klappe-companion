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

    session.delete(EntityKind::Splat, splat).unwrap();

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
