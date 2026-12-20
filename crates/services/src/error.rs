//! The one error type of the crate.

use companion_licht::{CardFault, LightError, LutError, MaterialError};
use companion_store::StoreError;
use klappe_datenblatt::VfxError;
use klappe_remote::RemoteError;
use klappe_sucher::SucherError;

use crate::vfx::MEDIA_MAX_BYTES;

/// What can go wrong in a session call.
#[derive(Debug, thiserror::Error)]
pub enum ServiceError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Vfx(#[from] VfxError),
    #[error(transparent)]
    Set(#[from] klappe_datenblatt::SetError),
    #[error("pdf: {0}")]
    Pdf(#[from] klappe_export::ExportError),
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("yaml: {0}")]
    Yaml(#[from] serde_norway::Error),
    #[error("{doc} of schema {schema}, from a later app")]
    NewerFile { doc: &'static str, schema: u32 },
    #[error("the file is not text")]
    NotText,
    #[error("the file is no backup this app reads")]
    NotBackup,
    #[error("unknown {what} {name:?}")]
    Unknown { what: &'static str, name: String },
    #[error("there is no such project")]
    NoProject,
    #[error("both are one project already")]
    OneProject,
    #[error("the edit is not an object of known parts: {0}")]
    BadEdit(String),
    #[error(transparent)]
    Remote(#[from] RemoteError),
    #[error("the account's address names no folder")]
    NoFolder,
    #[error("the Klappe project's folder is not on the server")]
    NoKlappe,
    #[error("no address given")]
    NoAddress,
    #[error("no folder given")]
    NoFolderGiven,
    #[error("the project was linked to another Klappe project meanwhile")]
    LinkChanged,
    #[error("the file is bigger than {MEDIA_MAX_BYTES} bytes")]
    MediaTooBig,
    #[error("not a photo that can be read: {0}")]
    Photo(String),
    #[error(transparent)]
    Light(#[from] LightError),
    #[error("light material: {0}")]
    Material(#[from] MaterialError),
    #[error("grey card: {0}")]
    Card(#[from] CardFault),
    #[error("LUT: {0}")]
    Lut(#[from] LutError),
    #[error("no light was measured yet")]
    NoLight,
    /// The camera failed its check: no card is taken with it.
    #[error("the camera's answer to light is not to be trusted")]
    CameraUnsure,
    #[error(transparent)]
    Sucher(#[from] klappe_sucher::SucherError),
    #[error("the Sucher needs an open project")]
    NoSucherProject,
    #[error("no file of the picture on this device")]
    NoPicture,
    #[error("the day's ZIP or the backup is missing")]
    NotExported,
    #[error("Klappe project: {0}")]
    Klappe(#[from] klappe_store::StoreError),
}

impl ServiceError {
    /// The catalogue key of the text a page shows for this failure; the detail stays in
    /// the log (the bridge).
    pub fn key(&self) -> &'static str {
        if let Some(key) = self.media_key() {
            return key;
        }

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
            ServiceError::Yaml(_) | ServiceError::NewerFile { .. } => "ui.error.save",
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

impl ServiceError {
    /// Keys of media and the day close, apart to keep `key` short.
    fn media_key(&self) -> Option<&'static str> {
        match self {
            ServiceError::Vfx(VfxError::VoiceOnSplat) => Some("ui.error.voice_on_splat"),
            ServiceError::MediaTooBig => Some("ui.error.media_big"),
            ServiceError::Photo(_) => Some("ui.error.photo"),
            ServiceError::NoPicture => Some("ui.error.no_picture"),
            ServiceError::NotExported => Some("ui.error.not_closed"),
            _ => self
                .light_key()
                .or_else(|| self.sucher_key())
                .or_else(|| self.input_key()),
        }
    }

    /// Keys of what the person gave: an address, a file.
    fn input_key(&self) -> Option<&'static str> {
        match self {
            ServiceError::NoAddress => Some("ui.error.account_empty"),
            ServiceError::NotBackup => Some("ui.error.backup"),
            _ => None,
        }
    }

    /// Keys of the Sucher.
    fn sucher_key(&self) -> Option<&'static str> {
        match self {
            ServiceError::NoSucherProject => Some("ui.error.sucher_no_project"),
            ServiceError::Sucher(SucherError::NotFound(_)) => Some("ui.error.gone"),
            ServiceError::Sucher(
                SucherError::SchemaTooNew { .. } | SucherError::NoSchema | SucherError::Yaml(_),
            ) => Some("ui.error.save"),
            _ => None,
        }
    }

    /// Keys of the light module.
    fn light_key(&self) -> Option<&'static str> {
        match self {
            ServiceError::NoLight => Some("ui.error.light_none"),
            ServiceError::CameraUnsure => Some("ui.error.camera_unsure"),
            ServiceError::Card(CardFault::Screen) => Some("ui.error.card_screen"),
            ServiceError::Card(CardFault::Range) => Some("ui.error.card_range"),
            ServiceError::Card(CardFault::Uneven) => Some("ui.error.card_uneven"),
            ServiceError::Card(CardFault::Frame) => Some("ui.error.light_none"),
            ServiceError::Light(LightError::NoMeasurement(_)) => Some("ui.error.gone"),
            ServiceError::Light(LightError::Distance(_)) => Some("ui.error.light_distance"),
            ServiceError::Light(LightError::Look(_)) => Some("ui.error.light_look"),
            ServiceError::Material(MaterialError::NotFound(_)) => Some("ui.error.gone"),
            ServiceError::Material(MaterialError::OutOfBounds) => Some("ui.error.light_look"),
            ServiceError::Material(_) => Some("ui.error.save"),
            ServiceError::Lut(_) => Some("ui.error.light_lut"),
            _ => None,
        }
    }
}
