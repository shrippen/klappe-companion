//! What the pages get: plain data ready to show, serialized to JSON by the bridge.
//! `data` is the entity as stored (field path -> value); `labels` name its fields.

use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::EntityKind;

/// A checklist point with its text.
#[derive(Debug, Serialize)]
pub struct PointView {
    pub key: &'static str,
    pub text: String,
    pub done: bool,
    pub required: bool,
    /// The field to patch when the point is a check mark or an input.
    pub field: Option<&'static str>,
}

/// One section with its progress (LF-60): "4/6", complete or open.
#[derive(Debug, Serialize)]
pub struct SectionView {
    pub id: String,
    pub title: String,
    pub done: u32,
    pub total: u32,
    pub complete: bool,
    pub points: Vec<PointView>,
}

#[derive(Debug, Serialize)]
pub struct LabelView {
    pub field: &'static str,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct OptionView {
    pub value: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct ChoiceView {
    pub field: &'static str,
    pub options: Vec<OptionView>,
}

/// An open point or gap and where to jump to (LF-61, LF-62).
#[derive(Debug, Serialize)]
pub struct GapView {
    pub text: String,
    pub kind: EntityKind,
    pub id: Uuid,
    /// Where it is, e.g. `12/4 Take2`.
    pub place: String,
}

#[derive(Debug, Serialize)]
pub struct WarningView {
    pub text: String,
    pub take_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct SetupItem {
    pub id: Uuid,
    pub scene: String,
    pub number: String,
    pub takes: usize,
    /// Required fields are open (LF-61).
    pub incomplete: bool,
}

#[derive(Debug, Serialize)]
pub struct RunItem {
    pub id: Uuid,
    pub name: String,
    pub room: String,
    pub setups: Vec<SetupItem>,
}

#[derive(Debug, Serialize)]
pub struct DayView {
    pub id: Uuid,
    pub name: String,
    pub date: String,
    pub labels: Vec<LabelView>,
    pub runs: Vec<RunItem>,
}

/// LF-02: the newest day and the setup edited last.
#[derive(Debug, Serialize)]
pub struct StartView {
    pub project: String,
    pub day: Option<DayView>,
    pub last_setup: Option<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct RunView {
    pub id: Uuid,
    pub day_id: Uuid,
    pub data: Value,
    pub labels: Vec<LabelView>,
    /// Scan, HDRI and after the shoot.
    pub sections: Vec<SectionView>,
    pub warnings: Vec<WarningView>,
    pub setups: Vec<SetupItem>,
}

/// LF-41: a row of the take table, check marks as booleans.
#[derive(Debug, Serialize)]
pub struct TakeRow {
    pub id: Uuid,
    pub number: u32,
    pub name: String,
    pub hero_clip: bool,
    pub osmo_clip: bool,
    pub pattern_near: bool,
    pub clap_audible: bool,
    pub useful: bool,
    pub warning: bool,
}

#[derive(Debug, Serialize)]
pub struct LensItem {
    pub id: Uuid,
    pub name: String,
    pub focal_mm: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct SetupView {
    pub id: Uuid,
    pub run_id: Uuid,
    pub data: Value,
    pub labels: Vec<LabelView>,
    pub choices: Vec<ChoiceView>,
    /// Rig, witness, focus ring and takes.
    pub sections: Vec<SectionView>,
    pub incomplete: bool,
    pub gaps: Vec<GapView>,
    pub takes: Vec<TakeRow>,
    pub lenses: Vec<LensItem>,
}

#[derive(Debug, Serialize)]
pub struct TakeView {
    pub id: Uuid,
    pub setup_id: Uuid,
    pub data: Value,
    pub labels: Vec<LabelView>,
    pub choices: Vec<ChoiceView>,
    pub section: SectionView,
    pub warnings: Vec<WarningView>,
}

#[derive(Debug, Serialize)]
pub struct LensView {
    pub id: Uuid,
    pub data: Value,
    pub labels: Vec<LabelView>,
    pub choices: Vec<ChoiceView>,
}

/// LF-01, LF-21: the project name and the adjustable values; `data` is `Sheet.settings`.
#[derive(Debug, Serialize)]
pub struct SettingsView {
    pub project: String,
    pub data: Value,
    pub labels: Vec<LabelView>,
}
