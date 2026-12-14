#include "traces.h"

#include <QtMath>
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

    for (int y = 0; y < src.height(); y += kStep) {
        const uchar *line = src.constScanLine(y);
        for (int x = 0; x < src.width(); x += kStep) {
            const double r = line[x * 4] / kByte;
            const double g = line[x * 4 + 1] / kByte;
            const double b = line[x * 4 + 2] / kByte;
            const int col = x * paneW / src.width();
            const auto add = [&](int pane, double v) {
                const int row = h - 1 - level(v, h);
                bins[size_t(row) * w + pane * paneW + col]++;
            };
            switch (mode) {
            case WaveMode::Luma:
                add(0, kRedLuma * r + kGreenLuma * g + kBlueLuma * b);
                break;
            case WaveMode::Parade:
                add(0, r);
                add(1, g);
                add(2, b);
                break;
            case WaveMode::Red:
                add(0, r);
                break;
            case WaveMode::Green:
                add(0, g);
                break;
            case WaveMode::Blue:
                add(0, b);
                break;
            }
        }
    }

    // Samples that land in one bin when a column is a single level: its share is the full scale.
    const double perColumn = double((src.height() + kStep - 1) / kStep) * ((src.width() + kStep - 1) / kStep) / paneW;
    const double full = std::max(1.0, perColumn * kWaveFull);
    for (int row = 0; row < h; ++row) {
        auto *px = reinterpret_cast<QRgb *>(out.scanLine(row));
        for (int x = 0; x < w; ++x) {
            const quint32 count = bins[size_t(row) * w + x];
            QColor color = colors.luma;
            if (mode == WaveMode::Parade) {
                const int pane = std::min(x / paneW, kPanes - 1);
                color = pane == 0 ? colors.red : pane == 1 ? colors.green : colors.blue;
            } else if (mode == WaveMode::Red) {
                color = colors.red;
            } else if (mode == WaveMode::Green) {
                color = colors.green;
            } else if (mode == WaveMode::Blue) {
                color = colors.blue;
            }
            px[x] = shade(count, full, 1.0, color);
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
