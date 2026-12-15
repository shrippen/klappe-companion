#include "traces.h"

#include <QtMath>
#include <array>
#include <vector>

namespace Traces {

namespace {

constexpr int kStep = 2;                  // every 2nd pixel each way: speed
constexpr double kWaveFull = 1.0 / 8;     // share of a column's samples in one bin that is full brightness
constexpr double kScopeFull = 1.0 / 1000; // share of all samples in one bin that is full brightness
constexpr double kMaxChroma = 0.5;
constexpr double kCbScale = 1.8556;
constexpr double kCrScale = 1.5748;
constexpr double kRedLuma = 0.2126;
constexpr double kGreenLuma = 0.7152;
constexpr double kBlueLuma = 0.0722;
constexpr double kByte = 255.0;
constexpr int kPanes = 3;

// Counts to a premultiplied pixel: sqrt keeps sparse bins visible and dense ones from blowing out.
QRgb shade(quint32 count, double full, double boost, const QColor &color)
{
    if (count == 0) {
        return 0;
    }
    const double alpha = std::min(1.0, std::sqrt(count * boost / full));
    const auto part = [alpha](double v) { return int(std::lround(v * alpha * kByte)); };

    return qRgba(part(color.redF()), part(color.greenF()), part(color.blueF()), part(1.0));
}

QImage rgbx(const QImage &picture)
{
    if (picture.format() == QImage::Format_RGBX8888) {
        return picture;
    }

    return picture.convertToFormat(QImage::Format_RGBX8888);
}

int level(double v, int rows)
{
    return int(std::lround(std::clamp(v, 0.0, 1.0) * (rows - 1)));
}

// The levels one pixel adds to the waveform: one per pane (three for the parade).
struct Levels
{
    std::array<double, kPanes> value;
    int count;
};

Levels levelsOf(WaveMode mode, const uchar *rgb)
{
    const double r = rgb[0] / kByte;
    const double g = rgb[1] / kByte;
    const double b = rgb[2] / kByte;

    switch (mode) {
    case WaveMode::Parade:
        return {{r, g, b}, kPanes};
    case WaveMode::Red:
        return {{r}, 1};
    case WaveMode::Green:
        return {{g}, 1};
    case WaveMode::Blue:
        return {{b}, 1};
    case WaveMode::Luma:
        break;
    }

    return {{kRedLuma * r + kGreenLuma * g + kBlueLuma * b}, 1};
}

// The colour a pane's trace is drawn in: its channel's, or the luma's.
QColor paneColor(WaveMode mode, int pane, const TraceColors &colors)
{
    switch (mode) {
    case WaveMode::Parade:
        return pane == 0 ? colors.red : pane == 1 ? colors.green : colors.blue;
    case WaveMode::Red:
        return colors.red;
    case WaveMode::Green:
        return colors.green;
    case WaveMode::Blue:
        return colors.blue;
    case WaveMode::Luma:
        break;
    }

    return colors.luma;
}

} // namespace

QImage waveform(const QImage &picture, WaveMode mode, const TraceColors &colors, QSize size)
{
    QImage out(size, QImage::Format_ARGB32_Premultiplied);
    out.fill(Qt::transparent);
    if (picture.isNull() || size.isEmpty()) {
        return out;
    }
    const QImage src = rgbx(picture);
    const int w = size.width();
    const int h = size.height();
    const int panes = mode == WaveMode::Parade ? kPanes : 1;
    const int paneW = w / panes;
    std::vector<quint32> bins(size_t(w) * h, 0);

    // Each sampled pixel adds one count per pane: in its column, at its level.
    for (int y = 0; y < src.height(); y += kStep) {
        const uchar *line = src.constScanLine(y);
        for (int x = 0; x < src.width(); x += kStep) {
            const Levels levels = levelsOf(mode, line + x * 4);
            const int col = x * paneW / src.width();
            for (int pane = 0; pane < levels.count; ++pane) {
                const int row = h - 1 - level(levels.value[pane], h);
                bins[size_t(row) * w + pane * paneW + col]++;
            }
        }
    }

    // Samples that land in one bin when a column is a single level: its share is the full scale.
    const double perColumn = double((src.height() + kStep - 1) / kStep) * ((src.width() + kStep - 1) / kStep) / paneW;
    const double full = std::max(1.0, perColumn * kWaveFull);
    for (int row = 0; row < h; ++row) {
        auto *px = reinterpret_cast<QRgb *>(out.scanLine(row));
        for (int x = 0; x < w; ++x) {
            const QColor color = paneColor(mode, std::min(x / paneW, kPanes - 1), colors);
            px[x] = shade(bins[size_t(row) * w + x], full, 1.0, color);
        }
    }

    return out;
}

QImage vectorscope(const QImage &picture, const TraceColors &colors, int size, int gain, Bright bright)
{
    QImage out(size, size, QImage::Format_ARGB32_Premultiplied);
    out.fill(Qt::transparent);
    if (picture.isNull() || size <= 0) {
        return out;
    }
    const QImage src = rgbx(picture);
    const double centre = size / 2.0;
    const double scale = gain * centre / kMaxChroma;
    std::vector<quint32> bins(size_t(size) * size, 0);
    quint64 samples = 0;

    for (int y = 0; y < src.height(); y += kStep) {
        const uchar *line = src.constScanLine(y);
        for (int x = 0; x < src.width(); x += kStep) {
            samples++;
            const double r = line[x * 4] / kByte;
            const double g = line[x * 4 + 1] / kByte;
            const double b = line[x * 4 + 2] / kByte;
            const double luma = kRedLuma * r + kGreenLuma * g + kBlueLuma * b;
            const int px = int(std::floor(centre + (b - luma) / kCbScale * scale));
            const int py = int(std::floor(centre - (r - luma) / kCrScale * scale));
            if (px < 0 || py < 0 || px >= size || py >= size) {
                continue;
            }
            bins[size_t(py) * size + px]++;
        }
    }

    const double full = std::max(1.0, double(samples) * kScopeFull);
    const double boost = bright == Bright::Double ? 2.0 : 1.0;
    for (int row = 0; row < size; ++row) {
        auto *px = reinterpret_cast<QRgb *>(out.scanLine(row));
        for (int x = 0; x < size; ++x) {
            px[x] = shade(bins[size_t(row) * size + x], full, boost, colors.luma);
        }
    }

    return out;
}

} // namespace Traces
