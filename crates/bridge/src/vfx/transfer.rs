//! Export, backup and import. Files lie in the outbox; the platform moves them.

use core::pin::Pin;

use cxx_qt_lib::QString;

use companion_services::vfx::import_mode;

use super::call::{uuid, Call};
use crate::vfx::qobject::Vfx;

impl Vfx {
    /// `{"path": ..., "gaps": [...]}`; empty on failure.
    pub(super) fn export_day(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(Call::Command, |s| Ok(s.export_day(uuid(day_id)?)?))
    }

    /// The backup's path in the outbox; empty on failure.
    pub(super) fn backup(self: Pin<&mut Self>) -> QString {
        let path = self.attempt(Call::Command, |s| Ok(s.backup()?));
        let path = path.map(|p| p.to_string_lossy().into_owned());

        QString::from(path.unwrap_or_default().as_str())
    }

    /// `{"off": [names], "offers": [...]}`: the fields an import switched off because their
    /// export key clashes, and the projects and days of one name that can be joined (LF-05).
    /// `mode` is `replace` or `merge`. Empty on failure.
    pub(super) fn import_file(
        self: Pin<&mut Self>,
        file_name: &QString,
        mode: &QString,
    ) -> QString {
        let json = self.change(|s| {
            let mode = import_mode(&mode.to_string())?;
            let off = s.import(&file_name.to_string(), mode)?;

            let off = s.field_labels(&off);

            Ok(serde_json::json!({ "off": off, "offers": s.join_offers() }).to_string())
        });

        QString::from(json.unwrap_or_default().as_str())
    }
}
