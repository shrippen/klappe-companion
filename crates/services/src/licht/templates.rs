//! The false colour templates to choose: the makers' and the project's own, which are made and
//! changed here.

use companion_licht as licht;
use companion_licht::{Band, Exposure, FalseColor, MaterialError, Spec, Template, TypedBand};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::picture::{choice, template_key};
use crate::error::ServiceError;
use crate::session::Session;

const NAME_KEY: &str = "ui.light.said.own_template";
const COLOR_KEY: &str = "ui.light.said.color";

/// The keys of the texts made here.
#[cfg(test)]
pub(super) fn named_keys() -> impl Iterator<Item = String> {
    let colors = Exposure::ALL.into_iter().map(color_key);

    Template::ALL
        .into_iter()
        .map(template_key)
        .chain(colors)
        .chain([NAME_KEY.to_string()])
}

fn color_key(color: Exposure) -> String {
    format!("{COLOR_KEY}.{}", choice(color))
}

/// A template as the choice shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TemplateView {
    /// What `Look` calls a maker's, the id of an own one.
    pub value: String,
    pub text: String,
    pub own: bool,
}

/// An own template on its page.
#[derive(Debug, Serialize)]
pub struct OwnTemplateView {
    pub name: String,
    pub bands: Vec<BandView>,
    /// The colours to choose.
    pub colors: Vec<ColorView>,
    /// Whether one more band has room.
    pub room: bool,
}

#[derive(Debug, Serialize)]
pub struct BandView {
    /// Percent as the page types it, and the same as a share, to draw.
    pub from: String,
    pub to: String,
    pub low: f64,
    pub high: f64,
    pub color: Exposure,
}

#[derive(Debug, Serialize)]
pub struct ColorView {
    pub color: Exposure,
    pub text: String,
}

/// An own template as typed.
#[derive(Debug, Deserialize)]
pub struct TypedTemplate {
    name: String,
    bands: Vec<TypedBand>,
}

impl Session {
    /// The templates of the mode shown; the wall's and the makers' for a greenscreen.
    pub fn light_templates(&self) -> Vec<TemplateView> {
        let greenscreen = self.light_look().greenscreen;
        let makers = Template::ALL
            .into_iter()
            .filter(|t| greenscreen || *t != Template::Wall)
            .map(|t| TemplateView {
                value: choice(t),
                text: self.text(&template_key(t)).to_string(),
                own: false,
            });
        let material = self.material();
        let own = material
            .living::<FalseColor>()
            .into_iter()
            .filter(|_| !greenscreen)
            .map(|t| TemplateView {
                value: t.id.to_string(),
                text: t.spec.v.name.clone(),
                own: true,
            });

        makers.chain(own).collect()
    }

    /// The bands of the chosen template, darkest first; none for the wall's own.
    pub fn light_bands(&self) -> Vec<Band> {
        let look = self.light_look();
        if let Some(own) = look.own_template().and_then(|id| self.own_template(id)) {
            return own.bands;
        }

        licht::bands(look.template()).to_vec()
    }

    /// The own template, while it is in the project.
    pub(super) fn own_template(&self, id: Uuid) -> Option<FalseColor> {
        let material = self.material();

        material
            .living::<FalseColor>()
            .into_iter()
            .find(|t| t.id == id)
            .map(|t| t.spec.v.clone())
    }

    /// Makes an own template from the scale the monitor shows, and shows it.
    pub fn light_add_template(&mut self) -> Result<Uuid, ServiceError> {
        let shown = self.light_look();
        let bands = match shown.false_own.and_then(|id| self.own_template(id)) {
            Some(own) => own.bands,
            None => licht::bands(shown.false_template).to_vec(),
        };
        let spec = FalseColor {
            name: self.next_template_name(),
            bands,
        };
        let id = self.edit_material(|m, now| m.add(spec, now))?;
        self.set_light_look(licht::Look {
            false_own: Some(id),
            ..shown
        })?;

        Ok(id)
    }

    /// `Vorlage 1`, the first number free.
    fn next_template_name(&self) -> String {
        let material = self.material();
        let taken = material.living::<FalseColor>();
        let word = self.text(NAME_KEY);

        (1..)
            .map(|n| format!("{word} {n}"))
            .find(|name| taken.iter().all(|t| t.spec.v.name != *name))
            .unwrap_or_default()
    }

    pub fn light_own_template(&self, id: Uuid) -> Result<OwnTemplateView, ServiceError> {
        let template = self.own_template(id).ok_or(MaterialError::NotFound(id))?;

        Ok(OwnTemplateView {
            room: template.with_band().is_some(),
            bands: template.bands.iter().map(|b| self.band_view(b)).collect(),
            colors: Exposure::ALL
                .into_iter()
                .map(|color| ColorView {
                    color,
                    text: self.text(&color_key(color)).to_string(),
                })
                .collect(),
            name: template.name,
        })
    }

    fn band_view(&self, band: &Band) -> BandView {
        // As typed: the page sends back what it was given. Rounded only to lose the binary tail.
        let percent = |share: f64| self.number_text((share * 1e8).round() / 1e6);

        BandView {
            from: percent(band.from),
            to: percent(band.to),
            low: band.from,
            high: band.to,
            color: band.color,
        }
    }

    /// Keeps an own template as typed. False, and nothing is kept, while its bands cannot be
    /// shown; an empty name leaves the one before.
    pub fn light_set_template(
        &mut self,
        id: Uuid,
        text: TypedTemplate,
    ) -> Result<bool, ServiceError> {
        let before = self.own_template(id).ok_or(MaterialError::NotFound(id))?;
        let Some(mut spec) = FalseColor::from_typed(&text.name, &text.bands) else {
            return Ok(false);
        };
        if spec.name.is_empty() {
            spec.name = before.name.clone();
        }
        if spec != before {
            self.edit_material(|m, now| m.change(id, spec, now))?;
        }

        Ok(true)
    }

    /// One more band, where there is room.
    pub fn light_add_band(&mut self, id: Uuid) -> Result<(), ServiceError> {
        let template = self.own_template(id).ok_or(MaterialError::NotFound(id))?;
        match template.with_band().filter(Spec::is_valid) {
            Some(more) => self.edit_material(|m, now| m.change(id, more, now)),
            None => Ok(()),
        }
    }

    /// Takes an own template out of the project, on every device; who showed it sees the maker's
    /// chosen before.
    pub fn light_remove_template(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.edit_material(|m, now| m.delete::<FalseColor>(id, now))
    }
}
