//! A module's project document shared with the other devices (E-19): each device writes its own
//! file into `unterwegs/<folder>/`, and what the document holds is what all of them together say.
//!
//! ```text
//! unterwegs/<folder>/*.yaml ─► read ─► joined with the document here ─► saved ─► this device's file
//!                                └► cannot be read: named, left alone
//! ```

use klappe_datenblatt::Mark;
use klappe_remote::Fetched;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::klappe::KlappeLink;
use crate::project_file::ProjectFile;
use crate::session::{shown_ids, Session};

pub(crate) trait SharedFile: ProjectFile + Clone + PartialEq {
    /// The folder of the device files inside a Klappe project: `unterwegs/sucher`.
    const FOLDER: &'static str;

    /// Reads a device file; one with Git conflict markers or a newer schema is refused.
    fn read(text: &str) -> Result<Self, ServiceError>;

    /// This device's file.
    fn write(&self) -> Result<String, ServiceError>;
}

/// The folder of the module's device files on the server.
pub(crate) fn folder<T: SharedFile>(link: &KlappeLink) -> String {
    format!("{}/{}", link.folder, T::FOLDER)
}

/// What came of the device files.
pub(crate) struct Taken {
    /// Files left alone: Git conflict markers, a newer schema, unreadable.
    pub(crate) refused: Vec<String>,
    /// This device's file; none when there is nothing to share, or its own was left alone.
    pub(crate) own: Option<Vec<u8>>,
    /// There is something to share that this sync does not bring up.
    pub(crate) left_out: bool,
}

impl Session {
    /// Joins the device files into the linked project's document and makes this device's file;
    /// `own` is the name of that. A document that cannot be read or saved here is left as it is
    /// and not uploaded: the data of the other modules goes on.
    pub(crate) fn take_files<T: SharedFile>(
        &mut self,
        project: Uuid,
        files: Vec<Fetched>,
        own: &str,
    ) -> Taken {
        let module = T::FOLDER.rsplit('/').next().unwrap_or_default();
        let mut refused = Vec::new();
        let mut own_ok = true;
        let mut incoming = Vec::new();
        for file in files {
            match read::<T>(&file) {
                Ok(one) => incoming.push(one),
                Err(e) => {
                    eprintln!("device file {module}/{} left alone: {e}", file.path);
                    own_ok &= file.path != own;
                    refused.push(format!("{module}/{}", file.path));
                }
            }
        }

        let joined = self.join_files(project, incoming);
        if let Err(e) = &joined {
            eprintln!("{} not synced: {e}", T::FOLDER);
            refused.push(format!("{module}/{own}"));
        }
        let left_out = joined.is_err() || !own_ok;

        Taken {
            refused,
            own: joined.ok().flatten().filter(|_| own_ok),
            left_out,
        }
    }

    fn join_files<T: SharedFile>(
        &mut self,
        project: Uuid,
        incoming: Vec<T>,
    ) -> Result<Option<Vec<u8>>, ServiceError> {
        let id = self.project_root(project);
        let before = self.project_file::<T>(id)?;
        let joined = incoming.into_iter().fold(before.clone(), T::joined);
        if joined != before {
            self.save_project_file(id, &joined)?;
        }
        if joined == T::default() {
            return Ok(None);
        }

        Ok(Some(joined.write()?.into_bytes()))
    }

    /// The highest mark of the linked project's document.
    pub(crate) fn file_high<T: SharedFile>(&self, project: Uuid) -> Mark {
        self.project_file::<T>(self.project_root(project))
            .map_or(Mark::ZERO, |file| file.high())
    }

    /// The project shown for `project`, whose id its documents carry.
    pub(crate) fn project_root(&self, project: Uuid) -> Uuid {
        shown_ids(self.stored())(project)
    }
}

fn read<T: SharedFile>(file: &Fetched) -> Result<T, ServiceError> {
    let text = std::str::from_utf8(&file.bytes).map_err(|_| ServiceError::NotText)?;

    T::read(text)
}
