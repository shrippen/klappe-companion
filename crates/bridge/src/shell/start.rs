//! Opening the data, the texts and the language, and the count of `revision`.

use core::pin::Pin;

use companion_services::{Catalogue, Language, Session};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::{Call, Reports};
use crate::qt_clock::QtClock;
use crate::session;

impl Shell {
    /// Opens the session; the session decides the language from the person's choice and
    /// `device_lang`. Without a session the texts are in the device's language.
    pub(super) fn open(
        mut self: Pin<&mut Self>,
        data_dir: &QString,
        outbox_dir: &QString,
        device_lang: &QString,
    ) -> bool {
        let device = Language::from_locale(&device_lang.to_string());
        let opened = Session::open(
            data_dir.to_string().as_ref(),
            outbox_dir.to_string().as_ref(),
            Box::new(QtClock),
            device,
        );

        let failure = match opened {
            Ok(session) => {
                session::set(session);
                None
            }
            Err(e) => {
                session::set_fallback(Catalogue::new(device).ok());
                Some(e)
            }
        };
        // The texts first: pages that react to `ready` or `error` read them.
        self.as_mut().follow_language();

        let ok = failure.is_none();
        match failure {
            None => self.as_mut().set_error(QString::default()),
            Some(e) => {
                self.as_mut()
                    .set_detail(QString::from(e.to_string().as_str()));
                self.as_mut().set_error(QString::from(e.key()));
            }
        }
        self.as_mut().set_ready(ok);

        ok
    }

    /// Counts `revision`: the pages read again. A change of the preferences, or a backup that
    /// is taken in, may have switched the language.
    pub(super) fn bump(mut self: Pin<&mut Self>) {
        self.as_mut().follow_language();
        let next = self.revision().wrapping_add(1);
        self.as_mut().set_revision(next);
    }

    /// The text for `key` in `language`, or the key itself.
    pub(super) fn text(&self, key: &QString) -> QString {
        QString::from(session::text(&key.to_string()).as_str())
    }

    pub(super) fn number_text(self: Pin<&mut Self>, number: f64) -> QString {
        self.show(Call::View, |s| Ok(s.number_text(number)))
    }

    /// Sets `language` to the language of the texts (the session's, else the fallback's).
    fn follow_language(mut self: Pin<&mut Self>) {
        let Some(code) = session::language() else {
            return;
        };
        let code = QString::from(code);
        if *self.language() == code {
            return;
        }

        self.as_mut().rust_mut().get_mut().language = code;
        self.as_mut().language_changed();
    }
}
