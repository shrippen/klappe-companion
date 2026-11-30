//! The text catalogue: German and English, one flat YAML map of key to text each.
//! A missing key shows as the key itself, so a gap is visible, never a crash.

use std::collections::HashMap;

use crate::error::ServiceError;

const DE: &str = include_str!("de.yaml");
const EN: &str = include_str!("en.yaml");

/// A language of the catalogue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    German,
    English,
}

/// The texts of one language.
#[derive(Debug)]
pub struct Catalogue {
    texts: HashMap<String, String>,
}

impl Catalogue {
    pub fn new(lang: Language) -> Result<Self, ServiceError> {
        let source = match lang {
            Language::German => DE,
            Language::English => EN,
        };

        Ok(Self {
            texts: serde_yaml_ng::from_str(source)?,
        })
    }

    /// The text for `key`, or the key itself.
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.texts.get(key).map_or(key, String::as_str)
    }

    #[cfg(test)]
    pub(crate) fn has(&self, key: &str) -> bool {
        self.texts.contains_key(key)
    }

    #[cfg(test)]
    pub(crate) fn keys(&self) -> std::collections::BTreeSet<&str> {
        self.texts.keys().map(String::as_str).collect()
    }
}
