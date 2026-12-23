//! The link of a project to a Klappe project on the account, and the copy of that Klappe
//! project on the device (ARCHITECTURE.md, "Sync with Klappe"). The link names a folder on
//! this device's account, so it stays on the device (`klappe.yaml`), out of every backup.
//!
//! ```text
//! klappe_link ──folder──▶ Connection::fetch_klappe ──KlappeFiles──▶ Session::keep_klappe
//!  (session)               (beside the pages)                       (session: store stages,
//!                                                                    klappe-store reads, kept)
//! ```
//!
//! A copy of the format before (fetched, or lying since an earlier app) is converted where it
//! lies before it is read, as Klappe does when it opens a project; the server's files stay.

use std::collections::BTreeMap;
use std::path::Path;

use klappe_remote::Fetched;
use klappe_store::Loaded;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::account::Connection;
use crate::error::ServiceError;
use crate::memo::{self, Memo};
use crate::session::Session;

/// What the Companion never reads of a Klappe project: images and photos, the team (personal
/// data), locked script versions and the set data (synced on its own). Hidden ones (Klappe's
/// backups) are left out too.
const SKIP: [&str; 6] = [
    "bilder",
    "fotos",
    "personen.toml",
    "kontakte.toml",
    "drehbuch/fassungen",
    "unterwegs",
];

/// The Klappe folder of each linked project, by project id.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Links {
    projects: BTreeMap<Uuid, String>,
}

impl Memo for Links {
    const DOC: &'static str = "klappe";
}

/// A project and the folder of its Klappe project, relative to the account's address
/// (`Filme/Wartburg.klappe`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KlappeLink {
    pub project: Uuid,
    pub folder: String,
}

/// A Klappe project as fetched, on its way from the network to the session.
#[derive(Debug)]
pub struct KlappeFiles {
    link: KlappeLink,
    files: Vec<Fetched>,
}

impl Session {
    /// The link of the project shown; `None` when it has none. A link follows its project
    /// when a join (a sync) puts it under an older one.
    pub fn klappe_link(&self) -> Result<Option<KlappeLink>, ServiceError> {
        let Some(project) = self.current() else {
            return Ok(None);
        };
        let links = self.links();

        Ok(self.link_of(&links, project))
    }

    /// Links the project shown to the Klappe project in `folder` of the account.
    pub fn link_klappe(&mut self, folder: &str) -> Result<(), ServiceError> {
        let current = self.current().ok_or(ServiceError::NoProject)?;
        let folder = folder.trim().trim_matches('/');
        if folder.is_empty() {
            return Err(ServiceError::NoFolderGiven);
        }

        // The copy of another folder would offer the shots of the wrong Klappe project. It
        // goes first, also when the folder before is not known (no link, or an unreadable one):
        // cut short, the link stays the old one, never the copy of the old folder.
        let mut links = self.links();
        let project = self.link_of(&links, current).map_or(current, |l| l.project);
        let before = links.projects.insert(project, folder.to_string());
        if before.as_deref() != Some(folder) {
            self.store().drop_klappe(&project.to_string())?;
        }
        memo::write(self.store(), &links)?;
        Ok(())
    }

    /// Whether `link` is still saved as it is: a fetch for a changed one belongs elsewhere.
    pub(crate) fn link_holds(&self, link: &KlappeLink) -> Result<bool, ServiceError> {
        let folder = self.links().projects.get(&link.project).cloned();
        Ok(folder.as_ref() == Some(&link.folder))
    }

    /// The link whose project is shown as `project`: its own first, else that of the oldest
    /// project joined into it, so linked projects joined always keep the same one.
    fn link_of(&self, links: &Links, project: Uuid) -> Option<KlappeLink> {
        self.entry_of(&links.projects, project)
            .map(|(id, folder)| KlappeLink {
                project: *id,
                folder: folder.clone(),
            })
    }

    /// The entry of `by_project` that belongs to the project shown as `project`: its own, else
    /// that of the oldest project joined into it.
    pub(crate) fn entry_of<'a, T>(
        &self,
        by_project: &'a BTreeMap<Uuid, T>,
        project: Uuid,
    ) -> Option<(&'a Uuid, &'a T)> {
        let shown = |id: &Uuid| self.heads().root(*id);
        let born = |id: &Uuid| self.heads().stored().get(id).map(|p| p.born);
        let own = by_project.get_key_value(&project);
        let joined = || {
            let mut found: Vec<_> = by_project
                .iter()
                .filter(|(id, _)| shown(id) == project)
                .collect();
            found.sort_by_key(|(id, _)| (born(id), **id));
            found.into_iter().next()
        };

        own.or_else(joined)
    }

    /// Takes a fetched Klappe project as the project's copy, once it reads; an unreadable or
    /// newer one is refused and the last copy stays in use.
    /// A fetch whose link changed meanwhile is refused: it belongs to another folder.
    pub fn keep_klappe(&self, fetched: KlappeFiles) -> Result<(), ServiceError> {
        if !self.link_holds(&fetched.link)? {
            return Err(ServiceError::LinkChanged);
        }

        let id = fetched.link.project.to_string();
        let files: Vec<(String, Vec<u8>)> = fetched
            .files
            .into_iter()
            .map(|f| (f.path, f.bytes))
            .collect();

        let staged = self.store().stage_klappe(&id, &files)?;
        if let Err(e) = read_copy(&staged) {
            self.store().unstage_klappe(&id)?;
            return Err(e.into());
        }
        self.store().keep_klappe(&id)?;
        Ok(())
    }

    /// The copy of the Klappe project linked to `project`, read; `None` before the first fetch.
    pub(crate) fn klappe(&self, project: Uuid) -> Result<Option<Loaded>, ServiceError> {
        let Some(dir) = self.store().klappe_dir(&project.to_string())? else {
            return Ok(None);
        };
        Ok(Some(read_copy(&dir)?))
    }

    /// The copy of the linked Klappe project, or `None` without a link, before the first fetch
    /// and when it cannot be read: recording never waits for Klappe (the reason goes to the
    /// log).
    pub(crate) fn klappe_copy(&self) -> Option<Loaded> {
        let loaded = match self.klappe_link() {
            Ok(Some(link)) => self.klappe(link.project),
            Ok(None) => return None,
            Err(e) => Err(e),
        };
        match loaded {
            Ok(loaded) => loaded,
            Err(e) => {
                eprintln!("locations of the Klappe copy unreadable: {e}");
                None
            }
        }
    }

    fn links(&self) -> Links {
        memo::read_or_default(self.store())
    }

    pub(crate) fn forget_links(&self, ids: &[Uuid]) -> Result<(), ServiceError> {
        memo::change(self.store(), |links: &mut Links| {
            links.projects.retain(|id, _| !ids.contains(id));
        })
    }
}

impl Connection {
    /// Fetches the linked Klappe project's files, all but what the Companion never reads.
    pub fn fetch_klappe(&self, link: &KlappeLink) -> Result<KlappeFiles, ServiceError> {
        let files = self
            .client()
            .fetch_tree(&link.folder, skipped)?
            .ok_or(ServiceError::NoKlappe)?;

        Ok(KlappeFiles {
            link: link.clone(),
            files,
        })
    }
}

/// Reads the copy in `dir`, bringing one of the format before into today's first.
fn read_copy(dir: &Path) -> Result<Loaded, klappe_store::StoreError> {
    klappe_store::convert_older(dir)?;
    klappe_store::load(dir)
}

/// Whether a path in a Klappe project (`bilder`, `szenen/a.json`) is left out of the copy.
fn skipped(path: &str) -> bool {
    let hidden = path.split('/').any(|part| part.starts_with('.'));
    hidden || SKIP.contains(&path)
}

#[cfg(test)]
impl KlappeFiles {
    pub(crate) fn new(link: &KlappeLink, files: Vec<Fetched>) -> Self {
        Self {
            link: link.clone(),
            files,
        }
    }
}

/// The link of the project shown, as the page shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct KlappeView {
    /// The Klappe project's folder on the account; empty without a link.
    pub folder: String,
    /// How many shots its copy offers; 0 before the first sync.
    pub shots: usize,
}

impl Session {
    /// The link of the project shown and what its copy holds.
    pub fn klappe_view(&self) -> Result<KlappeView, ServiceError> {
        let Some(link) = self.klappe_link()? else {
            return Ok(KlappeView::default());
        };

        Ok(KlappeView {
            folder: link.folder,
            shots: self.shot_count()?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copy_leaves_out_images_versions_set_data_and_hidden() {
        for path in [
            "bilder",
            "drehbuch/fassungen",
            "unterwegs",
            "fotos",
            "personen.toml",
            "kontakte.toml",
            ".sicherung",
            "a/.x",
        ] {
            assert!(skipped(path), "{path}");
        }
        for path in [
            "projekt.toml",
            "szenen",
            "drehbuch",
            "breakdown/szenen/a.toml",
        ] {
            assert!(!skipped(path), "{path}");
        }
    }
}
