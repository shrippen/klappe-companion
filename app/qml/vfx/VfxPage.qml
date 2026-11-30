import QtQuick
import QtQuick.Layouts
import org.kde.kirigami as Kirigami
import Kante
import Companion.Bridge

// The ground of every pushed page of the module: Kante colours, a re-read when the data or the
// language changed, and the way to other pages.
Kirigami.ScrollablePage {
    id: page

    // A page reads its view again here: when Vfx.revision or Texts.language changes, and at start.
    signal reload()

    // The page has been left (its entity deleted): no more reading.
    property bool gone: false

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
                accessibleName: page.tr("ui.back")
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

    // The catalogue's text; follows the language.
    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    // Another page above this one: a kept one if there is (PageCache), else made from its file.
    function push(name, props) {
        page.Window.window.pages.open(page, name, props)
    }

    // A kept page is shown again: its data is read again, from the top. A subclass resets its
    // own state.
    function reuse() {
        page.gone = false
        page.dirty = false
        page.reload()
        if (page.flickable) {
            page.flickable.contentY = -page.flickable.topMargin
        }
    }

    // Closes the page first, so that nothing reads an entity that is about to go.
    function leave() {
        page.gone = true
        page.Kirigami.PageStack.pop()
    }

    // A change came while the page was hidden: it is read again when shown.
    property bool dirty: false
    onVisibleChanged: {
        if (page.visible && page.dirty) {
            page.dirty = false
            page.refresh()
        }
    }

    function refresh() {
        if (!Vfx.ready || page.gone) {
            return
        }
        if (!page.visible) {
            page.dirty = true
            return
        }
        page.reload()
    }

    Connections {
        target: Vfx
        function onRevisionChanged() {
            page.refresh()
        }
        function onReadyChanged() {
            page.refresh()
        }
    }
    Connections {
        target: Texts
        function onLanguageChanged() {
            page.refresh()
        }
    }
    Component.onCompleted: page.refresh()
}
