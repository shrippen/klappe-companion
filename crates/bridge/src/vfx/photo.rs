//! A photo is made ready on a thread of its own, then kept on the Qt thread: resizing 12 MP
//! takes about a second on a phone, which the pages must not wait for.
//!
//! ```text
//! keepPhoto ─Qt─▶ photo_job ─thread─▶ run ─Qt─▶ attach_media ─▶ photoKept(owner, file, id)
//! ```

use core::pin::Pin;

use companion_services::vfx::{MediaKind, PhotoMeta};
use companion_services::ServiceError;
use cxx_qt::Threading;
use cxx_qt_lib::QString;
use uuid::Uuid;

use super::qobject::Vfx;
use crate::call::{Call, Reports};

impl Vfx {
    pub(super) fn keep_photo(
        mut self: Pin<&mut Self>,
        owner_id: &QString,
        file: &QString,
        meta: &QString,
    ) {
        let file_id = file.clone();
        let (owner, file) = (owner_id.to_string(), file.to_string());
        let job = self.as_mut().attempt(Call::Command, |s| {
            let meta: PhotoMeta = serde_json::from_str(&meta.to_string())?;

            Ok(s.photo_job(&file, meta))
        });
        let Some(job) = job else {
            self.photo_kept(owner_id.clone(), file_id, QString::default());
            return;
        };

        let qt = self.qt_thread();
        std::thread::spawn(move || {
            let done = job.run();
            // Fails only when the object is gone, and then nobody waits for the answer.
            let _ = qt.queue(move |vfx| vfx.photo_ready(owner, file, done));
        });
    }

    /// On the Qt thread: the file is ready, or the failure is told; then it is kept.
    fn photo_ready(
        mut self: Pin<&mut Self>,
        owner: String,
        file: String,
        done: Result<(), ServiceError>,
    ) {
        let kept = self.as_mut().make(|s| {
            done?;

            Ok(s.attach_media(Uuid::parse_str(&owner)?, MediaKind::Photo, &file)?)
        });
        self.photo_kept(
            QString::from(owner.as_str()),
            QString::from(file.as_str()),
            kept,
        );
    }
}
