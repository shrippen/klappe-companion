#include "fixed_camera.h"

#include "paths.h"
#include "permission.h"

#include <QDateTime>
#include <QDir>
#include <QVideoFrame>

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

} // namespace

FixedCamera::FixedCamera(QObject *parent)
    : QObject(parent)
    , m_flow([this](double light) { return m_device->fix(light); })
{
    // The system takes the camera from an app out of sight; it starts again when the app is back.
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, [this](Qt::ApplicationState state) {
        if (state == Qt::ApplicationActive && m_wanted && m_granted && !m_device) {
            start();
        }
        if (state == Qt::ApplicationSuspended || state == Qt::ApplicationHidden) {
            stop();
        }
    });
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

    ::ask(this, QCameraPermission{}, [this](bool granted) {
        m_granted = granted;
        // Back before the answer came: no camera.
        if (!m_wanted || m_device) {
            return;
        }
        if (!granted) {
            fail(kKeyDenied);
            return;
        }
        start();
    });
}

void FixedCamera::close()
{
    m_wanted = false;
    stop();
}

void FixedCamera::start()
{
    const int run = ++m_run;
    // From the system's threads to this one; what an earlier run still sends is dropped.
    const auto post = [this, run](auto work) {
        QMetaObject::invokeMethod(this, [this, run, work = std::move(work)]() mutable {
            if (run == m_run) {
                work();
            }
        }, Qt::QueuedConnection);
    };

    m_device = std::make_unique<CameraDevice>();
    const char *key = m_device->open(
        [this, post](qint64 time, CameraDevice::Picture picture) {
            post([this, time, picture = std::move(picture)]() mutable { onPicture(time, std::move(picture)); });
        },
        [this, post](qint64 time, MeterFlow::Exposure exposure) {
            post([this, time, exposure] { onExposure(time, exposure); });
        },
        [this, post] { post([this] { lose(); }); });
    if (key) {
        fail(key);
        return;
    }
    m_error.clear();
    Q_EMIT errorChanged();
    CameraDevice::keepScreenOn(true);
    relock();
}

void FixedCamera::stop()
{
    if (!m_device) {
        return;
    }
    ++m_run;
    m_device.reset();
    m_pictures.clear();
    m_exposures.clear();
    m_last = QImage();
    m_flow.stop();
    setLocked(false);
    CameraDevice::keepScreenOn(false);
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
// it starts again when the app is back.
void FixedCamera::lose()
{
    stop();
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
    if (!m_device) {
        return;
    }
    setLocked(false);
    m_device->automatic();
    m_flow.begin();
}

QString FixedCamera::takePicture()
{
    if (m_last.isNull()) {
        return {};
    }
    QDir().mkpath(outboxFolder());
    const QString name = QStringLiteral("wall-%1.jpg").arg(QDateTime::currentMSecsSinceEpoch());

    return m_last.save(outboxFolder() + QLatin1Char('/') + name, "JPG", 90) ? name : QString();
}

void FixedCamera::onPicture(qint64 time, CameraDevice::Picture picture)
{
    m_last = picture.image;
    if (m_sink) {
        m_sink->setVideoFrame(QVideoFrame(picture.image));
    }
    m_pictures.insert_or_assign(time, std::move(picture));
    join(time);
}

void FixedCamera::onExposure(qint64 time, MeterFlow::Exposure exposure)
{
    m_exposures.insert_or_assign(time, exposure);
    join(time);
}

void FixedCamera::join(qint64 time)
{
    while (m_pictures.size() > kKept) {
        m_pictures.erase(m_pictures.begin());
    }
    while (m_exposures.size() > kKept) {
        m_exposures.erase(m_exposures.begin());
    }
    const auto picture = m_pictures.find(time);
    const auto exposure = m_exposures.find(time);
    if (picture == m_pictures.end() || exposure == m_exposures.end()) {
        return;
    }
    const std::vector<double> cells = std::move(picture->second.cells);
    const MeterFlow::Exposure e = exposure->second;
    m_pictures.erase(picture);
    m_exposures.erase(exposure);
    tell(m_flow.take(cells, e, QDateTime::currentMSecsSinceEpoch()));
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
