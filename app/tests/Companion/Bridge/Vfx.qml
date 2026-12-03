pragma Singleton
import QtQuick

// Test double of the bridge's `Vfx` (QML tests, app/tests): the members the pages read, with
// neutral values. Views are JSON strings as in the real bridge; commands do nothing and fail.
QtObject {
    property bool ready: true
    property string error: ""
    property string detail: ""
    property int revision: 0
    signal failed(string key)
    signal removed(string projectId, string kind, string key)

    // A day without takes: the take view of StartPage has its head, empty state and tabs.
    property string dayListJson: "[]"
    property string dayViewJson: "null"
    // The field page: no field.
    property string fieldViewJson: "null"

    function open(dataDir, outboxDir) { return true }

    function homeView() { return JSON.stringify({ resume: null, projects: [], unreadable: [] }) }
    function joinOffers() { return "[]" }
    function dayList() { return dayListJson }
    function dayView(id) { return dayViewJson }
    function prefsView() { return "{}" }
    function lensList() { return "[]" }
    function filterList() { return "[]" }
    function takeView(id) { return "null" }
    function splatView(id) { return "null" }
    function openView(day) { return "null" }
    function settingsView() { return "null" }
    function numberText(number) { return JSON.stringify(String(number)) }
    function templateView() { return "null" }
    function fieldView(id) { return fieldViewJson }
    function setPrefs(theme, language) { return false }
}
