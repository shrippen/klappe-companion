//! The one session of the app, shared by the QML objects `Shell` and `Vfx`. It lives on the Qt
//! thread (every call from QML and every `queue` of a thread's answer runs there), so a
//! thread-local cell holds it.
//!
//! Never hold the borrow across a call that can re-enter (a signal into QML): do the work in
//! `with`, let it return, then set properties and emit.

use std::cell::RefCell;

use companion_services::{Catalogue, Session};

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    /// The texts when the session failed to open: the device's language, no choice to read.
    static FALLBACK: RefCell<Option<Catalogue>> = const { RefCell::new(None) };
}

/// Runs `work` on the session; `None` when it never opened.
pub(crate) fn with<T>(work: impl FnOnce(Option<&mut Session>) -> T) -> T {
    SESSION.with_borrow_mut(|session| work(session.as_mut()))
}

pub(crate) fn set(session: Session) {
    SESSION.with_borrow_mut(|slot| *slot = Some(session));
}

pub(crate) fn set_fallback(catalogue: Option<Catalogue>) {
    FALLBACK.with_borrow_mut(|slot| *slot = catalogue);
}

/// The text for `key` in the session's language, else the fallback's, else the key itself.
pub(crate) fn text(key: &str) -> String {
    if let Some(text) = with(|session| session.map(|s| s.text(key).to_string())) {
        return text;
    }

    FALLBACK.with_borrow(|catalogue| match catalogue {
        Some(catalogue) => catalogue.text(key).to_string(),
        None => key.to_string(),
    })
}

/// The code of the language of the texts (the session's, else the fallback's); `None` when
/// neither exists.
pub(crate) fn language() -> Option<&'static str> {
    if let Some(code) = with(|session| session.map(|s| s.language().code())) {
        return Some(code);
    }

    FALLBACK.with_borrow(|catalogue| catalogue.as_ref().map(|c| c.language().code()))
}
