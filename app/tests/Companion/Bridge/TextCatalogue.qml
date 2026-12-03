pragma Singleton
import QtQuick

// Test double of the bridge's `TextCatalogue` (QML tests): a German text is its key, an English
// one "en:" and its key. Like the call into Rust, `t` is not tracked by a binding: it reads the
// language from a plain object, not from a property.
QtObject {
    id: catalogue

    property string language: "de"
    readonly property var current: ({ code: "de" })
    // A write through `Texts.setLanguage`.
    onLanguageChanged: catalogue.current.code = catalogue.language

    function t(key) {
        return catalogue.current.code === "de" ? key : catalogue.current.code + ":" + key
    }

    // As in Rust: the catalogue is switched before the change is announced (the tests).
    function switchTo(code) {
        catalogue.current.code = code
        catalogue.language = code
    }
}
