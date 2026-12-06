//! The views: JSON of what a page shows.

use core::pin::Pin;

use companion_services::Prefs;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use super::call::{uuid, Call};
use crate::vfx::qobject::Vfx;

impl Vfx {
    pub(super) fn home_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.home_view()))
    }

    pub(super) fn day_list(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.day_list()))
    }

    pub(super) fn day_view(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.day_view(uuid(day_id)?)?))
    }

    pub(super) fn day_fields(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.day_fields(uuid(day_id)?)?))
    }

    pub(super) fn take_view(self: Pin<&mut Self>, take_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.take_view(uuid(take_id)?)?))
    }

    pub(super) fn new_setup_view(self: Pin<&mut Self>, take_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.new_setup_view(uuid(take_id)?)?))
    }

    pub(super) fn first_setup_view(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.first_setup_view(uuid(day_id)?)?))
    }

    pub(super) fn setup_row(
        self: Pin<&mut Self>,
        day_id: &QString,
        field: &QString,
        value_json: &QString,
    ) -> QString {
        self.show(Call::View, |s| {
            let value = serde_json::from_str(&value_json.to_string())?;

            Ok(s.setup_row(uuid(day_id)?, &field.to_string(), &value)?)
        })
    }

    pub(super) fn day_proposal(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.day_proposal()))
    }

    pub(super) fn setup_proposal(
        self: Pin<&mut Self>,
        day_id: &QString,
        picture: &QString,
    ) -> QString {
        self.show(Call::View, |s| {
            Ok(s.setup_proposal(uuid(day_id)?, &picture.to_string())?)
        })
    }

    pub(super) fn splat_view(self: Pin<&mut Self>, splat_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.splat_view(uuid(splat_id)?)?))
    }

    pub(super) fn open_view(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.open_view(uuid(day_id)?)?))
    }

    pub(super) fn template_view(self: Pin<&mut Self>, name: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.template_view(&name.to_string())?))
    }

    pub(super) fn field_view(self: Pin<&mut Self>, field_id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.field_view(&field_id.to_string())?))
    }

    pub(super) fn lens_list(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.lens_list()))
    }

    pub(super) fn filter_list(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.filter_list()))
    }

    pub(super) fn settings_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.settings_view()))
    }

    /// Without a session (the data failed to open) the default choices: the shell still has
    /// a theme.
    pub(super) fn prefs_view(self: Pin<&mut Self>) -> QString {
        if self.rust().session.is_none() {
            let json = serde_json::to_string(&Prefs::default()).unwrap_or_default();
            return QString::from(json.as_str());
        }

        self.show(Call::View, |s| Ok(s.prefs().clone()))
    }

    pub(super) fn number_text(self: Pin<&mut Self>, number: f64) -> QString {
        self.show(Call::View, |s| Ok(s.number_text(number)))
    }
}
