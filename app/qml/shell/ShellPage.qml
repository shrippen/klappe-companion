import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge

// The ground of every pushed page of every module: Kante colours, the head with its back button
// and the way to other pages. A module's own page base inherits it.
Kirigami.ScrollablePage {
    id: page

    // The head is the page's own, as on the start pages: Kante type and a back button.
    globalToolBarStyle: Kirigami.ApplicationHeaderStyle.None
    header: Rectangle {
        implicitHeight: KanteStyle.unit(48)
        color: KanteStyle.cardColor

        RowLayout {
            anchors.fill: parent
            anchors.leftMargin: KanteStyle.unit(4)
            anchors.rightMargin: KanteStyle.unit(12)
            spacing: 0

            CutButton {
                implicitWidth: KanteStyle.unit(48)
                Layout.fillHeight: true
                color: "transparent"
                accessibleName: Texts.t("ui.back")
                onClicked: page.Kirigami.PageStack.pop()

                Text {
                    anchors.centerIn: parent
                    text: "‹"
                    color: KanteStyle.textColor
                    font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.8)
                }
            }
            Text {
                Layout.fillWidth: true
                elide: Text.ElideRight
                text: page.title
                color: KanteStyle.strongTextColor
                font: KanteStyle.headingFont(KanteStyle.defaultFont.pointSize * 1.1)
            }
        }
    }

    // Shallow: a page sliding in is not swept (NF-08, 2.2 s -> 0.62 s on the Pixel 4).
    property Item kanteScope: KanteScope { target: page; shallow: true }
    background: Rectangle { color: KanteStyle.backgroundColor }

    // The folder under app/qml of the module's pages: push() names a page relative to it.
    property string folder: ""

    // Another page above this one: a kept one if there is (PageCache), else made from its file.
    function push(name, props) {
        page.Window.window.pages.open(page, page.folder + name, props)
    }
}
