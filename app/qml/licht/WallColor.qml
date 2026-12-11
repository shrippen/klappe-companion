import Kante
import Companion.Bridge
import "stops.js" as Stops

// The wall in false colour, over its picture.
KanteFalseColor {
    tolerance: Stops.TOLERANCE
    limit: Stops.LIMIT
    formatter: value => Stops.text(value, Texts.number)
    accessibleName: Texts.t("ui.light.wave_y")
}
