//! Photos and voice notes (LF-79): attaching, deleting, listing, and the day's export with
//! them.
//!
//! ```text
//! attach  outbox file -> <data>/medien/<id>.<ext> (store), then the entry (sheet), saved
//! delete  entry marked deleted, the file stays; restore takes it back
//! export  the ZIP reads each file from store/; a missing one is a gap of the export
//! ```

use jiff::Timestamp;
use klappe_datenblatt::{EntityKind, GapKind, Media, MediaKind, Stamp};
use serde::Serialize;
use uuid::Uuid;

use super::names::{OPEN_SPLAT_KEY, OPEN_TAKE_KEY};
use super::views::OpenItem;
use crate::error::ServiceError;
use crate::session::Session;

/// The biggest file a medium may have.
pub(crate) const MEDIA_MAX_BYTES: u64 = 5 * 1024 * 1024;

/// A medium of a take or splat as the page shows it.
#[derive(Debug, Serialize)]
pub struct MediaView {
    pub id: Uuid,
    pub kind: MediaKind,
    /// Where the file is on this device; none while it has not arrived (another device's).
    pub file: Option<String>,
    /// When it was made, as a stamp.
    pub time: String,
    /// `time` to show: `21:40`, with the date before it when not today.
    pub time_text: String,
}

/// The name of a medium's file: `<id>.<ext>`.
pub(crate) fn file_name(media: &Media) -> String {
    format!("{}.{}", media.id, media.kind.ext())
}

impl Session {
    /// Attaches the file `outbox_file` as a medium of the take or splat `owner`. The store copies
    /// the file before the entry is saved, so no entry names a file that was never kept; the
    /// outbox file goes after the save, and stays when it fails.
    pub fn attach_media(
        &mut self,
        owner: Uuid,
        kind: MediaKind,
        outbox_file: &str,
    ) -> Result<Uuid, ServiceError> {
        if self.store().outbox_len(outbox_file)? > MEDIA_MAX_BYTES {
            return Err(ServiceError::MediaTooBig);
        }

        let store = self.store().clone();
        let mut name = String::new();
        let saved = self.edit(|sheet, now| {
            let id = sheet.add_media(owner, kind, now)?;
            let media = sheet.media.iter().find(|m| m.id == id);
            name = media.map(file_name).unwrap_or_default();
            store.keep_media(outbox_file, &name)?;

            Ok(id)
        });

        // The outbox file goes only once the entry is saved; a failed save leaves it for a retry.
        let Ok(id) = saved else {
            let _ = self.store().forget_media(&name);

            return saved;
        };
        // The entry is saved: a file that stays in the outbox is harmless.
        let _ = self.store().drop_outbox(outbox_file);

        Ok(id)
    }

    /// Deletes a medium; its file stays, so `restore_media` brings it back whole.
    pub fn remove_media(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.remove_media(id, now)?))
    }

    /// Takes a deleted medium back.
    pub fn restore_media(&mut self, id: Uuid) -> Result<(), ServiceError> {
        self.edit(|sheet, now| Ok(sheet.restore_media(id, now)?))
    }

    /// The living media of a take or splat, oldest first.
    pub(super) fn media_views(&self, owner: Uuid) -> Result<Vec<MediaView>, ServiceError> {
        let now = self.now();
        let mut views = Vec::new();

        for media in self.sheet().media_of(owner) {
            let file = self.store().media_path(&file_name(media))?;
            let at = Timestamp::from_second(media.born.secs()).unwrap_or(now.timestamp());
            let stamp = Stamp::new(at, now.offset());
            views.push(MediaView {
                id: media.id,
                kind: media.kind,
                file: file.map(|p| p.to_string_lossy().into_owned()),
                time: stamp.to_string(),
                time_text: self.when_stamp(stamp),
            });
        }

        Ok(views)
    }

    /// The ZIP's gaps: one entry per owner whose media files this device lacks.
    pub(super) fn missing_media(&self, missing: &[Uuid]) -> Vec<OpenItem> {
        let sheet = self.sheet();
        let mut items = Vec::new();

        let mut owners: Vec<Uuid> = Vec::new();
        for media in sheet.media.iter().filter(|m| missing.contains(&m.id)) {
            if owners.contains(&media.owner) {
                continue;
            }
            owners.push(media.owner);

            let item = match (sheet.take(media.owner), sheet.splat(media.owner)) {
                (Ok(take), _) => (
                    EntityKind::Take,
                    self.slate_text(&take.slate.v),
                    OPEN_TAKE_KEY,
                ),
                (_, Ok(splat)) => (EntityKind::Splat, splat.label(), OPEN_SPLAT_KEY),
                _ => continue,
            };
            items.push(OpenItem {
                kind: item.0,
                id: media.owner,
                place: item.1,
                kind_text: self.text(item.2).to_string(),
                missing: vec![self.text(GapKind::MEDIA_MISSING).to_string()],
                warnings: Vec::new(),
            });
        }

        items
    }
}
