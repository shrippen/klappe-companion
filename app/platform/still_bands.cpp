#include "still_bands.h"

#include <QFont>
#include <QFontMetrics>
#include <QPainter>
#include <algorithm>

namespace StillBands {

namespace {

// A band is this share of the picture's longer side, at least `kBandMin` pixels: as high upright
// as across.
constexpr double kBandShare = 0.035;
constexpr int kBandMin = 20;
// The text fills this share of the band's height.
constexpr double kTextShare = 0.55;

void band(QPainter &painter, QRect area, const QString &line, const Look &look)
{
    if (line.isEmpty()) {
        return;
    }
    painter.fillRect(area, look.ground);

    // The line, cut with "…" where it is wider than the picture.
    QFont font(look.family);
    font.setPixelSize(std::max(1, int(area.height() * kTextShare)));
    painter.setFont(font);
    painter.setPen(look.ink);
    const int margin = area.height() / 2;
    const QRect text = area.adjusted(margin, 0, -margin, 0);
    const QString shown = QFontMetrics(font).elidedText(line, Qt::ElideRight, text.width());
    painter.drawText(text, Qt::AlignVCenter | Qt::AlignLeft, shown);
}

} // namespace

QImage draw(const QImage &picture, const QString &top, const QString &bottom, const Look &look)
{
    QImage still = picture.convertToFormat(QImage::Format_RGB32);
    // A grab of the screen carries its pixel ratio; the painter would measure in points.
    still.setDevicePixelRatio(1);
    const int height = std::max(kBandMin, int(std::max(still.width(), still.height()) * kBandShare));

    QPainter painter(&still);
    painter.setRenderHint(QPainter::TextAntialiasing);
    band(painter, QRect(0, 0, still.width(), height), top, look);
    band(painter, QRect(0, still.height() - height, still.width(), height), bottom, look);

    return still;
}

} // namespace StillBands
