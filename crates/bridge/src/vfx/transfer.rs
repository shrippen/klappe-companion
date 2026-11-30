//! Export, backup and import. Files lie in the outbox; the platform moves them.

use core::pin::Pin;

use companion_services::vfx::import_mode;
use cxx_qt_lib::QString;

use super::call::uuid;
use crate::vfx::qobject::Vfx;

impl Vfx {
    /// `{"path": ..., "gaps": [...]}`; empty on failure.
    pub(super) fn export_day(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(|s| Ok(s.export_day(uuid(day_id)?)?))
    }

    /// The backup's path in the outbox; empty on failure.
    pub(super) fn backup(self: Pin<&mut Self>) -> QString {
        let path = self.attempt(|s| Ok(s.backup()?));
        let path = path.map(|p| p.to_string_lossy().into_owned());

        QString::from(path.unwrap_or_default().as_str())
    }

    pub(super) fn import_file(self: Pin<&mut Self>, file_name: &QString, mode: &QString) -> bool {
        self.alter(|s| Ok(s.import(&file_name.to_string(), import_mode(&mode.to_string())?)?))
    }
}
