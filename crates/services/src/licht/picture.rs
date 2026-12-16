//! The monitor's pictures: kept as seen, with a line under them that says how the view was set.

use std::path::PathBuf;

use companion_licht::{Look, Picture, Template, View, Wall, WaveMode};
use serde::Serialize;
use uuid::Uuid;

use super::PICTURE_EXT;
use crate::error::ServiceError;
use crate::foot::{Foot, SEPARATOR};
use crate::handout::Handout;
use crate::i18n::fill;
use crate::session::Session;

pub(super) const NAME_KEY: &str = "ui.light.said.picture";
const TITLE_KEY: &str = "ui.light.title";
const DOUBLE_KEY: &str = "ui.light.tool.gain";
const EVEN_KEY: &str = "ui.light.even";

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
pub(super) fn choice<T: Serialize>(value: T) -> String {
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

pub(super) fn template_key(template: Template) -> String {
    format!("ui.light.said.template.{}", choice(template))
}

fn wave_key(wave: WaveMode) -> String {
    format!("ui.light.wave_mode.{}", choice(wave))
}

impl Session {
    /// How the view is set: `Falschfarbe · ARRI`, `Bild · Wartburg · 2,39 : 1`.
    fn look_text(&self, look: &Look) -> String {
        self.look_parts(look).join(SEPARATOR)
    }

    /// The view's name, then each of its settings.
    fn look_parts(&self, look: &Look) -> Vec<String> {
        let mut parts: Vec<String> = view_keys(look)
            .iter()
            .map(|key| self.text(key).to_string())
            .collect();
        if look.view == View::FalseColor {
            let own = look.own_template().and_then(|id| self.own_template(id));
            if let Some(own) = own {
                parts.truncate(1);
                parts.push(own.name);
            }
        }
        if look.view == View::Picture {
            let lut = look.lut.filter(|_| look.lut_on);
            let named = self.light_luts().into_iter().find(|l| Some(l.id) == lut);
            parts.extend(named.map(|l| l.name));
            if look.frame_on {
                parts.push(self.ratio_text(look.frame_ratio, 1.0));
            }
        }

        parts
    }

    /// The line under a picture about to be kept: how the view is set, with a greenscreen what its
    /// wall measured. `light_keep` keeps that same wall.
    pub fn light_foot(&self) -> Foot {
        let wall = self.light.last.as_ref();
        let said = match wall.filter(|_| self.light_look().greenscreen) {
            Some(wall) => self.wall_foot(wall),
            None => self.look_foot(),
        };

        Foot {
            place: self.foot_project().unwrap_or_default(),
            when: [self.foot_date(), self.foot_time()].join(SEPARATOR),
            ..said
        }
    }

    /// `Falschfarbe`, `ARRI`.
    fn look_foot(&self) -> Foot {
        let mut parts = self.look_parts(&self.light_look()).into_iter();

        Foot {
            title: parts.next().unwrap_or_default(),
            sub: parts.next().unwrap_or_default(),
            more: parts.collect::<Vec<_>>().join(SEPARATOR),
            ..Foot::default()
        }
    }

    /// `82 %`, `in ±⅓ Blende`, `Setup 4 · 2,4 m`.
    fn wall_foot(&self, wall: &Wall) -> Foot {
        let setup = &self.light.book.setup;
        let mut more = vec![self.next_light_name()];
        more.extend(setup.distance_cm.map(|cm| self.wall_distance(cm)));

        Foot {
            title: Self::share_text(wall.even),
            sub: self.text(EVEN_KEY).to_string(),
            more: more.join(SEPARATOR),
            ..Foot::default()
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
            said: self.look_text(&self.light_look()),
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
        let book = &self.light.book;
        let pictures = &book.pictures;
        // One in the trash may come back with its name.
        let gone = |name: &String| book.gone.iter().any(|g| g.what.name() == name);
        let named = |number: usize| fill(self.text(NAME_KEY), &[&number.to_string()]);

        (pictures.len() + 1..)
            .map(named)
            .find(|name| !pictures.iter().any(|p| &p.name == name) && !gone(name))
            .unwrap_or_default()
    }

    /// Where a media file is on this device; none when it is gone.
    pub(super) fn light_file(&self, file: &str) -> Option<String> {
        let path = self.store().media_path(file).ok().flatten();

        path.map(|p| p.to_string_lossy().into_owned())
    }

    /// The picture of a kept picture or measurement in the outbox, `<Projekt>_Licht_<Name>.jpg`.
    pub fn light_share(&self, id: Uuid) -> Result<PathBuf, ServiceError> {
        let book = &self.light.book;
        let (media, name) = match book.picture(id) {
            Ok(picture) => (Some(&picture.file), &picture.name),
            Err(_) => {
                let wall = book.measurement(id)?;

                (wall.picture.as_ref(), &wall.name)
            }
        };
        let handout = Handout {
            media: media.ok_or(ServiceError::NoPicture)?.clone(),
            name: name.clone(),
        };

        self.hand_out(self.text(TITLE_KEY), &handout)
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
