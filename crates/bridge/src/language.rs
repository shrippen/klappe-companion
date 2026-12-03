//! The language the user reads, shared by `TextCatalogue` and `Vfx`: `TextCatalogue.language`
//! sets it (through QML's `Texts.setLanguage`), `Vfx` follows it before each call.

use std::sync::Mutex;

use companion_services::Language;

/// Variables that name the system locale, strongest first.
const LOCALE_VARS: [&str; 3] = ["LC_ALL", "LC_MESSAGES", "LANG"];

static CURRENT: Mutex<Option<Language>> = Mutex::new(None);

/// The language in use; before the first `set` the system's.
pub fn current() -> Language {
    let mut slot = CURRENT.lock().unwrap_or_else(|e| e.into_inner());

    *slot.get_or_insert_with(system)
}

pub fn set(lang: Language) {
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = Some(lang);
}

/// From the locale variables; German when none is set (Android sets none).
fn system() -> Language {
    let locale = LOCALE_VARS
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()));

    Language::from_locale(locale.as_deref().unwrap_or(""))
}
