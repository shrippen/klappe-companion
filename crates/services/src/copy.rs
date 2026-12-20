//! Backup of all projects, the safety copies of the app's `auto/` folder, and import of a
//! backup.

use std::path::PathBuf;

use serde::Serialize;
use uuid::Uuid;

use crate::backup::{without, Backup, Rest};
use crate::error::ServiceError;
use crate::project::Offer;
use crate::session::Session;
use crate::vfx::{import_mode, off_fields};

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
    /// Both are joined: per value the later change wins; no project is deleted by it (LF-61).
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

/// A safety copy of the device's data (the app's `auto/` folder).
#[derive(Debug, Serialize)]
pub struct SafetyCopy {
    pub name: String,
    /// When it was made: `2026-12-03 21:30:00`.
    pub at: String,
}

/// When a safety copy is made.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AutoCopy {
    /// At start, if none was made today.
    Daily,
    /// Before an import replaces the data.
    BeforeReplace,
}

impl Session {
    /// Writes all projects as one JSON file into the outbox (LF-61), named with date and
    /// time; a second one in the same minute does not replace the first.
    pub fn backup(&self) -> Result<PathBuf, ServiceError> {
        let json = self.backup_text()?;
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
        if self.heads().stored().is_empty() {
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
            .put_auto(&name, self.backup_text()?.as_bytes())?;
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
    pub fn import(&mut self, file: &str, mode: &str) -> Result<Imported, ServiceError> {
        let text = self.outbox_text(file)?;
        let off = self.join_backup(&text, import_mode(mode)?)?;

        Ok(Imported {
            off,
            offers: self.join_offers(),
        })
    }

    /// Fails as `import` does when the file is no backup this app reads; changes nothing. The page
    /// asks before it steps back to the start page.
    pub fn check_backup(&self, file: &str) -> Result<(), ServiceError> {
        Backup::read(&self.outbox_text(file)?)?;

        Ok(())
    }

    fn outbox_text(&self, file: &str) -> Result<String, ServiceError> {
        let bytes = self.store().read_outbox(file)?;

        String::from_utf8(bytes).map_err(|_| ServiceError::NotBackup)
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
        let backup = Backup::read(text)?;
        if mode == ImportMode::Replace {
            self.auto_backup(AutoCopy::BeforeReplace)?;
        }
        self.take_backup(backup, mode)?;

        let ids: Vec<String> = off_fields(self).into_iter().map(|id| id.0).collect();

        Ok(self.field_labels(&ids))
    }

    /// Takes the projects out of the copies in `auto/`: those of their own documents go, a backup
    /// is written anew without them, and one that holds no other goes too. One this app cannot read
    /// stays as it is.
    pub(crate) fn forget_copies(&self, ids: &[Uuid]) -> Result<(), ServiceError> {
        self.store().drop_half_auto()?;
        for name in self.store().auto_names()? {
            if ids.iter().any(|id| name.contains(&id.to_string())) {
                self.store().remove_auto(&name)?;
                continue;
            }
            if safety_copy(&name).is_none() {
                continue;
            }

            let bytes = self.store().read_auto(&name)?;
            match without(&bytes, ids) {
                Ok(Rest::Same) => {}
                Ok(Rest::Less(text)) => self.store().put_auto(&name, text.as_bytes())?,
                Ok(Rest::Nothing) => self.store().remove_auto(&name)?,
                Err(e) => eprintln!("safety copy {name} unreadable, kept: {e}"),
            }
        }

        Ok(())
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
