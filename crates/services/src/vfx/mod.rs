//! The VFX operations of the session: edits, views, export and import.

mod edit;
pub use edit::Saved;
mod join;
mod kinds;
mod klappe;
mod names;
mod parse;
mod projects;
mod show;
mod sync;
mod transfer;
mod trash;
mod views;

pub use join::{JoinNotes, Offer, OfferKind, Size};
pub use kinds::Group;
pub use klappe::{KlappeView, ShotChoice};
pub use klappe_datenblatt::{
    Added, EntityKind, FieldEdit, FilterEdit, Kind, LensEdit, Level, Optics, Step, TrashKind,
};
#[cfg(test)]
pub(crate) use names::named_keys;
pub use parse::trash_kind;
#[cfg(test)]
pub(crate) use parse::{entity_kind, field_kind, level};
pub use projects::{HomeView, ProjectItem, Resume};
#[cfg(test)]
pub(crate) use show::{
    FIRST_DAY_KEY, NO_SPLAT_KEY, ONLY_WITH_KEY, SHOT_LABEL_KEY, SLATE_KEY, SPLAT_LABEL_KEY,
};
#[cfg(test)]
pub(crate) use sync::{SyncFetch, SyncJob};
pub use sync::{SyncFetched, SyncOutcome, SyncPut, SyncReport, SyncRun, SyncStep, SyncTaken};
pub(crate) use transfer::AutoCopy;
pub use transfer::{Export, ImportMode, Imported, Merged};
pub use trash::{Removed, SafetyCopy, TrashItem, TrashView};
pub use views::{
    DayItem, DayView, FieldDetail, FieldRow, FilterItem, KindView, LensItem, LensRow, NewSetupView,
    OpenItem, OpenView, OptionView, SettingsView, SlateView, SplatRow, SplatView, TakeRow,
    TakeView, TemplateRow, TemplateView,
};
