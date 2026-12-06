pragma Singleton
import QtQuick
import Companion.Bridge

// The texts as the pages use them: `Texts.t("key")`, `Texts.number(2.8)`. The session decides the
// language and holds the one catalogue; `Shell` hands them out. A call into Rust is not tracked by a
// binding, so `t` and `number` read `language` first: every binding showing a text or a number is
// evaluated again when the language changes. The pages call this, never `Shell.text`.
QtObject {
    id: texts

    // "de" or "en", as the session decided it; empty before the data is opened.
    readonly property string language: Shell.language

    // The text for `key` in the current language; an unknown key returns the key.
    function t(key: string): string {
        // The read of `language` is what the binding depends on; before the start, the key.
        return texts.language === "" ? key : Shell.text(key)
    }

    // A number as the session writes it in the language (NF-07): "2,8" in German; "" before the start.
    function number(value: real): string {
        const json = texts.language === "" ? "" : Shell.numberText(value)
        return json ? JSON.parse(json) : ""
    }
}
