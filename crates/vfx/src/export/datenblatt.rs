//! `datenblatt.json` (6.3) and `takes.csv` of a day.

use serde_json::to_string_pretty;
use uuid::Uuid;

use super::take_yaml::cell;
use crate::error::VfxError;
use crate::model::Sheet;
use crate::template::{Level, Values};
use crate::value::Value;

const CSV_FIXED: [&str; 4] = ["bild", "einstellung", "take", "uhrzeit"];

impl Sheet {
    /// What belongs to a day: itself, its takes, splats and answers, the lenses they use,
    /// and project, settings and template. It is a sheet, so a backup reader loads it too.
    fn of_day(&self, day_id: Uuid) -> Result<Sheet, VfxError> {
        let day = self.day(day_id)?.clone();
        let takes: Vec<_> = self.takes_of(day_id).cloned().collect();
        let splats: Vec<_> = self.splats_of(day_id).cloned().collect();
        let setups: Vec<_> = self
            .setups
            .iter()
            .filter(|s| s.day_id == day_id)
            .cloned()
            .collect();

        let lists: [Vec<&Values>; 4] = [
            vec![&day.values],
            takes.iter().map(|t| &t.values).collect(),
            splats.iter().map(|s| &s.values).collect(),
            setups.iter().map(|s| &s.values).collect(),
        ];
        let used = |id: Uuid| {
            let wanted = Value::Lens(id);
            lists
                .iter()
                .flatten()
                .any(|v| v.values().any(|x| x == &wanted))
        };
        let lenses = self.lenses.iter().filter(|l| used(l.id)).cloned().collect();

        Ok(Sheet {
            schema: self.schema,
            project: self.project.clone(),
            settings: self.settings.clone(),
            template: self.template.clone(),
            lenses,
            days: vec![day],
            takes,
            splats,
            setups,
        })
    }
}

/// All entities of a day with ids, timestamps and values, plus the template (6.3).
pub fn day_json(sheet: &Sheet, day_id: Uuid) -> Result<String, VfxError> {
    Ok(to_string_pretty(&sheet.of_day(day_id)?)?)
}

/// One take per row after a header line: the slate, the time, then one column per enabled
/// take field and then per enabled new-setup field (from the take's setup answers), headed
/// by its export key. Takes in sheet order.
pub fn takes_csv(sheet: &Sheet, day_id: Uuid) -> Result<String, VfxError> {
    sheet.day(day_id)?;
    let enabled = |level| {
        let fields = sheet.template.of_level(level);
        fields.into_iter().filter(|f| f.enabled).collect::<Vec<_>>()
    };
    let (fields, setup_fields) = (enabled(Level::Take), enabled(Level::NewSetup));

    let mut header: Vec<String> = CSV_FIXED.iter().map(|h| h.to_string()).collect();
    header.extend(
        fields
            .iter()
            .chain(&setup_fields)
            .map(|f| f.export_key.clone()),
    );
    let mut out = header.join(",");
    out.push('\n');

    for take in sheet.takes_of(day_id) {
        let mut row = vec![
            take.slate.picture.clone(),
            take.slate.setup.clone(),
            take.slate.take.to_string(),
            take.time.to_string(),
        ];
        row.extend(fields.iter().map(|f| cell(sheet, f, &take.values)));
        let empty = Values::new();
        let answers = sheet.answers_of(take).map_or(&empty, |s| &s.values);
        row.extend(setup_fields.iter().map(|f| cell(sheet, f, answers)));
        let cells: Vec<String> = row.iter().map(|c| quote(c)).collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }

    Ok(out)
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
