//! The VFX share of the trash: which kinds the pages delete, and the name of an entry.

use klappe_datenblatt::{EntityKind, TrashKind, TrashName};

use crate::session::Session;
use crate::trash::Removed;

/// The trash kind of what the pages delete; the answers of a setup are only emptied.
pub(super) fn trashed(kind: EntityKind) -> Option<TrashKind> {
    match kind {
        EntityKind::Day => Some(TrashKind::Day),
        EntityKind::Take => Some(TrashKind::Take),
        EntityKind::Splat => Some(TrashKind::Splat),
        EntityKind::Lens => Some(TrashKind::Lens),
        EntityKind::Filter => Some(TrashKind::Filter),
        EntityKind::Setup => None,
    }
}

impl Session {
    /// What the current project's delete took, for the page's "Rückgängig".
    pub(super) fn removed(&self, kind: TrashKind, key: String) -> Removed {
        Removed {
            project: self.sheet().id,
            kind,
            key,
        }
    }

    /// The name a trash entry shows: a take by its slate in the language.
    pub(crate) fn trash_name(&self, name: TrashName) -> String {
        match name {
            TrashName::Text(text) => text,
            TrashName::Slate(slate) => self.slate_text(&slate),
        }
    }
}
