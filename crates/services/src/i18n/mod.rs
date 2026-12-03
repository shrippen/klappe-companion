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

impl Language {
    /// `de` or `en`.
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "de" => Some(Language::German),
            "en" => Some(Language::English),
            _ => None,
        }
    }

    /// The language for a locale name such as `en_US.UTF-8`: English for `en`, else German.
    pub fn from_locale(locale: &str) -> Self {
        match locale.get(..2) {
            Some("en") => Language::English,
            _ => Language::German,
        }
    }

    /// The language to show: the person's choice (`de`, `en`), else the device's.
    /// `pick("", English)` is English, `pick("de", English)` German.
    pub(crate) fn pick(chosen: &str, device: Language) -> Self {
        Language::from_code(chosen).unwrap_or(device)
    }

    pub fn code(self) -> &'static str {
        match self {
            Language::German => "de",
            Language::English => "en",
        }
    }
}

/// `form` with `%1`, `%2` … replaced by `args` in order: `fill("%1/%2", &["12", "4"])` is
/// `12/4`.
pub(crate) fn fill(form: &str, args: &[&str]) -> String {
    let mut text = form.to_string();
    for (i, arg) in args.iter().enumerate() {
        text = text.replace(&format!("%{}", i + 1), arg);
    }

    text
}

/// The texts of one language.
#[derive(Debug)]
pub struct Catalogue {
    lang: Language,
    texts: HashMap<String, String>,
    decimal_sign: &'static str,
}

impl Catalogue {
    pub fn new(lang: Language) -> Result<Self, ServiceError> {
        let (source, decimal_sign) = match lang {
            Language::German => (DE, ","),
            Language::English => (EN, "."),
        };

        Ok(Self {
            lang,
            texts: serde_yaml_ng::from_str(source)?,
            decimal_sign,
        })
    }

    pub fn language(&self) -> Language {
        self.lang
    }

    /// The text for `key`, or the key itself.
    pub fn text<'a>(&'a self, key: &'a str) -> &'a str {
        self.texts.get(key).map_or(key, String::as_str)
    }

    /// The sign between whole and fraction in the language (NF-07).
    pub fn decimal_sign(&self) -> &'static str {
        self.decimal_sign
    }

    /// The text for `key`, if the catalogue has it.
    pub fn find(&self, key: &str) -> Option<&str> {
        self.texts.get(key).map(String::as_str)
    }

    #[cfg(test)]
    pub(crate) fn has(&self, key: &str) -> bool {
        self.texts.contains_key(key)
    }

    /// Puts `text` under `key`: a test shows that a text comes from the catalogue.
    #[cfg(test)]
    pub(crate) fn put(&mut self, key: &str, text: &str) {
        self.texts.insert(key.to_string(), text.to_string());
    }

    #[cfg(test)]
    pub(crate) fn keys(&self) -> std::collections::BTreeSet<&str> {
        self.texts.keys().map(String::as_str).collect()
    }
}
