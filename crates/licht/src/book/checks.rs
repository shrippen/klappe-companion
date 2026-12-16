//! The checks before the shoot, a list each project may change (owner, 15.12.2026). Until it does,
//! it has the standard ones.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::{Book, LightError};

/// The standard checks, by key; the catalogue names them.
pub const CHECKS: [&str; 7] = [
    "folds", "floor", "shadows", "kelvin", "separate", "shutter", "format",
];

/// One check of a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    /// The key of a standard one, else a UUID.
    pub id: String,
    /// As the person named it; empty: the catalogue names it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// The list of a project that never changed its own.
pub fn standard_checks() -> Vec<Check> {
    CHECKS
        .map(|id| Check {
            id: id.to_string(),
            name: String::new(),
        })
        .to_vec()
}

impl Book {
    /// The checks of `project`.
    pub fn checks(&self, project: Option<Uuid>) -> Vec<Check> {
        self.check_lists
            .get(&project.unwrap_or_default())
            .cloned()
            .unwrap_or_else(standard_checks)
    }

    /// Whether `project` changed its checks.
    pub fn has_own_checks(&self, project: Option<Uuid>) -> bool {
        self.check_lists.contains_key(&project.unwrap_or_default())
    }

    /// Adds a check at the end.
    pub fn add_check(&mut self, project: Option<Uuid>, name: &str) -> Result<(), LightError> {
        let name = named(name)?;
        self.own_checks(project).push(Check {
            id: Uuid::new_v4().to_string(),
            name,
        });

        Ok(())
    }

    pub fn rename_check(
        &mut self,
        project: Option<Uuid>,
        id: &str,
        name: &str,
    ) -> Result<(), LightError> {
        let name = named(name)?;
        self.known(project, id)?;
        for check in self.own_checks(project).iter_mut().filter(|c| c.id == id) {
            check.name.clone_from(&name);
        }

        Ok(())
    }

    /// Takes a check off the list; the walls kept still name it. Its tick stays in the setup, which
    /// is the same for every project.
    pub fn remove_check(&mut self, project: Option<Uuid>, id: &str) -> Result<(), LightError> {
        self.known(project, id)?;
        self.own_checks(project).retain(|c| c.id != id);

        Ok(())
    }

    /// The standard checks again.
    pub fn reset_checks(&mut self, project: Option<Uuid>) {
        self.check_lists.remove(&project.unwrap_or_default());
    }

    /// `to` gets the checks of `from`.
    pub fn copy_checks(&mut self, from: Uuid, to: Option<Uuid>) {
        if let Some(list) = self.check_lists.get(&from).cloned() {
            self.check_lists.insert(to.unwrap_or_default(), list);
        }
    }

    /// How many checks of `project` are done in this setup.
    pub fn checks_done(&self, project: Option<Uuid>) -> usize {
        let list = self.checks(project);

        list.iter()
            .filter(|c| self.setup.checks.contains(&c.id))
            .count()
    }

    /// Whether the person is to be asked for the checks once a wall is kept: one time in a setup,
    /// and not when all are done.
    pub fn asks(&self, project: Option<Uuid>) -> bool {
        !self.setup.asked && self.checks_done(project) < self.checks(project).len()
    }

    /// Ticks a check as `toggle` does, also for the wall just kept: asked after it, the answer is
    /// about it.
    pub fn toggle_kept(&mut self, project: Option<Uuid>, id: &str) -> Result<(), LightError> {
        self.toggle(project, id)?;
        if let Some(last) = self.measurements.last_mut() {
            last.checks.clone_from(&self.setup.checks);
        }

        Ok(())
    }

    /// Ticks a check, or takes the tick away; the walls kept stay as they were.
    pub fn toggle(&mut self, project: Option<Uuid>, id: &str) -> Result<(), LightError> {
        self.known(project, id)?;
        let done = &mut self.setup.checks;
        match done.iter().position(|c| c == id) {
            Some(at) => {
                done.remove(at);
            }
            None => done.push(id.to_string()),
        }

        Ok(())
    }

    fn known(&self, project: Option<Uuid>, id: &str) -> Result<(), LightError> {
        let found = self.checks(project).iter().any(|c| c.id == id);

        found
            .then_some(())
            .ok_or_else(|| LightError::NoCheck(id.to_string()))
    }

    /// The project's own list, begun with the standard one.
    fn own_checks(&mut self, project: Option<Uuid>) -> &mut Vec<Check> {
        self.check_lists
            .entry(project.unwrap_or_default())
            .or_insert_with(standard_checks)
    }
}

fn named(name: &str) -> Result<String, LightError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(LightError::NoName);
    }

    Ok(name.to_string())
}
