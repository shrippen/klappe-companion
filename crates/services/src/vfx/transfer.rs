//! Export of a day, backup of the whole sheet, and import of a backup.

use std::collections::BTreeSet;
use std::path::PathBuf;

use companion_vfx::{backup_json, day_zip, day_zip_stem, merge_projects, read_as_one, restore};
use serde::Serialize;
use uuid::Uuid;

use super::views::OpenItem;
use crate::error::ServiceError;
use crate::session::{Session, Stale};

const ZIP_EXT: &str = "zip";
const BACKUP_PREFIX: &str = "klappe-companion-backup-";
const BACKUP_EXT: &str = "json";
const AUTO_PREFIX: &str = "auto-";
/// How many safety copies are kept; the oldest are deleted.
const AUTO_KEEP: usize = 7;

/// What an import does with the data on this device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportMode {
    /// The backup becomes the data.
    Replace,
    /// Both are joined: per value the later change wins, deletions hold (LF-61).
    Merge,
}

/// When a safety copy is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AutoCopy {
    /// At start, if none was made today.
    Daily,
    /// Before an import replaces the data.
    BeforeReplace,
}

/// A finished export: the file in the outbox and what is still open (LF-60).
#[derive(Debug, Serialize)]
pub struct Export {
    pub path: PathBuf,
    pub gaps: Vec<OpenItem>,
}

impl Session {
    /// Writes the day's ZIP (LF-60) into the outbox as `<Projekt>_<Drehtag>.zip`; a name in use gets `-2`, ...
    pub fn export_day(&self, day: Uuid) -> Result<Export, ServiceError> {
        let sheet = self.sheet();
        let bytes = day_zip(sheet, day)?;
        let name = day_zip_stem(&sheet.project.v, sheet.day(day)?);
        let path = self
            .store()
            .put_outbox_new(&format!("{name}.{ZIP_EXT}"), &bytes)?;

        Ok(Export {
            path,
            gaps: self.open_items(day)?,
        })
    }

    /// Writes all projects as one JSON file into the outbox (LF-61), named with date and
    /// time; a second one in the same minute does not replace the first.
    pub fn backup(&self) -> Result<PathBuf, ServiceError> {
        let json = backup_json(self.stored())?;
        let at = self.now().local();
        let name = format!(
            "{BACKUP_PREFIX}{}-{:02}{:02}.{BACKUP_EXT}",
            at.date(),
            at.hour(),
            at.minute()
        );

        Ok(self.store().put_outbox_new(&name, json.as_bytes())?)
    }

    /// Writes a safety copy of all projects into the app's own `auto/` folder (same format
    /// as the backup, not shared) and deletes all but the newest `AUTO_KEEP`. `Daily` does
    /// nothing if today has a copy; a device without a project has nothing to copy.
    pub(crate) fn auto_backup(&self, when: AutoCopy) -> Result<(), ServiceError> {
        if self.stored().is_empty() {
            return Ok(());
        }

        let at = self.now().local();
        let day = format!("{AUTO_PREFIX}{}", at.date());
        let mut names = self.store().auto_names()?;
        names.retain(|n| n.starts_with(AUTO_PREFIX));
        if when == AutoCopy::Daily && names.iter().any(|n| n.starts_with(&day)) {
            return Ok(());
        }

        let name = format!(
            "{day}-{:02}{:02}{:02}.{BACKUP_EXT}",
            at.hour(),
            at.minute(),
            at.second()
        );
        self.store()
            .put_auto(&name, backup_json(self.stored())?.as_bytes())?;
        if !names.contains(&name) {
            names.push(name.clone());
        }

        // Names sort by date and time, so the oldest come first. The copy just written
        // stays even when a clock set back makes it the oldest.
        names.sort();
        let surplus = names.len().saturating_sub(AUTO_KEEP);
        let others = names.iter().filter(|n| **n != name);
        for old in others.take(surplus) {
            self.store().remove_auto(old)?;
        }

        Ok(())
    }

    /// Reads a backup the platform copied into the outbox: it replaces all projects, or is
    /// merged into them (LF-61). Gives the ids of the fields that count as switched off now,
    /// in any project, because their export key clashes with an earlier field's.
    pub fn import(&mut self, file: &str, mode: ImportMode) -> Result<Vec<String>, ServiceError> {
        let bytes = self.store().read_outbox(file)?;
        let text = String::from_utf8(bytes).map_err(|_| ServiceError::NotText)?;
        let backup = restore(&text)?;
        if mode == ImportMode::Replace {
            self.auto_backup(AutoCopy::BeforeReplace)?;
        }
        let (next, stale) = match mode {
            ImportMode::Replace => (backup, Stale::Remove),
            ImportMode::Merge => (merge_projects(self.stored(), &backup), Stale::Keep),
        };
        let off: BTreeSet<_> = read_as_one(&next)
            .iter()
            .flat_map(|s| s.template.effective_off())
            .collect();
        self.replace_sheets(next, stale)?;

        Ok(off.into_iter().map(|id| id.0).collect())
    }
}
