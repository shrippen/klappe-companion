//! The one error type of the crate.

use companion_store::StoreError;
use companion_vfx::VfxError;

/// What can go wrong in a session call.
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Vfx(#[from] VfxError),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_yaml_ng::Error),
    #[error("the file is not text")]
    NotText,
    #[error("the span must be a number of hours of 0 or more")]
    BadSpan,
    #[error("unknown {what} {name:?}")]
    Unknown { what: &'static str, name: String },
    #[error("the edit is not an object of known parts: {0}")]
    BadEdit(String),
}
