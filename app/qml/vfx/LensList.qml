import QtQuick
import Companion.Bridge
import "../shell/data.js" as Data

// LF-44: the project's lenses; a tap edits one, the button adds one.
EntryList {
    id: list

    read: () => Vfx.lensList()
    rowText: lens => lens.focal_mm !== null
        ? Data.fill(Texts.t("ui.lens.summary"), [Texts.number(lens.focal_mm), lens.optics_text])
        : lens.optics_text
    emptyTitle: Texts.t("ui.lens.none")
    emptyText: Texts.t("ui.lens.none_hint")
    addText: Texts.t("ui.lens.add")
    page: Qt.resolvedUrl("LensPage.qml")
    idName: "lensId"
    onAddRequested: naming.open()

    LensDialog {
        id: naming

        onMade: id => list.open(id)
    }
}
