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

        /// The names of the licence texts, as a JSON list.
        #[qinvokable]
        #[cxx_name = "licences"]
        fn licences(self: &AppInfo) -> QString;

        /// The paragraphs of one licence text, as a JSON list.
        #[qinvokable]
        #[cxx_name = "licenceText"]
        fn licence_text(self: &AppInfo, name: &QString) -> QString;
    }
}

use cxx_qt_lib::QString;

/// What the licences of the parts ask the app to carry (app/third_party/README.md).
const LICENCES: [(&str, &str); 9] = [
    ("Klappe Companion", include_str!("../../../LICENSE")),
    ("Qt", include_str!("../../../app/third_party/qt.txt")),
    (
        "LGPL 3",
        include_str!("../../../app/third_party/LGPL-3.0.txt"),
    ),
    (
        "GPL 3",
        include_str!("../../../app/third_party/GPL-3.0.txt"),
    ),
    (
        "QtKeychain",
        include_str!("../../../app/third_party/qtkeychain/COPYING"),
    ),
    ("LLVM", include_str!("../../../app/third_party/LLVM.txt")),
    (
        "Rust",
        include_str!("../../../app/third_party/rust-std.txt"),
    ),
    (
        "Rust crates, AndroidX",
        include_str!("../../../app/third_party/crates.txt"),
    ),
    (
        "Rajdhani, JetBrains Mono, Bravura",
        concat!(
            include_str!("../../../app/qml/Kante/fonts/OFL.txt"),
            "\n\n",
            include_str!("../../../app/qml/Kante/fonts/OFL-Bravura.txt")
        ),
    ),
];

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

fn json(list: &[&str]) -> QString {
    // A list of texts always has a JSON form.
    QString::from(&serde_json::to_string(list).unwrap_or_default())
}

impl qobject::AppInfo {
    fn licences(&self) -> QString {
        json(&LICENCES.map(|(name, _)| name))
    }

    fn licence_text(&self, name: &QString) -> QString {
        let name = name.to_string();
        let text = LICENCES.iter().find(|(n, _)| *n == name);
        let parts = text.map_or("", |(_, text)| text).split("\n\n");
        let parts: Vec<&str> = parts.filter(|p| !p.trim().is_empty()).collect();

        json(&parts)
    }
}

#[cfg(test)]
mod tests {
    use super::LICENCES;

    /// The parts a reviewer found missing before the first release (#200), and the texts they ask.
    #[test]
    fn the_app_carries_the_licences_of_what_is_built_in() {
        let of = |name: &str| LICENCES.iter().find(|(n, _)| *n == name).unwrap().1;
        for part in [
            "Freetype",
            "Harfbuzz",
            "Libpng",
            "Pcre2",
            "Libjpeg",
            "doubleconversion",
            "md4c",
            "yoga",
            "The FreeType Project LICENSE",
            "Independent JPEG Group",
        ] {
            assert!(of("Qt").contains(part), "{part}");
        }
        for part in ["The Rust Project Developers", "gimli", "Unicode"] {
            assert!(of("Rust").contains(part), "{part}");
        }
        assert!(LICENCES.iter().all(|(_, text)| text.len() > 500));
    }
}
