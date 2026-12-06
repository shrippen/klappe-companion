//! Joining days of one name (LF-05). Joining projects is the shell's.

use core::pin::Pin;

use cxx_qt_lib::QString;

use crate::call::{uuid, Reports};
use crate::vfx::qobject::Vfx;

impl Vfx {
    pub(super) fn join_days(
        self: Pin<&mut Self>,
        project: &QString,
        a: &QString,
        b: &QString,
    ) -> bool {
        self.alter(|s| Ok(s.join_days(uuid(project)?, uuid(a)?, uuid(b)?)?))
    }
}
