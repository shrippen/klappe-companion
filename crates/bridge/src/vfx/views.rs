//! The views: JSON of what a page shows.

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::call::uuid;
use crate::vfx::qobject::Vfx;

impl Vfx {
    pub(super) fn start_view(self: Pin<&mut Self>) -> QString {
        self.show(|s| Ok(s.start_view()?))
    }

    pub(super) fn day_view(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(|s| Ok(s.day_view(uuid(day_id)?)?))
    }

    pub(super) fn run_view(self: Pin<&mut Self>, run_id: &QString) -> QString {
        self.show(|s| Ok(s.run_view(uuid(run_id)?)?))
    }

    pub(super) fn setup_view(self: Pin<&mut Self>, setup_id: &QString) -> QString {
        self.show(|s| Ok(s.setup_view(uuid(setup_id)?)?))
    }

    pub(super) fn take_view(self: Pin<&mut Self>, take_id: &QString) -> QString {
        self.show(|s| Ok(s.take_view(uuid(take_id)?)?))
    }

    pub(super) fn open_list(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(|s| Ok(s.open_list(uuid(day_id)?)?))
    }

    pub(super) fn lens_list(self: Pin<&mut Self>) -> QString {
        self.show(|s| Ok(s.lens_list()))
    }

    pub(super) fn lens_view(self: Pin<&mut Self>, lens_id: &QString) -> QString {
        self.show(|s| Ok(s.lens_view(uuid(lens_id)?)?))
    }

    pub(super) fn settings_view(self: Pin<&mut Self>) -> QString {
        self.show(|s| Ok(s.settings_view()?))
    }
}
