//! The edits. Each is saved by the session before it returns.

use core::pin::Pin;

use companion_services::vfx::{EntityKind, StampField};
use cxx_qt_lib::QString;

use super::call::{unknown, uuid, Outcome};
use crate::vfx::qobject::Vfx;

fn kind(name: &QString) -> Outcome<EntityKind> {
    match EntityKind::from_name(&name.to_string()) {
        Some(kind) => Ok(kind),
        None => unknown("kind", name),
    }
}

fn fields(json: &QString) -> Outcome<serde_json::Value> {
    Ok(serde_json::from_str(&json.to_string())?)
}

impl Vfx {
    pub(super) fn add_day(self: Pin<&mut Self>, name: &QString) -> QString {
        self.make(|s| Ok(s.add_day(&name.to_string())?))
    }

    pub(super) fn add_run(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.make(|s| Ok(s.add_run(uuid(day_id)?)?))
    }

    pub(super) fn add_setup(self: Pin<&mut Self>, run_id: &QString) -> QString {
        self.make(|s| Ok(s.add_setup(uuid(run_id)?)?))
    }

    pub(super) fn add_take(self: Pin<&mut Self>, setup_id: &QString) -> QString {
        self.make(|s| Ok(s.add_take(uuid(setup_id)?)?))
    }

    pub(super) fn add_lens(self: Pin<&mut Self>, name: &QString) -> QString {
        self.make(|s| Ok(s.add_lens(&name.to_string())?))
    }

    pub(super) fn next_take(self: Pin<&mut Self>, take_id: &QString) -> QString {
        self.make(|s| Ok(s.next_take(uuid(take_id)?)?))
    }

    pub(super) fn duplicate_setup(self: Pin<&mut Self>, setup_id: &QString) -> QString {
        self.make(|s| Ok(s.duplicate_setup(uuid(setup_id)?)?))
    }

    pub(super) fn duplicate_run(self: Pin<&mut Self>, run_id: &QString) -> QString {
        self.make(|s| Ok(s.duplicate_run(uuid(run_id)?)?))
    }

    pub(super) fn apply_lens(self: Pin<&mut Self>, setup_id: &QString, lens_id: &QString) -> bool {
        self.alter(|s| Ok(s.apply_lens(uuid(setup_id)?, uuid(lens_id)?)?))
    }

    pub(super) fn remove(self: Pin<&mut Self>, kind_name: &QString, id: &QString) -> bool {
        self.alter(|s| Ok(s.delete(kind(kind_name)?, uuid(id)?)?))
    }

    pub(super) fn stamp_now(self: Pin<&mut Self>, run_id: &QString, field: &QString) -> bool {
        self.alter(|s| {
            let Some(field) = StampField::from_name(&field.to_string()) else {
                return unknown("field", field);
            };

            Ok(s.stamp_now(uuid(run_id)?, field)?)
        })
    }

    pub(super) fn patch(
        self: Pin<&mut Self>,
        kind_name: &QString,
        id: &QString,
        fields_json: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.patch(kind(kind_name)?, uuid(id)?, fields(fields_json)?)?))
    }

    pub(super) fn set_project(self: Pin<&mut Self>, name: &QString) -> bool {
        self.alter(|s| Ok(s.set_project(&name.to_string())?))
    }

    pub(super) fn patch_settings(self: Pin<&mut Self>, fields_json: &QString) -> bool {
        self.alter(|s| Ok(s.patch_settings(fields(fields_json)?)?))
    }
}
