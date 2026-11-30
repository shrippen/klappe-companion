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
    #[error("a patch must be a JSON object")]
    PatchNotObject,
    #[error("no field {0:?}")]
    UnknownField(String),
    #[error("field {0:?} cannot be changed")]
    FixedField(String),
    #[error("the file is not text")]
    NotText,
}
