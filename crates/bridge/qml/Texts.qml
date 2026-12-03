pragma Singleton
import QtQuick
import Companion.Bridge

// The text catalogue as the pages use it: `Texts.t("key")`. A call into Rust is not tracked by
// a binding, so `t` reads `language` first: every binding showing a text is evaluated again when
// the language changes. The pages call this, never `TextCatalogue`.
QtObject {
    id: texts

    // "de" or "en", as the catalogue has it.
    readonly property string language: TextCatalogue.language

    // Switches the catalogue (and `Vfx`); an unknown code changes nothing.
    function setLanguage(code: string) {
        TextCatalogue.language = code
    }

    // The text for `key` in the current language; an unknown key returns the key.
    function t(key: string): string {
        // The language is never empty; the read is what the binding depends on.
        return texts.language === "" ? key : TextCatalogue.t(key)
    }
}
