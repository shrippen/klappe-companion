//! `datenblatt.json` (6.2) and `takes.csv` of a run.

use serde_json::to_string_pretty;
use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Sheet, Take, VfxTask};

/// Separates the VFX tasks inside one CSV cell.
const TASK_SEPARATOR: &str = " | ";

const CSV_HEADER: [&str; 15] = [
    "scene",
    "setup",
    "take",
    "time",
    "hero_clip",
    "osmo_clip",
    "pattern_near",
    "pattern_from_s",
    "pattern_to_s",
    "clap_audible",
    "offset_s",
    "useful",
    "vfx",
    "focus",
    "notes",
];

impl Sheet {
    /// What belongs to a run: its day, itself, its setups and takes, and the lenses they use.
    /// It is a sheet, so a backup reader can load it too.
    fn of_run(&self, run_id: Uuid) -> Result<Sheet, VfxError> {
        let run = self.run(run_id)?.clone();
        let setups: Vec<_> = self.setups_of(run_id).cloned().collect();
        let takes = self
            .takes
            .iter()
            .filter(|t| setups.iter().any(|s| s.id == t.setup_id))
            .cloned()
            .collect();
        let lenses = self
            .lenses
            .iter()
            .filter(|l| setups.iter().any(|s| s.lens_id == Some(l.id)))
            .cloned()
            .collect();

        Ok(Sheet {
            schema: self.schema,
            project: self.project.clone(),
            settings: self.settings.clone(),
            days: vec![self.day(run.day_id)?.clone()],
            runs: vec![run],
            setups,
            takes,
            lenses,
        })
    }
}

/// All entities of a run with ids, timestamps and every field (6.2).
pub fn sheet_json(sheet: &Sheet, run_id: Uuid) -> Result<String, VfxError> {
    Ok(to_string_pretty(&sheet.of_run(run_id)?)?)
}

/// One take per row, with a header line. Takes follow the setups' order.
pub fn takes_csv(sheet: &Sheet, run_id: Uuid) -> Result<String, VfxError> {
    sheet.run(run_id)?;

    let mut out = CSV_HEADER.join(",");
    out.push('\n');
    for setup in sheet.setups_of(run_id) {
        for take in sheet.takes_of(setup.id) {
            let row = row(&setup.scene, &setup.number, take);
            let cells: Vec<String> = row.iter().map(|c| quote(c)).collect();
            out.push_str(&cells.join(","));
            out.push('\n');
        }
    }

    Ok(out)
}

fn row(scene: &str, setup: &str, t: &Take) -> Vec<String> {
    vec![
        scene.to_string(),
        setup.to_string(),
        t.name.clone(),
        t.time.to_string(),
        t.hero_clip.clone().unwrap_or_default(),
        t.osmo_clip.clone().unwrap_or_default(),
        t.pattern_near.to_string(),
        number(t.pattern_from_s),
        number(t.pattern_to_s),
        t.clap_audible.to_string(),
        number(t.offset_s),
        t.useful.to_string(),
        tasks(&t.vfx),
        focus(t),
        t.notes.clone(),
    ]
}

fn number(value: Option<f64>) -> String {
    value.map(|v| v.to_string()).unwrap_or_default()
}

/// `geist 450-603 Hand durchscheinend | objekt 10-20`.
fn tasks(vfx: &[VfxTask]) -> String {
    let parts: Vec<String> = vfx
        .iter()
        .map(|t| {
            let from = t.from_frame.map(|f| f.to_string()).unwrap_or_default();
            let to = t.to_frame.map(|f| f.to_string()).unwrap_or_default();

            format!("{} {from}-{to} {}", t.art.export(), t.text)
                .trim_end()
                .to_string()
        })
        .collect();

    parts.join(TASK_SEPARATOR)
}

/// Focus start and end marks as `start-end`; empty if neither is set.
fn focus(t: &Take) -> String {
    if t.focus_start.is_none() && t.focus_end.is_none() {
        return String::new();
    }

    let start = t.focus_start.clone().unwrap_or_default();
    let end = t.focus_end.clone().unwrap_or_default();

    format!("{start}-{end}")
}

/// RFC 4180: a cell with a comma, quote or line break is quoted, quotes doubled.
fn quote(cell: &str) -> String {
    if !cell.contains([',', '"', '\n', '\r']) {
        return cell.to_string();
    }

    format!("\"{}\"", cell.replace('"', "\"\""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting_follows_rfc_4180() {
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote("a,b"), "\"a,b\"");
        assert_eq!(quote("say \"hi\""), "\"say \"\"hi\"\"\"");
        assert_eq!(quote("two\nlines"), "\"two\nlines\"");
    }
}
