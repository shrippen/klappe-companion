//! What the module reads of the link to a Klappe project: the shots.

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::qobject::Vfx;
use crate::call::{uuid, Call, Reports};

impl Vfx {
    pub(super) fn klappe_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.klappe_view()?))
    }

    pub(super) fn shot_row(
        self: Pin<&mut Self>,
        picture: &QString,
        setup: &QString,
        take_id: &QString,
    ) -> QString {
        self.show(Call::View, |s| {
            // An empty id is no take: the row of a setup not yet made.
            let take = match take_id.is_empty() {
                true => None,
                false => Some(uuid(take_id)?),
            };

            Ok(s.shot_row(&picture.to_string(), &setup.to_string(), take)?)
        })
    }

    pub(super) fn set_shot(self: Pin<&mut Self>, take_id: &QString, text: &QString) -> bool {
        self.alter(|s| Ok(s.set_shot(uuid(take_id)?, &text.to_string())?))
    }

    pub(super) fn set_take_splat(
        self: Pin<&mut Self>,
        take_id: &QString,
        splat_id: &QString,
    ) -> bool {
        self.alter(|s| {
            let text = splat_id.to_string();
            let splat = match text.is_empty() {
                true => None,
                false => Some(uuid(splat_id)?),
            };

            Ok(s.set_take_splat(uuid(take_id)?, splat)?)
        })
    }
}
