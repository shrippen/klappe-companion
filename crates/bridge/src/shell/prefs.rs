//! The device's choices: theme, language and name.

use core::pin::Pin;

use companion_services::Prefs;
use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::{Call, Reports};
use crate::session;

impl Shell {
    /// Without a session (the data failed to open) the default choices: the shell still has
    /// a theme.
    pub(super) fn prefs_view(self: Pin<&mut Self>) -> QString {
        if session::with(|s| s.is_none()) {
            let json = serde_json::to_string(&Prefs::default()).unwrap_or_default();
            return QString::from(json.as_str());
        }

        self.show(Call::View, |s| Ok(s.prefs().clone()))
    }

    pub(super) fn languages_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.language_options()))
    }

    pub(super) fn device_name(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.device_name()))
    }

    pub(super) fn set_device_name(self: Pin<&mut Self>, name: &QString) -> bool {
        self.alter(|s| Ok(s.set_device_name(&name.to_string())?))
    }

    pub(super) fn set_prefs(self: Pin<&mut Self>, theme: &QString, language: &QString) -> bool {
        self.alter(|s| Ok(s.set_prefs(&theme.to_string(), &language.to_string())?))
    }

    pub(super) fn note_module(self: Pin<&mut Self>, id: &QString) {
        session::with(|session| {
            if let Some(s) = session {
                s.note_module(&id.to_string());
            }
        });
    }
}
