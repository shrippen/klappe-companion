//! The data: one `Sheet` document with flat lists, each entity pointing to its parent by id.
//!
//! ```text
//! Sheet
//!  ├─ template  fields per level (what is asked)
//!  ├─ lenses    lens list
//!  ├─ days      Drehtag                 values (Level::Day)
//!  ├─ takes     Take (day_id)           slate, time, values (Level::Take)
//!  ├─ setups    SetupAnswers (day_id)   picture + setup, values (Level::NewSetup)
//!  └─ splats    Splat (day_id)          S<n>, room, light, values (Level::Splat)
//! ```
//! Field names are English snake_case in the stored YAML (the app's own data).

use jiff::civil::{time, Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::stamp::Stamp;
use crate::template::{Template, Values};

/// Version of the stored and exported data (NF-09).
pub const SCHEMA: u32 = 2;

const DEFAULT_SCAN_GAP_H: f64 = 2.0;
const DEFAULT_DAY_START_H: i8 = 6;
const DEFAULT_DAY_END_H: i8 = 20;

/// What the sheet holds by id: used by merge and lookups.
pub trait Entity {
    fn id(&self) -> Uuid;
    fn changed(&self) -> Stamp;
}

/// The whole document (LF-01).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub schema: u32,
    pub project: String,
    pub settings: Settings,
    pub template: Template,
    pub lenses: Vec<Lens>,
    pub days: Vec<Day>,
    pub takes: Vec<Take>,
    pub splats: Vec<Splat>,
    pub setups: Vec<SetupAnswers>,
}

impl Sheet {
    pub fn new(project: &str) -> Self {
        Self {
            schema: SCHEMA,
            project: project.to_string(),
            settings: Settings::default(),
            template: Template::standard(),
            lenses: Vec::new(),
            days: Vec::new(),
            takes: Vec::new(),
            splats: Vec::new(),
            setups: Vec::new(),
        }
    }
}

/// Adjustable values (LF-32).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// Largest allowed gap between the last splat and a take, in hours.
    pub scan_gap_h: f64,
    /// Daylight window `[day_start, day_end)` in local time.
    pub day_start: Time,
    pub day_end: Time,
}

impl Settings {
    /// The span is a number of hours of 0 or more.
    pub fn validate(&self) -> Result<(), VfxError> {
        if !self.scan_gap_h.is_finite() || self.scan_gap_h < 0.0 {
            return Err(VfxError::BadSpan);
        }

        Ok(())
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            scan_gap_h: DEFAULT_SCAN_GAP_H,
            day_start: time(DEFAULT_DAY_START_H, 0, 0, 0),
            day_end: time(DEFAULT_DAY_END_H, 0, 0, 0),
        }
    }
}

/// Drehtag.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    /// Shooting day name, e.g. `DT05`.
    pub name: String,
    pub date: Date,
    pub values: Values,
}

/// The slate (Klappe). Picture and setup are text: "12", "4A".
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Slate {
    pub picture: String,
    pub setup: String,
    pub take: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Take {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub day_id: Uuid,
    pub slate: Slate,
    pub time: Stamp,
    pub values: Values,
}

/// The answers of the "new setup" level, shared by all takes of a day + picture + setup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetupAnswers {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub day_id: Uuid,
    pub picture: String,
    pub setup: String,
    pub values: Values,
}

/// An area scan for the Gaussian splat; its slate is `S<number>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Splat {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub day_id: Uuid,
    pub number: u32,
    pub room: String,
    pub light: String,
    pub time: Option<Stamp>,
    pub values: Values,
}

impl Splat {
    /// `S3`.
    pub fn label(&self) -> String {
        format!("S{}", self.number)
    }
}

/// Lens optics (LF-44).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Optics {
    Spherical,
    Anamorphic133,
    Anamorphic2,
    /// The squeeze is the lens's own `squeeze` value.
    CustomSqueeze,
}

impl Optics {
    pub const ALL: [Optics; 4] = [
        Optics::Spherical,
        Optics::Anamorphic133,
        Optics::Anamorphic2,
        Optics::CustomSqueeze,
    ];

    pub fn key(&self) -> &'static str {
        match self {
            Optics::Spherical => "vfx.optics.spherical",
            Optics::Anamorphic133 => "vfx.optics.anamorphic_133",
            Optics::Anamorphic2 => "vfx.optics.anamorphic_2",
            Optics::CustomSqueeze => "vfx.optics.custom_squeeze",
        }
    }

    /// Squeeze factor; `own` is used for `CustomSqueeze`. `None` for spherical.
    pub fn squeeze(&self, own: Option<f64>) -> Option<f64> {
        match self {
            Optics::Spherical => None,
            Optics::Anamorphic133 => Some(1.33),
            Optics::Anamorphic2 => Some(2.0),
            Optics::CustomSqueeze => own,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub name: String,
    pub focal_mm: Option<f64>,
    pub optics: Optics,
    pub squeeze: Option<f64>,
}

macro_rules! entity {
    ($($kind:ty),*) => {$(
        impl Entity for $kind {
            fn id(&self) -> Uuid {
                self.id
            }

            fn changed(&self) -> Stamp {
                self.changed
            }
        }
    )*};
}

entity!(Day, Take, Splat, SetupAnswers, Lens);
