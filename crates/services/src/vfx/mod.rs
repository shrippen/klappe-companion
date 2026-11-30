//! The VFX operations of the session: edits, views, export and import.

mod edit;
mod join;
mod parse;
mod projects;
mod show;
mod transfer;
mod views;

pub use companion_vfx::{Added, EntityKind, FieldEdit, FilterEdit, Kind, LensEdit, Level, Optics};
pub use join::{JoinNotes, Offer, OfferKind};
pub use parse::{entity_kind, field_kind, import_mode, level};
pub use projects::{HomeView, ProjectItem, Resume};
pub(crate) use transfer::AutoCopy;
pub use transfer::{Export, ImportMode};
pub use views::{
    DayItem, DayView, FieldDetail, FieldRow, FilterItem, KindView, LensItem, LensRow, NewSetupView,
    OpenItem, OpenView, OptionView, SettingsView, SlateView, SplatRow, SplatView, TakeRow,
    TakeView, TemplateRow, TemplateView,
};
