pragma Singleton
import QtQuick

// Test double of the bridge's `Texts` (QML tests): a text is its key.
QtObject {
    property string language: "de"
    function t(key) { return key }
}
