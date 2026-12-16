//! The WebDAV account: its view, saving it, and the check that runs beside the pages.

use core::pin::Pin;

use cxx_qt::Threading;
use cxx_qt_lib::QString;
use serde_json::json;

use companion_services::Listing;

use super::qobject::Shell;
use crate::call::{uuid, Call, Reports, NOT_OPEN_KEY};
use crate::session;

impl Shell {
    /// The keystore name of the password when a sync is due at start; empty for none.
    pub(super) fn start_sync_key(self: Pin<&mut Self>) -> QString {
        let key = self.attempt(Call::View, |s| Ok(s.start_sync_key()?));

        QString::from(key.flatten().unwrap_or_default().as_str())
    }

    pub(super) fn gone_secrets(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.gone_secrets()))
    }

    pub(super) fn secret_gone(self: Pin<&mut Self>, key: &QString) -> bool {
        self.alter(|s| Ok(s.secret_gone(&key.to_string())?))
    }

    pub(super) fn account_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.account_view()?))
    }

    pub(super) fn set_account(self: Pin<&mut Self>, url: &QString, user: &QString) -> bool {
        self.alter(|s| Ok(s.set_account(&url.to_string(), &user.to_string())?))
    }

    pub(super) fn set_certificates(self: Pin<&mut Self>, check: &QString) -> bool {
        self.alter(|s| Ok(s.set_certificates(&check.to_string())?))
    }

    pub(super) fn adopt_account(self: Pin<&mut Self>, project: &QString) -> bool {
        self.alter(|s| Ok(s.adopt_account(uuid(project)?)?))
    }

    pub(super) fn clear_account(self: Pin<&mut Self>) -> bool {
        self.alter(|s| Ok(s.clear_account()?))
    }

    /// Connects with the saved account here, logs in on a thread of its own, and answers with
    /// `accountChecked` on the Qt thread, so no page waits for the network.
    pub(super) fn check_account(
        mut self: Pin<&mut Self>,
        password: &QString,
        certificates: &QString,
    ) {
        let connected = session::with(|session| match session {
            Some(session) => session
                .connect(&password.to_string(), certificates.to_string().as_bytes())
                .map_err(|e| e.key()),
            None => Err(NOT_OPEN_KEY),
        });
        let connection = match connected {
            Ok(connection) => connection,
            Err(key) => {
                self.as_mut().account_checked(QString::from(key));
                return;
            }
        };

        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let key = connection.check_key();
            // Fails only when the object is gone, and then nobody waits for the answer.
            let _ = qt.queue(move |shell| shell.account_checked(QString::from(key)));
        });
    }
}

impl Shell {
    /// Like `check_account`, but lists the subfolders of `path`; answers with `foldersListed`.
    pub(super) fn list_folders(
        mut self: Pin<&mut Self>,
        password: &QString,
        certificates: &QString,
        path: &QString,
    ) {
        let path = path.to_string();
        let connected = session::with(|session| match session {
            Some(session) => session
                .connect(&password.to_string(), certificates.to_string().as_bytes())
                .map_err(|e| e.key()),
            None => Err(NOT_OPEN_KEY),
        });
        let connection = match connected {
            Ok(connection) => connection,
            Err(key) => {
                self.as_mut()
                    .folders_listed(folders_answer(key, &path, None));
                return;
            }
        };

        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let answer = match connection.folders_key(&path) {
                Ok(listing) => folders_answer("", &path, Some(&listing)),
                Err(key) => folders_answer(key, &path, None),
            };
            // Fails only when the object is gone, and then nobody waits for the answer.
            let _ = qt.queue(move |shell| shell.folders_listed(answer));
        });
    }
}

/// `project`: the folder shown is a Klappe project itself.
fn folders_answer(key: &str, path: &str, listing: Option<&Listing>) -> QString {
    let folders = listing.map(|l| l.folders.as_slice()).unwrap_or_default();
    let project = listing.is_some_and(|l| l.project);
    let answer = json!({ "key": key, "path": path, "folders": folders, "project": project });
    QString::from(answer.to_string().as_str())
}
