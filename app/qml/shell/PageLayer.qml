import QtQuick
import QtQuick.Controls as QQC2

// Shows a kept page over the whole window, above the page stack: for a page that covers
// everything and is opened often from a full page (the camera above a day).
//
// Kirigami's column locks the page below a pushed one and unlocks it again, and each time every
// themed item in it works out its colours anew: 1.4 s on the Pixel 4 for the day below the
// camera. A popup over the stack locks nothing and hides nothing below.
//
//   PageCache.open ──► show(page) ─► [page in the popup] ── back, close() ──► left(page) ─► pool
QQC2.Popup {
    id: layer

    // The page shown, null when closed.
    property Item page: null

    // The page was closed (its own button, the system's back, a photo kept).
    signal left(Item page)

    function show(page) {
        layer.page = page
        page.parent = holder
        page.anchors.fill = holder
        layer.open()
    }

    padding: 0
    margins: 0
    focus: true
    // Also the system's back on Android.
    closePolicy: QQC2.Popup.CloseOnEscape
    enter: null
    exit: null
    background: null
    contentItem: Item { id: holder }

    onClosed: {
        const page = layer.page
        layer.page = null
        page.anchors.fill = undefined
        layer.left(page)
    }
}
