//! Joining projects and days of one name (LF-05).

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::call::{uuid, Call};
use crate::vfx::qobject::Vfx;

impl Vfx {
    /// The pairs of the same name that can be joined: `[{kind, project, older, younger, name}]`.
    pub(super) fn join_offers(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.join_offers()))
    }

    /// `{"off": [names of fields switched off], "lenses": [names of lenses that stay two]}`;
    /// empty on failure.
    pub(super) fn join_projects(self: Pin<&mut Self>, a: &QString, b: &QString) -> QString {
        let json = self.change(|s| {
            let notes = s.join_projects(uuid(a)?, uuid(b)?)?;
            let off = s.field_labels(&notes.off);

            Ok(serde_json::json!({ "off": off, "lenses": notes.lenses }).to_string())
        });

        QString::from(json.unwrap_or_default().as_str())
    }

    pub(super) fn join_days(
        self: Pin<&mut Self>,
        project: &QString,
        a: &QString,
        b: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.join_days(uuid(project)?, uuid(a)?, uuid(b)?)?))
    }
}
