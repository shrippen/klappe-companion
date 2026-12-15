//! The line under a kept picture, of every module that keeps one: what it shows, large, how it
//! was set, where and when. The page draws it (`StillCard.qml`); here are its words.
//!
//! ```text
//! ┌──────────────────────────────────────────────┐
//! │ 50 mm   Super 35            Burghof · Tatort │
//! │         2,39 : 1 · LUT      15.12.2026 · 9:41│
//! └──────────────────────────────────────────────┘
//!  title    sub, more                 place, when
//! ```

use serde::Serialize;

use crate::i18n::fill;
use crate::session::Session;

/// Between two parts of a line.
pub(crate) const SEPARATOR: &str = " · ";
pub(crate) const DATE_KEY: &str = "ui.date.full";

/// The steps a ratio is said in: 16:9 is `1,78 : 1`, as the frame's menu says it.
const RATIO_STEPS: f64 = 100.0;

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Foot {
    pub title: String,
    pub sub: String,
    pub more: String,
    pub place: String,
    pub when: String,
}

impl Session {
    /// A frame: `2,39 : 1`.
    pub(crate) fn ratio_text(&self, width: f64, height: f64) -> String {
        let said = |side: f64| self.number_text((side * RATIO_STEPS).round() / RATIO_STEPS);

        format!("{} : {}", said(width), said(height))
    }

    /// The name of the project open; none without one or while it has no name.
    pub(crate) fn foot_project(&self) -> Option<String> {
        self.current()
            .map(|_| self.sheet().project.v.clone())
            .filter(|name| !name.is_empty())
    }

    /// Today, with the year: the picture leaves the app.
    pub(crate) fn foot_date(&self) -> String {
        let local = self.now().local();
        let parts = [
            local.day().to_string(),
            local.month().to_string(),
            local.year().to_string(),
        ];

        fill(self.text(DATE_KEY), &[&parts[0], &parts[1], &parts[2]])
    }

    pub(crate) fn foot_time(&self) -> String {
        self.clock_text(self.now())
    }
}
