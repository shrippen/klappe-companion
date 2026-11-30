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

    property Item kanteScope: KanteScope { target: page }
    background: Rectangle { color: KanteStyle.backgroundColor }

    // The catalogue's text; follows the language.
    function tr(key) {
        const language = Texts.language
        return Texts.t(key)
    }

    function push(name, props) {
        page.Kirigami.PageStack.push(Qt.resolvedUrl(name + ".qml"), props)
    }

    // Closes the page first, so that nothing reads an entity that is about to go.
    function leave() {
        page.gone = true
        page.Kirigami.PageStack.pop()
    }

    function refresh() {
        if (Vfx.ready && !page.gone) {
            page.reload()
        }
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
