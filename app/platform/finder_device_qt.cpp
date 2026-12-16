#include "finder_device.h"

#include <QCamera>
#include <QCameraDevice>
#include <QMediaCaptureSession>
#include <QMediaDevices>
#include <QVideoSink>

namespace {

// Qt does not tell a camera's lens. A phone's main lens shows about what 26 mm show on full frame
// (36 mm wide); a webcam shows a little less, which a person reads as a slightly wider view.
constexpr double kAssumedWidthMm = 36;
constexpr double kAssumedFocalMm = 26;
// Qt tells the zoom range only once a camera runs; this many times is what a phone crops at most.
constexpr double kZoomMax = 8;
// Nor the range of the exposure: what a phone's camera moves at least, in stops.
constexpr double kExposureReach = 2;

class QtFinder final : public FinderDevice
{
public:
    std::vector<LensChoice::Camera> cameras() override
    {
        std::vector<LensChoice::Camera> found;
        for (const QCameraDevice &device : QMediaDevices::videoInputs()) {
            if (device.position() == QCameraDevice::FrontFace) {
                continue;
            }
            found.push_back({device.id().toStdString(), kAssumedWidthMm, kAssumedFocalMm, 1, kZoomMax});
        }
        return found;
    }

    const char *open(const std::string &id, OnFrame frame, OnLost lost) override
    {
        close();
        const QByteArray wanted = QByteArray::fromStdString(id);
        for (const QCameraDevice &device : QMediaDevices::videoInputs()) {
            if (device.id() == wanted) {
                return start(device, std::move(frame), std::move(lost));
            }
        }
        return KeyFailed;
    }

    void zoom(double ratio) override
    {
        if (m_camera) {
            m_camera->zoomTo(float(ratio), -1);
        }
    }

    // Held, whether the stops still move the exposure is up to the camera's driver.
    void expose(double stops, Meter meter) override
    {
        if (!m_camera) {
            return;
        }
        m_camera->setExposureCompensation(float(stops));
        if (m_camera->isExposureModeSupported(QCamera::ExposureManual)) {
            m_camera->setExposureMode(meter == Meter::Held ? QCamera::ExposureManual : QCamera::ExposureAuto);
        }
    }

    // Qt does not tell.
    bool settled() const override { return true; }

    double exposureReach() const override
    {
        return m_camera && m_camera->supportedFeatures().testFlag(QCamera::Feature::ExposureCompensation) ? kExposureReach : 0;
    }

    void close() override
    {
        m_session.reset();
        m_camera.reset();
        m_sink.reset();
    }

private:
    const char *start(const QCameraDevice &device, OnFrame frame, OnLost lost)
    {
        m_camera = std::make_unique<QCamera>(device);
        m_sink = std::make_unique<QVideoSink>();
        m_session = std::make_unique<QMediaCaptureSession>();
        m_session->setCamera(m_camera.get());
        m_session->setVideoSink(m_sink.get());

        QObject::connect(m_sink.get(), &QVideoSink::videoFrameChanged, m_sink.get(),
                         [frame = std::move(frame)](const QVideoFrame &picture) { frame(picture); });
        QObject::connect(m_camera.get(), &QCamera::errorOccurred, m_camera.get(),
                         [lost = std::move(lost)](QCamera::Error error) {
                             if (error != QCamera::NoError) {
                                 lost();
                             }
                         });
        m_camera->start();

        return m_camera->isAvailable() ? nullptr : KeyFailed;
    }

    std::unique_ptr<QCamera> m_camera;
    std::unique_ptr<QVideoSink> m_sink;
    std::unique_ptr<QMediaCaptureSession> m_session;
};

} // namespace

std::unique_ptr<FinderDevice> FinderDevice::make()
{
    return std::make_unique<QtFinder>();
}
