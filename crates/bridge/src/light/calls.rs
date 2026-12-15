//! The calls of `Light`: each is one call of the session.

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::qobject::Light;
use crate::call::{uuid, Call, Reports};

impl Light {
    /// A measuring call as JSON; empty on failure. It changes no data, so no page reads again.
    fn read<T: serde::Serialize>(
        self: Pin<&mut Self>,
        work: impl FnOnce(&mut companion_services::Session) -> crate::call::Outcome<T>,
    ) -> QString {
        let json = self.attempt(Call::View, |s| Ok(serde_json::to_string(&work(s)?)?));

        QString::from(json.unwrap_or_default().as_str())
    }

    pub(super) fn response(self: Pin<&mut Self>, full: &QString, half: &QString) -> QString {
        self.read(|s| Ok(s.light_response(&full.to_string(), &half.to_string())?))
    }

    pub(super) fn measure(self: Pin<&mut Self>, frame: &QString) -> QString {
        self.read(|s| Ok(s.light_frame(&frame.to_string())?))
    }

    pub(super) fn take_card(self: Pin<&mut Self>, frame: &QString) -> bool {
        self.alter(|s| Ok(s.light_card(&frame.to_string())?))
    }

    pub(super) fn keep(self: Pin<&mut Self>, file: &QString) -> QString {
        self.make(|s| Ok(s.light_keep(&file.to_string())?))
    }

    pub(super) fn foot(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_foot()))
    }

    pub(super) fn keep_picture(self: Pin<&mut Self>, file: &QString) -> QString {
        self.make(|s| Ok(s.light_keep_picture(&file.to_string())?))
    }

    pub(super) fn set_distance(self: Pin<&mut Self>, metres: &QString) -> bool {
        self.alter(|s| Ok(s.set_light_distance(&metres.to_string())?))
    }

    pub(super) fn toggle_check(self: Pin<&mut Self>, check: &QString) -> bool {
        self.alter(|s| Ok(s.toggle_light_check(&check.to_string())?))
    }

    pub(super) fn toggle_kept_check(self: Pin<&mut Self>, check: &QString) -> bool {
        self.alter(|s| Ok(s.toggle_kept_light_check(&check.to_string())?))
    }

    pub(super) fn checks(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_checks()))
    }

    pub(super) fn add_check(self: Pin<&mut Self>, name: &QString) -> bool {
        self.alter(|s| Ok(s.add_light_check(&name.to_string())?))
    }

    pub(super) fn rename_check(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool {
        self.alter(|s| Ok(s.rename_light_check(&id.to_string(), &name.to_string())?))
    }

    pub(super) fn remove_check(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.remove_light_check(&id.to_string())?))
    }

    pub(super) fn reset_checks(self: Pin<&mut Self>) -> bool {
        self.alter(|s| Ok(s.reset_light_checks()?))
    }

    pub(super) fn checks_asked(self: Pin<&mut Self>) -> bool {
        self.alter(|s| Ok(s.light_checks_asked()?))
    }

    pub(super) fn next_setup(self: Pin<&mut Self>) -> bool {
        self.alter(|s| Ok(s.next_light_setup()?))
    }

    pub(super) fn rename(self: Pin<&mut Self>, id: &QString, name: &QString) -> bool {
        self.alter(|s| Ok(s.rename_light(uuid(id)?, &name.to_string())?))
    }

    pub(super) fn remove(mut self: Pin<&mut Self>, id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(Some(s.remove_light(uuid(id)?)?)));

        self.announce_removed(done)
    }

    pub(super) fn add_lut(self: Pin<&mut Self>, file: &QString, name: &QString) -> QString {
        self.make(|s| Ok(s.light_add_lut(&file.to_string(), &name.to_string())?))
    }

    pub(super) fn luts(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_luts()))
    }

    pub(super) fn set_lut_input(self: Pin<&mut Self>, id: &QString, input: &QString) -> bool {
        self.alter(|s| {
            let input = serde_json::from_value(serde_json::Value::String(input.to_string()))?;
            Ok(s.set_light_lut_input(uuid(id)?, input)?)
        })
    }

    pub(super) fn remove_lut(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.remove_light_lut(uuid(id)?)?))
    }

    pub(super) fn chain(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_chain()?))
    }

    pub(super) fn chain_of(self: Pin<&mut Self>, id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.light_chain_of(uuid(id)?)?))
    }

    pub(super) fn look(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_look()))
    }

    pub(super) fn set_look(self: Pin<&mut Self>, json: &QString) -> bool {
        self.alter(|s| Ok(s.set_light_look(serde_json::from_str(&json.to_string())?)?))
    }

    pub(super) fn bands(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_bands()))
    }

    pub(super) fn templates(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_templates()))
    }

    pub(super) fn add_template(self: Pin<&mut Self>) -> QString {
        self.make(|s| Ok(s.light_add_template()?))
    }

    pub(super) fn own_template(self: Pin<&mut Self>, id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.light_own_template(uuid(id)?)?))
    }

    pub(super) fn set_template(mut self: Pin<&mut Self>, id: &QString, json: &QString) -> bool {
        let kept = self.as_mut().attempt(Call::Command, |s| {
            let text = serde_json::from_str(&json.to_string())?;
            Ok(s.light_set_template(uuid(id)?, text)?)
        });
        // Refused bands are no change; kept ones the other pages read again.
        if kept != Some(true) {
            return false;
        }
        self.succeeded();

        true
    }

    pub(super) fn add_band(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.light_add_band(uuid(id)?)?))
    }

    pub(super) fn remove_template(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.light_remove_template(uuid(id)?)?))
    }

    pub(super) fn frames(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_frames()))
    }

    pub(super) fn add_frame(self: Pin<&mut Self>, width: &QString, height: &QString) -> f64 {
        let ratio = self.attempt(Call::Command, |s| {
            Ok(s.light_add_frame(&width.to_string(), &height.to_string())?)
        });

        ratio.flatten().unwrap_or(0.0)
    }

    pub(super) fn remove_frame(self: Pin<&mut Self>, id: &QString) -> bool {
        self.alter(|s| Ok(s.light_remove_frame(uuid(id)?)?))
    }

    pub(super) fn home_view(self: Pin<&mut Self>) -> QString {
        self.show(Call::View, |s| Ok(s.light_home()))
    }

    pub(super) fn measurement_view(self: Pin<&mut Self>, id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.light_measurement(uuid(id)?)?))
    }

    pub(super) fn picture_view(self: Pin<&mut Self>, id: &QString) -> QString {
        self.show(Call::View, |s| Ok(s.light_picture(uuid(id)?)?))
    }

    pub(super) fn share(self: Pin<&mut Self>, id: &QString) -> QString {
        self.show(Call::Command, |s| Ok(s.light_share(uuid(id)?)?))
    }
}
