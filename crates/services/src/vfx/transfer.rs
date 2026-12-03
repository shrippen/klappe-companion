//! Export of a day, backup of the whole sheet, and import of a backup.

use std::collections::BTreeSet;
use std::path::PathBuf;

use companion_vfx::{
    backup_json, day_zip, day_zip_stem, merge_projects, read_as_one, restore, Entity, Sheet,
};
use serde::Serialize;
use uuid::Uuid;

use super::join::Offer;
use super::trash::SafetyCopy;
use super::views::OpenItem;
use crate::error::ServiceError;
use crate::session::{Session, Stale};

const ZIP_EXT: &str = "zip";
const BACKUP_PREFIX: &str = "klappe-companion-backup-";
const BACKUP_EXT: &str = "json";
const AUTO_PREFIX: &str = "auto-";
/// `HHMMSS` in the name of a safety copy.
const CLOCK_DIGITS: usize = 6;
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

/// What an import tells the page: the fields it switched off, by name, and the projects and
/// days of one name that can be joined now (LF-05).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Imported {
    pub off: Vec<String>,
    pub offers: Vec<Offer>,
}

/// What joining a safety copy tells the page: the fields it switched off, by name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Merged {
    pub off: Vec<String>,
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
    /// merged into them (LF-61).
    pub fn import(&mut self, file: &str, mode: ImportMode) -> Result<Imported, ServiceError> {
        let bytes = self.store().read_outbox(file)?;
        let text = String::from_utf8(bytes).map_err(|_| ServiceError::NotText)?;
        let off = self.join_backup(&text, mode)?;

        Ok(Imported {
            off,
            offers: self.join_offers(),
        })
    }

    /// Joins a safety copy of the `auto/` folder into the data, as an import in merge mode
    /// does, without a file dialog (LF-63). Only a copy that `safety_copies` lists.
    pub fn merge_copy(&mut self, name: &str) -> Result<Merged, ServiceError> {
        if !self.safety_copies().iter().any(|c| c.name == name) {
            return Err(ServiceError::Unknown {
                what: "safety copy",
                name: name.to_string(),
            });
        }

        let bytes = self.store().read_auto(name)?;
        let text = String::from_utf8(bytes).map_err(|_| ServiceError::NotText)?;

        let off = self.join_backup(&text, ImportMode::Merge)?;

        Ok(Merged { off })
    }

    /// Joins a backup into the data. Gives the names of the fields that count as switched off
    /// now because their export key clashes with an earlier field's; named by the current
    /// project's template, so a field only another project has is not named.
    fn join_backup(&mut self, text: &str, mode: ImportMode) -> Result<Vec<String>, ServiceError> {
        let backup = restore(text)?;
        if mode == ImportMode::Replace {
            self.auto_backup(AutoCopy::BeforeReplace)?;
        }
        let (next, stale) = match mode {
            ImportMode::Replace => (self.with_own_trash(backup), Stale::Remove),
            ImportMode::Merge => (merge_projects(self.stored(), &backup), Stale::Keep),
        };
        let off: BTreeSet<_> = read_as_one(&next)
            .iter()
            .flat_map(|s| s.template.effective_off())
            .collect();
        self.replace_sheets(next, stale)?;

        let ids: Vec<String> = off.into_iter().map(|id| id.0).collect();

        Ok(self.field_labels(&ids))
    }

    /// The safety copies of the `auto/` folder (backups, not the copies of unreadable
    /// documents), the newest first.
    pub(crate) fn safety_copies(&self) -> Vec<SafetyCopy> {
        let names = self.store().auto_names().unwrap_or_else(|e| {
            eprintln!("safety copies not listed: {e}");
            Vec::new()
        });
        let mut copies: Vec<SafetyCopy> = names.iter().filter_map(|n| safety_copy(n)).collect();
        copies.reverse();

        copies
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

/// `auto-2026-12-03-213000.json` as a copy made at `2026-12-03 21:30:00`; any other name is
/// no copy.
fn safety_copy(name: &str) -> Option<SafetyCopy> {
    let stem = name.strip_prefix(AUTO_PREFIX)?;
    let stem = stem.strip_suffix(&format!(".{BACKUP_EXT}"))?;
    let (date, clock) = stem.rsplit_once('-')?;
    let valid = date.parse::<jiff::civil::Date>().is_ok() && clock.len() == CLOCK_DIGITS;
    if !valid || !clock.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let at = format!("{date} {}:{}:{}", &clock[..2], &clock[2..4], &clock[4..]);

    Some(SafetyCopy {
        name: name.to_string(),
        at,
    })
}
