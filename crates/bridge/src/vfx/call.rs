//! The helpers every call of `Vfx` uses: run on the session, set `error`, count `revision`.

use core::pin::Pin;
use std::error::Error;

use companion_services::Session;
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;
use uuid::Uuid;

use super::qobject::Vfx;
use crate::language;
use crate::qt_clock::QtClock;

/// What a call can fail with; its text goes to `Vfx.error`.
pub(super) type Outcome<T> = Result<T, Box<dyn Error>>;

const NOT_OPEN: &str = "the data is not open";

/// A Uuid from a QML string.
pub(super) fn uuid(text: &QString) -> Outcome<Uuid> {
    Ok(Uuid::parse_str(&text.to_string())?)
}

/// An unknown name from QML.
pub(super) fn unknown<T>(what: &str, name: &QString) -> Outcome<T> {
    Err(format!("unknown {what} {name}").into())
}

impl Vfx {
    /// Runs `work` on the session with the language of `Texts`. A failure goes to `error`
    /// and gives `None`; a success clears `error`.
    pub(super) fn attempt<T>(
        mut self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> Option<T> {
        let lang = language::current();
        let rust = self.as_mut().rust_mut().get_mut();
        let result = match rust.session.as_mut() {
            Some(session) => follow(session, &mut rust.language, lang).and_then(|()| work(session)),
            None => Err(NOT_OPEN.into()),
        };

        match result {
            Ok(out) => {
                self.as_mut().set_error(QString::default());
                Some(out)
            }
            Err(e) => {
                self.as_mut()
                    .set_error(QString::from(e.to_string().as_str()));
                None
            }
        }
    }

    /// `attempt` for a change: counts a success in `revision`.
    pub(super) fn change<T>(
        mut self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> Option<T> {
        let out = self.as_mut().attempt(work)?;
        let next = self.revision().wrapping_add(1);
        self.as_mut().set_revision(next);

        Some(out)
    }

    /// A view as JSON; empty on failure.
    pub(super) fn show<T: serde::Serialize>(
        self: Pin<&mut Self>,
        work: impl FnOnce(&Session) -> Outcome<T>,
    ) -> QString {
        let json = self.attempt(|s| Ok(serde_json::to_string(&work(s)?)?));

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

    /// A change without an answer.
    pub(super) fn alter(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<()>,
    ) -> bool {
        self.change(work).is_some()
    }

    pub(super) fn open(mut self: Pin<&mut Self>, data_dir: &QString, outbox_dir: &QString) -> bool {
        let lang = language::current();
        let opened = Session::open(
            data_dir.to_string().as_ref(),
            outbox_dir.to_string().as_ref(),
            Box::new(QtClock),
            lang,
        );

        let ok = match opened {
            Ok(session) => {
                let rust = self.as_mut().rust_mut().get_mut();
                rust.session = Some(session);
                rust.language = Some(lang);
                self.as_mut().set_error(QString::default());
                true
            }
            Err(e) => {
                self.as_mut()
                    .set_error(QString::from(e.to_string().as_str()));
                false
            }
        };
        self.as_mut().set_ready(ok);

        ok
    }
}

/// Switches the session's catalogue when `Texts` changed the language.
fn follow(
    session: &mut Session,
    seen: &mut Option<companion_services::Language>,
    lang: companion_services::Language,
) -> Outcome<()> {
    if *seen == Some(lang) {
        return Ok(());
    }

    session.set_language(lang)?;
    *seen = Some(lang);

    Ok(())
}
