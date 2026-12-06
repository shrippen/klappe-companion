//! The helpers every call of `Shell` and `Vfx` uses: run on the session, set `error`, tell the
//! pages after a change.

use core::pin::Pin;
use std::error::Error;

use companion_services::vfx::Added;
use companion_services::{Removed, ServiceError, Session};
use cxx_qt_lib::QString;
use serde_json::json;
use uuid::Uuid;

use crate::session;

/// What a call can fail with; its text goes to `error`.
pub(crate) type Outcome<T> = Result<T, Box<dyn Error>>;

/// The session was never opened (the data folder failed to open at start).
#[derive(Debug)]
struct NotOpen;

impl std::fmt::Display for NotOpen {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the data is not open")
    }
}

impl Error for NotOpen {}

pub(crate) const NOT_OPEN_KEY: &str = "ui.error.not_open";
/// A value from QML that is no id, no JSON, no number: the input, not the data.
const INPUT_KEY: &str = "ui.error.input";

/// Who asks: a view only reads; a command changes something and answers for the failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Call {
    View,
    Command,
}

/// `error` after a call: the key of the text to show, empty for none. Only a command sets
/// or clears it, so a view read right after a failed command (the page reading again) does not
/// wipe the failure before anyone saw it.
fn next_error(call: Call, current: &str, failed: Option<&str>) -> String {
    match call {
        Call::View => current.to_string(),
        Call::Command => failed.unwrap_or_default().to_string(),
    }
}

/// Whether a call tells the pages it failed (the signal `failed`): every failed command does,
/// also the same failure twice in a row, which the property `error` cannot show (it does not
/// change). A view does not.
fn announces(call: Call, failed: Option<&str>) -> bool {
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
pub(crate) fn uuid(text: &QString) -> Outcome<Uuid> {
    Ok(Uuid::parse_str(&text.to_string())?)
}

/// The name of a trash kind as QML knows it (`take`, `field`, ...).
fn kind_name(removed: &Removed) -> String {
    let name = serde_json::to_value(removed.kind).ok();

    name.and_then(|n| n.as_str().map(str::to_string))
        .unwrap_or_default()
}

/// What `Shell` and `Vfx` share: run a call on the session and report its failure through the
/// object's `error`, `detail` and `failed`.
pub(crate) trait Reports: Sized {
    fn error_now(&self) -> String;
    fn put_error(self: Pin<&mut Self>, key: &str);
    fn put_detail(self: Pin<&mut Self>, detail: &str);
    fn announce(self: Pin<&mut Self>, key: &str);
    /// What a successful change does: the pages read again.
    fn succeeded(self: Pin<&mut Self>);
    /// Sends the object's `removed` signal: project id, kind, key and the kind's text.
    fn send_removed(self: Pin<&mut Self>, project: &str, kind: &str, key: &str, text: &str);

    /// Sends `removed` for a delete that went to the trash; true when it was saved.
    fn announce_removed(mut self: Pin<&mut Self>, done: Option<Option<Removed>>) -> bool {
        let Some(removed) = done else {
            return false;
        };
        let Some(what) = removed else {
            return true;
        };
        let (project, kind) = (what.project.to_string(), kind_name(&what));
        let text = self
            .as_mut()
            .attempt(Call::View, |s| Ok(s.trash_kind_text(what.kind)))
            .unwrap_or_default();
        self.send_removed(&project, &kind, &what.key, &text);

        true
    }

    /// Runs `work` on the session. A failure gives `None`; its English detail goes to `detail`
    /// (for the log) and, for a command, the key of its text to `error` (see `next_error`).
    fn attempt<T>(
        mut self: Pin<&mut Self>,
        call: Call,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> Option<T> {
        let result = session::with(|session| match session {
            Some(session) => work(session),
            None => Err(NotOpen.into()),
        });
        let (out, failed) = match result {
            Ok(out) => (Some(out), None),
            Err(e) => (None, Some((fail_key(e.as_ref()), e.to_string()))),
        };

        let current = self.error_now();
        let next = next_error(call, &current, failed.as_ref().map(|f| f.0));
        if let Some((_, detail)) = &failed {
            self.as_mut().put_detail(detail);
        }
        if next != current {
            self.as_mut().put_error(&next);
        }
        if let Some((key, _)) = failed.filter(|f| announces(call, Some(f.0))) {
            self.as_mut().announce(key);
        }

        out
    }

    /// `attempt` for a change: a success tells the pages (`succeeded`).
    fn change<T>(
        mut self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> Option<T> {
        let out = self.as_mut().attempt(Call::Command, work)?;
        self.succeeded();

        Some(out)
    }

    /// A view as JSON; empty on failure. `call` says whether it may touch `error`.
    fn show<T: serde::Serialize>(
        self: Pin<&mut Self>,
        call: Call,
        work: impl FnOnce(&Session) -> Outcome<T>,
    ) -> QString {
        let json = self.attempt(call, |s| Ok(serde_json::to_string(&work(s)?)?));

        QString::from(json.unwrap_or_default().as_str())
    }

    /// A change whose answer the page reads as JSON; empty on failure.
    fn answer<T: serde::Serialize>(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut Session) -> Outcome<T>,
    ) -> QString {
        let json = self.change(|s| Ok(serde_json::to_string(&work(s)?)?));

        QString::from(json.unwrap_or_default().as_str())
    }

    /// A change that makes an entity; its id, empty on failure.
    fn make(self: Pin<&mut Self>, work: impl FnOnce(&mut Session) -> Outcome<Uuid>) -> QString {
        let id = self.change(work);

        QString::from(id.map(|id| id.to_string()).unwrap_or_default().as_str())
    }

    /// A change that makes an entity of a name: `{"id": ..., "existing": bool}`, where
    /// `existing` says the name was taken and nothing was made; empty on failure.
    fn name(self: Pin<&mut Self>, work: impl FnOnce(&mut Session) -> Outcome<Added>) -> QString {
        let added = self.change(work);
        let json = added.map(|a| json!({ "id": a.id(), "existing": !a.is_new() }).to_string());

        QString::from(json.unwrap_or_default().as_str())
    }

    /// A change without an answer.
    fn alter(self: Pin<&mut Self>, work: impl FnOnce(&mut Session) -> Outcome<()>) -> bool {
        self.change(work).is_some()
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
