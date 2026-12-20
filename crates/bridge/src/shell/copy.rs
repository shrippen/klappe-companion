//! The safety copy and the import. Files lie in the outbox; the platform moves them.

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::{Call, Reports};

impl Shell {
    /// The backup's path in the outbox; empty on failure.
    pub(super) fn backup(self: Pin<&mut Self>) -> QString {
        let path = self.attempt(Call::Command, |s| Ok(s.backup()?));
        let path = path.map(|p| p.to_string_lossy().into_owned());

        QString::from(path.unwrap_or_default().as_str())
    }

    /// `{"has": "2 Projekte, ...", "without": ["Ohne ..."]}`; empty on failure.
    pub(super) fn backup_contents(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.backup_contents()))
    }

    pub(super) fn check_backup(self: Pin<&mut Self>, file_name: &QString) -> bool {
        let read = self.attempt(Call::Command, |s| {
            Ok(s.check_backup(&file_name.to_string())?)
        });

        read.is_some()
    }

    /// `{"off": [names], "offers": [...]}`: the fields an import switched off because their
    /// export key clashes, and the projects and days of one name that can be joined (LF-05).
    /// `mode` is `replace` or `merge`. Empty on failure.
    pub(super) fn import_file(
        self: Pin<&mut Self>,
        file_name: &QString,
        mode: &QString,
    ) -> QString {
        self.answer(|s| Ok(s.import(&file_name.to_string(), &mode.to_string())?))
    }

    /// Joins a safety copy into the data. `{"off": [names]}`: the fields switched off because
    /// their export key clashes, as an import tells; empty on failure.
    pub(super) fn merge_copy(self: Pin<&mut Self>, name: &QString) -> QString {
        self.answer(|s| Ok(s.merge_copy(&name.to_string())?))
    }
}
