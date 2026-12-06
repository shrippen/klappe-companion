//! Deleting inside a project (LF-63): every delete announces what it took, so the page can
//! offer "Rückgängig". The trash page and `restore` are the shell's (`shell/trash.rs`).

use core::pin::Pin;

use cxx_qt_lib::QString;

use crate::call::{uuid, Reports};
use crate::vfx::qobject::Vfx;

impl Vfx {
    pub(super) fn remove(mut self: Pin<&mut Self>, kind: &QString, id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(s.delete(&kind.to_string(), uuid(id)?)?));

        self.announce_removed(done)
    }

    pub(super) fn remove_field(mut self: Pin<&mut Self>, field_id: &QString) -> bool {
        let done = self
            .as_mut()
            .change(|s| Ok(Some(s.remove_field(&field_id.to_string())?)));

        self.announce_removed(done)
    }
}
