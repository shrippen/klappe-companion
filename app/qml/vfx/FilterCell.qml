import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// The filters of the take (LF-48): the ones chosen as chips (a tap removes one), "Keine Filter",
// then the project's filters; two taps add one, the filter and its strength. The same filter may
// be added again. With no filter in the list a hint and a tap to the list.
ColumnLayout {
    id: cell

    property var row: ({})
    property bool big: false
    // The filter whose strengths are offered now, "" for none.
    property string picked: ""
    readonly property var filters: row.kind ? row.kind.filters : []
    readonly property var chosen: Array.isArray(row.value) ? row.value : []
    readonly property bool none: Array.isArray(row.value) && row.value.length === 0
    readonly property var pickedFilter: filters.find(f => f.id === cell.picked) ?? null

    signal commit(var value)

    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    // What is sent: filter and strength; the name is for showing only.
    function entries() {
        return cell.chosen.map(e => ({ filter: e.filter, strength: e.strength }))
    }

    function add(filterId, strength) {
        cell.picked = ""
        cell.commit(cell.entries().concat([{ filter: filterId, strength: strength }]))
    }

    function removeAt(index) {
        const rest = cell.entries()
        rest.splice(index, 1)
        cell.commit(rest.length > 0 ? rest : null)
    }

    // A filter without strengths is added at once; else its strengths are offered.
    function pick(filter) {
        if (filter.strengths.length === 0) {
            cell.add(filter.id, null)
            return
        }
        cell.picked = cell.picked === filter.id ? "" : filter.id
    }

    spacing: KanteStyle.unit(4)

    Text {
        Layout.fillWidth: true
        text: (cell.row.label ?? "") + (cell.row.changed ? "  Δ" : "")
        elide: Text.ElideRight
        color: cell.row.gap ? KanteStyle.warningColor : KanteStyle.mutedTextColor
        font: KanteStyle.labelFont()
    }
    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: cell.chosen

            CutButton {
                id: used

                required property var modelData
                required property int index
                readonly property string shown: modelData.name + (modelData.strength !== null ? " " + modelData.strength : "")

                implicitHeight: KanteStyle.unit(48)
                implicitWidth: usedLabel.implicitWidth + KanteStyle.unit(28)
                color: KanteStyle.primaryColor
                accessibleName: Data.fill(cell.tr("ui.filter.remove"), [shown])
                onClicked: cell.removeAt(index)

                Text {
                    id: usedLabel

                    anchors.centerIn: parent
                    text: used.shown + "  ×"
                    color: KanteStyle.primaryTextColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                }
            }
        }
        CutButton {
            visible: cell.chosen.length === 0
            implicitHeight: KanteStyle.unit(48)
            implicitWidth: noneLabel.implicitWidth + KanteStyle.unit(28)
            color: cell.none ? KanteStyle.primaryColor : KanteStyle.cardColor
            accessibleName: cell.tr("ui.filter.no_filters")
            onClicked: cell.commit(cell.none ? null : [])

            Text {
                id: noneLabel

                anchors.centerIn: parent
                text: cell.tr("ui.filter.no_filters")
                color: cell.none ? KanteStyle.primaryTextColor : KanteStyle.textColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
            }
        }
    }
    CutButton {
        visible: cell.filters.length === 0
        Layout.fillWidth: true
        implicitHeight: KanteStyle.unit(52)
        accessibleName: cell.tr("ui.filter.none")
        onClicked: cell.Window.window.pageStack.push(Qt.resolvedUrl("FilterListPage.qml"))

        Text {
            anchors.verticalCenter: parent.verticalCenter
            x: KanteStyle.unit(12)
            text: cell.tr("ui.filter.none") + "  ›"
            color: KanteStyle.focusColor
            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
        }
    }
    Flow {
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: cell.filters

            CutButton {
                id: pick

                required property var modelData
                readonly property bool open: cell.picked === modelData.id

                implicitHeight: KanteStyle.unit(48)
                implicitWidth: pickLabel.implicitWidth + KanteStyle.unit(28)
                color: open ? KanteStyle.tint2Color : KanteStyle.cardColor
                accessibleName: modelData.name
                onClicked: cell.pick(modelData)

                Text {
                    id: pickLabel

                    anchors.centerIn: parent
                    text: "+ " + pick.modelData.name
                    color: KanteStyle.textColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize)
                }
            }
        }
    }
    Flow {
        visible: cell.pickedFilter !== null
        Layout.fillWidth: true
        spacing: KanteStyle.unit(6)

        Repeater {
            model: cell.pickedFilter ? cell.pickedFilter.strengths : []

            CutButton {
                id: strength

                required property string modelData

                implicitHeight: KanteStyle.unit(48)
                implicitWidth: Math.max(strengthLabel.implicitWidth + KanteStyle.unit(28), KanteStyle.unit(48))
                accessibleName: cell.pickedFilter.name + " " + modelData
                onClicked: cell.add(cell.picked, modelData)

                Text {
                    id: strengthLabel

                    anchors.centerIn: parent
                    text: strength.modelData
                    color: KanteStyle.textColor
                    font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize, false)
                }
            }
        }
    }
}
