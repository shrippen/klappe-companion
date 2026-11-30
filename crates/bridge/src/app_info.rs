//! Version and build facts for the About page.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]

#[cxx_qt::bridge]
mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qml_singleton]
        #[qproperty(QString, version)]
        type AppInfo = super::AppInfoRust;
    }
}

use cxx_qt_lib::QString;

/// Backing data of `AppInfo`.
#[derive(Debug)]
pub struct AppInfoRust {
    version: QString,
}

impl Default for AppInfoRust {
    fn default() -> Self {
        Self {
            version: QString::from(env!("CARGO_PKG_VERSION")),
        }
    }
}
