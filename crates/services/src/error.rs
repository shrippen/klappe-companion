//! The one error type of the crate.

use companion_remote::RemoteError;
use companion_store::StoreError;
use klappe_datenblatt::VfxError;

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
    #[error("unknown {what} {name:?}")]
    Unknown { what: &'static str, name: String },
    #[error("there is no such project")]
    NoProject,
    #[error("the edit is not an object of known parts: {0}")]
    BadEdit(String),
    #[error(transparent)]
    Remote(#[from] RemoteError),
    #[error("the account's address names no folder")]
    NoFolder,
    #[error("the Klappe project's folder is not on the server")]
    NoKlappe,
    #[error("no folder given")]
    NoFolderGiven,
    #[error("the project was linked to another Klappe project meanwhile")]
    LinkChanged,
    #[error("Klappe project: {0}")]
    Klappe(#[from] klappe_store::StoreError),
}

impl ServiceError {
    /// The catalogue key of the text a page shows for this failure; the detail stays in
    /// the log (the bridge).
    pub fn key(&self) -> &'static str {
        match self {
            ServiceError::Store(_) => "ui.error.store",
            ServiceError::Vfx(VfxError::NotFound { .. })
            | ServiceError::NoProject
            | ServiceError::LinkChanged => "ui.error.gone",
            ServiceError::Vfx(VfxError::BadFilter(_)) => "ui.error.filter",
            ServiceError::Vfx(
                VfxError::SchemaTooNew { .. }
                | VfxError::SchemaTooOld { .. }
                | VfxError::NoSchema
                | VfxError::ZipTooBig
                | VfxError::Yaml(_),
            ) => "ui.error.save",
            ServiceError::Yaml(_) => "ui.error.save",
            ServiceError::Remote(RemoteError::Address(_)) | ServiceError::NoFolder => {
                "ui.error.account_address"
            }
            ServiceError::Remote(RemoteError::NoCertificates) => "ui.error.certificates",
            ServiceError::Remote(RemoteError::Login) => "ui.error.login",
            ServiceError::Remote(RemoteError::Network(_)) => "ui.error.network",
            ServiceError::Remote(RemoteError::Status { .. } | RemoteError::Answer(_)) => {
                "ui.error.server"
            }
            ServiceError::NoKlappe => "ui.error.klappe_missing",
            ServiceError::Klappe(klappe_store::StoreError::NewerFormat { .. }) => {
                "ui.error.klappe_newer"
            }
            ServiceError::Klappe(_) => "ui.error.klappe",
            _ => "ui.error.input",
        }
    }
}
