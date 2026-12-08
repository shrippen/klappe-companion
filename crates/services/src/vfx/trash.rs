//! The VFX share of the trash: which kinds the pages delete, and the name of an entry.

use klappe_datenblatt::{EntityKind, Mark, TrashKind, TrashName};
use uuid::Uuid;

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

/// Key prefix of a medium that is gone, in the record of when deletions were seen.
const MEDIA_KEY: &str = "media";

/// Something deleted, as the record of when this device saw it needs it (`crate::trash`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Deletion {
    /// `<project>/<kind>/<key>` of a trash entry, `media/<id>` of a medium that is gone.
    pub(crate) key: String,
    /// The mark of the deletion.
    pub(crate) mark: Mark,
    /// The file of a medium that is gone: it is what may be removed from the device.
    pub(crate) file: Option<String>,
    /// The medium was made on this device: its file may be the only copy until the server is
    /// known to hold it.
    pub(crate) mine: bool,
}

/// The key of a trash entry in the record.
pub(crate) fn entry_key(project: Uuid, kind: TrashKind, key: &str) -> String {
    format!("{project}/{kind:?}/{key}")
}

impl Session {
    /// Every trash entry and every medium that is gone, of the projects as shown (joined ones
    /// read as one, so a medium of a living take is never gone for want of its owner).
    pub(crate) fn deletions(&self) -> Vec<Deletion> {
        let mut out = Vec::new();
        for sheet in self.view() {
            for entry in sheet.trash() {
                out.push(Deletion {
                    key: entry_key(sheet.id, entry.kind, &entry.key),
                    mark: entry.deleted,
                    file: None,
                    mine: false,
                });
            }
            for gone in sheet.gone_media() {
                let born = sheet.media.iter().find(|m| m.id == gone.id).map(|m| m.born);
                out.push(Deletion {
                    key: format!("{MEDIA_KEY}/{}", gone.id),
                    mark: gone.mark,
                    file: Some(format!("{}.{}", gone.id, gone.kind.ext())),
                    mine: born.is_some_and(|b| b.device() == self.device()),
                });
            }
        }

        out
    }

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
