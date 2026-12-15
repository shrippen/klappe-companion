//! The light module's part of the session: the greenscreen being lit and the measurements kept.
//! The measurements belong to no project, the settings of the views to the open one; its document
//! is `<data>/licht.yaml`.
//!
//! ```text
//! page: frame (JSON, several a second) ──► light_frame ──► LightView   nothing is saved
//!       frame of the grey card         ──► light_card  ──► setup, saved
//!       picture in the outbox          ──► light_keep  ──► measurement, saved
//!       view as seen, in the outbox    ──► light_keep_picture ──► picture, saved
//! ```

mod frames;
mod lut;
mod material;
mod picture;
mod show;
pub(crate) mod sync;
mod templates;

use std::collections::BTreeMap;

use companion_licht as licht;
use companion_licht::{Book, Frame, Look, Response, Wall};
use companion_store::Store;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

pub use frames::FrameView;
pub use lut::{ChainView, LutView};
pub use picture::PictureView;
#[cfg(test)]
pub(crate) use show::named_keys;
pub use show::{
    CheckView, Kept, LightHome, LightItem, LightView, MeasurementView, ResponseView, Tier,
};
pub use templates::{OwnTemplateView, TemplateView, TypedTemplate};

/// Name of the document; in no backup yet (ARCHITECTURE.md, known deviations).
const DOC: &str = "licht";
const PICTURE_EXT: &str = "jpg";
const CM_PER_M: f64 = 100.0;

/// What the module holds while the app runs.
#[derive(Debug, Default)]
pub(crate) struct Light {
    book: Book,
    /// How this camera answers to the exposure, as last checked.
    response: Option<Response>,
    /// The wall of the last frame: what `light_keep` keeps.
    last: Option<Wall>,
    /// The name a document that cannot be read still has to be set aside under: until then
    /// nothing is written over it.
    aside: Option<String>,
}

impl Light {
    /// Reads the document. One that cannot be read is set aside in `auto/` and the module starts
    /// empty: the meter must work on set whatever its notes look like.
    pub(crate) fn load(store: &Store, now_secs: i64) -> Self {
        let read = match store.load::<Book>(DOC) {
            Ok(book) => {
                let book = book.unwrap_or_default();
                book.check().map(|()| book).map_err(|e| e.to_string())
            }
            Err(e) => Err(e.to_string()),
        };

        let mut light = Self::default();
        match read {
            Ok(book) => light.book = book,
            Err(e) => {
                eprintln!("{DOC}.yaml unreadable, set aside: {e}");
                let name = format!("{DOC}-{now_secs}.yaml");
                if let Err(e) = store.copy_to_auto(DOC, &name) {
                    eprintln!("{DOC}.yaml not set aside: {e}");
                    light.aside = Some(name);
                }
            }
        }

        light
    }

    fn camera(&self) -> Response {
        self.response.unwrap_or(Response::PLAIN)
    }
}

impl Session {
    /// Runs `change` on a copy of the book and keeps it only once it is saved.
    pub(super) fn edit_light<T>(
        &mut self,
        change: impl FnOnce(&mut Book) -> Result<T, licht::LightError>,
    ) -> Result<T, ServiceError> {
        if let Some(name) = &self.light.aside {
            self.store().copy_to_auto(DOC, name)?;
            self.light.aside = None;
        }
        let mut next = self.light.book.clone();
        let out = change(&mut next)?;
        self.store().save(DOC, &next)?;
        self.light.book = next;

        Ok(out)
    }

    /// Two frames of the same picture, the second with less exposure: what a stop reads as.
    /// Later frames are corrected by it.
    pub fn light_response(&mut self, full: &str, half: &str) -> Result<ResponseView, ServiceError> {
        let (full, half): (Frame, Frame) =
            (serde_json::from_str(full)?, serde_json::from_str(half)?);
        let response = licht::response(&full, &half);
        self.light.response = Some(response);

        Ok(self.response_view(response))
    }

    /// Measures one frame; none when there is no light in it. Saves nothing.
    pub fn light_frame(&mut self, frame: &str) -> Result<Option<LightView>, ServiceError> {
        let frame: Frame = serde_json::from_str(frame)?;
        self.light.last = licht::wall(&frame, self.light.camera());

        Ok(self.light.last.as_ref().map(|wall| self.light_view(wall)))
    }

    /// Takes the grey card in the middle of the frame as the light on the person.
    pub fn light_card(&mut self, frame: &str) -> Result<(), ServiceError> {
        let frame: Frame = serde_json::from_str(frame)?;
        // A wrong card would shift every later comparison.
        if self.light.camera() == Response::Useless {
            return Err(ServiceError::CameraUnsure);
        }
        let level = licht::card(&frame, self.light.camera())?;
        let at = self.now().timestamp();

        self.edit_light(|book| {
            book.set_card(level, at);
            Ok(())
        })
    }

    /// Keeps the wall of the last frame with the setup. `picture` is a JPEG in the outbox (the
    /// photo beside the wall's colours, with the line of `light_foot`), or empty; it goes into the media files first, so no measurement names a file never kept.
    pub fn light_keep(&mut self, picture: &str) -> Result<Uuid, ServiceError> {
        let wall = self.light.last.clone().ok_or(ServiceError::NoLight)?;
        let id = Uuid::new_v4();
        let file = (!picture.is_empty()).then(|| format!("{id}.{PICTURE_EXT}"));
        if let Some(file) = &file {
            self.store().keep_media(picture, file)?;
        }

        let name = self.next_light_name();
        let at = self.now().timestamp();
        let kept = self.edit_light(|book| {
            book.keep(id, &name, at, &wall, file.clone());
            Ok(id)
        });
        if let (Err(_), Some(file)) = (&kept, &file) {
            let _ = self.store().forget_media(file);
        }
        // The measurement is saved: a file that stays in the outbox is harmless.
        if kept.is_ok() && !picture.is_empty() {
            let _ = self.store().drop_outbox(picture);
        }

        kept
    }

    /// The distance from the person to the wall in metres as typed (`2,4`); empty takes it away.
    pub fn set_light_distance(&mut self, metres: &str) -> Result<(), ServiceError> {
        let cm = match metres.trim().replace(',', ".").as_str() {
            "" => None,
            // A number out of range becomes one the book refuses.
            text => Some((text.parse::<f64>().unwrap_or(0.0) * CM_PER_M).round() as u32),
        };

        self.edit_light(|book| book.set_distance(cm))
    }

    /// Ticks a check of the setup, or takes the tick away.
    pub fn toggle_light_check(&mut self, check: &str) -> Result<(), ServiceError> {
        self.edit_light(|book| book.toggle(check))
    }

    /// As `toggle_light_check`, also for the wall just kept.
    pub fn toggle_kept_light_check(&mut self, check: &str) -> Result<(), ServiceError> {
        self.edit_light(|book| book.toggle_kept(check))
    }

    /// The checks are being asked: not again in this setup.
    pub fn light_checks_asked(&mut self) -> Result<(), ServiceError> {
        self.edit_light(|book| {
            book.ask();
            Ok(())
        })
    }

    /// Starts the next setup; the measurements stay.
    pub fn next_light_setup(&mut self) -> Result<(), ServiceError> {
        self.edit_light(|book| {
            book.next_setup();
            Ok(())
        })
    }

    /// The material and the settings follow a project joined into an older one; a failed write is logged, as for
    /// `prefs.yaml`.
    pub(crate) fn join_light_looks(&mut self, root: impl Fn(Uuid) -> Uuid) {
        self.join_materials(&root);
        if !self.light.book.clone().join_looks(&root) {
            return;
        }
        let saved = self.edit_light(|book| {
            book.join_looks(&root);
            Ok(())
        });
        if let Err(e) = saved {
            eprintln!("{DOC}.yaml not written: {e}");
        }
    }

    /// The open project gets the material and the settings of the views of `from`; answers the LUTs'
    /// new ids by their old ones.
    pub(crate) fn copy_light_look(
        &mut self,
        from: Uuid,
    ) -> Result<BTreeMap<Uuid, Uuid>, ServiceError> {
        let copied = self.copy_material(from);
        let mut look = self.light.book.look(Some(from));
        look.lut = look.lut.and_then(|id| copied.get(&id).copied());
        look.false_own = look.false_own.and_then(|id| copied.get(&id).copied());

        self.set_light_look(look).map(|()| copied)
    }

    /// The settings of the analysis views in the open project.
    pub fn light_look(&self) -> Look {
        let look = self.light.book.look(self.current());

        Look {
            // Taken out meanwhile, also by another device.
            lut: look.lut.filter(|id| self.lut_entry(*id).is_some()),
            false_own: look.false_own.filter(|id| self.own_template(*id).is_some()),
            ..look
        }
    }

    /// Keeps the settings of the analysis views; a wrong one leaves the stored ones.
    pub fn set_light_look(&mut self, look: Look) -> Result<(), ServiceError> {
        if let Some(id) = look.lut.filter(|id| self.lut_entry(*id).is_none()) {
            return Err(licht::MaterialError::NotFound(id).into());
        }
        if let Some(id) = look.false_own.filter(|id| self.own_template(*id).is_none()) {
            return Err(licht::MaterialError::NotFound(id).into());
        }
        let project = self.current();

        self.edit_light(|book| book.set_look(project, look))
    }

    pub fn rename_light(&mut self, id: Uuid, name: &str) -> Result<(), ServiceError> {
        self.edit_light(|book| book.rename(id, name))
    }

    /// Removes a measurement or a picture, and its file, for good; the page asks first.
    pub fn remove_light(&mut self, id: Uuid) -> Result<(), ServiceError> {
        let gone = self.edit_light(|book| book.remove(id))?;
        if let Some(file) = gone {
            if let Err(e) = self.store().forget_media(&file) {
                eprintln!("picture {file} not removed: {e}");
            }
        }

        Ok(())
    }
}
