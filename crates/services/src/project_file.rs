//! A module's own document per project, `<data>/<prefix><project id>.yaml`: read, edited, joined
//! the same way for every module. What is in it and how two of them become one is the module's.
//!
//! ```text
//! edit ─► read ─► marks above everything in it ─► change ─► save    nothing is kept on a failure
//! ```

use std::collections::BTreeMap;

use klappe_datenblatt::{Mark, Now};
use serde::{de::DeserializeOwned, Serialize};
use serde_norway::Value;
use uuid::Uuid;

use crate::docs::keep_aside;
use crate::error::ServiceError;
use crate::session::Session;

pub(crate) trait ProjectFile: Default + Serialize + DeserializeOwned {
    /// The document's name before the project's id.
    const PREFIX: &'static str;

    /// The document as kept; one that a later app wrote is refused.
    fn from_doc(doc: Value) -> Result<Self, ServiceError>;

    /// The highest mark in it.
    fn high(&self) -> Mark;

    /// Two of them as one: nothing is lost, the later edit wins.
    fn joined(self, other: Self) -> Self;
}

/// Refuses a document of a later app: writing it back would lose what this one cannot read.
pub(crate) fn known_schema(doc: &Value, name: &'static str, max: u32) -> Result<(), ServiceError> {
    let schema = doc.get("schema").and_then(Value::as_u64).unwrap_or(0);
    if schema > u64::from(max) {
        return Err(ServiceError::NewerFile {
            doc: name,
            schema: u32::try_from(schema).unwrap_or(u32::MAX),
        });
    }

    Ok(())
}

fn doc<T: ProjectFile>(project: Uuid) -> String {
    format!("{}{project}", T::PREFIX)
}

impl Session {
    /// The project's document; an empty one while it has none. One that cannot be read, or that a
    /// later app wrote, is an error, so nothing is written over it.
    pub(crate) fn project_file<T: ProjectFile>(&self, project: Uuid) -> Result<T, ServiceError> {
        let Some(doc) = self.store().load::<Value>(&doc::<T>(project))? else {
            return Ok(T::default());
        };

        T::from_doc(doc)
    }

    /// Once at the start, over the documents of all projects: the marks of later edits lie above
    /// theirs, and one that cannot be read is named on the start page.
    pub(crate) fn look_through<T: ProjectFile>(&mut self) {
        for id in self.ids_to_tidy::<T>() {
            match self.project_file::<T>(id) {
                Ok(file) => self.note_mark(file.high()),
                Err(e) => {
                    eprintln!("{} not read: {e}", doc::<T>(id));
                    self.note_damaged(doc::<T>(id));
                }
            }
        }
    }

    pub(crate) fn save_project_file<T: ProjectFile>(
        &mut self,
        project: Uuid,
        file: &T,
    ) -> Result<(), ServiceError> {
        let name = doc::<T>(project);
        self.store().save(&name, file)?;
        self.note_sound(&name);
        self.note_mark(file.high());

        Ok(())
    }

    /// The documents of all projects that can be read; one that cannot is named in the log. Where
    /// the folder itself cannot be read it is an error: a backup would pass for complete.
    pub(crate) fn project_files<T: ProjectFile>(&self) -> Result<BTreeMap<Uuid, T>, ServiceError> {
        let mut out = BTreeMap::new();
        for id in self.file_ids::<T>()? {
            match self.project_file(id) {
                Ok(file) => drop(out.insert(id, file)),
                Err(e) => eprintln!("{} left out: {e}", doc::<T>(id)),
            }
        }

        Ok(out)
    }

    /// Joins `files`, of a backup, with the documents here.
    pub(crate) fn add_files<T: ProjectFile>(
        &mut self,
        files: BTreeMap<Uuid, T>,
    ) -> Result<(), ServiceError> {
        for (id, file) in files {
            let both = match self.project_file::<T>(id) {
                Ok(own) => own.joined(file),
                Err(_) => self.set_aside(id, file)?,
            };
            self.save_project_file(id, &both)?;
        }

        Ok(())
    }

    /// Writes `files`, of a backup, over the documents. The projects whose documents are to stay
    /// after it: theirs and `stay`; the others go with `drop_files`.
    pub(crate) fn put_files<T: ProjectFile>(
        &mut self,
        files: BTreeMap<Uuid, T>,
        stay: &[Uuid],
    ) -> Result<Vec<Uuid>, ServiceError> {
        let keep = files.keys().chain(stay).copied().collect();
        for (id, file) in files {
            self.put_file(id, file)?;
        }

        Ok(keep)
    }

    /// Writes `file` over the project's document; one that cannot be read is copied aside first.
    pub(crate) fn put_file<T: ProjectFile>(
        &mut self,
        id: Uuid,
        file: T,
    ) -> Result<(), ServiceError> {
        let file = match self.project_file::<T>(id) {
            Ok(_) => file,
            Err(_) => self.set_aside(id, file)?,
        };

        self.save_project_file(id, &file)
    }

    /// For settings, written anew with `put_file`: ones that cannot be read are the defaults, as
    /// the module must work all the same.
    pub(crate) fn file_or_default<T: ProjectFile>(&self, project: Uuid) -> T {
        self.project_file(project).unwrap_or_else(|e| {
            eprintln!("{} unreadable, the defaults: {e}", doc::<T>(project));
            T::default()
        })
    }

    /// Removes the documents of the projects not in `keep`, but for those that cannot be read.
    pub(crate) fn drop_files<T: ProjectFile>(&mut self, keep: &[Uuid]) -> Result<(), ServiceError> {
        for id in self.project_files::<T>()?.keys() {
            if !keep.contains(id) {
                self.store().remove(&doc::<T>(*id))?;
            }
        }

        Ok(())
    }

    pub(crate) fn drop_project_file<T: ProjectFile>(&self, id: Uuid) -> Result<(), ServiceError> {
        Ok(self.store().remove(&doc::<T>(id))?)
    }

    /// Copies a document that cannot be read into `auto/`, so `file` can take its place.
    fn set_aside<T: ProjectFile>(&self, id: Uuid, file: T) -> Result<T, ServiceError> {
        keep_aside(self.store(), self.now(), &doc::<T>(id))?;

        Ok(file)
    }

    fn file_ids<T: ProjectFile>(&self) -> Result<Vec<Uuid>, ServiceError> {
        let names = self.store().names(T::PREFIX)?;
        let ids = names.iter().filter_map(|n| n.strip_prefix(T::PREFIX));

        Ok(ids.filter_map(|id| id.parse().ok()).collect())
    }

    /// For what is done again at the next start: none when the folder cannot be read.
    fn ids_to_tidy<T: ProjectFile>(&self) -> Vec<Uuid> {
        self.file_ids::<T>().unwrap_or_else(|e| {
            eprintln!("{}* not listed: {e}", T::PREFIX);
            Vec::new()
        })
    }

    /// Runs `change` on the project's document and saves it; nothing is kept when it fails.
    pub(crate) fn edit_project_file<T: ProjectFile, O, E>(
        &mut self,
        project: Uuid,
        change: impl FnOnce(&mut T, Now) -> Result<O, E>,
    ) -> Result<O, ServiceError>
    where
        ServiceError: From<E>,
    {
        let mut file: T = self.project_file(project)?;
        // A clock behind what is in it already must not make this edit the older one.
        self.note_mark(file.high());
        let now = self.next_now();
        let out = change(&mut file, now)?;
        self.save_project_file(project, &file)?;
        self.note_mark(now.mark);

        Ok(out)
    }

    /// The document of a project joined into an older one becomes part of that one's. What fails
    /// stays where it is, for the next time.
    pub(crate) fn join_project_files<T: ProjectFile>(&mut self, root: impl Fn(Uuid) -> Uuid) {
        let ids = self.ids_to_tidy::<T>();
        for id in ids.into_iter().filter(|id| root(*id) != *id) {
            if let Err(e) = self.join_project_file::<T>(id, root(id)) {
                eprintln!("{} not joined: {e}", doc::<T>(id));
            }
        }
    }

    fn join_project_file<T: ProjectFile>(
        &mut self,
        from: Uuid,
        into: Uuid,
    ) -> Result<(), ServiceError> {
        let file = self.project_file::<T>(from)?;
        // One without a document takes it as it is: settings cannot tell that from the defaults.
        let both = match self.store().load::<Value>(&doc::<T>(into))? {
            Some(own) => T::from_doc(own)?.joined(file),
            None => file,
        };
        self.save_project_file(into, &both)?;

        Ok(self.store().remove(&doc::<T>(from))?)
    }
}
