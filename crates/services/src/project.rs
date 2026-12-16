//! The projects of the device (LF-01, LF-04): the list for the start page, making, renaming,
//! deleting and joining one, and which one and which day were used last.
//!
//! ```text
//! einstellungen.yaml  recent: [P2, P1]   projects, the one used last first
//!             days:   P1 -> D3   the day used last, per project
//! ```

use std::collections::BTreeSet;

use klappe_datenblatt::{
    clean_name, find_project, join_projects, project_offers, Added, Sheet, TrashKind,
};
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::prefs::Prefs;
use crate::session::Session;
use crate::trash::Removed;
use crate::vfx::{copy_settings, day_tile, days_newest_first, size_of, DayItem, DayTile, Size};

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
    /// What the module's tile says of the day; none if it could not be counted.
    pub tile: Option<DayTile>,
}

/// The start page of the module.
#[derive(Debug, Serialize)]
pub struct HomeView {
    /// The project open for every module, none for "Kein Projekt".
    pub open: Option<Uuid>,
    pub resume: Option<Resume>,
    /// The projects, the one used last first.
    pub projects: Vec<ProjectItem>,
    /// Documents that could not be read and were left untouched, shown as a notice.
    pub unreadable: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OfferKind {
    Project,
    Day,
}

/// Two entries of one name that can be joined: the older and the younger.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offer {
    pub kind: OfferKind,
    /// The project: the older one for two projects, the one the days are in for two days.
    pub project: Uuid,
    pub older: Uuid,
    pub younger: Uuid,
    pub name: String,
    /// What each holds: its days and takes; for two days one day and its takes.
    pub older_size: Size,
    pub younger_size: Size,
}

/// What joining two projects left apart (LF-05): the app tells it. Only what this join made
/// so, not what was already.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct JoinNotes {
    /// Names of fields switched off: same key, other kind.
    pub off: Vec<String>,
    /// Names of lenses that stay two.
    pub lenses: Vec<String>,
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

    /// The projects with their days, the open one, and what "Weiter" opens: the open project's
    /// day used last (else its newest); none without an open project or without a day.
    pub fn home_view(&self) -> HomeView {
        let projects: Vec<ProjectItem> = self
            .ordered()
            .into_iter()
            .map(|s| ProjectItem {
                id: s.id,
                name: s.project.v.clone(),
                days: days_newest_first(self, s),
                takes: size_of(s).takes,
            })
            .collect();

        let open = self.current();
        let resume = projects
            .iter()
            .filter(|p| Some(p.id) == open)
            .find_map(|p| {
                let used = self.prefs.days.get(&p.id);
                let day = p.days.iter().find(|d| Some(&d.id) == used);
                let day = day.or(p.days.first())?;
                let sheet = self.sheet_of(p.id)?;

                Some(Resume {
                    project_id: p.id,
                    project: p.name.clone(),
                    day_id: day.id,
                    day: day.name.clone(),
                    tile: day_tile(sheet, day.id)
                        .inspect_err(|e| eprintln!("the day's tile: {e}"))
                        .ok(),
                })
            });

        HomeView {
            open,
            resume,
            projects,
            unreadable: self.unreadable().to_vec(),
        }
    }

    /// A new project with the standard template and now the current one, or the project that
    /// already has the name (LF-04); that one is not opened.
    pub fn add_project(&mut self, name: &str) -> Result<Added, ServiceError> {
        self.add_project_like(name, None)
    }

    /// `add_project` with the settings of the project `from` as a copy (owner, 15.12.2026): no
    /// day, take or picture, and no account. An existing project keeps its own.
    pub fn add_project_like(
        &mut self,
        name: &str,
        from: Option<Uuid>,
    ) -> Result<Added, ServiceError> {
        let name = clean_name(name)?;
        if let Some(sheet) = find_project(self.view(), &name) {
            return Ok(Added::Existing(sheet.id));
        }

        let now = self.next_now();
        let mut sheet = Sheet::new(&name, now);
        if let Some(from) = from {
            copy_settings(self.shown_project(from)?, &mut sheet);
        }
        let id = sheet.id;
        self.push_sheet(sheet, now)?;
        self.set_current(Some(id));
        self.note_use(id, None);
        if let Some(from) = from {
            // The project is made: a view setting that fails to copy is its default.
            let copied = self
                .copy_light_look(from)
                .and_then(|luts| self.copy_finder(from, &luts));
            if let Err(e) = copied {
                eprintln!("settings not copied: {e}");
            }
        }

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
            eprintln!("einstellungen.yaml not written: {e}");
        }

        Ok(Removed {
            project: id,
            kind: TrashKind::Project.into(),
            key: id.to_string(),
        })
    }

    /// The projects, and in each project the days, that share a name (LF-05).
    pub fn join_offers(&self) -> Vec<Offer> {
        let name = |id: Uuid| {
            let sheet = self.sheet_of(id);
            sheet.map(|s| s.project.v.clone()).unwrap_or_default()
        };
        let size = |id: Uuid| self.sheet_of(id).map(size_of).unwrap_or_default();
        let projects = project_offers(self.view())
            .into_iter()
            .map(|(older, younger)| Offer {
                kind: OfferKind::Project,
                project: older,
                older,
                younger,
                name: name(older),
                older_size: size(older),
                younger_size: size(younger),
            });

        projects.chain(self.day_offers()).collect()
    }

    /// Joins two shown projects; the joined one becomes the current. Cannot be undone.
    pub fn join_projects(&mut self, a: Uuid, b: Uuid) -> Result<JoinNotes, ServiceError> {
        self.sheet_of(a)
            .zip(self.sheet_of(b))
            .filter(|(x, y)| x.shown() && y.shown())
            .ok_or(ServiceError::NoProject)?;
        let (off_a, lenses_a) = self.apart_in(a);
        let (off_b, lenses_b) = self.apart_in(b);

        self.change_stored(|sheets, now| Ok(join_projects(sheets, a, b, now)?))?;

        // Of the two ids only the older is still a project of its own.
        let joined = self.view().iter().find(|s| s.id == a || s.id == b);
        let id = joined.map(|s| s.id).ok_or(ServiceError::NoProject)?;
        self.set_current(Some(id));
        self.note_use(id, None);

        let (off, lenses) = self.apart_in(id);
        let off: Vec<String> = off.difference(&(&off_a | &off_b)).cloned().collect();

        Ok(JoinNotes {
            off: self.field_labels(&off),
            lenses: lenses
                .difference(&(&lenses_a | &lenses_b))
                .cloned()
                .collect(),
        })
    }

    /// The ids of the switched off fields and the names of the lenses that are two although
    /// they share a name, in the project as shown.
    fn apart_in(&self, id: Uuid) -> (BTreeSet<String>, BTreeSet<String>) {
        let Some(sheet) = self.sheet_of(id) else {
            return Default::default();
        };
        let off = sheet.template.effective_off().into_iter().map(|f| f.0);

        (
            off.collect(),
            sheet.same_name_lenses().into_iter().collect(),
        )
    }

    /// Makes the project the current one and the one used last.
    pub fn open_project(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.shown_project(id)?;
        self.set_current(Some(id));
        self.note_use(id, None);

        Ok(())
    }

    /// "Kein Projekt": no project is open, also after a restart, until one is opened.
    pub fn close_project(&mut self) {
        self.set_current(None);
        let mut next = self.prefs.clone();
        next.none = true;
        if next == self.prefs {
            return;
        }
        if let Err(e) = self.save_prefs(next) {
            eprintln!("einstellungen.yaml not written: {e}");
        }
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
            eprintln!("einstellungen.yaml not written: {e}");
        }
    }

    /// Notes `project` as used last, and `day` as its day used last. Writes only a change.
    pub(crate) fn touch(&mut self, project: Uuid, day: Option<Uuid>) -> Result<(), ServiceError> {
        let mut next: Prefs = self.prefs.clone();
        next.none = false;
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
