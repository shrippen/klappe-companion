//! The sync with the linked Klappe project (ARCHITECTURE.md, "Sync with Klappe"; Klappe's
//! FORMAT.md, "Daten vom Set"). The network steps run beside the pages;
//! merging and saving run on the session like any edit. The caller (the bridge) only walks
//! the four hand-overs and shows the end:
//!
//! ```text
//! Session::sync_start ─▶ SyncRun::fetch ─▶ Session::sync_take ─▶ SyncPut::run ─▶ SyncOutcome
//!  Qt: link, own file,    thread: the        Qt: copy kept; files   thread: own     key of a
//!  connection             Klappe project     merged, joined to      file into       failure, what
//!                         and unterwegs/     the project; own       unterwegs/      the sync found
//!                         <module>/*.yaml    file made              <module>/
//! ```
//! Every device file of the folder belongs to the linked project, so what it holds is joined
//! into it. A file with Git conflict markers or a newer schema is named and left alone; when
//! it is this device's own, this device does not write it either.

use companion_licht::Material;
use klappe_datenblatt::Mark;
use klappe_remote::{Condition, Fetched};
use klappe_sucher::Sheet as Stills;
use serde::Serialize;
use uuid::Uuid;

use crate::account::Connection;
use crate::devices;
use crate::error::ServiceError;
use crate::klappe::{KlappeFiles, KlappeLink};
use crate::session::Session;
use crate::shared_file::{folder, SharedFile};
use crate::sync_media::{MediaRemote, MediaStep};
use crate::sync_status::SyncDone;
use crate::vfx;

const NOT_UPLOADED_KEY: &str = "ui.error.klappe_not_uploaded";
const NO_COPY_KEY: &str = "ui.error.klappe_no_copy";
const DEVICE_EXT: &str = ".yaml";

/// Whether a path below `unterwegs/<module>/` is no device file: only `*.yaml` right there count.
fn skipped(path: &str) -> bool {
    path.contains('/') || !path.ends_with(DEVICE_EXT)
}

/// How a sync ended: the key of the text of a failure (empty for none) and what it found.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyncOutcome {
    pub key: &'static str,
    pub report: Option<SyncReport>,
    /// Set when this device's file went up: the page hands the outcome back to
    /// `Session::sync_done`.
    #[serde(skip)]
    pub done: Option<Box<SyncDone>>,
    /// Media files that came in after the data: the pages read again for them.
    #[serde(skip)]
    pub media_came: usize,
}

impl SyncOutcome {
    /// A failure: its English detail goes to the log, the key of its text to the page.
    fn failed(e: &ServiceError) -> Self {
        eprintln!("sync with Klappe failed: {e}");

        Self {
            key: e.key(),
            report: None,
            done: None,
            media_came: 0,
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
    Upload(Box<SyncPut>),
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
    /// The files of `unterwegs/material/`: LUTs, frames, templates.
    material: Vec<Fetched>,
    /// The files of `unterwegs/sucher/`.
    stills: Vec<Fetched>,
    /// The files of `unterwegs/geraete/`: the names of the devices (`devices.rs`).
    names: Vec<Fetched>,
}

/// This device's file, to be written.
#[derive(Debug)]
pub struct SyncUpload {
    job: SyncJob,
    bytes: Vec<u8>,
    /// This device's files for `unterwegs/material/` and `unterwegs/sucher/`; none while there is
    /// nothing to share, or when the one on the server was left alone.
    material: Option<Vec<u8>>,
    stills: Option<Vec<u8>>,
    /// This device's file for `unterwegs/geraete/`.
    name: Vec<u8>,
    /// The project's highest mark in `bytes`.
    high: Mark,
    /// A module's part stays here: edits wait all the same.
    left_out: bool,
    /// The media files to move once the file is up.
    media: MediaStep,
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
    /// Media files of this device not on the server yet (LF-79).
    pub media_up: usize,
    /// Media files of other devices not on this device yet.
    pub media_down: usize,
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
                done: None,
                media_came: 0,
            }),
            Ok((report, Some(upload))) => SyncStep::Upload(Box::new(SyncPut {
                connection,
                upload,
                report,
            })),
        };

        SyncTaken { changed, step }
    }

    /// The sync of the project shown; `None` when it is linked to no Klappe project.
    pub(crate) fn sync_job(&self) -> Result<Option<SyncJob>, ServiceError> {
        let own = vfx::sync::own_name(self.device());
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
            material,
            stills,
            names,
        } = fetch;
        if !self.link_holds(&job.link)? {
            return Err(ServiceError::LinkChanged);
        }

        let mut report = SyncReport::default();
        if let Err(e) = self.keep_klappe(klappe) {
            eprintln!("Klappe project not kept: {e}");
            report.klappe = e.key().to_string();
        }

        self.take_names(names);

        let incoming = vfx::sync::read_all(devices, &job.own);
        report.devices = incoming.devices;
        report.refused = incoming.refused;
        self.take_in(job.link.project, incoming.sheets)?;
        let material = self.take_material(job.link.project, material, &job.own);
        report.refused.extend(material.refused);
        let stills = self.take_files::<Stills>(job.link.project, stills, &job.own);
        report.refused.extend(stills.refused);
        self.record_deletions();

        // A folder never read as a Klappe project (mistyped) gets no `unterwegs/` of ours.
        let dir = self.store().klappe_dir(&job.link.project.to_string())?;
        report.copy = dir.is_some();
        report.upload = incoming.own_ok && report.copy;
        if !report.upload {
            return Ok((report, None));
        }
        report.partly = !report.klappe.is_empty() || !report.refused.is_empty();
        let bytes = self.own_bytes(job.link.project)?;
        let name = self.name_bytes()?;
        let high = self.group_high(job.link.project);
        let media = MediaStep {
            store: self.store().clone(),
            device: self.device(),
            plans: vec![
                self.media_plan(&job.link),
                self.lut_media_plan(&job.link),
                self.still_media_plan(&job.link),
            ],
        };

        Ok((
            report,
            Some(SyncUpload {
                job,
                bytes,
                material: material.own,
                stills: stills.own,
                left_out: material.left_out || stills.left_out,
                name,
                high,
                media,
            }),
        ))
    }
}

impl Session {
    /// The highest mark of what `project` shares, every module's: what files made now hold at most.
    pub(crate) fn group_high(&self, project: Uuid) -> Mark {
        self.sheets_high(project)
            .max(self.file_high::<Material>(project))
            .max(self.file_high::<Stills>(project))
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
    /// Writes this device's file, then moves the media files; runs without the session, on a
    /// thread of its own. A failure of the media step leaves the sync done: the files wait.
    pub fn run(self) -> SyncOutcome {
        let Self {
            connection,
            upload,
            report,
        } = self;
        if let Err(e) = connection.put_sync(&upload) {
            return SyncOutcome {
                report: Some(report),
                ..SyncOutcome::failed(&e)
            };
        }

        finish(upload, report, connection.client())
    }
}

/// The end of a sync whose file is up: the media step, then the outcome.
fn finish(upload: SyncUpload, mut report: SyncReport, remote: &impl MediaRemote) -> SyncOutcome {
    let waiting = upload.media.run(remote);
    report.media_up = waiting.up;
    report.media_down = waiting.down;

    SyncOutcome {
        key: "",
        report: Some(report),
        done: Some(Box::new(SyncDone {
            link: upload.job.link,
            high: upload.high,
            left_out: upload.left_out,
            media_waiting: waiting.up,
            held: waiting.held,
        })),
        media_came: waiting.came,
    }
}

impl Connection {
    /// Fetches the linked Klappe project and every device file of the module in its
    /// `unterwegs/<module>/`.
    pub(crate) fn fetch_sync(&self, job: SyncJob) -> Result<SyncFetch, ServiceError> {
        let klappe = self.fetch_klappe(&job.link)?;
        let sheets = vfx::sync::folder(&job.link);
        // Only the files right in the folder; none while no device wrote one.
        let devices = self
            .client()
            .fetch_tree(&sheets, skipped)?
            .unwrap_or_default();
        let material = self.fetch_files::<Material>(&job.link)?;
        let stills = self.fetch_files::<Stills>(&job.link)?;
        let names = self.fetch_names(&job.link);

        Ok(SyncFetch {
            job,
            klappe,
            devices,
            material,
            stills,
            names,
        })
    }

    /// The device files of a module; none while no device wrote one.
    fn fetch_files<T: SharedFile>(&self, link: &KlappeLink) -> Result<Vec<Fetched>, ServiceError> {
        let files = self.client().fetch_tree(&folder::<T>(link), skipped)?;

        Ok(files.unwrap_or_default())
    }

    /// The device name files; a missing folder or a failure gives none: the names are no
    /// reason to fail a sync.
    fn fetch_names(&self, link: &KlappeLink) -> Vec<Fetched> {
        let folder = devices::folder(link);
        let names = self.client().fetch_tree(&folder, devices::skipped);

        names
            .unwrap_or_else(|e| {
                eprintln!("device names not fetched: {e}");
                None
            })
            .unwrap_or_default()
    }

    /// Writes this device's file, and the folders above it where missing.
    pub(crate) fn put_sync(&self, upload: &SyncUpload) -> Result<(), ServiceError> {
        let link = &upload.job.link;
        self.put_own(&vfx::sync::folder(link), upload, &upload.bytes)?;
        if let Some(bytes) = &upload.material {
            self.put_own(&folder::<Material>(link), upload, bytes)?;
        }
        if let Some(bytes) = &upload.stills {
            self.put_own(&folder::<Stills>(link), upload, bytes)?;
        }
        self.put_name(upload);

        Ok(())
    }

    fn put_own(&self, folder: &str, upload: &SyncUpload, bytes: &[u8]) -> Result<(), ServiceError> {
        self.client().make_folder(folder)?;
        // The device's own file: nobody else writes it, so no condition.
        self.client().put(
            &format!("{folder}/{}", upload.job.own),
            bytes,
            Condition::Any,
        )?;

        Ok(())
    }

    /// This device's name file; a failure is logged only, as with the fetch.
    fn put_name(&self, upload: &SyncUpload) {
        let folder = devices::folder(&upload.job.link);
        let put = self.client().make_folder(&folder).and_then(|()| {
            self.client()
                .put(
                    &format!("{folder}/{}", upload.job.own),
                    &upload.name,
                    Condition::Any,
                )
                .map(|_| ())
        });

        if let Err(e) = put {
            eprintln!("device name not written: {e}");
        }
    }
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
            material: Vec::new(),
            stills: Vec::new(),
            names: Vec::new(),
        }
    }

    pub(crate) fn with_material(self, material: Vec<Fetched>) -> Self {
        Self { material, ..self }
    }

    pub(crate) fn with_stills(self, stills: Vec<Fetched>) -> Self {
        Self { stills, ..self }
    }

    pub(crate) fn with_names(self, names: Vec<Fetched>) -> Self {
        Self { names, ..self }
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
impl SyncPut {
    /// What `run` hands back once the file is up, with `remote` as the server of the media.
    pub(crate) fn finished(self, remote: &impl MediaRemote) -> SyncOutcome {
        finish(self.upload, self.report, remote)
    }

    /// What `run` hands back when the upload worked, without the network.
    pub(crate) fn uploaded(self) -> SyncOutcome {
        SyncOutcome {
            key: "",
            report: Some(self.report),
            done: Some(Box::new(SyncDone {
                link: self.upload.job.link.clone(),
                high: self.upload.high,
                left_out: self.upload.left_out,
                media_waiting: 0,
                held: Vec::new(),
            })),
            media_came: 0,
        }
    }
}

#[cfg(test)]
impl SyncUpload {
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.bytes
    }

    pub(crate) fn name(&self) -> &[u8] {
        &self.name
    }

    pub(crate) fn material(&self) -> Option<&[u8]> {
        self.material.as_deref()
    }

    pub(crate) fn stills(&self) -> Option<&[u8]> {
        self.stills.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_device_files_right_in_the_folder_are_fetched() {
        assert!(!skipped("0000beef.yaml"));
        for path in [
            "notiz.txt",
            "alt",
            "alt/0000beef.yaml",
            "x.yaml/0000beef.yaml",
        ] {
            assert!(skipped(path), "{path}");
        }
    }
}
