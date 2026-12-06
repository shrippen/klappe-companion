//! The VFX data of the session: the projects as stored, as shown, and the documents that
//! could not be read. Saving goes through here, so a write that fails leaves the memory as
//! it was.

use companion_store::Store;
use klappe_datenblatt::{check_schema, read_as_one, Mark, Now, Sheet, Stamp};
use serde_norway::Value;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Stale;

/// Documents of the projects: `project-<id>`.
const PROJECT_PREFIX: &str = "project-";

/// Name of a project's document in the data folder.
fn doc_name(id: Uuid) -> String {
    format!("{PROJECT_PREFIX}{id}")
}

#[derive(Debug)]
pub(crate) struct Sheets {
    /// Every project of the device as stored, deleted ones too (they are hidden, not
    /// removed), joined ones apart.
    stored: Vec<Sheet>,
    /// The projects as shown: each project with those joined into it (`read_as_one`).
    view: Vec<Sheet>,
    /// What the session shows while there is no project: empty, never saved.
    blank: Sheet,
    /// Names of the project documents that could not be read; kept on disk, copied aside
    /// before a write replaces one.
    unreadable: Vec<String>,
}

impl Sheets {
    /// Reads the saved projects. A document that cannot be read (damaged, another schema
    /// than this app knows) is skipped and left on disk as it is; its name is kept, so one
    /// bad file does not lock the rest.
    pub(crate) fn load(store: &Store, at: Stamp) -> Result<Self, ServiceError> {
        let mut stored = Vec::new();
        let mut unreadable = Vec::new();
        for name in store.names(PROJECT_PREFIX)? {
            match read_project(store, &name) {
                Ok(Some(sheet)) => stored.push(sheet),
                Ok(None) => {}
                Err(e) => {
                    eprintln!("{name} unreadable, skipped and kept: {e}");
                    unreadable.push(name);
                }
            }
        }
        let blank = Sheet::new(
            "",
            Now {
                stamp: at,
                mark: Mark::ZERO,
            },
        );

        Ok(Self {
            view: read_as_one(&stored),
            stored,
            blank,
            unreadable,
        })
    }

    /// All projects as stored: what a backup holds and a merge joins.
    pub(crate) fn stored(&self) -> &[Sheet] {
        &self.stored
    }

    /// All projects as shown, deleted ones too.
    pub(crate) fn view(&self) -> &[Sheet] {
        &self.view
    }

    pub(crate) fn blank(&self) -> &Sheet {
        &self.blank
    }

    pub(crate) fn unreadable(&self) -> &[String] {
        &self.unreadable
    }

    /// The project `id` as shown.
    pub(crate) fn of(&self, id: Uuid) -> Option<&Sheet> {
        self.view.iter().find(|s| s.id == id)
    }

    /// The highest mark of all stored projects.
    pub(crate) fn high(&self) -> Mark {
        self.stored
            .iter()
            .map(Sheet::high)
            .max()
            .unwrap_or(Mark::ZERO)
    }

    /// Before a write of the documents of `ids`: one that was skipped as unreadable is
    /// copied unchanged into `auto/` first, then it counts as replaced. A failed copy
    /// refuses the write.
    fn keep_unreadable(
        &mut self,
        store: &Store,
        at: Stamp,
        ids: impl Iterator<Item = Uuid>,
    ) -> Result<(), ServiceError> {
        let at = at.local();
        for id in ids {
            let name = doc_name(id);
            if !self.unreadable.contains(&name) {
                continue;
            }

            let file = format!(
                "unreadable-{name}-{}-{:02}{:02}{:02}.yaml",
                at.date(),
                at.hour(),
                at.minute(),
                at.second()
            );
            store.copy_to_auto(&name, &file)?;
            self.unreadable.retain(|n| *n != name);
        }

        Ok(())
    }

    /// The one step every write of projects goes through (an edit, an import, a new
    /// project): copies an unreadable document aside before it is replaced, saves the
    /// stored projects that differ from `next`, with `Stale::Remove` removes the files of
    /// those not in `next`, then takes `next` over.
    pub(crate) fn save(
        &mut self,
        store: &Store,
        at: Stamp,
        next: Vec<Sheet>,
        stale: Stale,
    ) -> Result<(), ServiceError> {
        self.keep_unreadable(store, at, next.iter().map(|s| s.id))?;
        for sheet in &next {
            if self.stored.iter().find(|s| s.id == sheet.id) != Some(sheet) {
                store.save(&doc_name(sheet.id), sheet)?;
            }
        }
        if stale == Stale::Remove {
            for old in self
                .stored
                .iter()
                .filter(|o| !next.iter().any(|s| s.id == o.id))
            {
                store.remove(&doc_name(old.id))?;
            }
        }

        self.view = read_as_one(&next);
        self.stored = next;

        Ok(())
    }
}

/// One project document; another schema than this app knows is refused before parsing.
fn read_project(store: &Store, name: &str) -> Result<Option<Sheet>, ServiceError> {
    let Some(doc) = store.load::<Value>(name)? else {
        return Ok(None);
    };
    check_schema(doc.get("schema").and_then(Value::as_u64))?;

    let sheet: Sheet = serde_norway::from_value(doc)?;
    // Read is read up: an older schema is written as the current one (LF-18: focus text to
    // a distance where it reads as one).
    Ok(Some(sheet.read_up()?))
}
