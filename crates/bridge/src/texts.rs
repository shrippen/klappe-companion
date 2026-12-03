//! The text catalogue behind QML's `Texts` (`qml/Texts.qml`): pages call `Texts.t("key")`,
//! never `TextCatalogue` itself, since a call into Rust does not make a binding follow the
//! language.

// cxx-qt generates the FFI; the bridge has no hand-written unsafe code.
#![allow(unsafe_code)]

use core::pin::Pin;

use companion_services::{Catalogue, Language};
use cxx_qt::CxxQtType;
use cxx_qt_lib::QString;

use crate::language;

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
        #[qproperty(QString, language, READ, WRITE = set_lang, NOTIFY)]
        type TextCatalogue = super::TextCatalogueRust;

        /// The text for `key`; an unknown key returns the key.
        #[qinvokable]
        fn t(self: &TextCatalogue, key: &QString) -> QString;

        fn set_lang(self: Pin<&mut TextCatalogue>, code: &QString);
    }
}

/// Backing data of `TextCatalogue`.
#[derive(Debug)]
pub struct TextCatalogueRust {
    language: QString,
    catalogue: Option<Catalogue>,
}

impl Default for TextCatalogueRust {
    fn default() -> Self {
        let lang = language::current();

        Self {
            language: QString::from(lang.code()),
            catalogue: Catalogue::new(lang).ok(),
        }
    }
}

impl qobject::TextCatalogue {
    fn t(&self, key: &QString) -> QString {
        let key = key.to_string();
        let Some(catalogue) = &self.rust().catalogue else {
            return QString::from(key.as_str());
        };

        QString::from(catalogue.text(&key))
    }

    /// Switches catalogue and `Vfx`; an unknown code changes nothing.
    fn set_lang(mut self: Pin<&mut Self>, code: &QString) {
        let Some(lang) = Language::from_code(&code.to_string()) else {
            return;
        };
        if self.language() == code {
            return;
        }

        language::set(lang);
        let rust = self.as_mut().rust_mut().get_mut();
        rust.language = QString::from(lang.code());
        rust.catalogue = Catalogue::new(lang).ok();
        self.language_changed();
    }
}
