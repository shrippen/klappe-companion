//! A module's own document per project, `<data>/<prefix><project id>.yaml`: read, edited, joined
//! the same way for every module. What is in it and how two of them become one is the module's.
//!
//! ```text
//! edit ─► read ─► marks above everything in it ─► change ─► save    nothing is kept on a failure
//! ```

use klappe_datenblatt::{Mark, Now};
use serde::{de::DeserializeOwned, Serialize};
use serde_norway::Value;
use uuid::Uuid;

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

    /// The marks of later edits lie above those of every project's document, also after a restart.
    pub(crate) fn note_file_marks<T: ProjectFile>(&mut self) {
        for id in self.file_ids::<T>() {
            match self.project_file::<T>(id) {
                Ok(file) => self.note_mark(file.high()),
                Err(e) => eprintln!("{} not read: {e}", doc::<T>(id)),
            }
        }
    }

    fn file_ids<T: ProjectFile>(&self) -> Vec<Uuid> {
        let names = self.store().names(T::PREFIX).unwrap_or_default();
        let ids = names.iter().filter_map(|n| n.strip_prefix(T::PREFIX));

        ids.filter_map(|id| id.parse().ok()).collect()
    }

    pub(crate) fn save_project_file<T: ProjectFile>(
        &mut self,
        project: Uuid,
        file: &T,
    ) -> Result<(), ServiceError> {
        self.store().save(&doc::<T>(project), file)?;
        self.note_mark(file.high());

        Ok(())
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
        let ids = self.file_ids::<T>();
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
        let both = self
            .project_file::<T>(into)?
            .joined(self.project_file(from)?);
        self.save_project_file(into, &both)?;

        Ok(self.store().remove(&doc::<T>(from))?)
    }
}
