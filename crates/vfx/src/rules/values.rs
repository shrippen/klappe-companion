//! The generic value edit: a page's JSON into a field of an entity.

use serde_json::Value as Json;
use uuid::Uuid;

use super::EntityKind;
use crate::error::VfxError;
use crate::mark::Now;
use crate::model::Sheet;
use crate::template::{FieldId, Level, Values};
use crate::value::Value;

impl EntityKind {
    /// The level whose fields the entity holds; `None` for lenses.
    fn level(&self) -> Option<Level> {
        match self {
            EntityKind::Day => Some(Level::Day),
            EntityKind::Take => Some(Level::Take),
            EntityKind::Setup => Some(Level::NewSetup),
            EntityKind::Splat => Some(Level::Splat),
            EntityKind::Lens => None,
        }
    }
}

impl Sheet {
    /// Sets (or, for null and empty text, clears) the value of `field` on an entity. A
    /// value of the wrong type, an unknown lens or a field of another level changes
    /// nothing.
    pub fn set_value(
        &mut self,
        kind: EntityKind,
        id: Uuid,
        field: &FieldId,
        json: &Json,
        now: Now,
    ) -> Result<(), VfxError> {
        let level = kind.level().ok_or(VfxError::NoValues)?;
        let template_field = self
            .template
            .field(field)
            .filter(|f| f.level == level)
            .ok_or_else(|| VfxError::UnknownField(field.0.clone()))?;
        let value = template_field.parse(json)?;
        if let Some(Value::Lens(lens)) = &value {
            self.lens(*lens)?;
        }

        self.values_mut(kind, id)?
            .set(field.clone(), value, now.mark);

        Ok(())
    }

    fn values_mut(&mut self, kind: EntityKind, id: Uuid) -> Result<&mut Values, VfxError> {
        match kind {
            EntityKind::Day => Ok(&mut self.day_mut(id)?.values),
            EntityKind::Take => Ok(&mut self.take_mut(id)?.values),
            EntityKind::Setup => Ok(&mut self.setup_mut(id)?.values),
            EntityKind::Splat => Ok(&mut self.splat_mut(id)?.values),
            EntityKind::Lens => Err(VfxError::NoValues),
        }
    }
}
