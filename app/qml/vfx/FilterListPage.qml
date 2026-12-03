import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge

// The filter list as a page of its own (the take screen and the settings lead here).
VfxPage {
    id: page

    title: Texts.t("ui.filter.list")

    FilterList {
        width: page.width - 2 * KanteStyle.unit(16)
    }
}
