#pragma once

#include <QColor>
#include <QImage>
#include <QSize>

// Waveform and vectorscope of a preview picture, drawn as transparent images that QML lays over the
// picture. Plain C++ without a device, so it is tested (tests/traces_test.cpp). The picture is
// display-encoded; the traces show the encoded values, as Rec.709 scopes do.
//
//   picture ─► count samples per bin ─► sqrt curve to alpha ─► ARGB32_Premultiplied
namespace Traces {

enum class WaveMode { Luma, Parade, Red, Green, Blue };
enum class Bright { Normal, Double };

// The colours to draw with, from the page (Kante's); none are fixed here.
struct TraceColors
{
    QColor luma;
    QColor red;
    QColor green;
    QColor blue;
};

// x: the picture's column, y: the level, 0 at the bottom, 1 at the top.
QImage waveform(const QImage &picture, WaveMode mode, const TraceColors &colors, QSize size);

// Rec.709 Cb to the right, Cr up; the circle of radius size/2 is chroma 0.5. `gain` scales the
// chroma; points outside the image are dropped.
QImage vectorscope(const QImage &picture, const TraceColors &colors, int size, int gain, Bright bright);

} // namespace Traces
