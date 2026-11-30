//! The one error type of the crate.

use uuid::Uuid;

/// What can go wrong in the sheet's rules, exports and backup.
#[derive(Debug, thiserror::Error)]
pub enum VfxError {
    #[error("{kind} {id} not found")]
    NotFound { kind: &'static str, id: Uuid },
    #[error("schema {found} is newer than this app reads ({max})")]
    SchemaTooNew { found: u64, max: u32 },
    #[error("backup has no schema number")]
    NoSchema,
    #[error("invalid time {0:?}")]
    Time(String),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_yaml_ng::Error),
    #[error("the ZIP would pass the format's limits")]
    ZipTooBig,
}
