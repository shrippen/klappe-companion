import QtQuick
import org.kde.kirigami as Kirigami
import Companion.Bridge

Kirigami.ApplicationWindow {
    id: root
    title: "Klappe Companion"

    pageStack.initialPage: Kirigami.Page {
        title: "Klappe Companion"
        Kirigami.Heading {
            anchors.centerIn: parent
            text: "Version " + AppInfo.version
        }
    }
}
