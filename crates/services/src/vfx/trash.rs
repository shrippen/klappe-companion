//! The VFX share of the trash: which kinds the pages delete, and the name of an entry.

use std::collections::BTreeMap;

use klappe_datenblatt::{EntityKind, Mark, TrashKind, TrashName};
use uuid::Uuid;

use super::media::file_name;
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
    /// The deleted entries of the projects that are not deleted themselves.
    pub(crate) fn vfx_trash(&self) -> Vec<Trashed> {
        let mut out = Vec::new();
        for (project, sheet) in self.living() {
            out.extend(sheet.trash().into_iter().map(|entry| Trashed {
                project: project.id,
                project_name: project.name.v.clone(),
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
    /// of a living take is never gone for want of its owner); all of a deleted project's.
    pub(crate) fn vfx_gone_media(&self) -> Vec<Deletion> {
        let mut out = Vec::new();
        for sheet in self.view() {
            let project = self.heads().of(sheet.id).and_then(|p| p.deleted.v);
            let gone: BTreeMap<Uuid, Mark> =
                sheet.gone_media().iter().map(|g| (g.id, g.mark)).collect();
            for medium in &sheet.media {
                let Some(mark) = gone.get(&medium.id).copied().or(project) else {
                    continue;
                };
                out.push(Deletion {
                    key: format!("{MEDIA_KEY}/{}", medium.id),
                    mark,
                    file: Some(file_name(medium)),
                    // Made here: the server may not have it yet.
                    keep_file: medium.born.device() == self.device(),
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
