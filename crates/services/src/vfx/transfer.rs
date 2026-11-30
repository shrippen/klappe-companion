//! Export of a day, backup of the whole sheet, and import of a backup.

use std::path::PathBuf;

use companion_vfx::{backup_json, day_folder, day_zip, merge, restore};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::views::OpenItem;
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
    /// By id: new entries are added, newer ones win (LF-61).
    Merge,
}

/// A finished export: the file in the outbox and what is still open (LF-60).
#[derive(Debug, Serialize)]
pub struct Export {
    pub path: PathBuf,
    pub gaps: Vec<OpenItem>,
}

impl Session {
    /// Writes the day's ZIP (LF-60) into the outbox as `<Drehtag>.zip`.
    pub fn export_day(&self, day: Uuid) -> Result<Export, ServiceError> {
        let sheet = self.sheet();
        let bytes = day_zip(sheet, day)?;
        let name = day_folder(sheet.day(day)?);
        let path = self
            .store()
            .put_outbox(&format!("{name}.{ZIP_EXT}"), &bytes)?;

        Ok(Export {
            path,
            gaps: self.open_items(day)?,
        })
    }

    /// Writes all data as one JSON file into the outbox (LF-61).
    pub fn backup(&self) -> Result<PathBuf, ServiceError> {
        let json = backup_json(self.sheet())?;
        let date = self.now().local().date();
        let name = format!("{BACKUP_PREFIX}{date}.{BACKUP_EXT}");

        Ok(self.store().put_outbox(&name, json.as_bytes())?)
    }

    /// Reads a backup the platform copied into the outbox and applies it. Returns the ids
    /// of incoming fields a merge had to switch off because their export key clashes.
    pub fn import(&mut self, file: &str, mode: ImportMode) -> Result<Vec<String>, ServiceError> {
        let bytes = self.store().read_outbox(file)?;
        let text = String::from_utf8(bytes).map_err(|_| ServiceError::NotText)?;
        let backup = restore(&text)?;

        self.edit(|sheet, _| {
            let off = match mode {
                ImportMode::Replace => {
                    *sheet = backup;
                    Vec::new()
                }
                ImportMode::Merge => merge(sheet, backup),
            };

            Ok(off.into_iter().map(|f| f.0).collect())
        })
    }
}
