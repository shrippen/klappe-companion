//! The checks of the setup, and the list the open project may change (owner, 15.12.2026).

use serde::Serialize;

use super::show::CheckView;
use crate::error::ServiceError;
use crate::session::Session;

/// The project's list, as the settings change it.
#[derive(Debug, Serialize)]
pub struct CheckList {
    pub checks: Vec<CheckView>,
    /// Changed: the standard one can be had again.
    pub own: bool,
}

impl Session {
    pub fn light_checks(&self) -> CheckList {
        let project = self.current();
        let book = &self.light.book;

        CheckList {
            checks: self.check_views(book.checks(project), &[]),
            own: book.has_own_checks(project),
        }
    }

    pub fn add_light_check(&mut self, name: &str) -> Result<(), ServiceError> {
        let project = self.current();
        self.edit_light(|book| book.add_check(project, name))
    }

    pub fn rename_light_check(&mut self, id: &str, name: &str) -> Result<(), ServiceError> {
        let project = self.current();
        self.edit_light(|book| book.rename_check(project, id, name))
    }

    /// Takes a check off the list; the walls kept still name it.
    pub fn remove_light_check(&mut self, id: &str) -> Result<(), ServiceError> {
        let project = self.current();
        self.edit_light(|book| book.remove_check(project, id))
    }

    /// The standard list again.
    pub fn reset_light_checks(&mut self) -> Result<(), ServiceError> {
        let project = self.current();
        self.edit_light(|book| {
            book.reset_checks(project);
            Ok(())
        })
    }

    /// Ticks a check of the setup, or takes the tick away.
    pub fn toggle_light_check(&mut self, check: &str) -> Result<(), ServiceError> {
        let project = self.current();
        self.edit_light(|book| book.toggle(project, check))
    }

    /// As `toggle_light_check`, also for the wall just kept.
    pub fn toggle_kept_light_check(&mut self, check: &str) -> Result<(), ServiceError> {
        let project = self.current();
        self.edit_light(|book| book.toggle_kept(project, check))
    }

    /// The checks are being asked: not again in this setup.
    pub fn light_checks_asked(&mut self) -> Result<(), ServiceError> {
        self.edit_light(|book| {
            book.ask();
            Ok(())
        })
    }
}
