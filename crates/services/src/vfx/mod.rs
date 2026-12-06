//! The VFX module's part of the session: edits, views, the day's export, and its share of
//! projects, trash, backup and sync.

mod backup;
mod days;
mod edit;
mod export;
pub use edit::Saved;
mod join;
mod kinds;
mod klappe;
mod names;
mod parse;
mod sheets;
mod show;
mod sync;
mod trash;
mod views;

pub(crate) use backup::{backup_text, joined, off_fields, read_backup, replaced};
pub use days::Size;
pub(crate) use days::{days_newest_first, size_of};
pub use export::Export;
pub use kinds::Group;
pub use klappe::{KlappeView, ShotChoice};
pub use klappe_datenblatt::{
    Added, EntityKind, FieldEdit, FilterEdit, Kind, LensEdit, Level, Optics, Step, TrashKind,
};
#[cfg(test)]
pub(crate) use names::named_keys;
pub(crate) use parse::import_mode;
pub use parse::trash_kind;
#[cfg(test)]
pub(crate) use parse::{entity_kind, field_kind, level};
pub(crate) use sheets::Sheets;
#[cfg(test)]
pub(crate) use show::{NO_SPLAT_KEY, ONLY_WITH_KEY, SHOT_LABEL_KEY, SLATE_KEY, SPLAT_LABEL_KEY};
#[cfg(test)]
pub(crate) use sync::{SyncFetch, SyncJob};
pub use sync::{SyncFetched, SyncOutcome, SyncPut, SyncReport, SyncRun, SyncStep, SyncTaken};
pub use views::{
    DayItem, DayView, FieldDetail, FieldRow, FilterItem, KindView, LensItem, LensRow, NewSetupView,
    OpenItem, OpenView, OptionView, SettingsView, SlateView, SplatRow, SplatView, TakeRow,
    TakeView, TemplateRow, TemplateView,
};
