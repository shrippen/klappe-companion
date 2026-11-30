//! Deleting entities together with what hangs below them.

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::Sheet;
use crate::rules::Kind;
use crate::stamp::Stamp;

impl Sheet {
    /// Removes the entity and everything below it: a day its runs, a run its setups, a
    /// setup its takes.
    pub fn remove(&mut self, kind: Kind, id: Uuid) -> Result<(), VfxError> {
        match kind {
            Kind::Day => self.remove_day(id),
            Kind::Run => self.remove_run(id),
            Kind::Setup => self.remove_setup(id),
            Kind::Take => self.remove_take(id),
        }
    }

    /// Removes a lens; setups that used it keep their values and lose the link.
    pub fn remove_lens(&mut self, id: Uuid, now: Stamp) -> Result<(), VfxError> {
        self.lens(id)?;
        self.lenses.retain(|l| l.id != id);
        for setup in self.setups.iter_mut().filter(|s| s.lens_id == Some(id)) {
            setup.lens_id = None;
            setup.changed = now;
        }

        Ok(())
    }

    fn remove_day(&mut self, id: Uuid) -> Result<(), VfxError> {
        self.day(id)?;
        let runs: Vec<Uuid> = self.runs_of(id).map(|r| r.id).collect();
        for run in runs {
            self.remove_run(run)?;
        }
        self.days.retain(|d| d.id != id);

        Ok(())
    }

    fn remove_run(&mut self, id: Uuid) -> Result<(), VfxError> {
        self.run(id)?;
        let setups: Vec<Uuid> = self.setups_of(id).map(|s| s.id).collect();
        for setup in setups {
            self.remove_setup(setup)?;
        }
        self.runs.retain(|r| r.id != id);

        Ok(())
    }

    fn remove_setup(&mut self, id: Uuid) -> Result<(), VfxError> {
        self.setup(id)?;
        self.takes.retain(|t| t.setup_id != id);
        self.setups.retain(|s| s.id != id);

        Ok(())
    }

    fn remove_take(&mut self, id: Uuid) -> Result<(), VfxError> {
        self.take(id)?;
        self.takes.retain(|t| t.id != id);

        Ok(())
    }
}
