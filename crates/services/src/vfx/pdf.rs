//! The day's `datenblatt.pdf` (LF-62): the takes with a column per enabled take field, then
//! the splats. The texts are made here, Klappe's writer lays out the pages.

use klappe_datenblatt::{Level, Values};
use klappe_export::{tables_pdf, ReportTable, Theme};
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

const TAKES_KEY: &str = "ui.pdf.takes";
const SPLATS_KEY: &str = "ui.pdf.splats";
const SLATE_HEAD_KEY: &str = "ui.pdf.slate";
const TIME_HEAD_KEY: &str = "ui.pdf.time";
const SPLAT_HEAD_KEY: &str = "ui.splat.one";
const ROOM_HEAD_KEY: &str = "ui.splat.room";

impl Session {
    /// The PDF of a day as bytes.
    pub(super) fn day_pdf(&self, day: Uuid) -> Result<Vec<u8>, ServiceError> {
        Ok(tables_pdf(&self.day_tables(day)?, Theme::Light)?)
    }

    /// The takes' table, and the splats' while the day has one.
    pub(crate) fn day_tables(&self, day: Uuid) -> Result<Vec<ReportTable>, ServiceError> {
        self.sheet().day(day)?;

        let mut tables = vec![self.take_table(day)];
        let splats = self.splat_table(day);
        if !splats.rows.is_empty() {
            tables.push(splats);
        }

        Ok(tables)
    }

    /// The names of a level's enabled fields: the columns after the fixed ones.
    fn heads(&self, level: Level) -> Vec<String> {
        let fields = self.sheet().template.active(level);

        fields.iter().map(|f| self.label_text(&f.label)).collect()
    }

    /// The values of a level's enabled fields, in the order of `heads`.
    fn cells(&self, level: Level, values: &Values) -> Vec<String> {
        let fields = self.sheet().template.active(level);

        fields
            .iter()
            .map(|f| self.value_text(f, self.sheet().read(f, values)))
            .collect()
    }

    fn take_table(&self, day: Uuid) -> ReportTable {
        let mut head = vec![
            self.text(SLATE_HEAD_KEY).to_string(),
            self.text(TIME_HEAD_KEY).to_string(),
        ];
        head.extend(self.heads(Level::Take));

        let rows = self
            .sheet()
            .takes_of(day)
            .map(|take| {
                let mut row = vec![
                    self.slate_text(&take.slate.v),
                    self.when(&take.time.v.to_string()),
                ];
                row.extend(self.cells(Level::Take, &take.values));

                row
            })
            .collect();

        ReportTable {
            title: self.text(TAKES_KEY).to_string(),
            head,
            rows,
        }
    }

    fn splat_table(&self, day: Uuid) -> ReportTable {
        let mut head = vec![
            self.text(SPLAT_HEAD_KEY).to_string(),
            self.text(ROOM_HEAD_KEY).to_string(),
            self.text(TIME_HEAD_KEY).to_string(),
        ];
        head.extend(self.heads(Level::Splat));

        let rows = self
            .sheet()
            .splats_of(day)
            .map(|splat| {
                let time = splat
                    .time
                    .v
                    .map_or_else(String::new, |stamp| self.when_stamp(stamp));
                let mut row = vec![splat.label(), splat.room.v.clone(), time];
                row.extend(self.cells(Level::Splat, &splat.values));

                row
            })
            .collect();

        ReportTable {
            title: self.text(SPLATS_KEY).to_string(),
            head,
            rows,
        }
    }
}
