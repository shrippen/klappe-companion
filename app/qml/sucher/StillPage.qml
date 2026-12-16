import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell"
import "../shell/data.js" as Data

// One still: the picture with its line, swiped to the next of its location, a tap shows it in full;
// to hand it on; its name and note (saved while typing), its location,
// and "Löschen" (asked first; the still stays in the data, E-30, so it can come back).
ShellPage {
    id: page

    objectName: "stillPage"

    property string stillId: ""
    property var still: ({ id: "", name: "", note: "", place: "", file: "", time: "", focal: "", format: "" })
    property var places: []
    // The stills of its location, for the swipe.
    property var siblings: []

    // Its still was deleted on another phone: the page would go on taking a name and a note.
    property bool lost: false
    readonly property bool stray: page.lost && page.opened && !page.gone && page.isCurrentPage

    folder: "sucher/"
    title: page.still.name !== "" ? page.still.name : page.still.time
    onReload: page.read()
    onStillIdChanged: page.read()

    // Draws the page once before it is opened (PageCache).
    function warm() {
        page.read()
    }

    function read() {
        page.places = Data.parse(Sucher.places()) ?? []
        if (page.stillId === "") {
            return
        }
        // The still is found among those of every location: it may have moved.
        const all = [""].concat(page.places.map(p => p.id))
        for (const place of all) {
            const stills = Data.parse(Sucher.stills(place)) ?? []
            const found = stills.find(s => s.id === page.stillId)
            if (found) {
                page.lost = false
                page.still = found
                page.siblings = stills.map(s => ({ id: s.id, file: s.file, name: [s.name, s.time, s.focal].filter(t => t !== "").join(", ") }))
                // A reread after its own save must not undo what is being typed ("Burg " kept).
                if (!name.activeFocus) {
                    name.text = found.name
                }
                if (!note.area.activeFocus) {
                    note.text = found.note
                }
                return
            }
        }
        page.lost = page.still.id === page.stillId
    }

    // Closed once nothing is above it, and after what is running now (the page above closing).
    onStrayChanged: Qt.callLater(page.goIfStray)

    function goIfStray() {
        if (!page.stray) {
            return
        }
        viewer.close()
        removeAsk.close()
        page.leave()
    }

    // Another still of the location: what is being typed is the one's before, and saved as its when
    // the field is left.
    function go(id) {
        name.focus = false
        note.area.focus = false
        page.stillId = id
    }

    PictureViewer {
        id: viewer

        pictures: page.siblings
        current: page.stillId
        note: hand.note
        onMoved: id => page.go(id)
        onShareAsked: hand.handOn()
    }
    ConfirmDialog {
        id: removeAsk

        objectName: "stillRemoveAsk"
        heading: Texts.t("ui.sucher.remove")
        question: Texts.t("ui.sucher.remove_ask")
        onAccepted: {
            // Before the call: its reread must not take the still for lost.
            page.gone = true
            if (Sucher.remove(page.stillId)) {
                page.leave()
            } else {
                page.gone = false
            }
        }
    }

    ColumnLayout {
        spacing: KanteStyle.unit(12)

        PictureStrip {
            id: strip

            objectName: "stillPictures"
            Layout.fillWidth: true
            pictures: page.siblings
            current: page.stillId
            onMoved: id => page.go(id)
            onOpened: viewer.open()
        }
        Text {
            Layout.fillWidth: true
            wrapMode: Text.Wrap
            text: [page.still.time, page.still.focal, page.still.format].filter(t => t !== "").join(" · ")
            color: KanteStyle.mutedTextColor
            font: KanteStyle.labelFont()
        }

        ShareActions {
            id: hand

            objectName: "stillShare"
            make: () => {
                strip.settle()
                return Data.parse(Sucher.share(page.stillId)) ?? ""
            }
            fileName: Data.baseName(hand.target)
            mime: "image/jpeg"
        }

        SectionCard {
            title: Texts.t("ui.sucher.still")

            KanteTextField {
                id: name

                objectName: "stillName"
                Layout.fillWidth: true
                placeholderText: Texts.t("ui.sucher.name")
                Accessible.name: Texts.t("ui.sucher.name")
                onTextEdited: nameSaver.typed()
                onEditingFinished: Sucher.setName(nameSaver.settle(), name.text)
            }
            SaveWhileTyping {
                id: nameSaver

                owner: page.stillId
                onDue: Sucher.setName(nameSaver.settle(), name.text)
            }
            KanteTextArea {
                id: note

                objectName: "stillNote"
                Layout.fillWidth: true
                placeholderText: Texts.t("ui.sucher.note")
                Accessible.name: Texts.t("ui.sucher.note")
                onTextChanged: {
                    if (note.area.activeFocus) {
                        noteSaver.typed()
                    }
                }
            }
            // Leaving the note saves it at once.
            Connections {
                target: note.area

                function onActiveFocusChanged() {
                    if (!note.area.activeFocus) {
                        Sucher.setNote(noteSaver.settle(), note.text)
                    }
                }
            }
            SaveWhileTyping {
                id: noteSaver

                owner: page.stillId
                onDue: Sucher.setNote(noteSaver.settle(), note.text)
            }
            KanteComboBox {
                objectName: "stillPlace"
                Layout.fillWidth: true
                Layout.preferredHeight: KanteStyle.unit(48)
                model: [{ id: "", name: Texts.t("ui.sucher.no_place") }].concat(page.places)
                textRole: "name"
                currentIndex: Math.max(0, model.findIndex(p => p.id === page.still.place))
                onActivated: index => {
                    if (Sucher.setPlace(page.stillId, model[index].id)) {
                        page.read()
                    }
                }
            }
        }

        KanteButton {
            objectName: "stillRemove"
            Layout.fillWidth: true
            emphasis: KanteButton.Emphasis.Destructive
            text: Texts.t("ui.sucher.remove")
            onClicked: removeAsk.open()
        }
    }
}
