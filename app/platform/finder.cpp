#include "finder.h"

#include "camera_app.h"
#include "paths.h"
#include "screen.h"

#include <algorithm>

using namespace PhoneCamera;

namespace {

constexpr auto kKeyDenied = "ui.error.camera_denied";
constexpr auto kKeyFailed = "ui.error.camera_failed";
// Super 35 until the page sets the project's format (FORMAT.md, `unterwegs/sucher/`).
constexpr LensChoice::Format kSuper35{24.89, 18.66};

} // namespace

Finder::Finder(QObject *parent)
    : QObject(parent)
    , m_format(kSuper35)
    , m_flow({[this] { return openCamera(); }, [this] { closeCamera(); }, [this](CameraFlow::Fault fault) { tell(fault); }})
{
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
    return m_device ? m_device->exposureReach() : 0;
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
    m_flow.want();
}

void Finder::close()
{
    m_flow.drop();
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
    if (!m_device) {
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

bool Finder::openCamera()
{
    m_device = FinderDevice::make();
    m_cameras = m_device->cameras();
    if (m_cameras.empty()) {
        return false;
    }
    for (LensChoice::Camera &camera : m_cameras) {
        camera.focalMm *= m_scale;
    }
    m_open.clear();
    CameraApp::keep(CameraApp::Display::StaysOn);

    // At first the main lens as it is: the focal length it shows on the format.
    if (m_wanted <= 0) {
        m_wanted = LensChoice::focalAt(m_cameras.front(), filmed(), 1);
    }
    return point();
}

void Finder::closeCamera()
{
    m_device.reset();
    m_open.clear();
    if (m_ready) {
        m_ready = false;
        Q_EMIT readyChanged();
    }
    CameraApp::keep(CameraApp::Display::GoesDark);
}

void Finder::tell(CameraFlow::Fault fault)
{
    m_error = fault == CameraFlow::Fault::None ? QString()
        : QLatin1String(fault == CameraFlow::Fault::Denied ? kKeyDenied : kKeyFailed);
    Q_EMIT errorChanged();
}

void Finder::aim()
{
    if (m_device && !point()) {
        m_flow.fail(CameraFlow::Fault::Missing);
    }
}

// The camera and zoom for the focal length asked for; another camera is opened when needed. False
// if it does not open.
bool Finder::point()
{
    const LensChoice::Choice choice = LensChoice::choose(m_cameras, filmed(), m_wanted);
    if (choice.id != m_open) {
        m_flow.swap();
        const bool opened = m_device->open(
            choice.id, m_flow.hear(CameraFlow::What::Picture, [this](QVideoFrame frame) { show(std::move(frame)); }), m_flow.lost());
        if (!opened) {
            return false;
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
    return true;
}

// The picture turned as the screen stands, so it is upright however the phone is held.
void Finder::show(QVideoFrame frame)
{
    frame.setRotation(QtVideo::Rotation(Screen::upright(int(frame.rotation()))));
    const std::string before = m_open;
    learn(frame);
    if (before != m_open) {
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
