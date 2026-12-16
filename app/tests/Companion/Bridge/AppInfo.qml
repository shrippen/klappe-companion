pragma Singleton
import QtQuick

// Test double of the bridge's `AppInfo` (QML tests).
QtObject {
    readonly property string version: "test"

    function licences() { return JSON.stringify(["Qt", "LGPL 3"]) }
    function licenceText(name) { return JSON.stringify([name, "Second paragraph"]) }
}
