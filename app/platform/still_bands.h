#pragma once

#include <QColor>
#include <QImage>
#include <QString>

// The bands a Sucher still carries in the picture (E-30): one at the top and one at the bottom,
// each a line of what the person chose to show (focal length, format, time, place …). Plain Qt
// drawing without a device, so it is the same on every system and tested.
//
//   ┌──────────────────────────────┐
//   │ 50 mm · Super 35 · 09:41     │ ◄ top band, over the picture
//   │                              │
//   │          the picture         │
//   │                              │
//   │ Wartburg, Rittersaal         │ ◄ bottom band
//   └──────────────────────────────┘
namespace StillBands {

// Colours and font come from the page (Kante), not from here.
struct Look {
    QString family;
    QColor ink;
    QColor ground;
};

// `picture` with a band for each line that is not empty; the size stays.
QImage draw(const QImage &picture, const QString &top, const QString &bottom, const Look &look);

} // namespace StillBands
