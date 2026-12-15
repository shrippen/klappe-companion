import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "lenses.js" as Lenses
import "../shell"
import "../shell/data.js" as Data

// The project's focal lengths: a set of primes, or a zoom lens with its two ends (owner,
// 15.12.2026). Both stay when the other is chosen. Below, how this phone's lens was matched.
//
//   on its side: [Festbrennweiten|Zoom]    │ Abgleich mit der Kamera
//                [18 ×][25 ×][35 ×] …      │ …
//   upright: one under the other
GridLayout {
    id: panel

    property var lenses: ({ kind: "set", set: [], zoom_min: 0, zoom_max: 0 })
    property real scale: 1
    // The camera is there: the match can start (`tuneAsked`). In the settings it is only told.
    property bool canTune: false
    readonly property bool zoom: lenses?.kind === "zoom"
    readonly property var primes: lenses?.set ?? []

    signal changed()
    signal tuneAsked()

    function read() {
        const now = Data.parse(Sucher.lenses())
        // The same again would take a half typed end of the zoom out of its field.
        if (now && JSON.stringify(now) !== JSON.stringify(panel.lenses)) {
            panel.lenses = now
        }
        panel.scale = Sucher.scale()
    }
    // `change` makes the new values out of the lenses read anew: the settings page changes the same
    // set while this one is kept.
    function save(change) {
        panel.read()
        const good = Sucher.setLenses(JSON.stringify(Object.assign({}, panel.lenses, change(panel.lenses))))
        panel.read()
        if (good) {
            panel.changed()
        }
        return good
    }
    function add() {
        const mm = Sucher.focal(own.text)
        own.invalid = mm === 0
        if (mm > 0 && panel.save(now => ({ set: now.set.concat([mm]) }))) {
            own.text = ""
        }
    }
    function takeZoom() {
        const min = Sucher.focal(least.text)
        const max = Sucher.focal(most.text)
        least.invalid = min === 0
        most.invalid = max === 0 || max <= min
        if (!least.invalid && !most.invalid) {
            panel.save(() => ({ zoom_min: min, zoom_max: max }))
        }
    }
    function match(scale) {
        if (Sucher.setScale(scale)) {
            panel.read()
            panel.changed()
        }
    }

    component Focal: KanteTextField {
        Layout.preferredWidth: KanteStyle.unit(90)
        Layout.preferredHeight: KanteStyle.unit(48)
        inputMethodHints: Qt.ImhFormattedNumbersOnly
    }
    component Word: Text {
        color: KanteStyle.textColor
        font: KanteStyle.defaultFont
    }
    component Note: Text {
        Layout.fillWidth: true
        wrapMode: Text.Wrap
        color: KanteStyle.mutedTextColor
        font: KanteStyle.defaultFont
    }

    columns: width >= KanteStyle.unit(560) ? 2 : 1
    columnSpacing: KanteStyle.unit(24)
    rowSpacing: KanteStyle.unit(12)

    Reread {
        page: panel
        source: Shell
        onReread: panel.read()
    }

    ColumnLayout {
        Layout.fillWidth: true
        Layout.preferredWidth: 1
        Layout.alignment: Qt.AlignTop
        spacing: KanteStyle.unit(8)

        KanteSegmented {
            objectName: "lensKind"
            Layout.preferredHeight: KanteStyle.unit(48)
            model: [Texts.t("ui.sucher.lens.set"), Texts.t("ui.sucher.lens.zoom")]
            currentIndex: panel.zoom ? 1 : 0
            onActivated: index => panel.save(() => ({ kind: index === 1 ? "zoom" : "set" }))
        }

        Flow {
            visible: !panel.zoom
            Layout.fillWidth: true
            spacing: KanteStyle.unit(6)

            Repeater {
                model: panel.primes

                KanteButton {
                    required property real modelData

                    objectName: "lens_" + modelData
                    height: KanteStyle.unit(48)
                    leftPadding: KanteStyle.unit(12)
                    rightPadding: KanteStyle.unit(12)
                    // The last one stays: the wheel needs one.
                    enabled: panel.primes.length > 1
                    text: Texts.number(modelData) + "  ×"
                    Accessible.name: Data.fill(Texts.t("ui.sucher.lens.remove"), [Texts.number(modelData)])
                    onClicked: panel.save(now => ({ set: now.set.filter(mm => mm !== modelData) }))
                }
            }
        }
        RowLayout {
            visible: !panel.zoom
            spacing: KanteStyle.unit(6)

            Focal {
                id: own

                objectName: "lensOwn"
                placeholderText: "mm"
                Accessible.name: Texts.t("ui.sucher.lens.add")
                onAccepted: panel.add()
            }
            KanteButton {
                objectName: "lensAdd"
                Layout.preferredHeight: KanteStyle.unit(48)
                text: "+ " + Texts.t("ui.sucher.lens.add")
                onClicked: panel.add()
            }
        }

        RowLayout {
            visible: panel.zoom
            spacing: KanteStyle.unit(6)

            Focal {
                id: least

                objectName: "zoomMin"
                text: Texts.number(panel.lenses?.zoom_min ?? 0)
                Accessible.name: Texts.t("ui.sucher.lens.from")
                onAccepted: panel.takeZoom()
            }
            Word { text: "–" }
            Focal {
                id: most

                objectName: "zoomMax"
                text: Texts.number(panel.lenses?.zoom_max ?? 0)
                Accessible.name: Texts.t("ui.sucher.lens.to")
                onAccepted: panel.takeZoom()
            }
            Word { text: "mm" }
            KanteButton {
                objectName: "zoomTake"
                Layout.preferredHeight: KanteStyle.unit(48)
                text: "✓"
                Accessible.name: Texts.t("ui.sucher.lens.take")
                onClicked: panel.takeZoom()
            }
        }

    }
    ColumnLayout {
        Layout.fillWidth: true
        Layout.preferredWidth: 1
        Layout.alignment: Qt.AlignTop
        spacing: KanteStyle.unit(8)

        KanteSectionLabel {
            Layout.fillWidth: true
            text: Texts.t("ui.sucher.match")
            rule: true
        }
        Note {
            objectName: "matchNote"
            text: {
                const off = Lenses.matched(panel.scale)
                const said = off === 0 ? Texts.t("ui.sucher.match.none")
                    : Data.fill(Texts.t("ui.sucher.match.by"), [(off > 0 ? "+" : "") + Texts.number(off)])
                return said + " " + Texts.t(panel.canTune ? "ui.sucher.match.how" : "ui.sucher.match.where") + " " + Texts.t("ui.settings.for_phone")
            }
        }
        RowLayout {
            spacing: KanteStyle.unit(6)

            KanteButton {
                objectName: "matchStart"
                visible: panel.canTune
                Layout.preferredHeight: KanteStyle.unit(48)
                text: Texts.t("ui.sucher.match.start")
                onClicked: panel.tuneAsked()
            }
            KanteButton {
                objectName: "matchReset"
                visible: panel.scale !== 1
                Layout.preferredHeight: KanteStyle.unit(48)
                emphasis: KanteButton.Emphasis.Quiet
                text: Texts.t("ui.sucher.match.reset")
                onClicked: panel.match(1)
            }
        }
    }
}
