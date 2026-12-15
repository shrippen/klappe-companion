// Builds the QML module `Companion.Bridge` with the Rust QObjects and `Texts`, the catalogue as
// QML sees it.
use cxx_qt_build::{CxxQtBuilder, QmlFile, QmlModule};

fn main() {
    let texts = QmlFile::from("qml/Texts.qml").singleton(true);

    CxxQtBuilder::new_qml_module(QmlModule::new("Companion.Bridge").qml_file(texts))
        .files([
            "src/app_info.rs",
            "src/light.rs",
            "src/shell.rs",
            "src/sucher.rs",
            "src/vfx.rs",
        ])
        .build();
}
