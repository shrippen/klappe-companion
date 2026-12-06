//! Export. Files lie in the outbox; the platform moves them. Backup and import are the
//! shell's.

use core::pin::Pin;

use cxx_qt_lib::QString;

use crate::call::{uuid, Call, Reports};
use crate::vfx::qobject::Vfx;

impl Vfx {
    /// `{"path": ..., "gaps": [...]}`; empty on failure.
    pub(super) fn export_day(self: Pin<&mut Self>, day_id: &QString) -> QString {
        self.show(Call::Command, |s| Ok(s.export_day(uuid(day_id)?)?))
    }
}
