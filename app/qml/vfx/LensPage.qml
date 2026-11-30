import QtQuick
import QtQuick.Controls as QQC2
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "data.js" as Data

// One lens (LF-44): name, focal length, optics; the squeeze only for an own squeeze.
VfxPage {
    id: page

    required property string lensId
    property var lens: null

    title: lens ? lens.name : ""

    onReload: {
        const all = Data.parse(Vfx.lensList()) ?? []
        page.lens = all.find(l => l.id === page.lensId) ?? null
    }

    readonly property var optics: [
        { value: "spherical", text: tr("vfx.optics.spherical") },
        { value: "anamorphic133", text: tr("vfx.optics.anamorphic_133") },
        { value: "anamorphic2", text: tr("vfx.optics.anamorphic_2") },
        { value: "custom_squeeze", text: tr("vfx.optics.custom_squeeze") }
    ]

    function edit(part) {
        Vfx.editLens(page.lensId, JSON.stringify(part))
    }

    ConfirmDialog {
        id: removal

        question: page.tr("ui.lens.delete_ask")
        onAccepted: {
            page.leave()
            Vfx.remove("lens", page.lensId)
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(10)
        visible: page.lens !== null

        TextCell {
            Layout.fillWidth: true
            row: ({ label: page.tr("ui.lens.name"), value: page.lens ? page.lens.name : "" })
            onCommit: value => page.edit({ name: value ?? "" })
        }
        NumberCell {
            Layout.fillWidth: true
            row: ({ label: page.tr("ui.lens.focal"), value: page.lens ? page.lens.focal_mm : null, kind: { unit: page.tr("ui.unit.mm") } })
            onCommit: value => page.edit({ focal_mm: value })
        }
        ChoiceCell {
            Layout.fillWidth: true
            row: ({ label: page.tr("ui.lens.optics"), value: page.lens ? page.lens.optics : null, kind: { options: page.optics } })
            onCommit: value => {
                if (value !== null) {
                    page.edit({ optics: value })
                }
            }
        }
        NumberCell {
            visible: page.lens !== null && page.lens.optics === "custom_squeeze"
            Layout.fillWidth: true
            row: ({ label: page.tr("ui.lens.squeeze"), value: page.lens ? page.lens.squeeze : null, kind: { unit: page.tr("ui.unit.x") } })
            onCommit: value => page.edit({ squeeze: value })
        }
        KanteButton {
            Layout.fillWidth: true
            size: KanteButton.Size.Large
            destructive: true
            emphasis: KanteButton.Emphasis.Quiet
            text: page.tr("ui.delete")
            onClicked: removal.open()
        }
    }
}
