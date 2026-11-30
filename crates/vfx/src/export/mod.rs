//! The export formats as bytes and strings; the caller writes them (ARCHITECTURE.md).

mod backup;
mod datenblatt;
mod take_yaml;
mod zip;

use std::collections::HashSet;

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Run, Sheet};

pub use backup::{backup_json, merge, restore};
pub use datenblatt::{sheet_json, takes_csv};
pub use take_yaml::take_yaml;

/// Folder name used when a run name is empty.
const FALLBACK_NAME: &str = "Durchlauf";

/// The run name as folder in the ZIP and as file stem of the ZIP: letters, digits, `-`, `_`,
/// `.` and spaces stay, the rest becomes `_` (`Saal:Nacht` is `Saal_Nacht`); never empty,
/// never starts with a dot.
pub fn run_folder(run: &Run) -> String {
    let kept: String = run
        .name
        .trim()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || matches!(c, '-' | '_' | '.' | ' ') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let kept = kept.trim_start_matches('.');
    if kept.is_empty() {
        return FALLBACK_NAME.to_string();
    }

    kept.to_string()
}

/// The ZIP of a run, the tree of LF-70 (the PDF follows later):
///
/// ```text
/// <Durchlauf>/Splat/Nikon/.keep
/// <Durchlauf>/Splat/Osmo/.keep
/// <Durchlauf>/Takes/<Take>/take.yaml
/// <Durchlauf>/datenblatt.json
/// <Durchlauf>/takes.csv
/// ```
/// Take folders must be unique: a name used before gets `_<scene>_<setup>` appended, then
/// `_2`, `_3`, ... (the `take:` in the YAML keeps the plain name).
pub fn run_zip(sheet: &Sheet, run_id: Uuid) -> Result<Vec<u8>, VfxError> {
    let root = run_folder(sheet.run(run_id)?);
    let mut zip = zip::Zip::default();
    zip.add(&format!("{root}/Splat/Nikon/.keep"), &[])?;
    zip.add(&format!("{root}/Splat/Osmo/.keep"), &[])?;

    let mut used = HashSet::new();
    for setup in sheet.setups_of(run_id) {
        for take in sheet.takes_of(setup.id) {
            let plain = clean(&take.name, "Take");
            let suffix = format!("{}_{}", clean(&setup.scene, "x"), clean(&setup.number, "x"));
            let folder = unique(&mut used, &plain, &suffix);
            let yaml = take_yaml(sheet, take.id)?;
            zip.add(&format!("{root}/Takes/{folder}/take.yaml"), yaml.as_bytes())?;
        }
    }

    zip.add(
        &format!("{root}/datenblatt.json"),
        sheet_json(sheet, run_id)?.as_bytes(),
    )?;
    zip.add(
        &format!("{root}/takes.csv"),
        takes_csv(sheet, run_id)?.as_bytes(),
    )?;

    zip.finish()
}

/// `name`, or `name_<suffix>`, or that with a counter: the first one not in `used`.
fn unique(used: &mut HashSet<String>, name: &str, suffix: &str) -> String {
    let mut candidate = name.to_string();
    let mut counter = 1;
    while !used.insert(candidate.clone()) {
        counter += 1;
        candidate = match counter {
            2 => format!("{name}_{suffix}"),
            n => format!("{name}_{suffix}_{}", n - 1),
        };
    }

    candidate
}

/// A name safe as one path part: separators and control characters become `_`.
fn clean(name: &str, fallback: &str) -> String {
    let name: String = name
        .trim()
        .chars()
        .map(|c| {
            if c == '/' || c == '\\' || c.is_control() {
                '_'
            } else {
                c
            }
        })
        .collect();
    if name.is_empty() || name == "." || name == ".." {
        return fallback.to_string();
    }

    name
}
