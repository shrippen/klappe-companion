import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data

// The project's list of checks before the shoot (owner, 15.12.2026): each is named, taken off or
// added. A name is saved while it is typed; the standard list can be had again.
ShellPage {
    id: page

    // `Light.checks`.
    property var view: ({ checks: [], own: false })

    objectName: "checksPage"
    folder: "licht/"
    title: Texts.t("ui.light.checks")

    onReload: page.read()
    // A name typed and not yet added is kept when the page is left, also for a page above it:
    // there another project may be opened, and the name belongs to this one.
    readonly property bool current: page.Window.window?.pageStack.currentItem === page
    onCurrentChanged: {
        if (!page.current) {
            page.add()
        }
    }
    // Beside another page (a wide window) it may never have been the current one.
    onVisibleChanged: {
        if (!page.visible) {
            page.add()
        }
    }

    function read() {
        page.view = Data.parse(Light.checks()) ?? page.view
    }

    function add() {
        if (fresh.text.trim() !== "" && Light.addCheck(fresh.text)) {
            fresh.text = ""
            page.read()
        }
    }

    // The row goes with it: nothing of it may run after.
    function drop(id) {
        if (Light.removeCheck(id)) {
            page.read()
        }
    }

    ConfirmDialog {
        id: resetAsk

        objectName: "checksResetAsk"
        heading: Texts.t("ui.light.checks.reset")
        question: Texts.t("ui.light.checks.reset_ask")
        onAccepted: {
            if (Light.resetChecks()) {
                page.read()
            }
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(8)

        Repeater {
            // Its length only: a field being typed in stays.
            model: page.view.checks.length

            RowLayout {
                id: line

                required property int index
                readonly property var check: page.view.checks[line.index] ?? { id: "", name: "" }

                Layout.fillWidth: true
                spacing: KanteStyle.unit(8)

                // An empty name is not kept: the last one comes back when the field is left.
                function save() {
                    const id = saver.settle()
                    const name = field.text.trim()
                    if (id === line.check.id && name !== "" && name !== line.check.name) {
                        Light.renameCheck(id, name)
                        page.read()
                    }
                }

                SaveWhileTyping {
                    id: saver

                    // Takes no room in the row.
                    visible: false
                    owner: line.check.id
                    onDue: line.save()
                }
                KanteTextField {
                    id: field

                    readonly property string kept: line.check.name

                    objectName: "checkName"
                    Layout.fillWidth: true
                    Layout.preferredHeight: KanteStyle.unit(48)
                    Accessible.name: Texts.t("ui.light.checks.name")
                    onKeptChanged: {
                        if (!field.activeFocus) {
                            field.show()
                        }
                    }
                    onTextEdited: saver.typed()
                    onEditingFinished: {
                        line.save()
                        field.show()
                    }

                    // From its beginning, also where it is longer than the field.
                    function show() {
                        field.text = field.kept
                        field.cursorPosition = 0
                    }
                }
                KanteButton {
                    objectName: "checkRemove"
                    Layout.preferredWidth: KanteStyle.unit(48)
                    Layout.preferredHeight: KanteStyle.unit(48)
                    // The phone's style pads so much that the sign had no room.
                    leftPadding: KanteStyle.unit(8)
                    rightPadding: KanteStyle.unit(8)
                    text: "×"
                    Accessible.name: Data.fill(Texts.t("ui.light.checks.remove"), [line.check.name])
                    onClicked: page.drop(line.check.id)
                }
            }
        }
        RowLayout {
            Layout.fillWidth: true
            Layout.topMargin: KanteStyle.unit(8)
            spacing: KanteStyle.unit(8)

            KanteTextField {
                id: fresh

                objectName: "checkNew"
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                placeholderText: Texts.t("ui.light.checks.new")
                Accessible.name: Texts.t("ui.light.checks.new")
                onAccepted: page.add()
            }
            KanteButton {
                objectName: "checkAdd"
                Layout.preferredHeight: KanteStyle.unit(48)
                enabled: fresh.text.trim() !== ""
                text: Texts.t("ui.light.checks.add")
                onClicked: page.add()
            }
        }
        KanteButton {
            objectName: "checksReset"
            visible: page.view.own
            Layout.fillWidth: true
            Layout.preferredHeight: KanteStyle.unit(48)
            emphasis: KanteButton.Emphasis.Quiet
            text: Texts.t("ui.light.checks.reset")
            onClicked: resetAsk.open()
        }
    }
}
