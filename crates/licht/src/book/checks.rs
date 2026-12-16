//! The ticks of the setup. The list is the open project's (`Settings`), so it is handed in.

use super::{Book, LightError};
use crate::settings::{known, Check};

impl Book {
    /// How many of the `checks` are done in this setup.
    pub fn checks_done(&self, checks: &[Check]) -> usize {
        checks
            .iter()
            .filter(|c| self.setup.checks.contains(&c.id))
            .count()
    }

    /// Whether the person is to be asked for the checks once a wall is kept: one time in a setup,
    /// and not when all are done.
    pub fn asks(&self, checks: &[Check]) -> bool {
        !self.setup.asked && self.checks_done(checks) < checks.len()
    }

    /// Ticks a check as `toggle` does, also for the wall just kept: asked after it, the answer is
    /// about it.
    pub fn toggle_kept(&mut self, checks: &[Check], id: &str) -> Result<(), LightError> {
        self.toggle(checks, id)?;
        if let Some(last) = self.measurements.last_mut() {
            last.checks.clone_from(&self.setup.checks);
        }

        Ok(())
    }

    /// Ticks one of the `checks`, or takes the tick away; the walls kept stay as they were.
    pub fn toggle(&mut self, checks: &[Check], id: &str) -> Result<(), LightError> {
        known(checks, id)?;
        let done = &mut self.setup.checks;
        match done.iter().position(|c| c == id) {
            Some(at) => {
                done.remove(at);
            }
            None => done.push(id.to_string()),
        }

        Ok(())
    }
}
