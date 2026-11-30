//! The VFX data sheet without window, files, clock or system (ARCHITECTURE.md): its data,
//! its rules and the export formats as bytes. Texts are keys only; the catalogue is in
//! `services`.

mod choices;
mod error;
mod export;
mod fields;
mod keys;
mod lookup;
mod model;
mod rules;
mod stamp;

pub use choices::{
    Bewegung, FokusringArt, Optik, OsmoObjektiv, OsmoProfil, Profil, Section, Traeger, VfxArt,
};
pub use error::VfxError;
pub use export::{
    backup_json, merge, restore, run_folder, run_zip, sheet_json, take_yaml, takes_csv,
};
pub use keys::all_keys;
pub use model::{
    AfterShoot, Day, Entity, Hdri, Lens, Ring, Run, Scan, Settings, Setup, Sheet, Take, VfxTask,
    SCHEMA,
};
pub use rules::{gaps, open, progress, Gap, Kind, Point, Progress, ScanWarning, Target, Warning};
pub use stamp::Stamp;

#[cfg(test)]
mod tests;
