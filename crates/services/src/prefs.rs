//! The person's device preferences: theme and language, and what was used last, one small
//! document beside the projects (`prefs.yaml`; not synced, not in a backup). The language
//! empty means the device's own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::i18n::Language;
use crate::session::Session;
use crate::sucher::FinderPrefs;

/// Name of the preferences' document in the data folder.
pub(crate) const DOC: &str = "prefs";

/// How the app looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    /// Dimmed, for dark sets (NF-03).
    #[default]
    Dark,
    Light,
}

impl Theme {
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "dark" => Some(Theme::Dark),
            "light" => Some(Theme::Light),
            _ => None,
        }
    }
}

/// What the person chose for this device. A key missing in the file keeps its default.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: Theme,
    /// `de`, `en`, or empty for the device's language.
    pub language: String,
    /// The projects, the one used last first.
    pub recent: Vec<Uuid>,
    /// The day used last, per project.
    pub days: BTreeMap<Uuid, Uuid>,
    /// "Kein Projekt" was chosen: the app starts without an open project.
    pub none: bool,
    /// The id of the module used last; its actions stand in the start page's thumb bar.
    pub module: String,
    /// How the Sucher is set, per project (owner, 15.12.2026).
    pub(crate) finders: BTreeMap<Uuid, FinderPrefs>,
    /// This phone's true focal length over the one it tells, once matched beside a film camera.
    pub(crate) focal_scale: Option<f64>,
}

/// The languages to choose from.
const LANGUAGES: [Language; 2] = [Language::German, Language::English];

fn language_key(language: Language) -> &'static str {
    match language {
        Language::German => "ui.language.de",
        Language::English => "ui.language.en",
    }
}

/// The catalogue keys of the language names, for the catalogue tests.
#[cfg(test)]
pub(crate) fn language_keys() -> Vec<&'static str> {
    LANGUAGES.map(language_key).to_vec()
}

/// A language to choose, by its code and its own name.
#[derive(Debug, Serialize)]
pub struct LanguageOption {
    pub value: String,
    pub text: String,
}

impl Session {
    /// The languages to choose from, each by its code and its own name.
    pub fn language_options(&self) -> Vec<LanguageOption> {
        LANGUAGES
            .into_iter()
            .map(|language| LanguageOption {
                value: language.code().to_string(),
                text: self.text(language_key(language)).to_string(),
            })
            .collect()
    }

    pub fn prefs(&self) -> &Prefs {
        &self.prefs
    }

    /// Saves theme (`dark`, `light`) and language (`de`, `en`, or empty).
    pub fn set_prefs(&mut self, theme: &str, language: &str) -> Result<(), ServiceError> {
        let unknown = |what, name: &str| ServiceError::Unknown {
            what,
            name: name.to_string(),
        };
        let theme = Theme::from_name(theme).ok_or_else(|| unknown("theme", theme))?;
        if !language.is_empty() && Language::from_code(language).is_none() {
            return Err(unknown("language", language));
        }

        let next = Prefs {
            theme,
            language: language.to_string(),
            ..self.prefs.clone()
        };

        self.save_prefs(next)?;
        self.follow_prefs()
    }

    /// Notes the module used last. Writes only a change; a failed write is logged, not an error: the
    /// module opens all the same.
    pub fn note_module(&mut self, id: &str) {
        if self.prefs.module == id {
            return;
        }

        let next = Prefs {
            module: id.to_string(),
            ..self.prefs.clone()
        };
        if let Err(e) = self.save_prefs(next) {
            eprintln!("prefs.yaml not written: {e}");
        }
    }

    /// Writes `next` and keeps it only when that worked.
    pub(crate) fn save_prefs(&mut self, next: Prefs) -> Result<(), ServiceError> {
        self.store().save(DOC, &next)?;
        self.prefs = next;

        Ok(())
    }
}
