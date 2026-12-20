#include "fixed_camera.h"

#include <QTransform>

#include "camera_picture.h"
#include "camera_app.h"
#include "paths.h"
#include "permission.h"
#include "screen.h"
#include "trace_provider.h"

#include <QDateTime>
#include <QDir>
#include <QGuiApplication>
#include <QVideoFrame>

using namespace PhoneCamera;

namespace {

constexpr auto kKeyDenied = "ui.error.camera_denied";
constexpr size_t kKept = 12;                // pictures waiting for their exposure

// Written by hand: 2304 numbers five times a second.
QString json(const MeterFlow::Reading &reading)
{
    QByteArray text;
    text.reserve(qsizetype(reading.cells.size()) * 7 + 64);
    text += "{\"columns\":" + QByteArray::number(CameraDevice::Columns) + ",\"exposure\":"
        + QByteArray::number(reading.light, 'f', 4) + ",\"cells\":[";
    for (size_t i = 0; i < reading.cells.size(); ++i) {
        if (i > 0) {
            text += ',';
        }
        text += QByteArray::number(reading.cells[i], 'f', 2);
    }
    text += "]}";

    return QString::fromLatin1(text);
}

constexpr QSize kWaveSize{256, 128};
constexpr int kScopeSize = 256;
constexpr int kDoubleGain = 2;
// Pixels across that the traces count: more only cost.
constexpr int kTraceWidth = 320;

QColor colorOf(const QVariantMap &colors, const char *key, const QColor &fallback)
{
    const QColor color = colors.value(QLatin1String(key)).value<QColor>();

    return color.isValid() ? color : fallback;
}

Traces::WaveMode waveMode(const QString &name)
{
    if (name == QLatin1String("parade")) {
        return Traces::WaveMode::Parade;
    }
    if (name == QLatin1String("red")) {
        return Traces::WaveMode::Red;
    }
    if (name == QLatin1String("green")) {
        return Traces::WaveMode::Green;
    }
    if (name == QLatin1String("blue")) {
        return Traces::WaveMode::Blue;
    }

    return Traces::WaveMode::Luma;
}

} // namespace

FixedCamera::FixedCamera(QObject *parent)
    : QObject(parent)
    , m_flow([this](double light) { return m_device->fix(light); })
{
    // The system takes the camera from an app out of sight; it starts again when the app is back.
    // A signal only asks where the app is now: Qt's come late and out of order (camera_hold.h).
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, [this] { hold(); });
}

FixedCamera::~FixedCamera() = default;

bool FixedCamera::available() const
{
    return CameraDevice::available();
}

bool FixedCamera::locked() const
{
    return m_locked;
}

bool FixedCamera::measuring() const
{
    return m_measuring;
}

void FixedCamera::setMeasuring(bool measuring)
{
    if (m_measuring == measuring) {
        return;
    }
    m_measuring = measuring;
    m_flow.resume();
    wantGrids();
    Q_EMIT measuringChanged();
}

// Finding the exposure needs them, and whoever measures.
void FixedCamera::wantGrids()
{
    if (m_device) {
        m_device->grid(m_measuring || m_flow.finding() ? CameraDevice::Grid::Each : CameraDevice::Grid::None);
    }
}

QString FixedCamera::error() const
{
    return m_error;
}

QVideoSink *FixedCamera::videoSink() const
{
    return m_sink;
}

void FixedCamera::setVideoSink(QVideoSink *sink)
{
    m_sink = sink;
}

void FixedCamera::open()
{
    if (!available() || m_wanted) {
        return;
    }
    m_wanted = true;
    m_error.clear();
    Q_EMIT errorChanged();

    PhoneCamera::ask(this, QCameraPermission{}, [this](bool granted) {
        m_granted = granted;
        // Back before the answer came: no camera.
        if (!m_wanted || m_device) {
            return;
        }
        if (!granted) {
            fail(kKeyDenied);
            return;
        }
        hold();
    });
}

void FixedCamera::close()
{
    m_wanted = false;
    stop();
    // The page is kept: opened again, it must not show the last picture of before.
    if (m_sink) {
        m_sink->setVideoFrame(QVideoFrame());
    }
}

void FixedCamera::hold()
{
    const auto wish = m_wanted && m_granted ? CameraHold::Wish::Camera : CameraHold::Wish::None;
    const auto device = m_device ? CameraHold::Device::Open : CameraHold::Device::Closed;
    switch (CameraHold::next(CameraApp::place(), wish, device)) {
    case CameraHold::Act::Start:
        start();
        return;
    case CameraHold::Act::Stop:
        stop();
        return;
    case CameraHold::Act::None:
        return;
    }
}

void FixedCamera::start()
{
    const int run = ++m_run;
    // From the system's threads to this one; what an earlier run still sends is dropped. A backlog
    // drops what would pile up while Qt's event loop stands still.
    const auto post = [this, run](CameraHold::Backlog *backlog, auto work) {
        if (backlog && !backlog->enter()) {
            return;
        }
        QMetaObject::invokeMethod(this, [this, run, backlog, work = std::move(work)]() mutable {
            if (backlog) {
                backlog->leave();
            }
            if (run == m_run) {
                work();
            }
        }, Qt::QueuedConnection);
    };

    m_seen = false;
    m_device = std::make_unique<CameraDevice>();
    const char *key = m_device->open(
        Screen::rows(),
        [this, post](qint64 time, CameraDevice::Picture picture) {
            post(&m_pictureBacklog, [this, time, picture = std::move(picture)]() mutable { onPicture(time, std::move(picture)); });
        },
        [this, post](qint64 time, MeterFlow::Exposure exposure) {
            post(&m_exposureBacklog, [this, time, exposure] { onExposure(time, exposure); });
        },
        [this, post] { post(nullptr, [this] { lose(); }); });
    if (key) {
        fail(key);
        return;
    }
    m_error.clear();
    Q_EMIT errorChanged();
    CameraApp::keep(CameraApp::Display::StaysOn);
    relock();
}

void FixedCamera::stop()
{
    if (!m_device) {
        return;
    }
    ++m_run;
    m_device.reset();
    m_cells.clear();
    m_exposures.clear();
    m_last = QVideoFrame();
    m_flow.stop();
    setLocked(false);
    CameraApp::keep(CameraApp::Display::GoesDark);
}

void FixedCamera::fail(const char *key)
{
    stop();
    m_device.reset();
    // open() works again: the person may have allowed the camera meanwhile.
    m_wanted = false;
    m_error = QLatin1String(key);
    Q_EMIT errorChanged();
}

// Another app took the camera, which Android may say before it says that this one is out of sight:
// it starts again when the app is back. Asleep Android takes it too and says so only on waking: a
// camera that ran starts once more at once if the app is in front.
void FixedCamera::lose()
{
    const bool ran = m_seen;
    stop();
    if (ran) {
        hold();
    }
    if (m_device) {
        return;
    }
    m_error = QLatin1String(CameraDevice::KeyFailed);
    Q_EMIT errorChanged();
}

void FixedCamera::setLocked(bool locked)
{
    if (m_locked == locked) {
        return;
    }
    m_locked = locked;
    Q_EMIT lockedChanged();
}

void FixedCamera::relock()
{
    // Lost and not back: the person asks for it again.
    if (!m_device) {
        m_wanted = false;
        open();
        return;
    }
    setLocked(false);
    m_device->automatic();
    m_flow.begin();
    wantGrids();
}

void FixedCamera::setExposure(double stops)
{
    m_flow.shift(stops);
    wantGrids();
}

QString FixedCamera::takePicture()
{
    const QImage picture = CameraPicture::sample(m_last, m_last.width());
    if (picture.isNull()) {
        return {};
    }
    QDir().mkpath(outboxFolder());
    const QString name = QStringLiteral("wall-%1.jpg").arg(QDateTime::currentMSecsSinceEpoch());

    return picture.save(outboxFolder() + QLatin1Char('/') + name, "JPG", 90) ? name : QString();
}

void FixedCamera::onPicture(qint64 time, CameraDevice::Picture picture)
{
    m_seen = true;
    m_last = picture.frame;
    drawTraces(picture.frame);
    if (m_sink) {
        m_sink->setVideoFrame(picture.frame);
    }
    if (picture.cells.empty()) {
        return;
    }
    m_cells.insert_or_assign(time, std::move(picture.cells));
    join(time);
}

void FixedCamera::onExposure(qint64 time, MeterFlow::Exposure exposure)
{
    m_exposures.insert_or_assign(time, exposure);
    join(time);
}

void FixedCamera::join(qint64 time)
{
    while (m_cells.size() > kKept) {
        m_cells.erase(m_cells.begin());
    }
    while (m_exposures.size() > kKept) {
        m_exposures.erase(m_exposures.begin());
    }
    const auto picture = m_cells.find(time);
    const auto exposure = m_exposures.find(time);
    if (picture == m_cells.end() || exposure == m_exposures.end()) {
        return;
    }
    const std::vector<double> cells = std::move(picture->second);
    const MeterFlow::Exposure e = exposure->second;
    m_cells.erase(picture);
    m_exposures.erase(exposure);
    tell(m_flow.take(cells, e, QDateTime::currentMSecsSinceEpoch()));
    wantGrids();
}

void FixedCamera::tell(const MeterFlow::Act &act)
{
    switch (act.kind) {
    case MeterFlow::Act::Kind::None:
        return;
    case MeterFlow::Act::Kind::Checked:
        Q_EMIT response(json(act.full), json(act.half));
        setLocked(true);
        return;
    case MeterFlow::Act::Kind::Frame:
        Q_EMIT frame(json(act.full));
        return;
    case MeterFlow::Act::Kind::Disobeyed:
        fail(CameraDevice::KeyFixed);
    }
}

int FixedCamera::traceNumber() const
{
    return m_traceNumber;
}

void FixedCamera::setTraces(const QVariantMap &settings)
{
    m_traces = settings;
}

// The settings are read here, on the Qt thread; the drawing runs on the worker (a picture that comes
// meanwhile gets no traces), the count goes up when it is done.
void FixedCamera::drawTraces(const QVideoFrame &frame)
{
    const QString wave = m_traces.value(QStringLiteral("wave")).toString();
    const bool scope = m_traces.value(QStringLiteral("scope")).toBool();
    if (wave.isEmpty() && !scope) {
        return;
    }
    const QVariantMap map = m_traces.value(QStringLiteral("colors")).toMap();
    const Traces::TraceColors colors{colorOf(map, "luma", Qt::white), colorOf(map, "red", Qt::red),
        colorOf(map, "green", Qt::green), colorOf(map, "blue", Qt::blue)};
    const Traces::WaveMode mode = waveMode(wave);
    const int turn = m_traces.value(QStringLiteral("turn")).toInt();
    const int gain = m_traces.value(QStringLiteral("gain")).toInt() >= kDoubleGain ? kDoubleGain : 1;
    const auto bright = m_traces.value(QStringLiteral("bright")).toBool() ? Traces::Bright::Double : Traces::Bright::Normal;

    const auto work = [=] {
        const QImage picture = CameraPicture::sample(frame, kTraceWidth);
        // The waveform runs left to right as the person sees the picture: turned like it (upright: 90).
        if (!wave.isEmpty()) {
            const QImage seen = turn == 0 ? picture : picture.transformed(QTransform().rotate(turn));
            TraceStore::instance().put(TraceStore::Kind::Wave, Traces::waveform(seen, mode, colors, kWaveSize));
        }
        if (scope) {
            TraceStore::instance().put(TraceStore::Kind::Scope, Traces::vectorscope(picture, colors, kScopeSize, gain, bright));
        }
    };
    m_traceWorker.submit(work, [this] {
        ++m_traceNumber;
        Q_EMIT tracesChanged();
    });
}
