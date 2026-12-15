#include "camera_picture.h"

#include <QVideoFrameFormat>
#include <algorithm>
#include <array>
#include <cmath>

namespace CameraPicture {

namespace {

constexpr double kGamma = 2.2;
// Every camera2 device with a curve takes 64 points.
constexpr int kPoints = 64;
constexpr float kByte = 255;
constexpr float kNeutral = 128;
// How far off Qt's rounding of the screen's size puts its rows (camera_picture.h).
constexpr int kRowsRounded = 2;
// Pixels read of a cell, each way: enough to average the noise out.
constexpr int kReads = 12;

// BT.601, full range: YUV to RGB and back.
constexpr float kRedCr = 1.402f;
constexpr float kGreenCb = 0.344136f;
constexpr float kGreenCr = 0.714136f;
constexpr float kBlueCb = 1.772f;
constexpr float kRedLuma = 0.299f;
constexpr float kGreenLuma = 0.587f;
constexpr float kBlueLuma = 0.114f;

// Evenly spread: the Pixel 4 takes any points as if they were (15.12.2026; points closer together
// in the dark came back as an almost straight line).
double pointIn(int i)
{
    return double(i) / (kPoints - 1);
}

double pointOut(int i)
{
    return std::pow(pointIn(i), 1 / kGamma);
}

// 0 to 255.
struct Rgb {
    uchar red;
    uchar green;
    uchar blue;
};

// Reads the pixels of a mapped frame of one of the three layouts the cameras give.
class Reader
{
public:
    explicit Reader(QVideoFrame frame)
        : m_frame(std::move(frame))
    {
        const auto kind = m_frame.pixelFormat();
        const bool pair = kind == QVideoFrameFormat::Format_NV12 || kind == QVideoFrameFormat::Format_NV21;
        if (!pair && kind != QVideoFrameFormat::Format_YUV420P) {
            return;
        }
        m_good = m_frame.map(QVideoFrame::ReadOnly);
        if (!m_good) {
            return;
        }
        m_step = pair ? 2 : 1;
        m_y = m_frame.bits(0);
        m_cb = pair ? m_frame.bits(1) + (kind == QVideoFrameFormat::Format_NV21 ? 1 : 0) : m_frame.bits(1);
        m_cr = pair ? m_frame.bits(1) + (kind == QVideoFrameFormat::Format_NV12 ? 1 : 0) : m_frame.bits(2);
        m_yRow = m_frame.bytesPerLine(0);
        m_cbRow = m_frame.bytesPerLine(1);
        m_crRow = pair ? m_cbRow : m_frame.bytesPerLine(2);
    }

    ~Reader()
    {
        if (m_good) {
            m_frame.unmap();
        }
    }

    Reader(const Reader &) = delete;
    Reader &operator=(const Reader &) = delete;

    bool good() const { return m_good; }
    QSize size() const { return m_frame.size(); }

    // As the screen shows it.
    Rgb at(int x, int y) const
    {
        const int column = x / 2 * m_step;
        const float luma = m_y[y * m_yRow + x];
        const float cb = m_cb[y / 2 * m_cbRow + column] - kNeutral;
        const float cr = m_cr[y / 2 * m_crRow + column] - kNeutral;
        const auto whole = [](float v) { return uchar(std::clamp(v, 0.0f, kByte) + 0.5f); };

        return {whole(luma + kRedCr * cr), whole(luma - kGreenCb * cb - kGreenCr * cr), whole(luma + kBlueCb * cb)};
    }

private:
    QVideoFrame m_frame;
    bool m_good = false;
    const uchar *m_y = nullptr;
    const uchar *m_cb = nullptr;
    const uchar *m_cr = nullptr;
    int m_step = 1;
    int m_yRow = 0;
    int m_cbRow = 0;
    int m_crRow = 0;
};

// light() for every byte, 0 to 255, as it runs for many pixels of each picture.
const std::array<float, 256> &byteLight()
{
    static const auto table = [] {
        std::array<float, 256> t{};
        for (int i = 0; i < int(t.size()); ++i) {
            t[size_t(i)] = float(kByte * light(i / double(kByte)));
        }
        return t;
    }();

    return table;
}

} // namespace

std::vector<float> toneCurve()
{
    std::vector<float> points;
    points.reserve(size_t(kPoints) * 2);
    for (int i = 0; i < kPoints; ++i) {
        points.insert(points.end(), {float(pointIn(i)), float(pointOut(i))});
    }

    return points;
}

double light(double encoded)
{
    // The camera draws straight lines between the points: so does the way back.
    for (int i = 1; i < kPoints; ++i) {
        if (encoded <= pointOut(i)) {
            const double share = (encoded - pointOut(i - 1)) / (pointOut(i) - pointOut(i - 1));
            return pointIn(i - 1) + share * (pointIn(i) - pointIn(i - 1));
        }
    }

    return 1;
}

QSize sizeFor(const std::vector<QSize> &sizes, int rows)
{
    QSize best;
    for (const QSize &size : sizes) {
        const bool enough = size.height() >= rows - kRowsRounded;
        const bool bestEnough = best.height() >= rows - kRowsRounded;
        const bool better = enough && bestEnough ? size.height() < best.height() : size.height() > best.height();
        if (!best.isValid() || better) {
            best = size;
        }
    }

    return best;
}

std::vector<double> grid(const QVideoFrame &frame, int columns, int rows)
{
    const Reader reader(frame);
    if (!reader.good()) {
        return {};
    }
    const int width = reader.size().width() / columns;
    const int height = reader.size().height() / rows;
    constexpr float count = kReads * kReads;
    const auto &linear = byteLight();

    std::vector<double> cells;
    cells.reserve(size_t(columns) * rows * 3);
    for (int cell = 0; cell < columns * rows; ++cell) {
        float red = 0;
        float green = 0;
        float blue = 0;
        for (int read = 0; read < kReads * kReads; ++read) {
            const int x = cell % columns * width + read % kReads * width / kReads;
            const int y = cell / columns * height + read / kReads * height / kReads;
            const Rgb shown = reader.at(x, y);
            red += linear[shown.red];
            green += linear[shown.green];
            blue += linear[shown.blue];
        }
        const float luma = (kRedLuma * red + kGreenLuma * green + kBlueLuma * blue) / count;
        cells.insert(cells.end(), {luma, kNeutral + (blue / count - luma) / kBlueCb, kNeutral + (red / count - luma) / kRedCr});
    }

    return cells;
}

QImage sample(const QVideoFrame &frame, int width)
{
    const Reader reader(frame);
    if (!reader.good() || width <= 0) {
        return {};
    }
    const QSize from = reader.size();
    const QSize to(std::min(width, from.width()), std::min(width, from.width()) * from.height() / from.width());
    QImage image(to, QImage::Format_RGBX8888);
    for (int r = 0; r < to.height(); ++r) {
        uchar *out = image.scanLine(r);
        for (int c = 0; c < to.width(); ++c, out += 4) {
            const Rgb shown = reader.at(c * from.width() / to.width(), r * from.height() / to.height());
            out[0] = shown.red;
            out[1] = shown.green;
            out[2] = shown.blue;
            out[3] = uchar(kByte);
        }
    }

    return image;
}

} // namespace CameraPicture
