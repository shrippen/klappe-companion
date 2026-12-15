//! The VFX share of the trash: which kinds the pages delete, and the name of an entry.

use klappe_datenblatt::{EntityKind, TrashKind, TrashName};

use crate::session::Session;
use crate::trash::{Deletion, Removed, Trashed};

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

/// Key prefix of a medium that is gone, in the record of when deletions were seen.
const MEDIA_KEY: &str = "media";

impl Session {
    /// The deleted entries of the projects as shown.
    pub(crate) fn vfx_trash(&self) -> Vec<Trashed> {
        let mut out = Vec::new();
        for sheet in self.view() {
            out.extend(sheet.trash().into_iter().map(|entry| Trashed {
                project: sheet.id,
                project_name: sheet.project.v.clone(),
                kind: entry.kind.into(),
                key: entry.key,
                label: self.trash_name(entry.label),
                day: entry.day,
                deleted: entry.deleted,
                file: None,
                keep_file: false,
            }));
        }

        out
    }

    /// Every medium that is gone, of the projects as shown (joined ones read as one, so a medium
    /// of a living take is never gone for want of its owner).
    pub(crate) fn vfx_gone_media(&self) -> Vec<Deletion> {
        let mut out = Vec::new();
        for sheet in self.view() {
            for gone in sheet.gone_media() {
                let born = sheet.media.iter().find(|m| m.id == gone.id).map(|m| m.born);
                out.push(Deletion {
                    key: format!("{MEDIA_KEY}/{}", gone.id),
                    mark: gone.mark,
                    file: Some(format!("{}.{}", gone.id, gone.kind.ext())),
                    // Made here: the server may not have it yet.
                    keep_file: born.is_some_and(|b| b.device() == self.device()),
                });
            }
        }

        out
    }

    /// What the current project's delete took, for the page's "Rückgängig".
    pub(super) fn removed(&self, kind: TrashKind, key: String) -> Removed {
        Removed {
            project: self.sheet().id,
            kind: kind.into(),
            key,
        }
    }

    /// The name a trash entry shows: a take by its slate in the language.
    fn trash_name(&self, name: TrashName) -> String {
        match name {
            TrashName::Text(text) => text,
            TrashName::Slate(slate) => self.slate_text(&slate),
        }
    }
}
