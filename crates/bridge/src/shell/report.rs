//! How `Shell` reports a call (`call.rs`): its own `error`, `detail` and `failed`; a success
//! counts `revision`.

use core::pin::Pin;

use cxx_qt_lib::QString;

use super::qobject::Shell;
use crate::call::Reports;

impl Reports for Shell {
    fn error_now(&self) -> String {
        self.error().to_string()
    }

    fn put_error(self: Pin<&mut Self>, key: &str) {
        self.set_error(QString::from(key));
    }

    fn put_detail(self: Pin<&mut Self>, detail: &str) {
        self.set_detail(QString::from(detail));
    }

    fn announce(self: Pin<&mut Self>, key: &str) {
        self.failed(QString::from(key));
    }

    /// A change of the preferences may have switched the language.
    fn succeeded(self: Pin<&mut Self>) {
        self.bump();
    }

    fn send_removed(self: Pin<&mut Self>, project: &str, kind: &str, key: &str, text: &str) {
        self.removed(
            QString::from(project),
            QString::from(kind),
            QString::from(key),
            QString::from(text),
        );
    }
}
