//! The day's `datenblatt.pdf` (LF-62): the takes with a column per enabled take field, then
//! the splats. The texts are made here, Klappe's writer lays out the pages.

use klappe_datenblatt::{Field, Level, Reach, Value, Values};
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
const INFINITE_KEY: &str = "ui.focus.infinite";

impl Session {
    /// The PDF of a day as bytes.
    pub(super) fn day_pdf(&self, day: Uuid) -> Result<Vec<u8>, ServiceError> {
        Ok(tables_pdf(&self.day_tables(day)?, Theme::Light)?)
    }

    /// The takes' table, and the splats' while the day has one.
    pub(crate) fn day_tables(&self, day: Uuid) -> Result<Vec<ReportTable>, ServiceError> {
        // Each title names day and project, so a printed sheet is known: "Takes · DT05 · Film".
        let name = &self.sheet().day(day)?.name.v;
        let place = format!("{name} · {}", self.project_name());

        let mut tables = vec![self.take_table(day, &place)];
        let splats = self.splat_table(day, &place);
        if !splats.rows.is_empty() {
            tables.push(splats);
        }

        Ok(tables)
    }

    /// The names of a level's enabled fields: the columns after the fixed ones.
    fn field_heads(&self, level: Level) -> Vec<String> {
        let fields = self.sheet().template.active(level);

        fields.iter().map(|f| self.label_text(&f.label)).collect()
    }

    /// The values of a level's enabled fields, in the order of `heads`. A field its condition
    /// hides is empty, as in `take.yaml` and `takes.csv`.
    fn cells(&self, level: Level, values: &Values) -> Vec<String> {
        let template = &self.sheet().template;

        template
            .active(level)
            .iter()
            .map(|f| match template.shown(f, values) {
                true => self.cell_text(f, self.sheet().read(f, values)),
                false => String::new(),
            })
            .collect()
    }

    /// A value as in the app, but ∞ as its word: the PDF writer knows only WinAnsi.
    fn cell_text(&self, field: &Field, value: Option<&Value>) -> String {
        if let Some(Value::Distance(distance)) = value {
            if distance.reach == Reach::Infinite {
                return self.text(INFINITE_KEY).to_string();
            }
        }

        self.value_text(field, value)
    }

    fn take_table(&self, day: Uuid, place: &str) -> ReportTable {
        let mut head = vec![
            self.text(SLATE_HEAD_KEY).to_string(),
            self.text(TIME_HEAD_KEY).to_string(),
        ];
        head.extend(self.field_heads(Level::Take));

        let rows = self
            .sheet()
            .takes_of(day)
            .map(|take| {
                let mut row = vec![self.slate_text(&take.slate.v), self.clock_text(take.time.v)];
                row.extend(self.cells(Level::Take, &take.values));

                row
            })
            .collect();

        ReportTable {
            title: format!("{} · {place}", self.text(TAKES_KEY)),
            head,
            rows,
        }
    }

    fn splat_table(&self, day: Uuid, place: &str) -> ReportTable {
        let mut head = vec![
            self.text(SPLAT_HEAD_KEY).to_string(),
            self.text(ROOM_HEAD_KEY).to_string(),
            self.text(TIME_HEAD_KEY).to_string(),
        ];
        head.extend(self.field_heads(Level::Splat));

        let rows = self
            .sheet()
            .splats_of(day)
            .map(|splat| {
                let time = splat
                    .time
                    .v
                    .map_or_else(String::new, |stamp| self.clock_text(stamp));
                let mut row = vec![splat.label(), splat.room.v.clone(), time];
                row.extend(self.cells(Level::Splat, &splat.values));

                row
            })
            .collect();

        ReportTable {
            title: format!("{} · {place}", self.text(SPLATS_KEY)),
            head,
            rows,
        }
    }
}
