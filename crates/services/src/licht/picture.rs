//! The monitor's pictures: kept as seen, with how the view was set in their bands.

use companion_licht::{Look, Picture, Template, View, WaveMode};
use serde::Serialize;
use uuid::Uuid;

use super::PICTURE_EXT;
use crate::error::ServiceError;
use crate::i18n::fill;
use crate::session::Session;

/// Between two parts of a line.
const SEPARATOR: &str = " · ";
pub(super) const NAME_KEY: &str = "ui.light.said.picture";
/// A frame's ratio is said to a hundredth, as its menu does: 16:9 is `1,78 : 1`.
const RATIO_STEPS: f64 = 100.0;
const DOUBLE_KEY: &str = "ui.light.tool.gain";

/// The two lines in a picture: how it was set, and when and for what it was taken.
#[derive(Debug, Serialize)]
pub struct LightBands {
    pub top: String,
    pub bottom: String,
}

/// One kept picture.
#[derive(Debug, Serialize)]
pub struct PictureView {
    pub id: Uuid,
    pub name: String,
    pub time_text: String,
    /// `Falschfarbe · ARRI`.
    pub said: String,
    /// Where the picture is on this device; none when its file is gone.
    pub picture: Option<String>,
}

/// The word a choice has in the catalogue: its name in the document.
fn choice<T: Serialize>(value: T) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => name,
        _ => String::new(),
    }
}

/// The keys that say how a view is set, its name first.
fn view_keys(look: &Look) -> Vec<String> {
    let name = |view: &str| format!("ui.light.view.{view}");
    match look.view {
        View::Picture => vec![name("picture")],
        View::FalseColor => vec![name("color"), template_key(look.template())],
        View::Mono => vec![name("mono"), format!("ui.light.mono.{}", choice(look.mono))],
        View::Wave => vec![name("wave"), wave_key(look.wave())],
        View::Scope if look.scope_gain => vec![name("scope"), DOUBLE_KEY.to_string()],
        View::Scope => vec![name("scope")],
    }
}

fn template_key(template: Template) -> String {
    format!("ui.light.template.{}", choice(template))
}

fn wave_key(wave: WaveMode) -> String {
    format!("ui.light.wave_mode.{}", choice(wave))
}

impl Session {
    /// How the view is set: `Falschfarbe · ARRI`, `Bild · Wartburg · 2,39 : 1`.
    fn look_text(&self, look: &Look) -> String {
        let mut parts: Vec<String> = view_keys(look)
            .iter()
            .map(|key| self.text(key).to_string())
            .collect();
        if look.view == View::Picture {
            let lut = look.lut.filter(|_| look.lut_on);
            let named = self.light.book.luts.iter().find(|l| Some(l.id) == lut);
            parts.extend(named.map(|l| l.name.clone()));
            if look.frame_on {
                let ratio = (look.frame_ratio * RATIO_STEPS).round() / RATIO_STEPS;
                parts.push(format!("{} : 1", self.number_text(ratio)));
            }
        }

        parts.join(SEPARATOR)
    }

    /// The bands for a picture about to be kept.
    pub fn light_picture_bands(&self) -> LightBands {
        let project = self
            .current()
            .map(|_| self.sheet().project.v.clone())
            .filter(|name| !name.is_empty());
        let mut bottom = vec![self.light_time(self.now().timestamp().as_second())];
        bottom.extend(project);

        LightBands {
            top: self.look_text(&self.light.book.look),
            bottom: bottom.join(SEPARATOR),
        }
    }

    /// Keeps the picture `file` of the outbox, the view as seen. The file goes into the media
    /// first, so no picture names a file never kept.
    pub fn light_keep_picture(&mut self, file: &str) -> Result<Uuid, ServiceError> {
        let id = Uuid::new_v4();
        let media = format!("{id}.{PICTURE_EXT}");
        self.store().keep_media(file, &media)?;

        let picture = Picture {
            id,
            name: self.next_picture_name(),
            at: self.now().timestamp(),
            said: self.look_text(&self.light.book.look),
            file: media.clone(),
        };
        let kept = self.edit_light(|book| {
            book.keep_picture(picture);
            Ok(id)
        });
        // Saved: a file that stays in the outbox is harmless.
        let _ = match kept {
            Ok(_) => self.store().drop_outbox(file),
            Err(_) => self.store().forget_media(&media),
        };

        kept
    }

    /// "Bild 3" after two; never a name another picture has.
    fn next_picture_name(&self) -> String {
        let pictures = &self.light.book.pictures;
        let named = |number: usize| fill(self.text(NAME_KEY), &[&number.to_string()]);

        (pictures.len() + 1..)
            .map(named)
            .find(|name| !pictures.iter().any(|p| &p.name == name))
            .unwrap_or_default()
    }

    pub fn light_picture(&self, id: Uuid) -> Result<PictureView, ServiceError> {
        let Picture {
            name,
            at,
            said,
            file,
            ..
        } = self.light.book.picture(id)?;
        let path = self.store().media_path(file)?;

        Ok(PictureView {
            id,
            name: name.clone(),
            time_text: self.light_time(at.as_second()),
            said: said.clone(),
            picture: path.map(|p| p.to_string_lossy().into_owned()),
        })
    }
}
