//! The edits. Each is saved by the session before it returns.

use core::pin::Pin;

use companion_services::vfx::{media_kind, Saved};
use cxx_qt_lib::QString;

use crate::call::{uuid, Call, Outcome, Reports};
use crate::vfx::qobject::Vfx;

fn json(text: &QString) -> Outcome<serde_json::Value> {
    Ok(serde_json::from_str(&text.to_string())?)
}

/// A slate's take number from QML; a negative one is no take.
fn number(take: i32) -> Outcome<u32> {
    Ok(u32::try_from(take)?)
}

impl Vfx {
    pub(super) fn add_day(self: Pin<&mut Self>, name: &QString) -> QString {
        self.name(|s| Ok(s.add_day(&name.to_string())?))
    }

    pub(super) fn first_take(
        self: Pin<&mut Self>,
        day_id: &QString,
        picture: &QString,
        setup: &QString,
        answers_json: &QString,
    ) -> QString {
        self.make(|s| {
            let (picture, setup) = (picture.to_string(), setup.to_string());

            Ok(s.open_first(uuid(day_id)?, &picture, &setup, &json(answers_json)?)?)
        })
    }

    pub(super) fn next_take(self: Pin<&mut Self>, take_id: &QString) -> QString {
        self.make(|s| Ok(s.next_take(uuid(take_id)?)?))
    }

    pub(super) fn new_setup(
        self: Pin<&mut Self>,
        take_id: &QString,
        picture: &QString,
        setup: &QString,
        answers_json: &QString,
    ) -> QString {
        self.make(|s| {
            let (picture, setup) = (picture.to_string(), setup.to_string());

            Ok(s.open_setup(uuid(take_id)?, &picture, &setup, &json(answers_json)?)?)
        })
    }

    pub(super) fn add_splat(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.make(|s| Ok(s.add_splat(uuid(day_id)?)?))
    }

    /// The new medium's id; `kind` is `photo` or `voice`, `file` a name in the outbox.
    pub(super) fn attach_media(
        self: Pin<&mut Self>,
        owner_id: &QString,
        kind: &QString,
        file: &QString,
    ) -> QString {
        self.make(|s| {
            let kind = media_kind(&kind.to_string())?;

            Ok(s.attach_media(uuid(owner_id)?, kind, &file.to_string())?)
        })
    }

    /// Makes the photo `file` in the outbox ready (size, upright, EXIF); `meta` is the JSON of
    /// what the platform knows: `make`, `model`, `lat`, `lon`.
    pub(super) fn prepare_photo(self: Pin<&mut Self>, file: &QString, meta: &QString) -> bool {
        // Only a file of the outbox changes, no data: the pages need not read again.
        let done = self.attempt(Call::Command, |s| {
            let meta = serde_json::from_str(&meta.to_string())?;

            Ok(s.prepare_photo(&file.to_string(), &meta)?)
        });

        done.is_some()
    }

    pub(super) fn remove_media(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.remove_media(uuid(id)?)?))
    }

    pub(super) fn restore_media(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.restore_media(uuid(id)?)?))
    }

    pub(super) fn add_lens(self: Pin<&mut Self>, name: &QString, details: &QString) -> QString {
        self.make(|s| Ok(s.make_lens(&name.to_string(), &json(details)?)?))
    }

    pub(super) fn add_filter(self: Pin<&mut Self>, name: &QString) -> QString {
        self.make(|s| Ok(s.add_filter(&name.to_string())?))
    }

    /// The new field's id (not a UUID for a standard field, but a new field is a user's).
    pub(super) fn add_field(
        self: Pin<&mut Self>,
        level_name: &QString,
        label: &QString,
        kind: &QString,
    ) -> QString {
        let id = self.change(|s| {
            let (level, label, kind) =
                (level_name.to_string(), label.to_string(), kind.to_string());

            Ok(s.add_field(&level, &label, &kind)?)
        });

        QString::from(id.unwrap_or_default().as_str())
    }

    pub(super) fn edit_day(
        self: Pin<&mut Self>,
        day_id: &QString,
        name: &QString,
        date: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.edit_day(uuid(day_id)?, &name.to_string(), &date.to_string())?))
    }

    pub(super) fn set_slate(
        self: Pin<&mut Self>,
        take_id: &QString,
        picture: &QString,
        setup: &QString,
        take: i32,
    ) -> bool {
        self.alter(|s| {
            let (picture, setup) = (picture.to_string(), setup.to_string());

            Ok(s.set_slate(uuid(take_id)?, &picture, &setup, number(take)?)?)
        })
    }

    pub(super) fn set_time(self: Pin<&mut Self>, take_id: &QString, time: &QString) -> bool {
        self.alter(|s| Ok(s.set_time(uuid(take_id)?, &time.to_string())?))
    }

    pub(super) fn set_splat_room(self: Pin<&mut Self>, splat_id: &QString, room: &QString) -> bool {
        self.alter(|s| Ok(s.set_splat_room(uuid(splat_id)?, &room.to_string())?))
    }

    pub(super) fn set_splat_light(
        self: Pin<&mut Self>,
        splat_id: &QString,
        light: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.set_splat_light(uuid(splat_id)?, &light.to_string())?))
    }

    pub(super) fn set_splat_time(self: Pin<&mut Self>, splat_id: &QString, time: &QString) -> bool {
        self.alter(|s| Ok(s.set_splat_time(uuid(splat_id)?, &time.to_string())?))
    }

    pub(super) fn splat_now(self: Pin<&mut Self>, splat_id: &QString) -> bool {
        self.alter(|s| Ok(s.splat_now(uuid(splat_id)?)?))
    }

    pub(super) fn set_value(
        self: Pin<&mut Self>,
        kind: &QString,
        id: &QString,
        field: &QString,
        value_json: &QString,
    ) -> bool {
        let saved = self.change(|s| {
            Ok(s.set_value(
                &kind.to_string(),
                uuid(id)?,
                &field.to_string(),
                json(value_json)?,
            )?)
        });

        saved == Some(Saved::Written)
    }

    pub(super) fn gap_followers(self: Pin<&mut Self>, take_id: &QString, field: &QString) -> i32 {
        let found = self.attempt(Call::View, |s| {
            Ok(s.gap_followers(uuid(take_id)?, &field.to_string())?.len())
        });

        found.map_or(0, |n| i32::try_from(n).unwrap_or(i32::MAX))
    }

    pub(super) fn fill_followers(self: Pin<&mut Self>, take_id: &QString, field: &QString) -> bool {
        self.alter(|s| {
            s.fill_followers(uuid(take_id)?, &field.to_string())?;
            Ok(())
        })
    }

    pub(super) fn edit_lens(self: Pin<&mut Self>, lens_id: &QString, edit_json: &QString) -> bool {
        self.alter(|s| Ok(s.patch_lens(uuid(lens_id)?, &json(edit_json)?)?))
    }

    pub(super) fn edit_filter(
        self: Pin<&mut Self>,
        filter_id: &QString,
        edit_json: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.patch_filter(uuid(filter_id)?, &json(edit_json)?)?))
    }

    pub(super) fn edit_field(
        self: Pin<&mut Self>,
        field_id: &QString,
        edit_json: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.patch_field(&field_id.to_string(), &json(edit_json)?)?))
    }

    pub(super) fn move_field(self: Pin<&mut Self>, field_id: &QString, step: &QString) -> bool {
        self.alter(|s| Ok(s.move_field(&field_id.to_string(), &step.to_string())?))
    }

    pub(super) fn set_project(self: Pin<&mut Self>, name: &QString) -> bool {
        self.alter(|s| Ok(s.set_project(&name.to_string())?))
    }

    pub(super) fn set_settings(
        self: Pin<&mut Self>,
        scan_gap_h: f64,
        day_start: &QString,
        day_end: &QString,
        focus_unit: &QString,
    ) -> bool {
        self.alter(|s| {
            let (start, end) = (day_start.to_string(), day_end.to_string());

            Ok(s.set_settings(scan_gap_h, &start, &end, &focus_unit.to_string())?)
        })
    }

    pub(super) fn set_first_day(self: Pin<&mut Self>, name: &QString) -> bool {
        self.alter(|s| Ok(s.set_first_day(&name.to_string())?))
    }
}
