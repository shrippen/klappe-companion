//! The trash (LF-63): a removed project offers "Rückgängig"; the trash page lists the deleted
//! and restores.

use core::pin::Pin;

use companion_services::vfx::trash_kind;
use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::{uuid, Call, Reports};

impl Shell {
    pub(super) fn remove_project(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(Some(s.remove_project(uuid(id)?)?)));

        self.announce_removed(done)
    }

    /// Takes a deleted entry back.
    pub(super) fn restore(
        self: Pin<&mut Self>,
        project_id: &QString,
        kind: &QString,
        key: &QString,
    ) -> bool {
        self.alter(|s| {
            let kind = trash_kind(&kind.to_string())?;

            Ok(s.restore(uuid(project_id)?, kind, &key.to_string())?)
        })
    }

    /// `{"items": [...], "copies": [...]}`, the newest deletion first.
    pub(super) fn trash_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.trash_view()))
    }
}
