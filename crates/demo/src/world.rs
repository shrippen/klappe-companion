//! The `set` section of the demo world (`demo/world.json`), as the code reads it. Only the
//! shape: every value comes from the file.

use std::collections::BTreeMap;

use serde::Deserialize;
use serde_json::{Map, Value};

use crate::error::DemoError;

/// A text of the world: plain, or `{de, en}`.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Text {
    Plain(String),
    Both(BTreeMap<String, String>),
}

impl Text {
    pub fn pick(&self, lang: &str) -> Result<String, DemoError> {
        match self {
            Text::Plain(text) => Ok(text.clone()),
            Text::Both(texts) => texts
                .get(lang)
                .cloned()
                .ok_or_else(|| DemoError::NoText(lang.to_string())),
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct Lens {
    pub id: String,
    pub name: String,
    pub focal_mm: f64,
    pub optics: String,
}

#[derive(Debug, Deserialize)]
pub struct Splat {
    pub id: String,
    pub time: String,
    pub room: Text,
    pub light: Text,
    pub checks: BTreeMap<String, bool>,
}

#[derive(Debug, Deserialize)]
pub struct Take {
    pub setup: String,
    pub time: String,
    pub splat: Option<String>,
    #[serde(default)]
    pub values: Map<String, Value>,
}

#[derive(Debug, Deserialize)]
pub struct Day {
    pub name: Text,
    /// `@date+0`: today; `@date-1`: yesterday.
    pub date: String,
    pub splats: Vec<Splat>,
    pub takes: Vec<Take>,
}

#[derive(Debug, Deserialize)]
pub struct Set {
    pub project: Text,
    pub picture: String,
    pub lenses: Vec<Lens>,
    pub days: Vec<Day>,
}

#[derive(Debug, Deserialize)]
pub struct World {
    pub set: Set,
}
