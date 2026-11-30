import QtQuick
import org.kde.kirigami as Kirigami
import Companion.Bridge
import Companion.Platform

Kirigami.ApplicationWindow {
    id: root
    title: "Klappe Companion"

    pageStack.initialPage: Kirigami.Page {
        title: "Klappe Companion"
        Kirigami.Heading {
            anchors.centerIn: parent
            text: "Version " + AppInfo.version + "\n" + Platform.dataDir
        }
    }
}
