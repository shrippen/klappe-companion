import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-63: everything that was deleted, the newest first; "Wiederherstellen" takes an
// entry back (a take or splat out of a deleted day brings the day back too).
ShellPage {
    id: page

    property var items: []
    property var copies: []
    // The note after a merge of a safety copy: done, and which fields a key clash switched off.
    property string note: ""
    // What was taken back last, e.g. "12/1 T2 wiederhergestellt".
    property string restored: ""

    title: Texts.t("ui.trash")

    onReload: {
        const view = Data.parse(Shell.trashView()) ?? { items: [], copies: [] }
        page.items = view.items
        page.copies = view.copies
    }

    // "Take · Mythos · DT05" and when it was deleted.
    function details(item) {
        const place = [item.kind_text, item.project, item.day ?? ""]
        return place.filter(t => t !== "").join(" · ") + " · " + item.deleted_text
    }

    function restore(item) {
        if (!Shell.restore(item.project_id, item.kind, item.key)) {
            return
        }
        page.restored = Data.fill(Texts.t("ui.trash.restored"), [item.label])
        page.show(restoredLabel)
    }

    function mergeNote(result) {
        if (result === null) {
            return Texts.t("ui.import.failed")
        }
        const done = Texts.t("ui.import.done")
        return result.off.length === 0 ? done : done + " " + Texts.t("ui.import.off") + " " + result.off.join(", ")
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Text {
            Layout.fillWidth: true
            text: Texts.t("ui.trash.hint")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
            wrapMode: Text.Wrap
        }
        Text {
            id: restoredLabel

            objectName: "restored"
            visible: page.restored !== ""
            Layout.fillWidth: true
            text: page.restored
            color: KanteStyle.positiveTextColor
            font: KanteStyle.defaultFont
            wrapMode: Text.Wrap
        }
        KanteEmptyState {
            visible: page.items.length === 0
            Layout.fillWidth: true
            title: Texts.t("ui.trash.none")
            text: Texts.t("ui.trash.none_hint")
        }
        Repeater {
            model: page.items

            Item {
                id: entry

                required property var modelData

                Layout.fillWidth: true
                implicitHeight: row.implicitHeight + 2 * KanteStyle.unit(12)

                KanteCard {
                    anchors.fill: parent
                }
                RowLayout {
                    id: row

                    anchors.fill: parent
                    anchors.margins: KanteStyle.unit(12)
                    spacing: KanteStyle.unit(10)

                    ColumnLayout {
                        Layout.fillWidth: true
                        spacing: 0

                        Text {
                            Layout.fillWidth: true
                            elide: Text.ElideRight
                            text: entry.modelData.label
                            color: KanteStyle.strongTextColor
                            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
                        }
                        Text {
                            objectName: "details"
                            Layout.fillWidth: true
                            text: page.details(entry.modelData)
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.smallFont
                            wrapMode: Text.Wrap
                        }
                    }
                    KanteButton {
                        Layout.alignment: Qt.AlignVCenter
                        text: Texts.t("ui.trash.restore")
                        onClicked: page.restore(entry.modelData)
                    }
                }
            }
        }
        Text {
            visible: page.copies.length > 0
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(12)
            text: Texts.t("ui.trash.copies")
            color: KanteStyle.strongTextColor
            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
        }
        Text {
            visible: page.copies.length > 0
            Layout.fillWidth: true
            text: Texts.t("ui.trash.copies_hint")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
            wrapMode: Text.Wrap
        }
        Text {
            visible: page.note !== ""
            Layout.fillWidth: true
            text: page.note
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
            wrapMode: Text.Wrap
        }
        Repeater {
            model: page.copies

            Item {
                id: copy

                required property var modelData

                Layout.fillWidth: true
                implicitHeight: copyRow.implicitHeight + 2 * KanteStyle.unit(12)

                KanteCard {
                    anchors.fill: parent
                }
                RowLayout {
                    id: copyRow

                    anchors.fill: parent
                    anchors.margins: KanteStyle.unit(12)
                    spacing: KanteStyle.unit(10)

                    Text {
                        Layout.fillWidth: true
                        text: copy.modelData.at
                        color: KanteStyle.strongTextColor
                        font: KanteStyle.defaultFont
                    }
                    KanteButton {
                        Layout.alignment: Qt.AlignVCenter
                        text: Texts.t("ui.trash.merge")
                        onClicked: page.note = page.mergeNote(Data.parse(Shell.mergeCopy(copy.modelData.name)))
                    }
                }
            }
        }
    }
}
