//! The person's device preferences: theme and language, and what was used last, one small
//! document beside the projects (`prefs.yaml`; not synced, not in a backup). The language
//! empty means the device's own.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::i18n::Language;
use crate::session::Session;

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
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub theme: Theme,
    /// `de`, `en`, or empty for the device's language.
    pub language: String,
    /// The projects, the one used last first.
    pub recent: Vec<Uuid>,
    /// The day used last, per project.
    pub days: BTreeMap<Uuid, Uuid>,
}

impl Session {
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

    /// Writes `next` and keeps it only when that worked.
    pub(crate) fn save_prefs(&mut self, next: Prefs) -> Result<(), ServiceError> {
        self.store().save(DOC, &next)?;
        self.prefs = next;

        Ok(())
    }
}
