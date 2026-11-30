//! The VFX operations of the session: edits, views, export and import.

mod edit;
mod labels;
mod patch;
mod show;
mod transfer;
mod views;

use companion_vfx::Kind;
use serde::{Deserialize, Serialize};

pub use transfer::{Export, ImportMode};
pub use views::{
    ChoiceView, DayView, GapView, LabelView, LensItem, LensView, OptionView, PointView, RunItem,
    RunView, SectionView, SettingsView, SetupItem, SetupView, StartView, TakeRow, TakeView,
    WarningView,
};

/// Which list of the sheet an id belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntityKind {
    Day,
    Run,
    Setup,
    Take,
    Lens,
}

impl From<Kind> for EntityKind {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Day => EntityKind::Day,
            Kind::Run => EntityKind::Run,
            Kind::Setup => EntityKind::Setup,
            Kind::Take => EntityKind::Take,
        }
    }
}

/// The "jetzt" buttons: a time field of a run that is set to the clock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StampField {
    ScanTime,
    HdriTime,
}
