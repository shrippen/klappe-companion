pragma Singleton
import QtQuick

// Test double of the platform's `Platform` (QML tests): no folders, no share dialog.
QtObject {
    readonly property string dataDir: ""
    readonly property string outboxDir: ""
    readonly property bool canShare: false
    readonly property string language: "de"
}
