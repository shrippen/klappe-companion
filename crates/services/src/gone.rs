//! A deleted project leaves the phone once its 14 days in the trash are over (owner, 16.12.2026):
//! its data, its files and what the app kept about it. A newer version may come later, with a
//! backup or from its Klappe folder.
//!
//! ```text
//! its files, but for those another project shows ─► what is set by project ─► data ─► head
//! ```
//! The head goes last: one that broke off is still in the list of deleted projects, and the next
//! start goes on.

use std::collections::BTreeSet;

use companion_licht::Material;
use klappe_sucher::Sheet as Stills;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

impl Session {
    /// Removes the projects from this phone. A failure is logged; that project stays as it is.
    pub(crate) fn drop_projects(&mut self, projects: &[Uuid]) {
        for project in projects {
            if let Err(e) = self.drop_project(*project) {
                eprintln!("deleted project {project} not removed: {e}");
            }
        }
    }

    fn drop_project(&mut self, project: Uuid) -> Result<(), ServiceError> {
        let stored = self.heads().stored().keys().copied();
        let (ids, others): (Vec<Uuid>, Vec<Uuid>) =
            stored.partition(|id| self.heads().root(*id) == project);

        for file in self.files_only_of(&ids, &others)? {
            self.store().forget_media(&file)?;
        }
        self.forget_settings(&ids)?;
        for id in &ids {
            self.drop_project_file::<Stills>(*id)?;
            self.drop_project_file::<Material>(*id)?;
        }

        self.drop_docs(&ids)
    }

    /// The files of `ids` but for those of `others`: deleted and taken anew from its folder, a
    /// project has the same pictures. While a document cannot be read nobody knows which, and
    /// all stays.
    fn files_only_of(
        &self,
        ids: &[Uuid],
        others: &[Uuid],
    ) -> Result<BTreeSet<String>, ServiceError> {
        if let Some(name) = self.heads().unreadable().first() {
            return Err(ServiceError::Unknown {
                what: "document",
                name: name.clone(),
            });
        }

        let kept = self.files_of_all(others)?;
        let mut files = self.files_of_all(ids)?;
        files.retain(|file| !kept.contains(file));

        Ok(files)
    }

    fn files_of_all(&self, projects: &[Uuid]) -> Result<BTreeSet<String>, ServiceError> {
        let mut files = BTreeSet::new();
        for project in projects {
            files.extend(self.files_of(*project)?);
        }

        Ok(files)
    }

    /// What the app keeps by project beside its data: link, copy, account, closes, settings.
    fn forget_settings(&mut self, ids: &[Uuid]) -> Result<(), ServiceError> {
        for id in ids {
            self.store().drop_klappe(&id.to_string())?;
        }
        self.forget_links(ids)?;
        self.forget_sync(ids)?;
        self.forget_accounts(ids)?;
        self.forget_closes(ids)?;
        self.forget_finders(ids)?;

        self.forget_light(ids)
    }

    /// The files in the media folder that belong to the project. An error where a document cannot
    /// be read: nobody knows what is in it.
    fn files_of(&self, project: Uuid) -> Result<BTreeSet<String>, ServiceError> {
        let mut files = self.vfx_files(project)?;
        files.extend(self.sucher_files(project)?);
        files.extend(self.lut_files(project)?);

        Ok(files)
    }
}
