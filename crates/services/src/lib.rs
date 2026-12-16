//! The session, the one door for every page (ARCHITECTURE.md): holds the app's files and
//! the sheet in use, takes each edit and saves it at once, builds the views and exports,
//! and holds the texts. The bridge calls this crate only.

mod account;
mod backup;
mod clock;
mod copy;
mod devices;
mod docs;
mod error;
mod foot;
mod gone;
mod handout;
mod head;
mod i18n;
mod keep;
mod klappe;
pub mod licht;
mod memo;
mod old;
mod prefs;
mod project;
mod project_file;
mod session;
mod shared_file;
mod sucher;
mod sync;
mod sync_media;
mod sync_status;
mod trash;
pub mod vfx;

pub use account::{
    Account, AccountOffer, AccountView, Connection, FolderEntry, Granted, Listing, NextcloudLogin,
};
pub use clock::{stamp_at, Clock};
pub(crate) use copy::AutoCopy;
pub use copy::{ImportMode, Imported, Merged, SafetyCopy};
pub use error::ServiceError;
pub use foot::Foot;
pub use i18n::{Catalogue, Language};
pub use klappe::{KlappeFiles, KlappeLink, KlappeView};
pub use klappe_datenblatt::Stamp;
pub use prefs::{LanguageOption, Prefs, Theme};
pub use project::{HomeView, JoinNotes, Offer, OfferKind, ProjectItem, Resume};
pub use session::Session;
pub use sucher::{parse_focal, FinderLenses, FinderLook, LensKind, Shot};
#[cfg(test)]
pub(crate) use sync::{SyncFetch, SyncJob};
pub use sync::{SyncFetched, SyncOutcome, SyncPut, SyncReport, SyncRun, SyncStep, SyncTaken};
pub use sync_status::{SyncDone, SyncStatus};
pub use trash::{trash_kind, Removed, TrashItem, TrashView};
pub use vfx::{CloseState, DayClose};

#[cfg(test)]
mod tests;
