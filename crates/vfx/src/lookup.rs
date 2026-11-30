//! Finding entities by id and walking the hierarchy.

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Entity, Lens, Run, Setup, Sheet, Take};

fn find<'a, T: Entity>(list: &'a [T], kind: &'static str, id: Uuid) -> Result<&'a T, VfxError> {
    list.iter()
        .find(|e| e.id() == id)
        .ok_or(VfxError::NotFound { kind, id })
}

impl Sheet {
    pub fn day(&self, id: Uuid) -> Result<&Day, VfxError> {
        find(&self.days, "day", id)
    }

    pub fn run(&self, id: Uuid) -> Result<&Run, VfxError> {
        find(&self.runs, "run", id)
    }

    pub fn setup(&self, id: Uuid) -> Result<&Setup, VfxError> {
        find(&self.setups, "setup", id)
    }

    pub fn take(&self, id: Uuid) -> Result<&Take, VfxError> {
        find(&self.takes, "take", id)
    }

    pub fn lens(&self, id: Uuid) -> Result<&Lens, VfxError> {
        find(&self.lenses, "lens", id)
    }

    /// Runs of a day, in sheet order.
    pub fn runs_of(&self, day_id: Uuid) -> impl Iterator<Item = &Run> {
        self.runs.iter().filter(move |r| r.day_id == day_id)
    }

    /// Setups of a run, in sheet order.
    pub fn setups_of(&self, run_id: Uuid) -> impl Iterator<Item = &Setup> {
        self.setups.iter().filter(move |s| s.run_id == run_id)
    }

    /// Takes of a setup, in sheet order.
    pub fn takes_of(&self, setup_id: Uuid) -> impl Iterator<Item = &Take> {
        self.takes.iter().filter(move |t| t.setup_id == setup_id)
    }

    pub(crate) fn setup_mut(&mut self, id: Uuid) -> Result<&mut Setup, VfxError> {
        self.setups
            .iter_mut()
            .find(|s| s.id == id)
            .ok_or(VfxError::NotFound { kind: "setup", id })
    }
}
