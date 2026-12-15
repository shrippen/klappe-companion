import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// Says what the settings below hold for: one project, no project, or the phone.
QQC2.Label {
    id: line

    enum Scope { Project, Phone }

    property int scope: ScopeLine.Scope.Project
    // The open project's name, empty without one.
    property string project: ""

    Layout.fillWidth: true
    text: line.scope === ScopeLine.Scope.Phone ? Texts.t("ui.settings.for_phone")
        : (line.project === "" ? Texts.t("ui.settings.for_none") : Data.fill(Texts.t("ui.settings.for_project"), [line.project]))
    color: KanteStyle.strongTextColor
    wrapMode: Text.Wrap
}
