//! The synced world (`demo/world.json`) comes out as a project with its days, takes and splats
//! in both languages, the last take with open fields.

use companion_demo::{DemoClock, Folders};
use companion_services::{Language, Session};

const WORLD: &str = include_str!("../../../demo/world.json");
const FIXED_TODAY: &str = "2026-12-16";
const TAKES: usize = 8;
const SPLATS: usize = 3;

fn written(lang: &str, dir: &std::path::Path) -> Session {
    let (data, outbox) = (dir.join("data"), dir.join("outbox"));
    let folders = Folders {
        data: &data,
        outbox: &outbox,
    };
    let done = companion_demo::write(WORLD, lang, &folders, DemoClock::new(0), Some(FIXED_TODAY));
    assert!(done.is_ok(), "{done:?}");

    let reopened = Session::open(
        &data,
        &outbox,
        Box::new(DemoClock::new(0)),
        Language::German,
    );
    assert!(reopened.is_ok(), "{:?}", reopened.err());
    reopened.unwrap_or_else(|_| unreachable!())
}

#[test]
fn the_world_makes_a_project_with_takes_and_splats() {
    for lang in ["de", "en"] {
        let dir = tempfile::tempdir();
        assert!(dir.is_ok());
        let dir = dir.unwrap_or_else(|_| unreachable!());
        let session = written(lang, dir.path());

        let home = session.home_view();
        assert_eq!(home.projects.len(), 1, "{lang}");
        let days = &home.projects[0].days;
        assert_eq!(days.len(), 2, "{lang}");

        let mut takes = 0;
        let mut splats = 0;
        let mut open = Vec::new();
        for day in days {
            let view = session.day_view(day.id);
            assert!(view.is_ok());
            let view = view.unwrap_or_else(|_| unreachable!());
            takes += view.takes.len();
            splats += view.splats.len();
            open.extend(
                view.takes
                    .iter()
                    .map(|t| (t.slate.label.clone(), t.incomplete)),
            );
        }
        assert_eq!((takes, splats), (TAKES, SPLATS), "{lang}");
        assert_eq!(open.iter().filter(|o| o.1).count(), 1, "{lang}");
        assert_eq!(
            open.iter().find(|o| o.1).map(|o| o.0.as_str()),
            Some("14/5 T1"),
            "{lang}"
        );
    }
}

#[test]
fn the_dates_follow_the_given_today() {
    let dir = tempfile::tempdir();
    assert!(dir.is_ok());
    let dir = dir.unwrap_or_else(|_| unreachable!());
    let session = written("de", dir.path());

    let dates: Vec<String> = session
        .home_view()
        .projects
        .iter()
        .flat_map(|p| p.days.iter().map(|d| d.date.clone()))
        .collect();

    assert!(
        dates
            .iter()
            .any(|d| d.contains("2026-12-16") || d.contains("16.12.2026")),
        "{dates:?}"
    );
}
