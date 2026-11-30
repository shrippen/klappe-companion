//! The data: one `Sheet` document with flat lists, each entity pointing to its parent by id.
//!
//! ```text
//! Sheet
//!  ├─ days      Drehtag
//!  ├─ runs      Durchlauf   (day_id)   scan, HDRI, after-shoot checklist
//!  ├─ setups    Einstellung (run_id)   rig, witness, focus ring, lens
//!  ├─ takes     Take        (setup_id) clips, checks, VFX tasks
//!  └─ lenses    lens list, used to pre-fill a setup (LF-35)
//! ```
//! Field names are English snake_case in the stored YAML (the app's own data).
//! Every checklist point and required field has a text key as an associated const
//! beside its struct; the UI looks the text up.

use jiff::civil::{time, Date, Time};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::choices::{
    Bewegung, FokusringArt, Optik, OsmoObjektiv, OsmoProfil, Profil, Traeger, VfxArt,
};
use crate::stamp::Stamp;

/// Version of the stored and exported data (NF-09).
pub const SCHEMA: u32 = 1;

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
    pub days: Vec<Day>,
    pub runs: Vec<Run>,
    pub setups: Vec<Setup>,
    pub takes: Vec<Take>,
    pub lenses: Vec<Lens>,
}

impl Sheet {
    pub const PROJECT: &'static str = "vfx.project";

    pub fn new(project: &str) -> Self {
        Self {
            schema: SCHEMA,
            project: project.to_string(),
            settings: Settings::default(),
            days: Vec::new(),
            runs: Vec::new(),
            setups: Vec::new(),
            takes: Vec::new(),
            lenses: Vec::new(),
        }
    }
}

/// Adjustable values (LF-21).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// Largest allowed gap between scan time and take time, in hours.
    pub scan_gap_h: f64,
    /// Daylight window `[day_start, day_end)` in local time.
    pub day_start: Time,
    pub day_end: Time,
}

impl Settings {
    pub const SCAN_GAP: &'static str = "vfx.settings.scan_gap_h";
    pub const DAY_START: &'static str = "vfx.settings.day_start";
    pub const DAY_END: &'static str = "vfx.settings.day_end";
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
}

/// Durchlauf: one room in one light, with scan and the takes belonging to it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub day_id: Uuid,
    /// Folder name of the export (LF-10).
    pub name: String,
    /// Motiv/Raum.
    pub room: String,
    pub scan: Scan,
    pub hdri: Hdri,
    pub after: AfterShoot,
    pub notes: String,
}

/// Scan checklist with an extra field per point (LF-20).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scan {
    pub in_light: bool,
    pub time: Option<Stamp>,
    pub pattern: bool,
    pub osmo: bool,
    pub osmo_clips: Option<String>,
    pub nikon: bool,
    pub nikon_count: Option<u32>,
    pub nikon_first: Option<String>,
    pub nikon_last: Option<String>,
    pub color_card: bool,
    pub color_card_clip: Option<String>,
}

impl Scan {
    pub const IN_LIGHT: &'static str = "vfx.scan.in_light";
    pub const PATTERN: &'static str = "vfx.scan.pattern";
    pub const OSMO: &'static str = "vfx.scan.osmo";
    pub const NIKON: &'static str = "vfx.scan.nikon";
    pub const COLOR_CARD: &'static str = "vfx.scan.color_card";
}

/// HDRI bracket with the Osmo 360 (LF-25). The sketch mark (LF-56) is not in this version.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hdri {
    pub position: Option<String>,
    pub height_cm: Option<f64>,
    pub iso: Option<u32>,
    pub white_balance_k: Option<u32>,
    pub exposure_count: Option<u32>,
    /// Exposure times in seconds.
    pub shutter_s: Vec<f64>,
    pub first_file: Option<String>,
    pub last_file: Option<String>,
    pub time: Option<Stamp>,
    /// ISO and white balance fixed, only the shutter differs.
    pub fixed_iso_wb: bool,
    pub color_card: bool,
}

impl Hdri {
    pub const POSITION: &'static str = "vfx.hdri.position";
    pub const SHUTTER: &'static str = "vfx.hdri.shutter";
    pub const FIRST_FILE: &'static str = "vfx.hdri.first_file";
    pub const LAST_FILE: &'static str = "vfx.hdri.last_file";
    pub const TIME: &'static str = "vfx.hdri.time";
    pub const FIXED_ISO_WB: &'static str = "vfx.hdri.fixed_iso_wb";
    pub const COLOR_CARD: &'static str = "vfx.hdri.color_card";
}

/// Checklist after the shoot (LF-50).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AfterShoot {
    pub folders: bool,
    pub backup: bool,
    pub clean_plate: bool,
    pub clean_plate_clip: Option<String>,
}

impl AfterShoot {
    pub const FOLDERS: &'static str = "vfx.after.folders";
    pub const BACKUP: &'static str = "vfx.after.backup";
    pub const CLEAN_PLATE: &'static str = "vfx.after.clean_plate";
}

/// Focus ring data of a lens (LF-33, LF-35).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ring {
    pub kind: Option<FokusringArt>,
    pub carrier: Option<Traeger>,
    pub diameter_mm: Option<f64>,
    pub stroke_mm: Option<f64>,
}

/// Einstellung: scene and number with one rig.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setup {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub run_id: Uuid,
    // Head (LF-10).
    pub scene: String,
    /// Text, not a number: "4" or "4A". Duplicating counts up numeric ones.
    pub number: String,
    pub camera: Option<String>,
    pub tasks: Vec<VfxArt>,
    pub tasks_note: String,
    // Hero (LF-30, LF-31).
    pub lens_id: Option<Uuid>,
    pub focal_mm: Option<f64>,
    pub optics: Option<Optik>,
    /// Used for `Optik::CustomSqueeze` only.
    pub squeeze: Option<f64>,
    pub aperture: Option<f64>,
    pub fps: Option<f64>,
    /// Angle or time as written, e.g. `180°` or `1/50`.
    pub shutter: Option<String>,
    pub iso: Option<u32>,
    pub white_balance_k: Option<u32>,
    pub tint: Option<f64>,
    pub hero_profile: Option<Profil>,
    pub resolution: Option<String>,
    pub movement: Option<Bewegung>,
    /// Lens centre above floor; required when the movement is a tripod.
    pub height_cm: Option<f64>,
    // Witness (LF-32).
    pub osmo_profile: Option<OsmoProfil>,
    pub osmo_lens: Option<OsmoObjektiv>,
    pub osmo_fixed: bool,
    pub ring_whole: bool,
    // Focus ring (LF-33).
    pub ring: Ring,
    pub ring_sweep: bool,
    pub ring_sweep_clip: Option<String>,
    pub ring_in_klecks: bool,
    pub ring_klecks_name: Option<String>,
    pub ring_note: String,
    pub notes: String,
}

impl Setup {
    pub const LENS: &'static str = "vfx.rig.lens";
    pub const FOCAL: &'static str = "vfx.rig.focal";
    pub const OPTICS: &'static str = "vfx.rig.optics";
    pub const HERO_PROFILE: &'static str = "vfx.rig.hero_profile";
    pub const MOVEMENT: &'static str = "vfx.rig.movement";
    pub const HEIGHT: &'static str = "vfx.rig.height";
    pub const OSMO_PROFILE: &'static str = "vfx.witness.profile";
    pub const OSMO_LENS: &'static str = "vfx.witness.lens";
    pub const OSMO_FIXED: &'static str = "vfx.witness.fixed";
    pub const RING_WHOLE: &'static str = "vfx.witness.ring_whole";
    pub const RING_KIND: &'static str = "vfx.ring.kind";
    pub const RING_CARRIER: &'static str = "vfx.ring.carrier";
    pub const RING_DIAMETER: &'static str = "vfx.ring.diameter";
    pub const RING_STROKE: &'static str = "vfx.ring.stroke";
    pub const RING_SWEEP: &'static str = "vfx.ring.sweep";
    pub const RING_IN_KLECKS: &'static str = "vfx.ring.in_klecks";

    /// An empty setup with only the head given.
    pub fn new(run_id: Uuid, scene: &str, number: &str, now: Stamp) -> Self {
        Self {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            run_id,
            scene: scene.to_string(),
            number: number.to_string(),
            camera: None,
            tasks: Vec::new(),
            tasks_note: String::new(),
            lens_id: None,
            focal_mm: None,
            optics: None,
            squeeze: None,
            aperture: None,
            fps: None,
            shutter: None,
            iso: None,
            white_balance_k: None,
            tint: None,
            hero_profile: None,
            resolution: None,
            movement: None,
            height_cm: None,
            osmo_profile: None,
            osmo_lens: None,
            osmo_fixed: false,
            ring_whole: false,
            ring: Ring::default(),
            ring_sweep: false,
            ring_sweep_clip: None,
            ring_in_klecks: false,
            ring_klecks_name: None,
            ring_note: String::new(),
            notes: String::new(),
        }
    }
}

/// One VFX task of a take with its frame range (LF-40).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VfxTask {
    pub art: VfxArt,
    pub from_frame: Option<u32>,
    pub to_frame: Option<u32>,
    pub text: String,
}

/// One recording: hero clip and Osmo witness clip (LF-40).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Take {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub setup_id: Uuid,
    pub number: u32,
    pub name: String,
    pub hero_clip: Option<String>,
    pub osmo_clip: Option<String>,
    /// Pattern within about 1 m of the Osmo, both cameras see it.
    pub pattern_near: bool,
    pub pattern_from_s: Option<f64>,
    pub pattern_to_s: Option<f64>,
    pub clap_audible: bool,
    /// Manual time offset between the cameras, seconds.
    pub offset_s: Option<f64>,
    pub vfx: Vec<VfxTask>,
    pub focus_start: Option<String>,
    pub focus_end: Option<String>,
    pub useful: bool,
    pub notes: String,
    /// When the take was made; set from the caller's "now".
    pub time: Stamp,
}

impl Take {
    pub const HERO_CLIP: &'static str = "vfx.take.hero_clip";
    pub const OSMO_CLIP: &'static str = "vfx.take.osmo_clip";
    pub const PATTERN_NEAR: &'static str = "vfx.take.pattern_near";
    pub const CLAP: &'static str = "vfx.take.clap";

    /// An empty take; the name defaults to `Take<number>` (LF-40).
    pub fn new(setup_id: Uuid, number: u32, now: Stamp) -> Self {
        Self {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            setup_id,
            number,
            name: format!("Take{number}"),
            hero_clip: None,
            osmo_clip: None,
            pattern_near: false,
            pattern_from_s: None,
            pattern_to_s: None,
            clap_audible: false,
            offset_s: None,
            vfx: Vec::new(),
            focus_start: None,
            focus_end: None,
            useful: false,
            notes: String::new(),
            time: now,
        }
    }
}

/// A lens of the lens list (LF-35).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lens {
    pub id: Uuid,
    pub created: Stamp,
    pub changed: Stamp,
    pub name: String,
    pub focal_mm: Option<f64>,
    pub optics: Option<Optik>,
    pub squeeze: Option<f64>,
    pub ring: Ring,
}

impl Lens {
    pub fn new(name: &str, now: Stamp) -> Self {
        Self {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            name: name.to_string(),
            focal_mm: None,
            optics: None,
            squeeze: None,
            ring: Ring::default(),
        }
    }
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

entity!(Day, Run, Setup, Take, Lens);

impl Day {
    pub fn new(name: &str, date: Date, now: Stamp) -> Self {
        Self {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            name: name.to_string(),
            date,
        }
    }
}

impl Run {
    /// An empty run with its checklists cleared.
    pub fn new(day_id: Uuid, name: &str, room: &str, now: Stamp) -> Self {
        Self {
            id: Uuid::new_v4(),
            created: now,
            changed: now,
            day_id,
            name: name.to_string(),
            room: room.to_string(),
            scan: Scan::default(),
            hdri: Hdri::default(),
            after: AfterShoot::default(),
            notes: String::new(),
        }
    }
}
