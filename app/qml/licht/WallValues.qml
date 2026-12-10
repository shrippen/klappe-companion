import QtQuick
import QtQuick.Layouts
import Kante
import Companion.Bridge
import "../shell/data.js" as Data

// The numbers of one measurement: how even the wall is, its range, and the wall against the grey
// card. ✓ and ! say what the colour says.
ColumnLayout {
    id: values

    // `{even, even_tier, low, high, key, key_tier}`.
    required property var view

    function toneOf(tier) {
        return tier === "good" ? KanteStyle.positiveTextColor : KanteStyle.warningColor
    }
    function signOf(tier) {
        return tier === "good" ? "✓ " : "! "
    }

    spacing: KanteStyle.unit(2)

    component Figure: RowLayout {
        id: figure

        property string number: ""
        property string unit: ""
        property string tier: ""
        property real grow: 1

        Layout.fillWidth: true
        spacing: KanteStyle.unit(8)

        Text {
            text: values.signOf(figure.tier) + figure.number
            color: values.toneOf(figure.tier)
            font: KanteStyle.monoFont(KanteStyle.defaultFont.pointSize * figure.grow, true)
        }
        Text {
            Layout.fillWidth: true
            text: figure.unit
            elide: Text.ElideRight
            color: KanteStyle.textColor
            font: KanteStyle.defaultFont
        }
    }

    Figure {
        objectName: "evenFigure"
        number: values.view.even
        unit: Texts.t("ui.light.even")
        tier: values.view.even_tier
        grow: 1.7
    }
    Text {
        Layout.fillWidth: true
        text: Data.fill(Texts.t("ui.light.range"), [values.view.low, values.view.high]) + " " + Texts.t("ui.light.stops")
        elide: Text.ElideRight
        color: KanteStyle.mutedTextColor
        font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
    }
    Figure {
        objectName: "keyFigure"
        visible: values.view.key !== ""
        Layout.topMargin: KanteStyle.unit(4)
        number: values.view.key
        unit: Texts.t("ui.light.key")
        tier: values.view.key_tier
        grow: 1.2
    }
    Text {
        Layout.fillWidth: true
        text: values.view.key !== "" ? Texts.t("ui.light.key_target") : Texts.t("ui.light.no_card")
        elide: Text.ElideRight
        color: KanteStyle.mutedTextColor
        font: KanteStyle.monoFont(KanteStyle.smallFont.pointSize, false)
    }
}
