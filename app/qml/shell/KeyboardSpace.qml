import QtQuick
import Kante

// Keeps the input being typed in sight above the on-screen keyboard: `height` is how far the
// keyboard covers `target` (the page's bottom edge); the page lifts its content by it, and the
// focused input scrolls into `flickable`.
QtObject {
    id: space

    required property Item target
    property Flickable flickable: null
    readonly property real margin: KanteStyle.unit(16)
    readonly property Item focusItem: target.Window.activeFocusItem
    property real height: 0

    function measure() {
        const keyboard = Qt.inputMethod.keyboardRectangle
        if (!Qt.inputMethod.visible || keyboard.height <= 0) {
            space.height = 0
            return
        }
        const bottom = space.target.mapToItem(null, 0, space.target.height).y
        space.height = Math.max(0, bottom - keyboard.y)
    }

    function reveal() {
        space.show(space.focusItem)
    }

    // Scrolls `item` (the input, a message) into sight.
    function show(item) {
        const view = space.flickable
        if (!item || !view || !view.contentItem) {
            return
        }
        let inside = false
        for (let p = item; p; p = p.parent) {
            if (p === view.contentItem) {
                inside = true
                break
            }
        }
        if (!inside) {
            return
        }
        const at = item.mapToItem(view.contentItem, 0, 0)
        const top = at.y - space.margin
        const bottom = at.y + item.height + space.margin
        let next = view.contentY
        if (top < next) {
            next = top
        } else if (bottom > next + view.height) {
            next = bottom - view.height
        }
        const last = Math.max(0, view.contentHeight - view.height)
        view.contentY = Math.max(0, Math.min(last, next))
    }

    // Focus left the text inputs (a tap on a button, a chip): the keyboard goes too. Android
    // keeps it open otherwise.
    onFocusItemChanged: {
        const item = space.focusItem
        if (!item || item.cursorPosition === undefined) {
            Qt.inputMethod.hide()
        }
        Qt.callLater(space.reveal)
    }
    onHeightChanged: Qt.callLater(space.reveal)

    property Connections keyboard: Connections {
        target: Qt.inputMethod

        function onKeyboardRectangleChanged() { space.measure() }
        function onVisibleChanged() { space.measure() }
    }
    property Connections view: Connections {
        target: space.flickable

        function onHeightChanged() { Qt.callLater(space.reveal) }
    }
    property Connections page: Connections {
        target: space.target

        function onHeightChanged() { space.measure() }
    }
}
