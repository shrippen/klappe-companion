import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// LF-63: everything that was deleted, the newest first; "Wiederherstellen" takes an
// entry back (a take or splat out of a deleted day brings the day back too).
VfxPage {
    id: page

    property var items: []
    property var copies: []

    title: tr("ui.trash")

    onReload: {
        const view = Data.parse(Vfx.trashView()) ?? { items: [], copies: [] }
        page.items = view.items
        page.copies = view.copies
    }

    // "Take · Mythos · DT05" and when it was deleted.
    function details(item) {
        const place = [page.tr("ui.trash.kind." + item.kind), item.project, item.day ?? ""]
        return place.filter(t => t !== "").join(" · ") + " · " + Data.dateOf(item.deleted) + " " + Data.clock(item.deleted)
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        Text {
            Layout.fillWidth: true
            text: page.tr("ui.trash.hint")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.defaultFont
            wrapMode: Text.Wrap
        }
        KanteEmptyState {
            visible: page.items.length === 0
            Layout.fillWidth: true
            title: page.tr("ui.trash.none")
            text: page.tr("ui.trash.none_hint")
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
                            Layout.fillWidth: true
                            text: page.details(entry.modelData)
                            color: KanteStyle.mutedTextColor
                            font: KanteStyle.smallFont
                            wrapMode: Text.Wrap
                        }
                    }
                    KanteButton {
                        Layout.alignment: Qt.AlignVCenter
                        text: page.tr("ui.trash.restore")
                        onClicked: Vfx.restore(entry.modelData.project_id, entry.modelData.kind, entry.modelData.key)
                    }
                }
            }
        }
        Text {
            visible: page.copies.length > 0
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(12)
            text: page.tr("ui.trash.copies")
            color: KanteStyle.strongTextColor
            font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
        }
        Text {
            visible: page.copies.length > 0
            Layout.fillWidth: true
            text: page.tr("ui.trash.copies_hint")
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
                        text: page.tr("ui.trash.merge")
                        onClicked: Vfx.mergeCopy(copy.modelData.name)
                    }
                }
            }
        }
    }
}
