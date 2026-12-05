//! The link of the project to a Klappe project, and the sync with it. Only the network steps
//! run on a thread of their own; taking what came in runs on the Qt thread, on the session,
//! between two edits, so no input is lost.
//!
//! ```text
//! syncKlappe ─Qt─▶ job, connection ─thread─▶ fetch_sync ─Qt─▶ take_sync ─thread─▶ put_sync
//!                                                                     ─Qt─▶ klappeSynced(answer)
//! ```

use core::pin::Pin;

use companion_services::vfx::{SyncFetch, SyncReport, SyncUpload};
use companion_services::{Connection, ServiceError};
use cxx_qt::{CxxQtType, Threading};
use cxx_qt_lib::QString;
use serde_json::json;

use super::call::{uuid, Call, NOT_OPEN_KEY};
use super::qobject::Vfx;

impl Vfx {
    pub(super) fn klappe_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.klappe_view()?))
    }

    pub(super) fn shot_row(
        self: Pin<&mut Self>,
        picture: &QString,
        setup: &QString,
        take_id: &QString,
    ) -> QString {
        self.show(Call::View, |s| {
            // An empty id is no take: the row of a setup not yet made.
            let take = match take_id.is_empty() {
                true => None,
                false => Some(uuid(take_id)?),
            };

            Ok(s.shot_row(&picture.to_string(), &setup.to_string(), take)?)
        })
    }

    pub(super) fn set_shot(self: Pin<&mut Self>, take_id: &QString, text: &QString) -> bool {
        self.alter(|s| Ok(s.set_shot(uuid(take_id)?, &text.to_string())?))
    }

    pub(super) fn set_take_splat(
        self: Pin<&mut Self>,
        take_id: &QString,
        splat_id: &QString,
    ) -> bool {
        self.alter(|s| {
            let text = splat_id.to_string();
            let splat = match text.is_empty() {
                true => None,
                false => Some(uuid(splat_id)?),
            };

            Ok(s.set_take_splat(uuid(take_id)?, splat)?)
        })
    }

    pub(super) fn link_klappe(self: Pin<&mut Self>, folder: &QString) -> bool {
        self.alter(|s| Ok(s.link_klappe(&folder.to_string())?))
    }

    /// Syncs the project shown with its Klappe project; `klappeSynced` brings the answer.
    /// One at a time, whichever page started it: two could write this device's file in the
    /// wrong order. A second start while one runs is ignored; `syncing` shows it.
    pub(super) fn sync_klappe(
        mut self: Pin<&mut Self>,
        password: &QString,
        certificates: &QString,
    ) {
        if *self.syncing() {
            return;
        }
        let started = match self.rust().session.as_ref() {
            Some(session) => session.sync_job().and_then(|job| {
                let job = job.ok_or(ServiceError::NoKlappe)?;
                let pem = certificates.to_string();
                Ok((job, session.connect(&password.to_string(), pem.as_bytes())?))
            }),
            None => {
                self.as_mut().synced(NOT_OPEN_KEY, None);
                return;
            }
        };
        let (job, connection) = match started {
            Ok(started) => started,
            Err(e) => {
                self.as_mut().synced(logged(&e), None);
                return;
            }
        };

        self.as_mut().set_syncing(true);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let fetched = connection.fetch_sync(job);
            // Fails only when the object is gone, and then nobody waits for the answer.
            let _ = qt.queue(move |vfx| vfx.take_fetch(connection, fetched));
        });
    }

    /// The second step, on the Qt thread: the session takes what came in; the data changed,
    /// so the pages read again. This device's file goes up on a thread again.
    fn take_fetch(
        mut self: Pin<&mut Self>,
        connection: Connection,
        fetched: Result<SyncFetch, ServiceError>,
    ) {
        let fetched_ok = fetched.is_ok();
        let taken = match self.as_mut().rust_mut().get_mut().session.as_mut() {
            Some(session) => fetched.and_then(|f| session.take_sync(f)),
            None => {
                self.as_mut().synced(NOT_OPEN_KEY, None);
                return;
            }
        };
        // Also a failed take may have saved part of it (the copy, the merge): the pages read
        // again. A failed fetch and a changed link stopped before anything was saved.
        if fetched_ok && !matches!(taken, Err(ServiceError::LinkChanged)) {
            let next = self.revision().wrapping_add(1);
            self.as_mut().set_revision(next);
        }
        let (report, upload) = match taken {
            Ok(taken) => taken,
            Err(e) => {
                self.as_mut().synced(logged(&e), None);
                return;
            }
        };

        let Some(upload) = upload else {
            self.as_mut().synced(report.key(), Some(report));
            return;
        };
        let qt = self.qt_thread();
        std::thread::spawn(move || put(&connection, &upload, report, qt));
    }

    /// The end of every sync: `klappeSynced` with the key of a failure (empty for none) and
    /// what the sync found; the next one may start.
    fn synced(mut self: Pin<&mut Self>, key: &str, report: Option<SyncReport>) {
        self.as_mut().set_syncing(false);
        let answer = json!({ "key": key, "report": report });
        self.klappe_synced(QString::from(answer.to_string().as_str()));
    }
}

/// The last step, on its thread: writes this device's file and answers on the Qt thread.
fn put(
    connection: &Connection,
    upload: &SyncUpload,
    report: SyncReport,
    qt: cxx_qt::CxxQtThread<Vfx>,
) {
    let key = match connection.put_sync(upload) {
        Ok(()) => "",
        Err(e) => logged(&e),
    };
    let _ = qt.queue(move |vfx| vfx.synced(key, Some(report)));
}

/// The key of the failure's text; its detail goes to the log.
fn logged(e: &ServiceError) -> &'static str {
    eprintln!("sync with Klappe failed: {e}");
    e.key()
}
