import QtQuick
import QtQuick.Controls as QQC2
import Kante
import "data.js" as Data

// A short message at the bottom of the window, often with a button ("Rückgängig"). `tell()` shows
// it. It stands above the page's main buttons, so that a tap meant for those never meets it (QA
// Q4-06), and above another message still shown. It goes with the page it belongs to.
//
//   │      "Foto gespeichert"      │   told second
//   │  "Foto gelöscht" Rückgängig  │   told first
//   │ [ main buttons: `above` ]    │
//
// It lives in the window's overlay and in no page before it is told: a toast slides whenever its
// width changes, so among a page's items it slid through the opening page. A page therefore holds
// it in a property, not among its children.
KanteToast {
    id: toast

    // The item it belongs to; its page takes it along. Null: the window's own.
    property Item owner: null
    // Stands above this; null: at the bottom edge.
    property Item above: null
    // How far it is lifted over other messages.
    property real raised: 0
    readonly property real gap: KanteStyle.unit(8)

    // The position is mapped once; what can move it is named, so that the binding follows: the
    // tabs come back once the keyboard goes.
    readonly property real lift: {
        if (!toast.parent || !toast.above) {
            return KanteStyle.unit(16)
        }
        return toast.liftOver(toast.parent.height, toast.above.y, toast.above.parent?.height)
    }

    // On set the hands are often busy (slate, camera): 6 s ran out before the tap.
    life: 10000
    anchors.horizontalCenter: parent ? parent.horizontalCenter : undefined
    anchors.bottom: parent ? parent.bottom : undefined
    anchors.bottomMargin: toast.lift + toast.raised
    width: parent ? Math.min(implicitWidth, parent.width - 2 * KanteStyle.unit(16)) : implicitWidth

    function liftOver(windowHeight, barY, barSpace) {
        return windowHeight - toast.above.mapToItem(toast.parent, 0, 0).y + toast.gap
    }

    function tell() {
        // A page pushed by url is made without a window (Kirigami): its overlay is there now.
        if (toast.owner) {
            toast.parent = toast.owner.QQC2.Overlay.overlay
        }
        if (!toast.shown) {
            toast.raised = toast.free()
        }
        toast.show()
    }

    // How far up there is room, past every message shown.
    function free() {
        const others = Array.from(toast.parent?.children ?? [])
            .filter(c => c !== toast && c.shown === true && c.raised !== undefined)
            .sort((a, b) => a.anchors.bottomMargin - b.anchors.bottomMargin)
        let from = toast.lift
        for (const other of others) {
            const start = other.anchors.bottomMargin
            const end = start + other.height + toast.gap
            if (from < end && start < from + toast.height + toast.gap) {
                from = end
            }
        }
        return from - toast.lift
    }

    readonly property Connections leaving: Connections {
        target: toast.owner?.Window.window?.pageStack ?? null
        function onPageRemoved(page) {
            if (Data.within(toast.owner, page)) {
                toast.hide()
            }
        }
    }
}
