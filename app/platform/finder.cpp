#include "finder.h"

#include "camera_app.h"
#include "paths.h"
#include "permission.h"
#include "screen.h"

#include <QGuiApplication>
#include <algorithm>

using namespace PhoneCamera;

namespace {

constexpr auto kKeyDenied = "ui.error.camera_denied";
constexpr auto kKeyNone = "ui.error.camera_failed";
// Super 35 until the page sets the project's format (FORMAT.md, `unterwegs/sucher/`).
constexpr LensChoice::Format kSuper35{24.89, 18.66};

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

double Finder::wanted() const
{
    return m_wanted;
}

double Finder::share() const
{
    return m_share;
}

double Finder::widest() const
{
    return LensChoice::widest(m_cameras, filmed());
}

int Finder::reach() const
{
    return m_reach;
}

double Finder::exposureReach() const
{
    return m_running && m_device ? m_device->exposureReach() : 0;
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
        hold();     // back so soon that close() did not come: one that failed is tried anew
        return;
    }
    m_wish = true;
    m_error.clear();
    Q_EMIT errorChanged();

    PhoneCamera::ask(this, QCameraPermission{}, [this](bool granted) {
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

void Finder::setFrame(double ratio)
{
    m_frame = std::max(0.0, ratio);
    aim();
}

void Finder::setScale(double scale)
{
    if (scale <= 0 || scale == m_scale) {
        return;
    }
    for (LensChoice::Camera &camera : m_cameras) {
        camera.focalMm *= scale / m_scale;
    }
    m_scale = scale;
    aim();
}

void Finder::setExposure(double stops, Meter meter)
{
    m_stops = stops;
    m_meter = meter;
    expose();
}

// A camera just opened must find its exposure before it may stand still.
void Finder::expose()
{
    if (!m_running || !m_device) {
        return;
    }
    const bool held = m_meter == Held && m_metering.done();
    m_device->expose(m_stops, held ? FinderDevice::Meter::Held : FinderDevice::Meter::Automatic);
}

void Finder::setFocal(double mm)
{
    if (mm <= 0) {
        return;
    }
    m_wanted = mm;
    m_chosen = true;
    aim();
}

void Finder::hold()
{
    const auto wish = m_wish && m_granted ? CameraHold::Wish::Camera : CameraHold::Wish::None;
    const auto device = m_running ? CameraHold::Device::Open : CameraHold::Device::Closed;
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

void Finder::start()
{
    m_device = FinderDevice::make();
    m_cameras = m_device->cameras();
    if (m_cameras.empty()) {
        fail(kKeyNone);
        return;
    }
    for (LensChoice::Camera &camera : m_cameras) {
        camera.focalMm *= m_scale;
    }
    if (!m_error.isEmpty()) {
        m_error.clear();
        Q_EMIT errorChanged();
    }
    m_running = true;
    m_open.clear();
    CameraApp::keep(CameraApp::Display::StaysOn);

    // At first the main lens as it is: the focal length it shows on the format.
    if (m_wanted <= 0) {
        m_wanted = LensChoice::focalAt(m_cameras.front(), filmed(), 1);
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
    CameraApp::keep(CameraApp::Display::GoesDark);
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

void Finder::lose()
{
    const auto sent = m_ready ? CameraHold::Sent::Pictures : CameraHold::Sent::Nothing;
    switch (CameraHold::lost(CameraApp::place(), sent)) {
    case CameraHold::After::Again:
        stop();
        hold();
        return;
    case CameraHold::After::Tell:
        // The page still wants it: once more when the app is back in front.
        stop();
        m_error = QLatin1String(FinderDevice::KeyFailed);
        Q_EMIT errorChanged();
        return;
    case CameraHold::After::Wait:
        stop();
        return;
    }
}

// The camera and zoom for the focal length asked for; another camera is opened when needed.
void Finder::aim()
{
    if (!m_running) {
        return;
    }
    const LensChoice::Choice choice = LensChoice::choose(m_cameras, filmed(), m_wanted);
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
        m_metering = {};
        expose();
    }
    m_device->zoom(choice.zoom);

    const LensChoice::Camera *open = camera(choice.id);
    m_focal = choice.reach != LensChoice::Choice::Reach::TooLong || !open
        ? m_wanted
        : LensChoice::focalAt(*open, filmed(), choice.zoom);
    m_share = choice.share;
    m_reach = Reach(choice.reach);
    Q_EMIT focalChanged();
}

// The picture turned as the screen stands, so it is upright however the phone is held.
void Finder::show(QVideoFrame frame)
{
    frame.setRotation(QtVideo::Rotation(Screen::upright(int(frame.rotation()))));
    const int run = m_run;
    learn(frame);
    if (run != m_run) {
        return;     // its shape chose another camera: this picture is the old one's
    }
    if (m_metering.saw(m_device->settled())) {
        expose();
    }
    // After `learn`: who waits for the first picture asks how far the phone reaches.
    if (!m_ready) {
        m_ready = true;
        Q_EMIT readyChanged();
    }
    if (m_sink) {
        m_sink->setVideoFrame(frame);
    }
}

// How the picture stands and its shape decide what the frame lines hold.
void Finder::learn(const QVideoFrame &frame)
{
    const QSize size = frame.size();
    if (size.isEmpty()) {
        return;
    }
    const bool turned = int(frame.rotation()) % 180 != 0;
    const bool upright = (size.height() > size.width()) != turned;
    const LensChoice::Held held = upright ? LensChoice::Held::Upright : LensChoice::Held::Lying;
    const double ratio = double(std::max(size.width(), size.height())) / std::min(size.width(), size.height());
    if (held == m_held && ratio == m_pictureRatio) {
        return;
    }
    m_held = held;
    m_pictureRatio = ratio;
    if (!m_chosen && !m_cameras.empty()) {
        m_wanted = LensChoice::focalAt(m_cameras.front(), filmed(), 1);
    }
    aim();
}

// The format as the phone's whole picture stands for it.
LensChoice::Format Finder::filmed() const
{
    return {LensChoice::span(m_format, m_frame, m_held, m_pictureRatio), m_format.heightMm};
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
