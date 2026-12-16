//! The media step of the sync (LF-79): after this device's file went up, the files of its
//! media go up and those of the other devices come down. A failure ends only this step; a
//! file the server refuses neither stops the others nor the other phase; a lost connection
//! ends the phase.
//!
//! ```text
//! unterwegs/<module>/medien/<device>/<id>.<ext>      written once by its device, never changed
//!   upload    list medien/<own>/, PUT each own living file the server lacks
//!   download  GET medien/<born.device>/<id>.<ext> for each living medium without a local
//!             file; 404 is "not there yet", the next sync tries again
//! ```
//! There is no way to cancel a running sync, so the step stays short by the size of the
//! files (a photo is about 0.5 MB; each module says how large its files may be).

use std::collections::BTreeSet;

use companion_store::Store;
use klappe_datenblatt::DeviceId;
use klappe_remote::{Client, Condition, Entry, EntryKind, RemoteError};
use serde::{Deserialize, Serialize};

use crate::error::ServiceError;
use crate::memo::{self, Memo};

/// Below `unterwegs/<module>/`: `medien/<device>/<id>.<ext>`.
const MEDIA_FOLDER: &str = "medien";

/// A living medium of another device: whose file it is, and its file name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MediaRef {
    pub(crate) device: DeviceId,
    pub(crate) name: String,
}

/// The files of a module's living media in a project: this device's to upload, the others' to
/// fetch.
#[derive(Debug)]
pub(crate) struct MediaPlan {
    /// `…/unterwegs/<module>/medien`.
    folder: String,
    /// A larger file of another device is left out.
    max_bytes: u64,
    pub(crate) mine: Vec<String>,
    pub(crate) others: Vec<MediaRef>,
}

impl MediaPlan {
    /// Nothing to move yet; `module` is the module's folder in the project.
    pub(crate) fn new(module: &str, max_bytes: u64) -> Self {
        Self {
            folder: format!("{module}/{MEDIA_FOLDER}"),
            max_bytes,
            mine: Vec::new(),
            others: Vec::new(),
        }
    }

    fn of_device(&self, device: DeviceId) -> String {
        format!("{}/{device}", self.folder)
    }
}

/// What the media step does with the server.
pub(crate) trait MediaRemote {
    fn list(&self, folder: &str) -> Result<Option<Vec<Entry>>, RemoteError>;
    fn get(&self, path: &str) -> Result<Option<Vec<u8>>, RemoteError>;
    fn put(&self, path: &str, bytes: &[u8]) -> Result<(), RemoteError>;
    fn make_folder(&self, folder: &str) -> Result<(), RemoteError>;
}

impl MediaRemote for Client {
    fn list(&self, folder: &str) -> Result<Option<Vec<Entry>>, RemoteError> {
        Client::list(self, folder)
    }

    fn get(&self, path: &str) -> Result<Option<Vec<u8>>, RemoteError> {
        Client::get(self, path)
    }

    fn put(&self, path: &str, bytes: &[u8]) -> Result<(), RemoteError> {
        // Media names are this device's own and unique: no condition, as before D-73.
        Client::put(self, path, bytes, Condition::Any).map(|_| ())
    }

    fn make_folder(&self, folder: &str) -> Result<(), RemoteError> {
        Client::make_folder(self, folder)
    }
}

/// The names of this device's media files the server is known to hold: the purge of LF-63 removes
/// an own file of a project still here only then. The server does not forget a file, so a name goes
/// only with its project. Never in a backup or export.
#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Held {
    #[serde(default)]
    files: BTreeSet<String>,
}

impl Memo for Held {
    const DOC: &'static str = "medienserver";
}

impl Held {
    /// The record; a missing or unreadable one holds nothing, so no file is removed.
    pub(crate) fn load(store: &Store) -> Self {
        memo::read_or_default(store)
    }

    pub(crate) fn has(&self, name: &str) -> bool {
        self.files.contains(name)
    }

    /// Takes out the files of a project that leaves the phone.
    pub(crate) fn forget(store: &Store, names: &BTreeSet<String>) -> Result<(), ServiceError> {
        memo::change(store, |held: &mut Self| {
            held.files.retain(|name| !names.contains(name));
        })
    }

    /// Adds `names` and writes the record, when something is new.
    pub(crate) fn keep(store: &Store, names: &[String]) -> Result<(), ServiceError> {
        let mut held = Self::load(store);
        let before = held.files.len();
        held.files.extend(names.iter().cloned());
        if held.files.len() == before {
            return Ok(());
        }

        memo::write(store, &held)
    }
}

/// The media files still to move after the step, and the own ones the server holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Waiting {
    pub(crate) up: usize,
    pub(crate) down: usize,
    /// Files this step fetched.
    pub(crate) came: usize,
    /// Own files seen on the server or put there by this step.
    pub(crate) held: Vec<String>,
}

/// What the media step needs: the files, this device and what each module moves, ready for a
/// thread.
#[derive(Debug)]
pub(crate) struct MediaStep {
    pub(crate) store: Store,
    pub(crate) device: DeviceId,
    pub(crate) plans: Vec<MediaPlan>,
}

/// Whether the connection or the login failed: the next file would wait out the same timeout,
/// so the phase ends. A refusal of one file (404, 507) leaves the others their turn.
fn lost(e: &RemoteError) -> bool {
    matches!(e, RemoteError::Network(_) | RemoteError::Login)
}

impl MediaStep {
    /// Runs the step; a failure is logged and what was not moved counts as waiting.
    pub(crate) fn run(&self, remote: &impl MediaRemote) -> Waiting {
        let mut all = Waiting::default();
        for plan in &self.plans {
            let mut waiting = Waiting::default();
            if let Err(e) = self.move_files(plan, remote, &mut waiting) {
                eprintln!("media not synced: {e}");
            }
            all.up += waiting.up;
            all.down += waiting.down;
            all.came += waiting.came;
            all.held.extend(waiting.held);
        }

        all
    }

    fn move_files(
        &self,
        plan: &MediaPlan,
        remote: &impl MediaRemote,
        waiting: &mut Waiting,
    ) -> Result<(), ServiceError> {
        let own = self.local(&plan.mine)?;
        waiting.up = own.len();
        // An own file lacking here is not waiting: the server may never have had it.
        waiting.down = self
            .missing_here(plan)?
            .iter()
            .filter(|o| o.device != self.device)
            .count();

        // A failed upload must not keep the downloads from running.
        if let Err(e) = self.upload(plan, remote, &own, waiting) {
            eprintln!("media not uploaded: {e}");
        }

        self.download(plan, remote, waiting)
    }

    /// The names of `names` whose file is on this device.
    fn local(&self, names: &[String]) -> Result<Vec<String>, ServiceError> {
        let mut found = Vec::new();
        for name in names {
            if self.store.media_path(name)?.is_some() {
                found.push(name.clone());
            }
        }

        Ok(found)
    }

    /// The media of other devices whose file this device lacks.
    fn missing_here<'a>(&self, plan: &'a MediaPlan) -> Result<Vec<&'a MediaRef>, ServiceError> {
        let mut missing = Vec::new();
        for other in &plan.others {
            if self.store.media_path(&other.name)?.is_none() {
                missing.push(other);
            }
        }

        Ok(missing)
    }

    /// Puts each of `own` the server lacks; the list of the folder is one request.
    fn upload(
        &self,
        plan: &MediaPlan,
        remote: &impl MediaRemote,
        own: &[String],
        waiting: &mut Waiting,
    ) -> Result<(), ServiceError> {
        if own.is_empty() {
            return Ok(());
        }

        let folder = plan.of_device(self.device);
        let there = match remote.list(&folder)? {
            Some(entries) => entries,
            None => {
                remote.make_folder(&folder)?;
                Vec::new()
            }
        };
        let on_server = |name: &String| {
            there
                .iter()
                .any(|e| e.kind == EntryKind::File && &e.name == name)
        };
        waiting.held = own.iter().filter(|n| on_server(n)).cloned().collect();
        let missing: Vec<&String> = own.iter().filter(|n| !on_server(n)).collect();
        waiting.up = missing.len();

        for name in missing {
            let Some(bytes) = self.store.read_media(name)? else {
                continue;
            };
            // One file the server refuses leaves the others their turn.
            if let Err(e) = remote.put(&format!("{folder}/{name}"), &bytes) {
                eprintln!("medium {name} not uploaded: {e}");
                if lost(&e) {
                    break;
                }
                continue;
            }
            waiting.up -= 1;
            waiting.held.push(name.clone());
        }

        Ok(())
    }

    /// Gets each file of another device this device lacks; one not there yet stays waiting.
    fn download(
        &self,
        plan: &MediaPlan,
        remote: &impl MediaRemote,
        waiting: &mut Waiting,
    ) -> Result<(), ServiceError> {
        for other in self.missing_here(plan)? {
            let path = format!("{}/{}", plan.of_device(other.device), other.name);
            let bytes = match remote.get(&path) {
                Ok(Some(bytes)) => bytes,
                Ok(None) => continue,
                Err(e) => {
                    eprintln!("medium {} not downloaded: {e}", other.name);
                    if lost(&e) {
                        break;
                    }
                    continue;
                }
            };
            if bytes.len() as u64 > plan.max_bytes {
                eprintln!("medium {} too big, left out", other.name);
                continue;
            }

            if let Err(e) = self.store.put_media(&other.name, &bytes) {
                eprintln!("medium {} not kept: {e}", other.name);
                continue;
            }
            waiting.came += 1;
            if other.device != self.device {
                waiting.down -= 1;
            }
        }

        Ok(())
    }
}
