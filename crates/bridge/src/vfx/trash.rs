//! Deleting and the trash (LF-63): every delete announces what it took, so the page can
//! offer "Rückgängig"; the trash page lists the deleted and restores.

use core::pin::Pin;

use companion_services::vfx::trash_kind;
use companion_services::Removed;
use cxx_qt_lib::QString;

use crate::call::{uuid, Call, Reports};
use crate::vfx::qobject::Vfx;

/// The name of a trash kind as QML knows it (`take`, `field`, ...).
fn kind_name(removed: &Removed) -> String {
    let name = serde_json::to_value(removed.kind).ok();

    name.and_then(|n| n.as_str().map(str::to_string))
        .unwrap_or_default()
}

impl Vfx {
    /// Sends `removed` for a delete that went to the trash; true when it was saved.
    fn announce_removed(mut self: Pin<&mut Self>, done: Option<Option<Removed>>) -> bool {
        let Some(removed) = done else {
            return false;
        };
        if let Some(what) = removed {
            let (project, kind) = (what.project.to_string(), kind_name(&what));
            let kind_text = self
                .as_mut()
                .attempt(Call::View, |s| Ok(s.trash_kind_text(what.kind)))
                .unwrap_or_default();
            self.as_mut().removed(
                QString::from(project.as_str()),
                QString::from(kind.as_str()),
                QString::from(what.key.as_str()),
                QString::from(kind_text.as_str()),
            );
        }

        true
    }

    pub(super) fn remove(mut self: Pin<&mut Self>, kind: &QString, id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(s.delete(&kind.to_string(), uuid(id)?)?));

        self.announce_removed(done)
    }

    pub(super) fn remove_project(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(Some(s.remove_project(uuid(id)?)?)));

        self.announce_removed(done)
    }

    pub(super) fn remove_field(mut self: Pin<&mut Self>, field_id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(Some(s.remove_field(&field_id.to_string())?)));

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

    /// Joins a safety copy into the data. `{"off": [names]}`: the fields switched off because
    /// their export key clashes, as an import tells; empty on failure.
    pub(super) fn merge_copy(self: Pin<&mut Self>, name: &QString) -> QString {
        self.answer(|s| Ok(s.merge_copy(&name.to_string())?))
    }

    /// `{"items": [...], "copies": [...]}`, the newest deletion first.
    pub(super) fn trash_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.trash_view()))
    }
}
