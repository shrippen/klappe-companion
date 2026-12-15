//! The projects: the film list, making, renaming, opening, joining (LF-05).

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::{uuid, Call, Reports};

impl Shell {
    pub(super) fn home_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.home_view()))
    }

    pub(super) fn add_project(self: Pin<&mut Self>, name: &QString, from: &QString) -> QString {
        self.name(|s| {
            let from = (!from.is_empty()).then(|| uuid(from)).transpose()?;

            Ok(s.add_project_like(&name.to_string(), from)?)
        })
    }

    pub(super) fn rename_project(self: Pin<&mut Self>, id: &QString, name: &QString) -> QString {
        self.name(|s| Ok(s.rename_project(uuid(id)?, &name.to_string())?))
    }

    pub(super) fn open_project(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.open_project(uuid(id)?)?))
    }

    pub(super) fn close_project(self: Pin<&mut Self>) -> bool {
        self.alter(|s| {
            s.close_project();
            Ok(())
        })
    }

    pub(super) fn open_day(self: Pin<&mut Self>, project_id: &QString, day_id: &QString) -> bool {
        self.alter(|s| Ok(s.open_day(uuid(project_id)?, uuid(day_id)?)?))
    }

    /// The pairs of the same name that can be joined: `[{kind, project, older, younger, name}]`.
    pub(super) fn join_offers(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.join_offers()))
    }

    /// `{"off": [names of fields switched off], "lenses": [names of lenses that stay two]}`;
    /// empty on failure.
    pub(super) fn join_projects(self: Pin<&mut Self>, a: &QString, b: &QString) -> QString {
        self.answer(|s| Ok(s.join_projects(uuid(a)?, uuid(b)?)?))
    }
}
