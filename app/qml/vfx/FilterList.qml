import QtQuick
import Companion.Bridge
import "../shell"

// LF-48: the project's filters; a tap edits one, the button adds one.
EntryList {
    id: list

    read: () => Vfx.filterList()
    rowText: filter => filter.strengths.length > 0
        ? filter.strengths.join(" ")
        : Texts.t("ui.filter.without_strength")
    emptyTitle: Texts.t("ui.filter.none")
    emptyText: Texts.t("ui.filter.none_hint")
    addText: Texts.t("ui.filter.add")
    page: Qt.resolvedUrl("FilterPage.qml")
    idName: "filterId"
    onAddRequested: {
        naming.name = ""
        naming.open()
    }

    NameDialog {
        id: naming

        label: Texts.t("ui.filter.name")
        onChosen: name => {
            const id = Vfx.addFilter(name)
            if (id !== "") {
                list.open(id)
            }
        }
    }
}
