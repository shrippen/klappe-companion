//! The generic value edit: a page's JSON into a field of an entity.

use serde_json::Value as Json;
use uuid::Uuid;

use super::EntityKind;
use crate::error::VfxError;
use crate::model::Sheet;
use crate::stamp::Stamp;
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
        now: Stamp,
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

        let (values, changed) = self.values_mut(kind, id)?;
        match value {
            Some(v) => values.insert(field.clone(), v),
            None => values.remove(field),
        };
        *changed = now;

        Ok(())
    }

    fn values_mut(
        &mut self,
        kind: EntityKind,
        id: Uuid,
    ) -> Result<(&mut Values, &mut Stamp), VfxError> {
        match kind {
            EntityKind::Day => {
                let e = self.day_mut(id)?;
                Ok((&mut e.values, &mut e.changed))
            }
            EntityKind::Take => {
                let e = self.take_mut(id)?;
                Ok((&mut e.values, &mut e.changed))
            }
            EntityKind::Setup => {
                let e = self.setup_mut(id)?;
                Ok((&mut e.values, &mut e.changed))
            }
            EntityKind::Splat => {
                let e = self.splat_mut(id)?;
                Ok((&mut e.values, &mut e.changed))
            }
            EntityKind::Lens => Err(VfxError::NoValues),
        }
    }
}
