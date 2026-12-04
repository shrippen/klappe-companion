//! The helpers every call of `Vfx` uses: run on the session, set `error`, count `revision`.

use core::pin::Pin;
use std::error::Error;

use companion_services::vfx::Added;
use companion_services::{Catalogue, Language, ServiceError, Session};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use serde_json::json;
use uuid::Uuid;

use super::qobject::Vfx;
use crate::qt_clock::QtClock;

/// What a call can fail with; its text goes to `Vfx.error`.
pub(super) type Outcome<T> = Result<T, Box<dyn Error>>;

/// The session was never opened (the data folder failed to open at start).
#[derive(Debug)]
struct NotOpen;

impl std::fmt::Display for NotOpen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the data is not open")
    }
}

impl Error for NotOpen {}

pub(super) const NOT_OPEN_KEY: &str = "ui.error.not_open";
/// A value from QML that is no id, no JSON, no number: the input, not the data.
const INPUT_KEY: &str = "ui.error.input";

/// Who asks: a view only reads; a command changes something and answers for the failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Call {
    View,
    Command,
}

/// `Vfx.error` after a call: the key of the text to show, empty for none. Only a command sets
/// or clears it, so a view read right after a failed command (the page reading again) does not
/// wipe the failure before anyone saw it.
pub(super) fn next_error(call: Call, current: &str, failed: Option<&str>) -> String {
    match call {
        Call::View => current.to_string(),
        Call::Command => failed.unwrap_or_default().to_string(),
    }
}

/// Whether a call tells the pages it failed (the signal `failed`): every failed command does,
/// also the same failure twice in a row, which the property `error` cannot show (it does not
/// change). A view does not.
pub(super) fn announces(call: Call, failed: Option<&str>) -> bool {
    call == Call::Command && failed.is_some()
}

/// The key of the text a page shows for a failure: the services name theirs; a session that
/// is not open has its own; what is left is a value from QML that does not fit (an id, JSON, a
/// number), which is the input.
fn fail_key(e: &(dyn Error + 'static)) -> &'static str {
    if let Some(service) = e.downcast_ref::<ServiceError>() {
        return service.key();
    }
    if e.is::<NotOpen>() {
        return NOT_OPEN_KEY;
    }

    INPUT_KEY
}

/// A Uuid from a QML string.
pub(super) fn uuid(text: &QString) -> Outcome<Uuid> {
    Ok(Uuid::parse_str(&text.to_string())?)
}

impl Vfx {
    /// Runs `work` on the session. A failure gives `None`; its English detail goes to `detail`
    /// (for the log) and, for a command, the key of its text to `error` (see `next_error`).
    pub(super) fn attempt<T>(
        mut self: Pin<&mut Self>,
        call: Call,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> Option<T> {
        let rust = self.as_mut().rust_mut().get_mut();
        let result = match rust.session.as_mut() {
            Some(session) => work(session),
            None => Err(NotOpen.into()),
        };
        let (out, failed) = match result {
            Ok(out) => (Some(out), None),
            Err(e) => (None, Some((fail_key(e.as_ref()), e.to_string()))),
        };

        let current = self.error().to_string();
        let next = next_error(call, &current, failed.as_ref().map(|f| f.0));
        if let Some((_, detail)) = &failed {
            self.as_mut().set_detail(QString::from(detail.as_str()));
        }
        if next != current {
            self.as_mut().set_error(QString::from(next.as_str()));
        }
        if let Some((key, _)) = failed.filter(|f| announces(call, Some(f.0))) {
            self.as_mut().failed(QString::from(key));
        }

        out
    }

    /// `attempt` for a change: counts a success in `revision`. A change of the preferences
    /// may have switched the language.
    pub(super) fn change<T>(
        mut self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> Option<T> {
        let out = self.as_mut().attempt(Call::Command, work)?;
        self.as_mut().follow_language();
        let next = self.revision().wrapping_add(1);
        self.as_mut().set_revision(next);

        Some(out)
    }

    /// A view as JSON; empty on failure. `call` says whether it may touch `error`.
    pub(super) fn show<T: serde::Serialize>(
        self: Pin<&mut Self>,
        call: Call,
        work: impl FnOnce(&Session) -> Outcome<T>,
    ) -> QString {
        let json = self.attempt(call, |s| Ok(serde_json::to_string(&work(s)?)?));

        QString::from(json.unwrap_or_default().as_str())
    }

    /// A change whose answer the page reads as JSON; empty on failure.
    pub(super) fn answer<T: serde::Serialize>(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> QString {
        let json = self.change(|s| Ok(serde_json::to_string(&work(s)?)?));

        QString::from(json.unwrap_or_default().as_str())
    }

    /// A change that makes an entity; its id, empty on failure.
    pub(super) fn make(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<Uuid>,
    ) -> QString {
        let id = self.change(work);

        QString::from(id.map(|id| id.to_string()).unwrap_or_default().as_str())
    }

    /// A change that makes an entity of a name: `{"id": ..., "existing": bool}`, where
    /// `existing` says the name was taken and nothing was made; empty on failure.
    pub(super) fn name(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<Added>,
    ) -> QString {
        let added = self.change(work);
        let json = added.map(|a| json!({ "id": a.id(), "existing": !a.is_new() }).to_string());

        QString::from(json.unwrap_or_default().as_str())
    }

    /// A change without an answer.
    pub(super) fn alter(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<()>,
    ) -> bool {
        self.change(work).is_some()
    }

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

        let rust = self.as_mut().rust_mut().get_mut();
        let failure = match opened {
            Ok(session) => {
                rust.session = Some(session);
                None
            }
            Err(e) => {
                rust.fallback = Catalogue::new(device).ok();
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

    /// The text for `key` in `language`, or the key itself.
    pub(super) fn text(&self, key: &QString) -> QString {
        let key = key.to_string();
        let rust = self.rust();
        let text = match (&rust.session, &rust.fallback) {
            (Some(session), _) => session.text(&key),
            (None, Some(catalogue)) => catalogue.text(&key),
            (None, None) => key.as_str(),
        };

        QString::from(text)
    }

    /// Sets `language` to the language of the texts (the session's, else the fallback's).
    fn follow_language(mut self: Pin<&mut Self>) {
        let rust = self.rust();
        let lang = match (&rust.session, &rust.fallback) {
            (Some(session), _) => session.language(),
            (None, Some(catalogue)) => catalogue.language(),
            (None, None) => return,
        };
        let code = QString::from(lang.code());
        if *self.language() == code {
            return;
        }

        self.as_mut().rust_mut().get_mut().language = code;
        self.as_mut().language_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_leaves_the_error_as_it_was() {
        assert_eq!(
            next_error(Call::View, "ui.error.store", None),
            "ui.error.store"
        );
        assert_eq!(
            next_error(Call::View, "ui.error.store", Some("ui.error.gone")),
            "ui.error.store"
        );
        assert_eq!(next_error(Call::View, "", Some("ui.error.gone")), "");
    }

    #[test]
    fn a_command_sets_and_clears_the_error() {
        assert_eq!(
            next_error(Call::Command, "", Some("ui.error.input")),
            "ui.error.input"
        );
        assert_eq!(next_error(Call::Command, "ui.error.input", None), "");
    }

    #[test]
    fn every_kind_of_failure_names_a_text() {
        let bad_id = Uuid::parse_str("x").unwrap_err();
        let bad_json = serde_json::from_str::<u8>("{").unwrap_err();
        let negative = u32::try_from(-1_i32).unwrap_err();
        let input = ServiceError::NotText;

        assert_eq!(fail_key(&bad_id), "ui.error.input");
        assert_eq!(fail_key(&bad_json), "ui.error.input");
        assert_eq!(fail_key(&negative), "ui.error.input");
        assert_eq!(fail_key(&NotOpen), "ui.error.not_open");
        assert_eq!(fail_key(&input), "ui.error.input");
    }

    #[test]
    fn a_failed_command_is_announced_every_time() {
        assert!(announces(Call::Command, Some("ui.error.input")));
        assert!(announces(Call::Command, Some("ui.error.input")));
        assert!(!announces(Call::Command, None));
        assert!(!announces(Call::View, Some("ui.error.input")));
    }
}
