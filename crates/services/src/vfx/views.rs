//! What the pages get: plain data with the texts resolved, serialized to JSON by the
//! bridge. Values are plain JSON: bool, text, number, choice value, lens id, filters as a list of
//! `{filter, strength, name, text}`, ISO time.

use klappe_datenblatt::{EntityKind, Level};
use serde::Serialize;
use serde_json::Value;
use uuid::Uuid;

use super::close::DayClose;
use super::contents::Contents;
use super::kinds::Group;
use super::media::MediaView;

#[derive(Debug, Serialize)]
pub struct SlateView {
    pub picture: String,
    pub setup: String,
    pub take: u32,
    /// The slate as the pages show it: `12A/4 T3`.
    pub label: String,
}

#[derive(Debug, Serialize)]
pub struct OptionView {
    pub value: String,
    pub text: String,
}

#[derive(Debug, Serialize)]
pub struct LensItem {
    pub id: Uuid,
    pub name: String,
}

/// A filter of the list with its strengths (LF-48).
#[derive(Debug, Serialize)]
pub struct FilterItem {
    pub id: Uuid,
    pub name: String,
    pub strengths: Vec<String>,
}

/// How a field is asked: its kind, with what the page needs to show the input.
#[derive(Debug, Serialize)]
pub struct KindView {
    /// `check`, `yes_no`, `text`, `number`, `choice`, `lens`, `filter`, `time`.
    pub name: &'static str,
    pub text: String,
    pub unit: Option<String>,
    /// A distance only: the project's unit as text.
    pub unit_text: Option<String>,
    /// The unit stands before the number: it ends in `/` (`f/` for `f/2.8`).
    pub unit_first: bool,
    /// Its block on the take page.
    pub group: Group,
    /// The input fills a row; the others share one.
    pub whole_row: bool,
    /// The field has preset values (LF-46).
    pub takes_suggestions: bool,
    /// The field page offers a unit.
    pub takes_unit: bool,
    /// The field page offers a list of values.
    pub takes_choices: bool,
    pub options: Vec<OptionView>,
    pub lenses: Vec<LensItem>,
    pub filters: Vec<FilterItem>,
}

/// A preset value of a field (LF-46): what a tap sets and what the chip says.
#[derive(Debug, Serialize)]
pub struct SuggestionView {
    /// A number for a number field, else the text as stored.
    pub value: Value,
    /// The chip's text, with the decimal sign of the language.
    pub text: String,
}

/// One field of an entity as the page shows it.
#[derive(Debug, Serialize)]
pub struct FieldRow {
    pub id: String,
    pub label: String,
    /// A shorter name for a small tile, where the catalogue has one (`<key>.short`).
    pub short: Option<String>,
    pub kind: KindView,
    pub value: Option<Value>,
    /// A time field only: the date it starts with while it has no time (`YYYY-MM-DD`).
    pub default_date: Option<String>,
    /// Differs from the previous take (LF-12).
    pub changed: bool,
    /// Required and empty, or an unticked reminder.
    pub gap: bool,
    pub required: bool,
    /// Preset values, shown as chips above the keyboard while the field is typed in (LF-46).
    pub suggestions: Vec<SuggestionView>,
    /// The value as written for the page: in the language for a text with numbers (shutter,
    /// decimal sign), the clock for a time (`21:30`).
    pub shown: Option<String>,
    /// The value was carried over from the previous take into the first take of another
    /// picture and is not typed in here yet.
    pub carried: bool,
    /// The field shown in the same row (focus from, to; LF-14); it has no row of its own.
    pub pair: Option<Box<FieldRow>>,
}

#[derive(Debug, Serialize)]
pub struct DayItem {
    pub id: Uuid,
    pub name: String,
    pub date: String,
    pub close: DayClose,
}

#[derive(Debug, Serialize)]
pub struct TakeRow {
    pub id: Uuid,
    pub slate: SlateView,
    pub time: String,
    /// `time` to show: `21:40`, with the date before it when not today.
    pub time_text: String,
    pub incomplete: bool,
    /// What changed against the previous take, "Blende 4 · Fokus von 3 m" (LF-12); empty
    /// for the first take of a day or when nothing changed.
    pub changes: String,
}

#[derive(Debug, Serialize)]
pub struct SplatRow {
    pub id: Uuid,
    pub label: String,
    pub room: String,
    pub incomplete: bool,
}

/// The day with the lists of its tabs; the counts are for the tab titles (LF-02).
#[derive(Debug, Serialize)]
pub struct DayView {
    pub id: Uuid,
    pub name: String,
    pub date: String,
    /// A required day field is empty.
    pub incomplete: bool,
    pub takes: Vec<TakeRow>,
    pub splats: Vec<SplatRow>,
    pub take_count: usize,
    pub splat_count: usize,
    pub open_count: usize,
    pub close: DayClose,
    /// What the day's ZIP holds and lacks.
    pub contents: Contents,
}

#[derive(Debug, Serialize)]
pub struct TakeView {
    pub id: Uuid,
    pub day_id: Uuid,
    pub slate: SlateView,
    pub time: String,
    /// `time` to show: `21:40`, with the date before it when not today.
    pub time_text: String,
    pub previous: Option<Uuid>,
    /// What the take is like, "Wie Take 4", or with the whole slate when the previous take is
    /// of another picture or setup, "Wie 12/1 T4"; empty for the first take of a day.
    pub like: String,
    /// The take made right after this one on the same day; none for the last.
    pub next: Option<Uuid>,
    /// The day's last take; none when this is it.
    pub last: Option<Uuid>,
    /// The answers record of the setup; the id for `set_value` of `EntityKind::Setup`.
    pub setup_id: Option<Uuid>,
    pub fields: Vec<FieldRow>,
    pub setup_fields: Vec<FieldRow>,
    /// The setup's shot (LF-73); none without a link to a Klappe project.
    pub shot: Option<FieldRow>,
    /// The scan (splat) the take belongs to (LF-17), a choice; none when the day has no splat.
    pub splat: Option<FieldRow>,
    pub incomplete: bool,
    /// How many fields (a pair once) and whether the scan changed against the previous
    /// take (LF-12); 0 for the first take of a day.
    pub changed_count: usize,
    /// Who changed the take last and when, as a line; empty for a take never edited (LF-78).
    pub changed_by: String,
    /// Photos and voice notes, oldest first (LF-79).
    pub media: Vec<MediaView>,
    /// Light warning (LF-32) and slate warning (LF-16), as texts.
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct NewSetupView {
    /// The take the sheet starts from; none for the first take of a day.
    pub take_id: Option<Uuid>,
    /// Picture of that take; empty for the first take of a day.
    pub picture: String,
    pub proposed: String,
    pub fields: Vec<FieldRow>,
    /// The take's lens field, for a quick change.
    pub lens: Option<FieldRow>,
}

#[derive(Debug, Serialize)]
pub struct SplatView {
    pub id: Uuid,
    pub day_id: Uuid,
    pub label: String,
    pub room: String,
    /// The locations of the linked Klappe project, offered for the room; none without a copy.
    pub room_suggestions: Vec<String>,
    pub light: String,
    pub time: Option<String>,
    /// The date the splat's time starts with while it has none (`YYYY-MM-DD`).
    pub default_date: String,
    pub fields: Vec<FieldRow>,
    pub incomplete: bool,
    /// Who changed the splat last and when, as a line; empty for one never edited (LF-78).
    pub changed_by: String,
    /// Photos, oldest first (LF-79).
    pub media: Vec<MediaView>,
    /// Slate warning (LF-30), as texts.
    pub warnings: Vec<String>,
}

/// An open day, take or splat (LF-51) with what is missing, as texts.
#[derive(Debug, Serialize)]
pub struct OpenItem {
    pub kind: EntityKind,
    pub id: Uuid,
    /// Where it is: the day name, `12/4 T3`, `S3`.
    pub place: String,
    /// What it is: "Take".
    pub kind_text: String,
    pub missing: Vec<String>,
    /// What is wrong beside the gaps: the slate twice in the day.
    pub warnings: Vec<String>,
}

#[derive(Debug, Serialize)]
pub struct OpenView {
    pub items: Vec<OpenItem>,
}

/// Whether a VFX shot of the day's scenes has a take (LF-77).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ShotState {
    Open,
    Shot,
}

/// A VFX shot of the Klappe plan in a scene of the day, as texts (LF-77).
#[derive(Debug, Serialize)]
pub struct DayShot {
    pub id: String,
    /// As on the slate: `12.3`.
    pub number: String,
    /// The short name beside the number; empty for none.
    pub name: String,
    pub effect: String,
    /// The needed checklist points by name.
    pub points: Vec<String>,
    pub takes_today: usize,
    pub takes_total: usize,
    /// "2 heute · 5 gesamt".
    pub takes_text: String,
    pub state: ShotState,
    pub state_text: String,
    /// A new setup of the shot has `hdri` answered yes.
    pub hdri: bool,
}

/// The VFX shots of the scenes with takes on the day (LF-77). `note` explains an empty list:
/// no link, no copy yet, an unreadable copy, no VFX shot.
#[derive(Debug, Serialize)]
pub struct DayShotsView {
    pub note: Option<String>,
    /// No Klappe project is linked: the page offers to do it.
    pub linkable: bool,
    pub shots: Vec<DayShot>,
}

#[derive(Debug, Serialize)]
pub struct TemplateRow {
    pub id: String,
    pub label: String,
    pub kind: &'static str,
    pub kind_text: String,
    pub enabled: bool,
    pub required: bool,
    pub carry: bool,
    pub user: bool,
    /// Counts as switched off: its export key clashes with an earlier field's (LF-61).
    pub key_clash: bool,
    /// The check box it waits for, as text: "nur mit Stativ"; empty when always shown.
    pub shown_with: String,
}

/// All fields of a level in order, switched off ones included (LF-40).
#[derive(Debug, Serialize)]
pub struct TemplateView {
    pub level: Level,
    pub title: String,
    /// Every level of the template, for the tabs.
    pub levels: Vec<OptionView>,
    pub fields: Vec<TemplateRow>,
}

#[derive(Debug, Serialize)]
pub struct FieldDetail {
    pub id: String,
    pub level: Level,
    pub label: String,
    pub user: bool,
    pub kind: KindView,
    pub order: u32,
    /// First or last of its level: no move up or down (LF-40).
    pub first: bool,
    pub last: bool,
    pub enabled: bool,
    pub carry: bool,
    pub required: bool,
    pub condition: Option<String>,
    /// Check fields of the level, to pick a condition from.
    pub condition_choices: Vec<OptionView>,
    /// Every kind a field of the project can take: its name and text.
    pub kinds: Vec<OptionView>,
    pub export_key: String,
    /// The preset values (LF-46), as the chips show them.
    pub suggestions: Vec<SuggestionView>,
}

#[derive(Debug, Serialize)]
pub struct LensRow {
    pub id: Uuid,
    pub name: String,
    pub focal_mm: Option<f64>,
    /// `spherical`, `anamorphic133`, `anamorphic2`, `custom_squeeze`.
    pub optics: String,
    pub optics_text: String,
    pub squeeze: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct SettingsView {
    pub project: String,
    pub scan_gap_h: f64,
    /// `HH:MM`.
    pub day_start: String,
    pub day_end: String,
    /// `m` or `ft`, the unit of new focus input.
    pub focus_unit: String,
    /// The name of the first shooting day, and the names offered for it.
    pub first_day: String,
    pub day_presets: Vec<String>,
}
