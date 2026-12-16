//! What can go wrong while the demo data is written.

use std::path::PathBuf;

use companion_services::ServiceError;

#[derive(Debug, thiserror::Error)]
pub enum DemoError {
    #[error("{path}: {source}")]
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    #[error("world: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Service(#[from] ServiceError),
    #[error("the world names no {what} {name:?}")]
    Missing { what: &'static str, name: String },
    #[error("no text in {0:?} for the language")]
    NoText(String),
    #[error("not a date: {0:?}")]
    BadDate(String),
    #[error("unknown language {0:?}")]
    BadLang(String),
}
