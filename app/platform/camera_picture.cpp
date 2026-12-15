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

// As the screen shows it, 0 to 255; a colour out of range lies up to kOver beside it.
struct Rgb {
    int red;
    int green;
    int blue;
};
constexpr int kOver = 256;

// What each chroma byte adds to the luma, as whole numbers: this runs for many pixels of each
// picture, 30 times a second.
struct ChromaSteps {
    std::array<int, 256> redCr;
    std::array<int, 256> greenCb;
    std::array<int, 256> greenCr;
    std::array<int, 256> blueCb;
};

const ChromaSteps &chromaSteps()
{
    static const auto steps = [] {
        ChromaSteps s{};
        for (size_t i = 0; i < s.redCr.size(); ++i) {
            const float off = float(i) - kNeutral;
            s.redCr[i] = int(std::lround(kRedCr * off));
            s.greenCb[i] = int(std::lround(kGreenCb * off));
            s.greenCr[i] = int(std::lround(kGreenCr * off));
            s.blueCb[i] = int(std::lround(kBlueCb * off));
        }
        return s;
    }();

    return steps;
}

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

    // One row of the picture.
    class Row
    {
    public:
        Rgb at(int x) const
        {
            const int column = x / 2 * m_step;
            const int luma = m_y[x];
            const uchar cb = m_cb[column];
            const uchar cr = m_cr[column];

            return {luma + m_steps.redCr[cr], luma - m_steps.greenCb[cb] - m_steps.greenCr[cr], luma + m_steps.blueCb[cb]};
        }

    private:
        friend class Reader;
        Row(const uchar *y, const uchar *cb, const uchar *cr, int step)
            : m_y(y), m_cb(cb), m_cr(cr), m_step(step), m_steps(chromaSteps())
        {
        }

        const uchar *m_y;
        const uchar *m_cb;
        const uchar *m_cr;
        int m_step;
        const ChromaSteps &m_steps;
    };

    Row row(int y) const
    {
        return {m_y + y * m_yRow, m_cb + y / 2 * m_cbRow, m_cr + y / 2 * m_crRow, m_step};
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

// light() for every value of an Rgb, 0 to 255; the value kOver lies at 0.
const std::array<float, 3 * kOver> &linearLight()
{
    static const auto table = [] {
        std::array<float, 3 * kOver> t{};
        for (int i = 0; i < int(t.size()); ++i) {
            const double value = std::clamp(i - kOver, 0, 255);
            t[size_t(i)] = float(kByte * light(value / double(kByte)));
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
    const float *linear = linearLight().data() + kOver;

    std::vector<double> cells;
    cells.reserve(size_t(columns) * rows * 3);
    for (int cell = 0; cell < columns * rows; ++cell) {
        const int left = cell % columns * width;
        const int top = cell / columns * height;
        float red = 0;
        float green = 0;
        float blue = 0;
        for (int r = 0; r < kReads; ++r) {
            const auto row = reader.row(top + r * height / kReads);
            for (int c = 0; c < kReads; ++c) {
                const Rgb shown = row.at(left + c * width / kReads);
                red += linear[shown.red];
                green += linear[shown.green];
                blue += linear[shown.blue];
            }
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
    const auto byte = [](int value) { return uchar(std::clamp(value, 0, 255)); };
    for (int r = 0; r < to.height(); ++r) {
        const auto row = reader.row(r * from.height() / to.height());
        uchar *out = image.scanLine(r);
        for (int c = 0; c < to.width(); ++c, out += 4) {
            const Rgb shown = row.at(c * from.width() / to.width());
            out[0] = byte(shown.red);
            out[1] = byte(shown.green);
            out[2] = byte(shown.blue);
            out[3] = uchar(kByte);
        }
    }

    return image;
}

} // namespace CameraPicture
