//! Finding entities by id and walking the hierarchy.

use uuid::Uuid;

use crate::error::VfxError;
use crate::model::{Day, Entity, Lens, SetupAnswers, Sheet, Splat, Take};

fn find<'a, T: Entity>(list: &'a [T], kind: &'static str, id: Uuid) -> Result<&'a T, VfxError> {
    list.iter()
        .find(|e| e.id() == id)
        .ok_or(VfxError::NotFound { kind, id })
}

fn find_mut<'a, T: Entity>(
    list: &'a mut [T],
    kind: &'static str,
    id: Uuid,
) -> Result<&'a mut T, VfxError> {
    list.iter_mut()
        .find(|e| e.id() == id)
        .ok_or(VfxError::NotFound { kind, id })
}

impl Sheet {
    pub fn day(&self, id: Uuid) -> Result<&Day, VfxError> {
        find(&self.days, "day", id)
    }

    pub fn take(&self, id: Uuid) -> Result<&Take, VfxError> {
        find(&self.takes, "take", id)
    }

    pub fn splat(&self, id: Uuid) -> Result<&Splat, VfxError> {
        find(&self.splats, "splat", id)
    }

    pub fn setup(&self, id: Uuid) -> Result<&SetupAnswers, VfxError> {
        find(&self.setups, "setup", id)
    }

    pub fn lens(&self, id: Uuid) -> Result<&Lens, VfxError> {
        find(&self.lenses, "lens", id)
    }

    pub(crate) fn day_mut(&mut self, id: Uuid) -> Result<&mut Day, VfxError> {
        find_mut(&mut self.days, "day", id)
    }

    pub(crate) fn take_mut(&mut self, id: Uuid) -> Result<&mut Take, VfxError> {
        find_mut(&mut self.takes, "take", id)
    }

    pub(crate) fn splat_mut(&mut self, id: Uuid) -> Result<&mut Splat, VfxError> {
        find_mut(&mut self.splats, "splat", id)
    }

    pub(crate) fn setup_mut(&mut self, id: Uuid) -> Result<&mut SetupAnswers, VfxError> {
        find_mut(&mut self.setups, "setup", id)
    }

    pub(crate) fn lens_mut(&mut self, id: Uuid) -> Result<&mut Lens, VfxError> {
        find_mut(&mut self.lenses, "lens", id)
    }

    /// Takes of a day, in sheet order.
    pub fn takes_of(&self, day_id: Uuid) -> impl Iterator<Item = &Take> {
        self.takes.iter().filter(move |t| t.day_id == day_id)
    }

    /// Splats of a day, in sheet order.
    pub fn splats_of(&self, day_id: Uuid) -> impl Iterator<Item = &Splat> {
        self.splats.iter().filter(move |s| s.day_id == day_id)
    }

    /// The new-setup answers of the take's day, picture and setup.
    pub fn answers_of(&self, take: &Take) -> Option<&SetupAnswers> {
        self.setups.iter().find(|s| {
            s.day_id == take.day_id
                && s.picture == take.slate.picture
                && s.setup == take.slate.setup
        })
    }
}
