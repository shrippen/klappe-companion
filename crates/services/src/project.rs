//! The projects of the device (LF-01, LF-04): the list for the start page, making, renaming,
//! deleting and joining one, and which one and which day were used last.
//!
//! ```text
//! einstellungen.yaml  recent: [P2, P1]   projects, the one used last first
//!             days:   P1 -> D3   the day used last, per project
//! ```

use std::collections::BTreeSet;

use klappe_datenblatt::{clean_name, same_name, Added, Reg, Sheet};
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::head::{Kind, Project};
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
    /// Documents of an older version a full phone could not move yet, shown as a notice.
    pub unmoved: Vec<String>,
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
    pub(crate) fn ordered(&self) -> Vec<&Project> {
        let rank = |p: &Project| {
            let used = self.prefs.recent.iter().position(|id| *id == p.id);
            used.unwrap_or(usize::MAX)
        };
        let mut projects: Vec<&Project> = self.living().map(|(p, _)| p).collect();
        projects.sort_by_key(|p| (rank(p), std::cmp::Reverse(p.born), p.id));

        projects
    }

    pub(crate) fn is_shown(&self, id: Uuid) -> bool {
        self.living().any(|(p, _)| p.id == id)
    }

    fn shown_project(&self, id: Uuid) -> Result<&Sheet, ServiceError> {
        let mut living = self.living();
        let found = living.find(|(p, _)| p.id == id);

        found.map(|(_, sheet)| sheet).ok_or(ServiceError::NoProject)
    }

    /// The projects with their days, the open one, and what "Weiter" opens: the open project's
    /// day used last (else its newest); none without an open project or without a day.
    pub fn home_view(&self) -> HomeView {
        let projects: Vec<ProjectItem> = self
            .ordered()
            .into_iter()
            .filter_map(|p| {
                let sheet = self.sheet_of(p.id)?;

                Some(ProjectItem {
                    id: p.id,
                    name: p.name.v.clone(),
                    days: days_newest_first(self, sheet),
                    takes: size_of(sheet).takes,
                })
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
            unreadable: self.unreadable(),
            unmoved: self.unmoved().to_vec(),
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
        if let Some(project) = self.project_named(&name) {
            return Ok(Added::Existing(project.id));
        }

        let now = self.next_now();
        let head = Project::new(&name, now)?;
        let mut sheet = Sheet::new(now);
        if let Some(from) = from {
            copy_settings(self.shown_project(from)?, &mut sheet);
        }
        let id = head.id;
        self.push_project(head, sheet, now)?;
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

        let name = clean_name(name)?;
        let taken = self.project_named(&name).map(|p| p.id);
        if let Some(other) = taken.filter(|other| *other != id) {
            return Ok(Added::Existing(other));
        }

        self.edit_head(id, |head, now| head.name = Reg::new(name, now.mark))?;

        Ok(Added::New(id))
    }

    /// Deletes the project from this device's list (none is open after the open one is deleted);
    /// it stays in the data, hidden with all the modules keep of it, until the trash lets it go
    /// (LF-63, `gone.rs`). No other device hears of it.
    pub fn remove_project(&mut self, id: Uuid) -> Result<Removed, ServiceError> {
        self.shown_project(id)?;
        self.edit_head(id, |head, now| {
            head.deleted = Reg::new(Some(now.mark), now.mark);
        })?;

        // The open project is gone: "Kein Projekt", not another one the person did not choose.
        let was_open = self.current() == Some(id);
        if was_open {
            self.set_current(None);
        }

        let mut next = self.prefs.clone();
        next.none |= was_open;
        next.recent.retain(|p| *p != id);
        next.days.remove(&id);
        if let Err(e) = self.save_prefs(next) {
            eprintln!("einstellungen.yaml not written: {e}");
        }

        Ok(Removed {
            project: id,
            kind: Kind::Project.into(),
            key: id.to_string(),
        })
    }

    /// The project of this name, the oldest first. One whose data cannot be read does not count:
    /// nobody could open it.
    fn project_named(&self, name: &str) -> Option<&Project> {
        let mut projects = self.living().map(|(project, _)| project);

        projects.find(|p| same_name(&p.name.v, name))
    }

    /// The projects, and in each project the days, that share a name (LF-05).
    pub fn join_offers(&self) -> Vec<Offer> {
        let size = |id: Uuid| self.sheet_of(id).map(size_of).unwrap_or_default();
        // Each later one with the oldest of its name.
        let projects = self.living().filter_map(|(younger, _)| {
            let older = self.project_named(&younger.name.v)?;

            (older.id != younger.id).then(|| Offer {
                kind: OfferKind::Project,
                project: older.id,
                older: older.id,
                younger: younger.id,
                name: older.name.v.clone(),
                older_size: size(older.id),
                younger_size: size(younger.id),
            })
        });

        projects.chain(self.day_offers()).collect()
    }

    /// Joins two shown projects; the joined one becomes the current. Cannot be undone.
    pub fn join_projects(&mut self, a: Uuid, b: Uuid) -> Result<JoinNotes, ServiceError> {
        self.shown_project(a)?;
        self.shown_project(b)?;
        let (off_a, lenses_a) = self.apart_in(a);
        let (off_b, lenses_b) = self.apart_in(b);

        self.join_heads(a, b)?;

        let id = self.heads().root(a);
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
