//! The frames both cameras offer: the usual ones and the project's own.

use companion_licht as licht;
use companion_licht::FrameSpec;
use serde::Serialize;
use uuid::Uuid;

use crate::error::ServiceError;
use crate::session::Session;

/// A frame as the choice shows it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FrameView {
    /// "" for a usual frame, which stays.
    pub id: String,
    pub text: String,
    pub ratio: f64,
}

impl Session {
    /// The usual frames, then the project's own.
    pub fn light_frames(&self) -> Vec<FrameView> {
        licht::frames(&self.material())
            .into_iter()
            .map(|f| FrameView {
                id: f.id.map(|id| id.to_string()).unwrap_or_default(),
                ratio: f.spec.ratio(),
                text: if f.spec.name.is_empty() {
                    self.ratio_text(f.spec.width, f.spec.height)
                } else {
                    f.spec.name
                },
            })
            .collect()
    }

    /// Keeps a frame typed as width and height for the project, unless its lines are offered
    /// already; its ratio, none if they make no frame.
    pub fn light_add_frame(
        &mut self,
        width: &str,
        height: &str,
    ) -> Result<Option<f64>, ServiceError> {
        let Some(spec) = FrameSpec::from_typed(width, height) else {
            return Ok(None);
        };
        let ratio = spec.ratio();
        if !licht::is_offered(&self.material(), &spec) {
            self.edit_material(|m, now| m.add(spec, now))?;
        }

        Ok(Some(ratio))
    }

    /// Takes a frame out of the project, on every device; lines that show it stay.
    pub fn light_remove_frame(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.edit_material(|m, now| m.delete::<FrameSpec>(id, now))
    }
}
