//! Documents the session holds in memory, one per project: `<data>/<prefix><project id>.yaml`.
//! Reading, saving what differs, and never writing over one that could not be read.
//!
//! ```text
//! load ─► all, by project          unreadable: skipped, named, left on disk
//! save ─► unreadable one of these projects copied to auto/ ─► what differs written ─► taken over
//! ```

use std::collections::BTreeMap;

use companion_store::Store;
use klappe_unterwegs::Stamp;
use serde::Serialize;
use serde_norway::Value;
use uuid::Uuid;

use crate::error::ServiceError;

pub(crate) trait Doc: Clone + PartialEq + Serialize {
    /// The document's name before the project's id.
    const PREFIX: &'static str;

    /// Reads a document; another schema than this app knows is refused before parsing.
    fn read(doc: Value) -> Result<Self, ServiceError>;
}

/// What a save does with the documents of projects it does not hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stale {
    Keep,
    Remove,
}

#[derive(Debug)]
pub(crate) struct Docs<T> {
    all: BTreeMap<Uuid, T>,
    unreadable: Vec<String>,
}

fn name<T: Doc>(project: Uuid) -> String {
    format!("{}{project}", T::PREFIX)
}

/// Copies a document that cannot be read unchanged into `auto/`, before it is replaced.
pub(crate) fn keep_aside(store: &Store, at: Stamp, name: &str) -> Result<(), ServiceError> {
    let at = at.local();
    let file = format!(
        "unreadable-{name}-{}-{:02}{:02}{:02}.yaml",
        at.date(),
        at.hour(),
        at.minute(),
        at.second()
    );

    Ok(store.copy_to_auto(name, &file)?)
}

impl<T: Doc> Docs<T> {
    /// Reads the saved documents. One that cannot be read (damaged, another schema) is skipped
    /// and left on disk as it is; its name is kept, so one bad file does not lock the rest.
    pub(crate) fn load(store: &Store) -> Result<Self, ServiceError> {
        let mut all = BTreeMap::new();
        let mut unreadable = Vec::new();
        for name in store.names(T::PREFIX)? {
            let project = name.strip_prefix(T::PREFIX).map(Uuid::parse_str);
            let Some(Ok(project)) = project else {
                unreadable.push(name);
                continue;
            };
            match store.load::<Value>(&name).map_err(ServiceError::from) {
                Ok(None) => {}
                Ok(Some(doc)) => match T::read(doc) {
                    Ok(doc) => drop(all.insert(project, doc)),
                    Err(e) => {
                        eprintln!("{name} unreadable, skipped and kept: {e}");
                        unreadable.push(name);
                    }
                },
                Err(e) => {
                    eprintln!("{name} unreadable, skipped and kept: {e}");
                    unreadable.push(name);
                }
            }
        }

        Ok(Self { all, unreadable })
    }

    pub(crate) fn all(&self) -> &BTreeMap<Uuid, T> {
        &self.all
    }

    pub(crate) fn of(&self, project: Uuid) -> Option<&T> {
        self.all.get(&project)
    }

    /// Names of the documents that could not be read.
    pub(crate) fn unreadable(&self) -> &[String] {
        &self.unreadable
    }

    /// Whether the project's document is there but cannot be read.
    pub(crate) fn is_unreadable(&self, project: Uuid) -> bool {
        self.unreadable.contains(&name::<T>(project))
    }

    /// A document only held, not written: what an edit of the project starts from.
    pub(crate) fn hold(&mut self, project: Uuid, doc: T) {
        self.all.insert(project, doc);
    }

    /// The one step every write goes through: an unreadable document is copied aside before it
    /// is replaced (a failed copy refuses the write), what differs is saved, with
    /// `Stale::Remove` the documents not in `next` go, then `next` is taken over. A write that
    /// fails leaves the memory as it was.
    pub(crate) fn save(
        &mut self,
        store: &Store,
        at: Stamp,
        next: BTreeMap<Uuid, T>,
        stale: Stale,
    ) -> Result<(), ServiceError> {
        for (project, doc) in &next {
            if self.all.get(project) == Some(doc) {
                continue;
            }

            let name = name::<T>(*project);
            if self.unreadable.contains(&name) {
                keep_aside(store, at, &name)?;
                self.unreadable.retain(|n| *n != name);
            }
            store.save(&name, doc)?;
        }
        if stale == Stale::Remove {
            for old in self.all.keys().filter(|id| !next.contains_key(id)) {
                store.remove(&name::<T>(*old))?;
            }
        }

        self.all = next;

        Ok(())
    }

    /// `save` with the one document changed.
    pub(crate) fn put(
        &mut self,
        store: &Store,
        at: Stamp,
        project: Uuid,
        doc: T,
    ) -> Result<(), ServiceError> {
        let mut next = self.all.clone();
        next.insert(project, doc);

        self.save(store, at, next, Stale::Keep)
    }
}
