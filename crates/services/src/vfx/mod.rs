//! The VFX module's part of the session: edits, views, the day's export, and its share of
//! projects, trash, backup and sync.

mod backup;
mod close;
mod contents;
mod copy;
mod days;
mod edit;
mod exif;
mod export;
pub use edit::Saved;
mod join;
mod kinds;
mod klappe;
mod lens_name;
mod media;
mod names;
mod parse;
mod pdf;
mod photo;
mod sheets;
mod show;
pub(crate) mod sync;
mod trash;
mod views;

pub(crate) use backup::{backup_text, joined, off_fields, read_backup, replaced};
pub use close::{CloseState, DayClose};
pub use contents::Contents;
pub(crate) use copy::copy_settings;
pub(crate) use days::{day_tile, days_newest_first, size_of};
pub use days::{DayTile, Size};
pub use edit::Filled;
pub use export::Export;
pub use kinds::Group;
pub use klappe::ShotChoice;
pub use klappe_datenblatt::{
    Added, EntityKind, FieldEdit, FilterEdit, Kind, LensEdit, Level, MediaKind, Optics, Step,
    TrashKind,
};
pub use lens_name::focal_in;
pub use media::MediaView;
pub(crate) use media::MEDIA_MAX_BYTES;
#[cfg(test)]
pub(crate) use names::named_keys;
pub(crate) use parse::import_mode;
#[cfg(test)]
pub(crate) use parse::{entity_kind, field_kind, level};
pub use parse::{media_kind, trash_kind};
pub use photo::{PhotoJob, PhotoMeta};
pub(crate) use sheets::Sheets;
#[cfg(test)]
pub(crate) use show::{NO_SPLAT_KEY, ONLY_WITH_KEY, SHOT_LABEL_KEY, SLATE_KEY, SPLAT_LABEL_KEY};
pub(crate) use trash::{entry_key, Deletion};
pub use views::{
    DayItem, DayShot, DayShotsView, DayView, FieldDetail, FieldRow, FilterItem, KindView, LensItem,
    LensRow, NewSetupView, OpenItem, OpenView, OptionView, SettingsView, ShotState, SlateView,
    SplatRow, SplatView, TakeRow, TakeView, TemplateRow, TemplateView,
};
