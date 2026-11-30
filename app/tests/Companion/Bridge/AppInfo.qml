pragma Singleton
import QtQuick

// Test double of the bridge's `AppInfo` (QML tests).
QtObject {
    readonly property string version: "test"
}
