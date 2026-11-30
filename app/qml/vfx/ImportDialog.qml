import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// A backup was picked: it is merged into the data, or replaces it once confirmed (LF-61).
KanteDialog {
    id: dialog

    // The picked file's name in the outbox (from Platform.copyIn).
    property string file: ""

    // Before the data is changed: pages that show it step back.
    signal aboutToRun()
    // The bridge's answer ({ off: [names of fields off by a key clash] }), null when it failed.
    signal done(var result)

    function run(mode) {
        dialog.close()
        dialog.aboutToRun()
        dialog.done(Data.parse(Vfx.importFile(dialog.file, mode)))
    }

    parent: QQC2.Overlay.overlay
    anchors.centerIn: parent
    modal: true
    size: KanteDialog.Size.Small
    title: { Texts.language; return Texts.t("ui.import") }
    standardButtons: QQC2.Dialog.Cancel
    rejectText: { Texts.language; return Texts.t("ui.cancel") }

    OpaqueBack { dialog: dialog }

    ColumnLayout {
        width: parent.width
        spacing: KanteStyle.unit(8)

        QQC2.Label {
            Layout.fillWidth: true
            text: { Texts.language; return Texts.t("ui.import.merge_ask") }
            wrapMode: Text.Wrap
            color: KanteStyle.textColor
        }
        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            text: { Texts.language; return Texts.t("ui.import.merge") }
            onClicked: dialog.run("merge")
        }
        QQC2.Label {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(8)
            text: { Texts.language; return Texts.t("ui.import.ask") }
            wrapMode: Text.Wrap
            color: KanteStyle.textColor
        }
        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            destructive: true
            text: { Texts.language; return Texts.t("ui.import.replace") }
            onClicked: dialog.run("replace")
        }
    }
}
