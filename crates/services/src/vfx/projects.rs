//! The projects of the device (LF-01, LF-04): the list for the start page, making, renaming
//! and deleting one, and which one and which day were used last.
//!
//! ```text
//! prefs.yaml  recent: [P2, P1]   projects, the one used last first
//!             days:   P1 -> D3   the day used last, per project
//! ```

use klappe_datenblatt::{clean_name, find_project, Added, Sheet, TrashKind};
use serde::Serialize;
use uuid::Uuid;

use super::join::size_of;
use super::trash::Removed;
use super::views::DayItem;
use crate::error::ServiceError;
use crate::prefs::Prefs;
use crate::session::Session;

/// One project of the start page, with its days, the newest first.
#[derive(Debug, Serialize)]
pub struct ProjectItem {
    pub id: Uuid,
    pub name: String,
    pub days: Vec<DayItem>,
    /// The takes of all its shown days.
    pub takes: usize,
}

/// What "Weiter" opens: the project used last and its day used last.
#[derive(Debug, Serialize)]
pub struct Resume {
    pub project_id: Uuid,
    pub project: String,
    pub day_id: Uuid,
    pub day: String,
}

/// The start page of the module.
#[derive(Debug, Serialize)]
pub struct HomeView {
    pub resume: Option<Resume>,
    /// The projects, the one used last first.
    pub projects: Vec<ProjectItem>,
    /// Documents that could not be read and were left untouched, shown as a notice.
    pub unreadable: Vec<String>,
}

/// The shown days of a project, the newest first: by date, then by when they were made.
fn days_newest_first(sheet: &Sheet) -> Vec<DayItem> {
    let mut days = sheet.live_days();
    days.sort_by_key(|d| std::cmp::Reverse((d.date.v, d.born, d.id)));

    days.into_iter()
        .map(|d| DayItem {
            id: d.id,
            name: d.name.v.clone(),
            date: d.date.v.to_string(),
        })
        .collect()
}

impl Session {
    /// The shown projects, the one used last first; the ones never used after them, the
    /// newest first.
    pub(crate) fn ordered(&self) -> Vec<&Sheet> {
        let rank = |s: &Sheet| {
            let used = self.prefs.recent.iter().position(|p| *p == s.id);
            used.unwrap_or(usize::MAX)
        };
        let mut sheets: Vec<&Sheet> = self.view().iter().filter(|s| s.shown()).collect();
        sheets.sort_by_key(|s| (rank(s), std::cmp::Reverse(s.born), s.id));

        sheets
    }

    pub(crate) fn is_shown(&self, id: Uuid) -> bool {
        self.sheet_of(id).is_some_and(Sheet::shown)
    }

    fn shown_project(&self, id: Uuid) -> Result<&Sheet, ServiceError> {
        self.sheet_of(id)
            .filter(|s| s.shown())
            .ok_or(ServiceError::NoProject)
    }

    /// The projects with their days, and what "Weiter" opens: the project used last that has
    /// a day, with the day used last in it (else its newest).
    pub fn home_view(&self) -> HomeView {
        let projects: Vec<ProjectItem> = self
            .ordered()
            .into_iter()
            .map(|s| ProjectItem {
                id: s.id,
                name: s.project.v.clone(),
                days: days_newest_first(s),
                takes: size_of(s).takes,
            })
            .collect();

        let resume = projects.iter().find_map(|p| {
            let used = self.prefs.days.get(&p.id);
            let day = p.days.iter().find(|d| Some(&d.id) == used);
            let day = day.or(p.days.first())?;

            Some(Resume {
                project_id: p.id,
                project: p.name.clone(),
                day_id: day.id,
                day: day.name.clone(),
            })
        });

        HomeView {
            resume,
            projects,
            unreadable: self.unreadable().to_vec(),
        }
    }

    /// A new project with the standard template and now the current one, or the project that
    /// already has the name (LF-04); that one is not opened.
    pub fn add_project(&mut self, name: &str) -> Result<Added, ServiceError> {
        let name = clean_name(name)?;
        if let Some(sheet) = find_project(self.view(), &name) {
            return Ok(Added::Existing(sheet.id));
        }

        let now = self.next_now();
        let sheet = Sheet::new(&name, now);
        let id = sheet.id;
        self.push_sheet(sheet, now)?;
        self.set_current(Some(id));
        self.note_use(id, None);

        Ok(Added::New(id))
    }

    /// Changes only the name; the id stays. Another project with the name is offered instead
    /// (`Existing`, as in `add_project`) and nothing is renamed.
    pub fn rename_project(&mut self, id: Uuid, name: &str) -> Result<Added, ServiceError> {
        self.shown_project(id)?;

        let taken = find_project(self.view(), &clean_name(name)?).map(|s| s.id);
        if let Some(other) = taken.filter(|other| *other != id) {
            return Ok(Added::Existing(other));
        }

        self.edit_in(id, |sheet, now| Ok(sheet.rename(name, now)?))?;

        Ok(Added::New(id))
    }

    /// Deletes the project with its days; it stays in the data, hidden (LF-63).
    pub fn remove_project(&mut self, id: Uuid) -> Result<Removed, ServiceError> {
        self.shown_project(id)?;
        self.edit_in(id, |sheet, now| {
            sheet.remove_project(now);

            Ok(())
        })?;

        if self.current() == Some(id) {
            let first = self.ordered().first().map(|s| s.id);
            self.set_current(first);
        }

        let mut next = self.prefs.clone();
        next.recent.retain(|p| *p != id);
        next.days.remove(&id);
        if let Err(e) = self.save_prefs(next) {
            eprintln!("prefs.yaml not written: {e}");
        }

        Ok(Removed {
            project: id,
            kind: TrashKind::Project,
            key: id.to_string(),
        })
    }

    /// Makes the project the current one and the one used last.
    pub fn open_project(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.shown_project(id)?;
        self.set_current(Some(id));
        self.note_use(id, None);

        Ok(())
    }

    /// `open_project`, and the day is the one used last in it.
    pub fn open_day(&mut self, project: Uuid, day: Uuid) -> Result<(), ServiceError> {
        self.shown_project(project)?.day(day)?;
        self.set_current(Some(project));
        self.note_use(project, Some(day));

        Ok(())
    }

    /// `touch` after the data is saved: a failed prefs write is logged, not an error, as in
    /// `Session::open`.
    pub(crate) fn note_use(&mut self, project: Uuid, day: Option<Uuid>) {
        if let Err(e) = self.touch(project, day) {
            eprintln!("prefs.yaml not written: {e}");
        }
    }

    /// Notes `project` as used last, and `day` as its day used last. Writes only a change.
    pub(crate) fn touch(&mut self, project: Uuid, day: Option<Uuid>) -> Result<(), ServiceError> {
        let mut next: Prefs = self.prefs.clone();
        next.recent.retain(|p| *p != project);
        next.recent.insert(0, project);
        if let Some(day) = day {
            next.days.insert(project, day);
        }
        if next == self.prefs {
            return Ok(());
        }

        self.save_prefs(next)
    }
}
