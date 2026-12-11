//! The link of the project to a Klappe project, and the start of the sync with it. The steps
//! are the session's (`sync.rs`); here only the network ones are put on a thread of their
//! own, and taking what came in runs on the Qt thread, on the session, between two edits, so
//! no input is lost.
//!
//! ```text
//! syncKlappe ─Qt─▶ sync_start ─thread─▶ fetch ─Qt─▶ sync_take ─thread─▶ put
//!                                                        ─Qt─▶ klappeSynced(answer)
//! ```

use core::pin::Pin;

use companion_services::{SyncFetched, SyncOutcome, SyncStep};
use cxx_qt::Threading;
use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::{Call, Reports, NOT_OPEN_KEY};
use crate::session;

impl Shell {
    pub(super) fn link_klappe(self: Pin<&mut Self>, folder: &QString) -> bool {
        self.alter(|s| Ok(s.link_klappe(&folder.to_string())?))
    }

    pub(super) fn klappe_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.klappe_view()?))
    }

    pub(super) fn sync_status(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sync_status()?))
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
        let pem = certificates.to_string();
        let started = session::with(|session| match session {
            Some(session) => session.sync_start(&password.to_string(), pem.as_bytes()),
            None => Err(not_open()),
        });
        let run = match started {
            Ok(run) => run,
            Err(outcome) => {
                self.as_mut().synced(outcome);
                return;
            }
        };

        self.as_mut().set_syncing(true);
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let fetched = run.fetch();
            // Fails only when the object is gone, and then nobody waits for the answer.
            let _ = qt.queue(move |shell| shell.take_fetch(fetched));
        });
    }

    /// The second step, on the Qt thread: the session takes what came in; when the data
    /// changed, the pages read again. This device's file goes up on a thread again.
    fn take_fetch(mut self: Pin<&mut Self>, fetched: SyncFetched) {
        let taken = match session::with(|session| session.map(|s| s.sync_take(fetched))) {
            Some(taken) => taken,
            None => {
                self.as_mut().synced(not_open());
                return;
            }
        };
        if taken.changed {
            self.as_mut().bump();
        }

        let put = match taken.step {
            SyncStep::Done(outcome) => {
                self.as_mut().synced(outcome);
                return;
            }
            SyncStep::Upload(put) => put,
        };
        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let outcome = put.run();
            let _ = qt.queue(move |shell| shell.synced(outcome));
        });
    }

    /// The end of every sync: `klappeSynced` with the key of a failure (empty for none) and
    /// what the sync found; the next one may start.
    fn synced(mut self: Pin<&mut Self>, outcome: SyncOutcome) {
        session::with(|session| {
            if let Some(session) = session {
                session.sync_done(&outcome);
            }
        });
        self.as_mut().set_syncing(false);
        // The data came before these files: the pages show their pictures, and a day's export
        // no longer names them missing.
        if outcome.media_came > 0 {
            self.as_mut().bump();
        }
        let answer = serde_json::to_string(&outcome).unwrap_or_default();
        self.klappe_synced(QString::from(answer.as_str()));
    }
}

/// The end of a sync whose session is gone.
fn not_open() -> SyncOutcome {
    SyncOutcome {
        key: NOT_OPEN_KEY,
        report: None,
        done: None,
        media_came: 0,
    }
}
