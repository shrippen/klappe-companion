//! Export of a day, backup of the whole sheet, and import of a backup.

use std::collections::BTreeSet;
use std::path::PathBuf;

use companion_vfx::{
    backup_json, day_folder, day_zip, merge_projects, read_as_one, restore, Entity, Sheet,
};
use serde::Serialize;
use uuid::Uuid;

use super::views::OpenItem;
use crate::error::ServiceError;
use crate::session::{Session, Stale};

const ZIP_EXT: &str = "zip";
const BACKUP_PREFIX: &str = "klappe-companion-backup-";
const BACKUP_EXT: &str = "json";
/// The file a replacing import writes first: what the device held (LF-63).
const ASIDE_PREFIX: &str = "klappe-companion-vor-ersetzen-";
const ASIDE_STAMP: &str = "%Y-%m-%d-%H%M%S";

/// What an import does with the data on this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    /// The backup becomes the data.
    Replace,
    /// Both are joined: per value the later change wins, deletions hold (LF-61).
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

    /// Writes all projects as one JSON file into the outbox (LF-61).
    pub fn backup(&self) -> Result<PathBuf, ServiceError> {
        let json = backup_json(self.stored())?;
        let date = self.now().local().date();
        let name = format!("{BACKUP_PREFIX}{date}.{BACKUP_EXT}");

        Ok(self.store().put_outbox(&name, json.as_bytes())?)
    }

    /// Reads a backup the platform copied into the outbox: it replaces all projects, or is
    /// merged into them (LF-61). Gives the ids of the fields that count as switched off now,
    /// in any project, because their export key clashes with an earlier field's.
    pub fn import(&mut self, file: &str, mode: ImportMode) -> Result<Vec<String>, ServiceError> {
        let bytes = self.store().read_outbox(file)?;
        let text = String::from_utf8(bytes).map_err(|_| ServiceError::NotText)?;
        let backup = restore(&text)?;
        let (next, stale) = match mode {
            ImportMode::Replace => {
                self.put_aside()?;

                (self.with_own_trash(backup), Stale::Remove)
            }
            ImportMode::Merge => (merge_projects(self.stored(), &backup), Stale::Keep),
        };
        let off: BTreeSet<_> = read_as_one(&next)
            .iter()
            .flat_map(|s| s.template.effective_off())
            .collect();
        self.replace_sheets(next, stale)?;

        Ok(off.into_iter().map(|id| id.0).collect())
    }

    /// Writes what the device holds as a backup file into the outbox, before a replacing
    /// import drops it: it can be imported again (LF-63).
    fn put_aside(&self) -> Result<(), ServiceError> {
        if self.stored().is_empty() {
            return Ok(());
        }

        let json = backup_json(self.stored())?;
        let at = self.now().local().strftime(ASIDE_STAMP);
        let name = format!("{ASIDE_PREFIX}{at}.{BACKUP_EXT}");
        self.store().put_outbox(&name, json.as_bytes())?;

        Ok(())
    }

    /// The projects of the backup, and the projects this device deleted that it does not
    /// hold: they stay in its trash.
    fn with_own_trash(&self, mut backup: Vec<Sheet>) -> Vec<Sheet> {
        let kept: Vec<Sheet> = self
            .stored()
            .iter()
            .filter(|s| s.is_deleted() && !s.shown() && !backup.iter().any(|b| b.id == s.id))
            .cloned()
            .collect();
        backup.extend(kept);

        backup
    }
}
