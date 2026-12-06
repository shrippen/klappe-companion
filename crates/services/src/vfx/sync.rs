//! The sync of the data sheet with the linked Klappe project (ARCHITECTURE.md, "Sync with
//! Klappe"; Klappe's FORMAT.md, "Daten vom Set"). The network steps run beside the pages;
//! merging and saving run on the session like any edit. The caller (the bridge) only walks
//! the four hand-overs and shows the end:
//!
//! ```text
//! Session::sync_start ─▶ SyncRun::fetch ─▶ Session::sync_take ─▶ SyncPut::run ─▶ SyncOutcome
//!  Qt: link, own file,    thread: the        Qt: copy kept; files   thread: own      key of a failure,
//!  connection             Klappe project     merged, joined to      file into        what the sync
//!                         and unterwegs/     the project; own       unterwegs/vfx/   found
//!                         vfx/*.yaml         file made
//! ```
//! Every device file of the folder belongs to the linked project, so what it holds is joined
//! into it. A file with Git conflict markers or a newer schema is named and left alone; when
//! it is this device's own, this device does not write it either.

use companion_remote::Fetched;
use klappe_datenblatt::{
    device_file, device_yaml, join_projects, merge_projects, read_device, Sheet, DEVICE_FOLDER,
};
use serde::Serialize;
use uuid::Uuid;

use crate::account::Connection;
use crate::error::ServiceError;
use crate::klappe::{KlappeFiles, KlappeLink};
use crate::session::shown_ids;
use crate::session::{Session, Stale};

const DEVICE_EXT: &str = ".yaml";
const NOT_UPLOADED_KEY: &str = "ui.error.klappe_not_uploaded";
const NO_COPY_KEY: &str = "ui.error.klappe_no_copy";

/// How a sync ended: the key of the text of a failure (empty for none) and what it found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyncOutcome {
    pub key: &'static str,
    pub report: Option<SyncReport>,
}

impl SyncOutcome {
    /// A failure: its English detail goes to the log, the key of its text to the page.
    fn failed(e: &ServiceError) -> Self {
        eprintln!("sync with Klappe failed: {e}");

        Self {
            key: e.key(),
            report: None,
        }
    }
}

/// A started sync: the link and a connection, ready for another thread.
#[derive(Debug)]
pub struct SyncRun {
    job: SyncJob,
    connection: Connection,
}

/// What came back from the network, on its way to the session.
#[derive(Debug)]
pub struct SyncFetched {
    connection: Connection,
    fetch: Result<SyncFetch, ServiceError>,
}

/// This device's file on its way to the server, with what the sync found.
#[derive(Debug)]
pub struct SyncPut {
    connection: Connection,
    upload: SyncUpload,
    report: SyncReport,
}

/// What the session did with a fetch.
#[derive(Debug)]
pub struct SyncTaken {
    /// The data may have changed: the pages read again. Also a failed take may have saved
    /// part of it (the copy, the merge); a failed fetch and a changed link stopped before.
    pub changed: bool,
    pub step: SyncStep,
}

/// What is left of a sync after the session took the fetch.
#[derive(Debug)]
pub enum SyncStep {
    Done(SyncOutcome),
    Upload(SyncPut),
}

/// What a sync fetches: the link and the name of this device's file.
#[derive(Debug, Clone)]
pub struct SyncJob {
    link: KlappeLink,
    own: String,
}

/// What a sync fetched, on its way from the network to the session.
#[derive(Debug)]
pub struct SyncFetch {
    job: SyncJob,
    klappe: KlappeFiles,
    devices: Vec<Fetched>,
}

/// This device's file, to be written.
#[derive(Debug)]
pub struct SyncUpload {
    job: SyncJob,
    bytes: Vec<u8>,
}

/// What a sync found, for the page.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SyncReport {
    /// Files of other devices read.
    pub devices: usize,
    /// Device files left alone: Git conflict markers, a newer schema, unreadable.
    pub refused: Vec<String>,
    /// The key of the text why the Klappe project's copy was not renewed; empty when it was.
    pub klappe: String,
    /// Whether this device's file is to be written: not when it was refused, nor before the
    /// folder was ever read as a Klappe project.
    pub upload: bool,
    /// Whether a copy of the Klappe project was ever read from the folder.
    #[serde(skip)]
    copy: bool,
    /// The data went up, but a line warns: the copy was not renewed or a file was left out.
    partly: bool,
}

impl SyncReport {
    /// The key of the text when the sync, though it ran, did not do its part: this device's
    /// data did not go up, as the folder is no Klappe project or its own file was left alone.
    /// Empty when it went well.
    pub fn key(&self) -> &'static str {
        if self.upload {
            return "";
        }
        if !self.copy {
            return NO_COPY_KEY;
        }
        NOT_UPLOADED_KEY
    }
}

impl Session {
    /// Starts the sync of the project shown with the saved account; the password and the
    /// certificates (PEM) are held for this call only. A failure is already logged.
    pub fn sync_start(&self, password: &str, roots_pem: &[u8]) -> Result<SyncRun, SyncOutcome> {
        let started = self.sync_job().and_then(|job| {
            let job = job.ok_or(ServiceError::NoKlappe)?;
            let connection = self.connect(password, roots_pem)?;

            Ok(SyncRun { job, connection })
        });

        started.map_err(|e| SyncOutcome::failed(&e))
    }

    /// Takes what the network part brought: the session keeps, merges and saves it, and
    /// makes this device's file; the caller then runs `SyncPut::run` or shows the outcome.
    pub fn sync_take(&mut self, fetched: SyncFetched) -> SyncTaken {
        let SyncFetched { connection, fetch } = fetched;
        let fetched_ok = fetch.is_ok();
        let taken = fetch.and_then(|f| self.take_sync(f));
        let changed = fetched_ok && !matches!(taken, Err(ServiceError::LinkChanged));

        let step = match taken {
            Err(e) => SyncStep::Done(SyncOutcome::failed(&e)),
            Ok((report, None)) => SyncStep::Done(SyncOutcome {
                key: report.key(),
                report: Some(report),
            }),
            Ok((report, Some(upload))) => SyncStep::Upload(SyncPut {
                connection,
                upload,
                report,
            }),
        };

        SyncTaken { changed, step }
    }

    /// The sync of the project shown; `None` when it is linked to no Klappe project.
    pub(crate) fn sync_job(&self) -> Result<Option<SyncJob>, ServiceError> {
        let own = device_file(self.device());
        Ok(self.klappe_link()?.map(|link| SyncJob { link, own }))
    }

    /// Takes what a sync fetched: keeps the Klappe project's copy, merges every readable
    /// device file and joins what it holds into the linked project, and makes this device's
    /// file from the result. A fetch whose link changed meanwhile is refused.
    pub(crate) fn take_sync(
        &mut self,
        fetch: SyncFetch,
    ) -> Result<(SyncReport, Option<SyncUpload>), ServiceError> {
        let SyncFetch {
            job,
            klappe,
            devices,
        } = fetch;
        if !self.link_holds(&job.link)? {
            return Err(ServiceError::LinkChanged);
        }

        let mut report = SyncReport::default();
        if let Err(e) = self.keep_klappe(klappe) {
            eprintln!("Klappe project not kept: {e}");
            report.klappe = e.key().to_string();
        }

        let mut incoming = Vec::new();
        let mut own_ok = true;
        for file in devices {
            match read_file(&file) {
                Ok(sheets) => incoming.extend(sheets),
                Err(e) => {
                    eprintln!("device file {} left alone: {e}", file.path);
                    own_ok &= file.path != job.own;
                    report.refused.push(file.path);
                    continue;
                }
            }
            if file.path != job.own {
                report.devices += 1;
            }
        }
        self.join_incoming(job.link.project, incoming)?;

        // A folder never read as a Klappe project (mistyped) gets no `unterwegs/` of ours.
        let dir = self.store().klappe_dir(&job.link.project.to_string())?;
        report.copy = dir.is_some();
        report.upload = own_ok && report.copy;
        if !report.upload {
            return Ok((report, None));
        }
        report.partly = !report.klappe.is_empty() || !report.refused.is_empty();
        let bytes = device_yaml(&self.group(job.link.project))?.into_bytes();

        Ok((report, Some(SyncUpload { job, bytes })))
    }

    /// Merges the sheets of the device files and joins each into the linked project.
    fn join_incoming(&mut self, project: Uuid, incoming: Vec<Sheet>) -> Result<(), ServiceError> {
        if incoming.is_empty() {
            return Ok(());
        }
        // Merged first, so the marks of the next edit go above everything that came in.
        let merged = merge_projects(self.stored(), &incoming);
        self.replace_sheets(merged, Stale::Keep)?;

        self.change_stored(|sheets, now| {
            for sheet in &incoming {
                let shown = shown_ids(sheets);
                if shown(sheet.id) != shown(project) {
                    join_projects(sheets, project, sheet.id, now)?;
                }
            }
            Ok(())
        })
    }

    /// The stored projects shown as one with `project`: what this device's file holds.
    fn group(&self, project: Uuid) -> Vec<Sheet> {
        let shown = shown_ids(self.stored());

        self.stored()
            .iter()
            .filter(|s| shown(s.id) == shown(project))
            .cloned()
            .collect()
    }
}

impl SyncRun {
    /// The network part before the merge; runs without the session, on a thread of its own.
    pub fn fetch(self) -> SyncFetched {
        let fetch = self.connection.fetch_sync(self.job);

        SyncFetched {
            connection: self.connection,
            fetch,
        }
    }
}

impl SyncPut {
    /// Writes this device's file; runs without the session, on a thread of its own.
    pub fn run(self) -> SyncOutcome {
        let key = match self.connection.put_sync(&self.upload) {
            Ok(()) => "",
            Err(e) => SyncOutcome::failed(&e).key,
        };

        SyncOutcome {
            key,
            report: Some(self.report),
        }
    }
}

impl Connection {
    /// Fetches the linked Klappe project and every device file in its `unterwegs/vfx/`.
    pub(crate) fn fetch_sync(&self, job: SyncJob) -> Result<SyncFetch, ServiceError> {
        let klappe = self.fetch_klappe(&job.link)?;
        let folder = device_folder(&job.link);
        // Only the files right in the folder; none while no device wrote one.
        let devices = self
            .client()
            .fetch_tree(&folder, device_skipped)?
            .unwrap_or_default();

        Ok(SyncFetch {
            job,
            klappe,
            devices,
        })
    }

    /// Writes this device's file, and the folders above it where missing.
    pub(crate) fn put_sync(&self, upload: &SyncUpload) -> Result<(), ServiceError> {
        let folder = device_folder(&upload.job.link);
        self.client().make_folder(&folder)?;
        self.client()
            .put(&format!("{folder}/{}", upload.job.own), &upload.bytes)?;
        Ok(())
    }
}

/// Whether a path below `unterwegs/vfx/` is no device file: only `*.yaml` right there count.
fn device_skipped(path: &str) -> bool {
    path.contains('/') || !path.ends_with(DEVICE_EXT)
}

fn device_folder(link: &KlappeLink) -> String {
    format!("{}/{DEVICE_FOLDER}", link.folder)
}

fn read_file(file: &Fetched) -> Result<Vec<Sheet>, ServiceError> {
    let text = std::str::from_utf8(&file.bytes).map_err(|_| ServiceError::NotText)?;
    Ok(read_device(text)?)
}

#[cfg(test)]
impl SyncFetched {
    pub(crate) fn new(connection: Connection, fetch: Result<SyncFetch, ServiceError>) -> Self {
        Self { connection, fetch }
    }
}

#[cfg(test)]
impl SyncFetch {
    pub(crate) fn new(job: SyncJob, klappe: KlappeFiles, devices: Vec<Fetched>) -> Self {
        Self {
            job,
            klappe,
            devices,
        }
    }
}

#[cfg(test)]
impl SyncJob {
    pub(crate) fn own(&self) -> &str {
        &self.own
    }

    pub(crate) fn link(&self) -> &KlappeLink {
        &self.link
    }
}

#[cfg(test)]
impl SyncUpload {
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_device_files_right_in_the_folder_are_fetched() {
        assert!(!device_skipped("0000beef.yaml"));
        for path in [
            "notiz.txt",
            "alt",
            "alt/0000beef.yaml",
            "x.yaml/0000beef.yaml",
        ] {
            assert!(device_skipped(path), "{path}");
        }
    }

    #[test]
    fn device_file_goes_into_the_projects_unterwegs_vfx() {
        let link = KlappeLink {
            project: Uuid::nil(),
            folder: "Filme/Wartburg.klappe".into(),
        };

        assert_eq!(device_folder(&link), "Filme/Wartburg.klappe/unterwegs/vfx");
        assert_eq!(
            device_file(klappe_datenblatt::DeviceId::new(0xbeef)),
            "0000beef.yaml"
        );
    }
}
