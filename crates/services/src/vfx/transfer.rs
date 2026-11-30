//! Export of a run, backup of the whole sheet, and import of a backup.

use std::path::PathBuf;

use companion_vfx::{backup_json, merge, restore, run_folder, run_zip};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::views::GapView;
use crate::error::ServiceError;
use crate::session::Session;

const ZIP_EXT: &str = "zip";
const BACKUP_PREFIX: &str = "klappe-companion-backup-";
const BACKUP_EXT: &str = "json";

/// What an import does with the sheet in use.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImportMode {
    /// The backup becomes the sheet.
    Replace,
    /// By id: new entries are added, newer ones win (LF-72).
    Merge,
}

/// A finished export: the file in the outbox and the required fields still open (LF-61).
#[derive(Debug, Serialize)]
pub struct Export {
    pub path: PathBuf,
    pub gaps: Vec<GapView>,
}

impl Session {
    /// Writes the run's ZIP (LF-70) into the outbox as `<run name>.zip`.
    pub fn export_run(&self, run: Uuid) -> Result<Export, ServiceError> {
        let sheet = self.sheet();
        let bytes = run_zip(sheet, run)?;
        let name = run_folder(sheet.run(run)?);
        let path = self
            .store()
            .put_outbox(&format!("{name}.{ZIP_EXT}"), &bytes)?;

        Ok(Export {
            path,
            gaps: self.run_gaps(run)?,
        })
    }

    /// Writes all data as one JSON file into the outbox (LF-72).
    pub fn backup(&self) -> Result<PathBuf, ServiceError> {
        let json = backup_json(self.sheet())?;
        let date = self.now().local().date();
        let name = format!("{BACKUP_PREFIX}{date}.{BACKUP_EXT}");

        Ok(self.store().put_outbox(&name, json.as_bytes())?)
    }

    /// Reads a backup the platform copied into the outbox and applies it.
    pub fn import(&mut self, file: &str, mode: ImportMode) -> Result<(), ServiceError> {
        let bytes = self.store().read_outbox(file)?;
        let text = String::from_utf8(bytes).map_err(|_| ServiceError::NotText)?;
        let backup = restore(&text)?;

        self.edit(|sheet, _| {
            match mode {
                ImportMode::Replace => *sheet = backup,
                ImportMode::Merge => merge(sheet, backup),
            }

            Ok(())
        })
    }
}
