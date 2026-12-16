//! The Sucher's share of the trash (`crate::trash`): the deleted stills of every living project.

use klappe_sucher::Sheet;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::picture_name;
use crate::error::ServiceError;
use crate::session::Session;
use crate::trash::{entry_id, TrashKind, Trashed};

/// What can be deleted here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Still,
}

impl Kind {
    pub(crate) fn key(self) -> &'static str {
        match self {
            Kind::Still => "ui.trash.kind.still",
        }
    }
}

impl Session {
    /// A project whose stills cannot be read has none here; its document stays as it is.
    pub(crate) fn sucher_trash(&self) -> Vec<Trashed> {
        let mut out = Vec::new();
        for project in self.heads().living() {
            let Ok(sheet) = self.project_file::<Sheet>(project.id) else {
                continue;
            };
            for still in &sheet.stills {
                let Some(deleted) = still.deleted.v else {
                    continue;
                };
                let label = match still.name.v.as_str() {
                    "" => self.focal_text(still.focal_mm),
                    name => name.to_string(),
                };
                out.push(Trashed {
                    project: project.id,
                    project_name: project.name.v.clone(),
                    kind: TrashKind::Sucher(Kind::Still),
                    key: still.id.to_string(),
                    label,
                    day: None,
                    deleted,
                    file: Some(picture_name(still.id)),
                    // Until the server holds it, this file is the only copy.
                    keep_file: still.born.device() == self.device(),
                });
            }
        }

        out
    }

    /// The pictures of the project's stills.
    pub(crate) fn sucher_files(&self, project: Uuid) -> Result<Vec<String>, ServiceError> {
        let sheet: Sheet = self.project_file(project)?;

        Ok(sheet.stills.iter().map(|s| picture_name(s.id)).collect())
    }

    pub(crate) fn sucher_restore(&mut self, project: Uuid, key: &str) -> Result<(), ServiceError> {
        let id = entry_id(key)?;
        // Joined into an older one since: its stills are there.
        let project = self.heads().root(project);
        self.edit_project_file(project, |sheet: &mut Sheet, now| {
            sheet.restore_still(id, now)
        })?;
        self.record_deletions();

        Ok(())
    }
}
