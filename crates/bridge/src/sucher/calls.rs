//! The calls of `Sucher`: each is one call of the session.

// The arguments are those of the QML call (`sucher.rs`).
#![allow(clippy::too_many_arguments)]

use core::pin::Pin;

use companion_services::{parse_focal, Shot};
use cxx_qt_lib::QString;

use super::qobject::Sucher;
use crate::call::{uuid, Call, Reports};

/// A location id from QML: empty for none.
fn place_id(text: &QString) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}

impl Sucher {
    pub(super) fn has_project(self: Pin<&mut Self>) -> bool {
        self.attempt(Call::View, |s| Ok(s.sucher_has_project()))
            .unwrap_or(false)
    }

    pub(super) fn places(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_places()))
    }

    pub(super) fn last_place(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_last_place()?))
    }

    pub(super) fn stills(self: Pin<&mut Self>, place: &QString) -> QString {
        self.show(Call::View, |s| {
            Ok(s.sucher_stills(place_id(place).as_deref())?)
        })
    }

    pub(super) fn gallery(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_gallery()?))
    }

    pub(super) fn share(self: Pin<&mut Self>, id: &QString) -> QString {
        self.show(Call::Command, |s| Ok(s.sucher_share(uuid(id)?)?))
    }

    pub(super) fn share_place(self: Pin<&mut Self>, place: &QString) -> QString {
        self.show(Call::Command, |s| {
            Ok(s.sucher_share_place(place_id(place).as_deref())?)
        })
    }

    pub(super) fn format(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_format()?))
    }

    pub(super) fn formats(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_formats()))
    }

    pub(super) fn foot(
        self: Pin<&mut Self>,
        focal_mm: f64,
        frame_w: f64,
        frame_h: f64,
        lut: &QString,
        place: &QString,
        lat: f64,
        lon: f64,
    ) -> QString {
        self.show(Call::View, |s| {
            let shot = Shot::from_parts(
                focal_mm,
                (frame_w, frame_h),
                &lut.to_string(),
                &place.to_string(),
                (lat, lon),
            );

            Ok(s.sucher_foot(&shot)?)
        })
    }

    pub(super) fn foot_fields(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_foot_fields()))
    }

    pub(super) fn look(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_look()))
    }

    pub(super) fn lenses(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.sucher_lenses()))
    }

    pub(super) fn focal(&self, text: &QString) -> f64 {
        parse_focal(&text.to_string()).unwrap_or(0.0)
    }

    pub(super) fn scale(self: Pin<&mut Self>) -> f64 {
        self.attempt(Call::View, |s| Ok(s.sucher_scale()))
            .unwrap_or(1.0)
    }

    pub(super) fn keep(
        self: Pin<&mut Self>,
        file: &QString,
        focal_mm: f64,
        frame_w: f64,
        frame_h: f64,
        lut: &QString,
        place: &QString,
        lat: f64,
        lon: f64,
    ) -> QString {
        self.make(|s| {
            let shot = Shot::from_parts(
                focal_mm,
                (frame_w, frame_h),
                &lut.to_string(),
                &place.to_string(),
                (lat, lon),
            );

            Ok(s.sucher_keep(&file.to_string(), shot)?)
        })
    }

    pub(super) fn set_format(
        self: Pin<&mut Self>,
        name: &QString,
        width_mm: f64,
        height_mm: f64,
    ) -> bool {
        self.alter(|s| Ok(s.sucher_set_format(&name.to_string(), width_mm, height_mm)?))
    }

    pub(super) fn set_foot_fields(self: Pin<&mut Self>, json: &QString) -> bool {
        self.alter(|s| Ok(s.sucher_set_foot(&json.to_string())?))
    }

    pub(super) fn set_look(self: Pin<&mut Self>, json: &QString) -> bool {
        self.alter(|s| Ok(s.sucher_set_look(&json.to_string())?))
    }

    pub(super) fn set_lenses(self: Pin<&mut Self>, json: &QString) -> bool {
        self.alter(|s| Ok(s.sucher_set_lenses(&json.to_string())?))
    }

    pub(super) fn set_scale(self: Pin<&mut Self>, scale: f64) -> bool {
        self.alter(|s| Ok(s.sucher_set_scale(scale)?))
    }

    pub(super) fn set_place(self: Pin<&mut Self>, id: &QString, place: &QString) -> bool {
        self.alter(|s| Ok(s.sucher_set_place(uuid(id)?, place_id(place))?))
    }

    pub(super) fn set_name(self: Pin<&mut Self>, id: &QString, text: &QString) -> bool {
        self.alter(|s| Ok(s.sucher_set_name(uuid(id)?, &text.to_string())?))
    }

    pub(super) fn set_note(self: Pin<&mut Self>, id: &QString, text: &QString) -> bool {
        self.alter(|s| Ok(s.sucher_set_note(uuid(id)?, &text.to_string())?))
    }

    pub(super) fn remove(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(Some(s.sucher_remove(uuid(id)?)?)));

        self.announce_removed(done)
    }
}
