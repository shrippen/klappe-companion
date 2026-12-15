#include "finder.h"

#include "camera_device.h"
#include "paths.h"
#include "permission.h"
#include "still_bands.h"

#include <QDateTime>
#include <QDir>
#include <QGuiApplication>
#include <QScreen>

namespace {

constexpr auto kKeyDenied = "ui.error.camera_denied";
constexpr auto kKeyNone = "ui.error.camera_failed";
// Super 35 until the page sets the project's format (FORMAT.md, `unterwegs/sucher/`).
constexpr LensChoice::Format kSuper35{24.89, 18.66};
constexpr int kJpegQuality = 90;
constexpr int kFullTurn = 360;

// How far the screen is turned from the way the device holds it upright, in degrees.
int screenTurn()
{
    const QScreen *screen = QGuiApplication::primaryScreen();
    if (!screen) {
        return 0;
    }
    return screen->angleBetween(screen->nativeOrientation(), screen->orientation());
}

} // namespace

Finder::Finder(QObject *parent)
    : QObject(parent)
    , m_format(kSuper35)
{
    // The system takes the camera from an app out of sight (camera_hold.h).
    connect(qGuiApp, &QGuiApplication::applicationStateChanged, this, [this] { hold(); });
}

Finder::~Finder() = default;

bool Finder::available() const
{
    return !FinderDevice::make()->cameras().empty();
}

double Finder::focal() const
{
    return m_focal;
}

int Finder::reach() const
{
    return m_reach;
}

bool Finder::ready() const
{
    return m_ready;
}

QString Finder::error() const
{
    return m_error;
}

QVideoSink *Finder::videoSink() const
{
    return m_sink;
}

void Finder::setVideoSink(QVideoSink *sink)
{
    m_sink = sink;
}

void Finder::open()
{
    if (m_wish) {
        return;
    }
    m_wish = true;
    m_error.clear();
    Q_EMIT errorChanged();

    ::ask(this, QCameraPermission{}, [this](bool granted) {
        m_granted = granted;
        if (!m_wish || m_running) {
            return;
        }
        if (!granted) {
            fail(kKeyDenied);
            return;
        }
        hold();
    });
}

void Finder::close()
{
    m_wish = false;
    stop();
}

void Finder::setFormat(double widthMm, double heightMm)
{
    if (widthMm <= 0 || heightMm <= 0) {
        return;
    }
    m_format = {widthMm, heightMm};
    aim();
}

void Finder::setFocal(double mm)
{
    if (mm <= 0) {
        return;
    }
    m_wanted = mm;
    aim();
}

void Finder::hold()
{
    const auto wish = m_wish && m_granted ? CameraHold::Wish::Camera : CameraHold::Wish::None;
    const auto device = m_running ? CameraHold::Device::Open : CameraHold::Device::Closed;
    switch (CameraHold::next(CameraHold::place(CameraDevice::importance()), wish, device)) {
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

void Finder::start()
{
    m_device = FinderDevice::make();
    m_cameras = m_device->cameras();
    if (m_cameras.empty()) {
        fail(kKeyNone);
        return;
    }
    m_running = true;
    m_open.clear();
    CameraDevice::keepScreenOn(true);

    // At first the main lens as it is: the focal length it shows on the format.
    if (m_wanted <= 0) {
        m_wanted = LensChoice::focalAt(m_cameras.front(), m_format, 1);
    }
    aim();
}

void Finder::stop()
{
    if (!m_running) {
        return;
    }
    ++m_run;
    m_running = false;
    m_device.reset();
    m_open.clear();
    if (m_ready) {
        m_ready = false;
        Q_EMIT readyChanged();
    }
    CameraDevice::keepScreenOn(false);
}

void Finder::fail(const char *key)
{
    stop();
    m_device.reset();
    // open() works again: the person may have allowed the camera meanwhile.
    m_wish = false;
    m_error = QLatin1String(key);
    Q_EMIT errorChanged();
}

// Another app took the camera: it starts again when the app is back in front.
void Finder::lose()
{
    stop();
    hold();
}

// The camera and zoom for the focal length asked for; another camera is opened when needed.
void Finder::aim()
{
    if (!m_running) {
        return;
    }
    const LensChoice::Choice choice = LensChoice::choose(m_cameras, m_format, m_wanted);
    if (choice.id != m_open) {
        const int run = ++m_run;
        const char *key = m_device->open(
            choice.id,
            [this, run](QVideoFrame frame) {
                if (!m_backlog.enter()) {
                    return;
                }
                QMetaObject::invokeMethod(this, [this, run, frame = std::move(frame)]() mutable {
                    m_backlog.leave();
                    if (run == m_run) {
                        show(std::move(frame));
                    }
                }, Qt::QueuedConnection);
            },
            [this, run] { QMetaObject::invokeMethod(this, [this, run] { if (run == m_run) { lose(); } }, Qt::QueuedConnection); });
        if (key) {
            fail(key);
            return;
        }
        m_open = choice.id;
    }
    m_device->zoom(choice.zoom);

    const LensChoice::Camera *open = camera(choice.id);
    m_focal = choice.reach == LensChoice::Choice::Reach::Within || !open
        ? m_wanted
        : LensChoice::focalAt(*open, m_format, choice.zoom);
    m_reach = Reach(choice.reach);
    Q_EMIT focalChanged();
}

// The picture turned as the screen stands, so it is upright however the phone is held.
void Finder::show(QVideoFrame frame)
{
    if (!m_ready) {
        m_ready = true;
        Q_EMIT readyChanged();
    }
    if (!m_sink) {
        return;
    }
    const int turn = (int(frame.rotation()) - screenTurn() + kFullTurn) % kFullTurn;
    frame.setRotation(QtVideo::Rotation(turn));
    m_sink->setVideoFrame(frame);
}

const LensChoice::Camera *Finder::camera(const std::string &id) const
{
    for (const LensChoice::Camera &camera : m_cameras) {
        if (camera.id == id) {
            return &camera;
        }
    }
    return nullptr;
}

QString Finder::keep(const QImage &picture, const QRectF &crop, const QString &top, const QString &bottom,
                     const QVariantMap &look)
{
    if (picture.isNull()) {
        return {};
    }
    const StillBands::Look colors{look.value(QStringLiteral("family")).toString(),
                                  look.value(QStringLiteral("ink")).value<QColor>(),
                                  look.value(QStringLiteral("ground")).value<QColor>()};
    const QRectF whole(QPointF(0, 0), QSizeF(picture.size()));
    const QRect cut = QRectF(crop.x() * whole.width(), crop.y() * whole.height(), crop.width() * whole.width(),
                             crop.height() * whole.height())
                          .toAlignedRect()
                          .intersected(picture.rect());
    const QImage still = StillBands::draw(cut.isEmpty() ? picture : picture.copy(cut), top, bottom, colors);

    QDir().mkpath(outboxFolder());
    const QString name = QStringLiteral("still-%1.jpg").arg(QDateTime::currentMSecsSinceEpoch());

    return still.save(outboxFolder() + QLatin1Char('/') + name, "JPG", kJpegQuality) ? name : QString();
}
