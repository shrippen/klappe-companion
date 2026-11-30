//! The data: one `Sheet` document with flat lists, each entity pointing to its parent by id.
//!
//! ```text
//! Sheet
//!  ├─ template  fields per level (what is asked)
//!  ├─ lenses    lens list
//!  ├─ days      Drehtag                 values (Level::Day)
//!  ├─ takes     Take (day_id)           slate, time, values (Level::Take)
//!  ├─ setups    SetupAnswers (day_id)   picture + setup, values (Level::NewSetup)
//!  ├─ splats    Splat (day_id)          S<n>, room, light, values (Level::Splat)
//!  └─ gone      ids deleted, with the mark of the deletion
//! ```
//! Every value that two devices can change is a `Reg`: the value and the mark of its last
//! change, so `merge` can join two copies (LF-61). Field names are English snake_case in the
//! stored YAML (the app's own data).

use std::collections::BTreeMap;

use jiff::civil::{time, Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::error::VfxError;
use crate::mark::{Mark, Reg};
use crate::stamp::Stamp;
use crate::template::{Template, Values};

/// Version of the stored data and the backup (NF-09, LF-61).
pub const SCHEMA: u32 = 3;
/// Version written into `take.yaml`, `splat.yaml`, `drehtag.yaml` and `datenblatt.json`.
pub const EXPORT_SCHEMA: u32 = 2;

/// Seed of the ids of shooting days: the same name gives the same id on every device.
const DAY_NAMESPACE: Uuid = Uuid::from_u128(0x6b6c_6170_7065_2d76_6678_2d64_6179_7331);

const DEFAULT_SCAN_GAP_H: f64 = 2.0;
const DEFAULT_DAY_START_H: i8 = 6;
const DEFAULT_DAY_END_H: i8 = 20;

/// What the sheet holds by id: used by lookups and the merge.
pub trait Entity {
    fn id(&self) -> Uuid;

    /// The mark of the entity's creation.
    fn born(&self) -> Mark;
}

/// The whole document (LF-01).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Sheet {
    pub schema: u32,
    pub project: Reg<String>,
    pub settings: Reg<Settings>,
    pub template: Template,
    pub lenses: Vec<Lens>,
    pub days: Vec<Day>,
    pub takes: Vec<Take>,
    pub splats: Vec<Splat>,
    pub setups: Vec<SetupAnswers>,
    /// Deleted takes, splats, lenses, user fields and days, each with the mark of its
    /// deletion. A merge removes what is listed here.
    pub gone: BTreeMap<Uuid, Mark>,
}

impl Sheet {
    pub fn new(project: &str) -> Self {
        Self {
            schema: SCHEMA,
            project: Reg::zero(project.to_string()),
            settings: Reg::zero(Settings::default()),
            template: Template::standard(),
            lenses: Vec::new(),
            days: Vec::new(),
            takes: Vec::new(),
            splats: Vec::new(),
            setups: Vec::new(),
            gone: BTreeMap::new(),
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

/// Drehtag. Its id comes from its name (`Day::make_id`), so the same day made on two
/// devices is one day.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Day {
    pub id: Uuid,
    pub born: Mark,
    /// Shooting day name, e.g. `DT05`.
    pub name: Reg<String>,
    pub date: Reg<Date>,
    pub values: Values,
}

impl Day {
    /// The id of the `n`-th day of this name (`n` is 0 unless the name is used twice).
    pub fn make_id(name: &str, n: u32) -> Uuid {
        Uuid::new_v5(&DAY_NAMESPACE, format!("{}\0{n}", name.trim()).as_bytes())
    }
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
    pub born: Mark,
    pub day_id: Uuid,
    pub slate: Reg<Slate>,
    pub time: Reg<Stamp>,
    pub values: Values,
}

/// The answers of the "new setup" level, shared by all takes of a day + picture + setup.
/// Its id comes from those three (`SetupAnswers::make_id`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SetupAnswers {
    pub id: Uuid,
    pub born: Mark,
    pub day_id: Uuid,
    pub picture: String,
    pub setup: String,
    pub values: Values,
}

impl SetupAnswers {
    pub fn make_id(day_id: Uuid, picture: &str, setup: &str) -> Uuid {
        Uuid::new_v5(&day_id, format!("{picture}\0{setup}").as_bytes())
    }
}

/// An area scan for the Gaussian splat; its slate is `S<number>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Splat {
    pub id: Uuid,
    pub born: Mark,
    pub day_id: Uuid,
    pub number: u32,
    pub room: Reg<String>,
    pub light: Reg<String>,
    pub time: Reg<Option<Stamp>>,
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

/// What a lens is: one register, so two devices' edits of a lens do not mix.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LensSpec {
    pub name: String,
    pub focal_mm: Option<f64>,
    pub optics: Optics,
    pub squeeze: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub id: Uuid,
    pub born: Mark,
    pub spec: Reg<LensSpec>,
}

macro_rules! entity {
    ($($kind:ty),*) => {$(
        impl Entity for $kind {
            fn id(&self) -> Uuid {
                self.id
            }

            fn born(&self) -> Mark {
                self.born
            }
        }
    )*};
}

entity!(Day, Take, Splat, SetupAnswers, Lens);
