// Builds the QML module `Companion.Bridge` with the Rust QObjects.
use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(QmlModule::new("Companion.Bridge"))
        .files(["src/app_info.rs", "src/texts.rs", "src/vfx.rs"])
        .build();
}
