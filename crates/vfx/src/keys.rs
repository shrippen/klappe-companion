//! Every text key of the crate in one list, so the catalogue can be checked for gaps.

use crate::choices::{
    Bewegung, FokusringArt, Optik, OsmoObjektiv, OsmoProfil, Profil, Section, Traeger, VfxArt,
};
use crate::model::{AfterShoot, Day, Hdri, Lens, Run, Scan, Settings, Setup, Sheet, Take, VfxTask};
use crate::rules::ScanWarning;

/// Keys of points and fields, beside their types in `model`.
const FIELD_KEYS: &[&str] = &[
    Day::NAME,
    Day::DATE,
    Run::NAME,
    Run::ROOM,
    Run::NOTES,
    Scan::IN_LIGHT,
    Scan::PATTERN,
    Scan::OSMO,
    Scan::NIKON,
    Scan::COLOR_CARD,
    Scan::TIME,
    Scan::OSMO_CLIPS,
    Scan::NIKON_COUNT,
    Scan::NIKON_FIRST,
    Scan::NIKON_LAST,
    Scan::COLOR_CARD_CLIP,
    Hdri::POSITION,
    Hdri::SHUTTER,
    Hdri::FIRST_FILE,
    Hdri::LAST_FILE,
    Hdri::TIME,
    Hdri::FIXED_ISO_WB,
    Hdri::COLOR_CARD,
    Hdri::HEIGHT,
    Hdri::ISO,
    Hdri::WHITE_BALANCE,
    Hdri::EXPOSURE_COUNT,
    AfterShoot::FOLDERS,
    AfterShoot::BACKUP,
    AfterShoot::CLEAN_PLATE,
    AfterShoot::CLEAN_PLATE_CLIP,
    Setup::SCENE,
    Setup::NUMBER,
    Setup::CAMERA,
    Setup::TASKS,
    Setup::TASKS_NOTE,
    Setup::NOTES,
    Setup::LENS,
    Setup::FOCAL,
    Setup::OPTICS,
    Setup::SQUEEZE,
    Setup::APERTURE,
    Setup::FPS,
    Setup::SHUTTER,
    Setup::ISO,
    Setup::WHITE_BALANCE,
    Setup::TINT,
    Setup::HERO_PROFILE,
    Setup::RESOLUTION,
    Setup::MOVEMENT,
    Setup::HEIGHT,
    Setup::OSMO_PROFILE,
    Setup::OSMO_LENS,
    Setup::OSMO_FIXED,
    Setup::RING_WHOLE,
    Setup::RING_KIND,
    Setup::RING_CARRIER,
    Setup::RING_DIAMETER,
    Setup::RING_STROKE,
    Setup::RING_SWEEP,
    Setup::RING_SWEEP_CLIP,
    Setup::RING_IN_KLECKS,
    Setup::RING_KLECKS_NAME,
    Setup::RING_NOTE,
    Take::NAME,
    Take::HERO_CLIP,
    Take::OSMO_CLIP,
    Take::PATTERN_NEAR,
    Take::PATTERN_FROM,
    Take::PATTERN_TO,
    Take::CLAP,
    Take::OFFSET,
    Take::VFX,
    Take::FOCUS_START,
    Take::FOCUS_END,
    Take::USEFUL,
    Take::NOTES,
    Take::TIME,
    VfxTask::FROM_FRAME,
    VfxTask::TO_FRAME,
    VfxTask::TEXT,
    Lens::NAME,
    Sheet::PROJECT,
    Settings::SCAN_GAP,
    Settings::DAY_START,
    Settings::DAY_END,
];

/// Every key a page can show: points, fields, choices, sections and warnings.
pub fn all_keys() -> Vec<&'static str> {
    let mut keys = FIELD_KEYS.to_vec();
    keys.extend([
        Profil::NLog.key(),
        Profil::Custom(String::new()).key(),
        ScanWarning::GapTooLarge.key(),
        ScanWarning::DayNightChange.key(),
    ]);

    keys.extend(Optik::ALL.map(|v| v.key()));
    keys.extend(Bewegung::ALL.map(|v| v.key()));
    keys.extend(OsmoProfil::ALL.map(|v| v.key()));
    keys.extend(OsmoObjektiv::ALL.map(|v| v.key()));
    keys.extend(FokusringArt::ALL.map(|v| v.key()));
    keys.extend(Traeger::ALL.map(|v| v.key()));
    keys.extend(VfxArt::ALL.map(|v| v.key()));
    keys.extend(Section::ALL.map(|v| v.key()));

    keys
}
