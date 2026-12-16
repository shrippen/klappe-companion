//! The settings of the open project, in `einstellungen-licht-<project id>.yaml`; "Kein Projekt" has
//! its own, under the nil id. The data and its rules are in `companion-licht`.

use companion_licht::{LightError, Settings, SETTINGS_SCHEMA};
use klappe_datenblatt::Mark;
use serde_norway::Value;

use crate::error::ServiceError;
use crate::project_file::{known_schema, ProjectFile};
use crate::session::Session;

impl ProjectFile for Settings {
    const PREFIX: &'static str = "einstellungen-licht-";

    fn from_doc(doc: Value) -> Result<Self, ServiceError> {
        known_schema(&doc, "einstellungen-licht", SETTINGS_SCHEMA)?;

        Ok(serde_norway::from_value(doc)?)
    }

    /// Settings carry no marks: they stay on this device.
    fn high(&self) -> Mark {
        Mark::ZERO
    }

    fn joined(self, other: Self) -> Self {
        Settings::joined(self, other)
    }
}

impl Session {
    pub(super) fn light_settings(&self) -> Settings {
        self.file_or_default(self.current().unwrap_or_default())
    }

    /// Runs `change` on the open project's settings and saves them; nothing is kept when it fails.
    pub(super) fn edit_light_settings(
        &mut self,
        change: impl FnOnce(&mut Settings) -> Result<(), LightError>,
    ) -> Result<(), ServiceError> {
        let mut set = self.light_settings();
        change(&mut set)?;

        self.put_file(self.current().unwrap_or_default(), set)
    }
}
