#include "photo_camera.h"

#ifdef Q_OS_ANDROID

#include "android_camera.h"
#include "camera_picture.h"
#include "camera_stream.h"

namespace {

// When the camera offers no 4:3 size of its own.
constexpr QSize kFallbackSize{640, 480};
// A kept photo is at most 2048 pixels long (PHOTO_LONG_SIDE, crates/services/src/vfx/photo.rs);
// more would only cost memory.
constexpr int kPhotoRows = 1536;

QSize sizeOf(const ACameraMetadata *facts, int32_t format, int rows)
{
    const QSize size = CameraPicture::sizeFor(AndroidCamera::sizes(facts, format), rows);
    return size.isValid() ? size : kFallbackSize;
}

} // namespace

class PhotoCamera::System
{
public:
    bool open(int rows, Events events)
    {
        if (!find(rows)) {
            return false;
        }

        CameraStream::Events own;
        own.picture = [turn = QtVideo::Rotation(m_turn), show = std::move(events.picture)](qint64, QVideoFrame picture) {
            picture.setRotation(turn);
            show(std::move(picture));
        };
        own.result = [](const ACameraMetadata *) {};
        own.photo = std::move(events.photo);
        own.lost = std::move(events.lost);

        m_stream.open(m_id.constData(), {m_picture, m_photo}, std::move(own), [](ACaptureRequest *) {});
        return true;
    }

    void shoot(int turn) { m_stream.shoot(turn); }

private:
    // The system's first back camera: its main one.
    bool find(int rows)
    {
        m_id.clear();
        m_stream.look([this, rows](const char *id, const ACameraMetadata *facts) {
            if (!AndroidCamera::has(facts, ACAMERA_LENS_FACING, ACAMERA_LENS_FACING_BACK)) {
                return CameraStream::Search::GoOn;
            }
            ACameraMetadata_const_entry turn{};
            m_id = id;
            m_picture = sizeOf(facts, AIMAGE_FORMAT_YUV_420_888, rows);
            m_photo = sizeOf(facts, AIMAGE_FORMAT_JPEG, kPhotoRows);
            m_turn = AndroidCamera::entry(facts, ACAMERA_SENSOR_ORIENTATION, &turn) ? turn.data.i32[0] : 0;
            return CameraStream::Search::Found;
        });
        return !m_id.isEmpty();
    }

    QByteArray m_id;
    QSize m_picture;
    QSize m_photo;
    int m_turn = 0;
    // Last: nothing more comes from it before the rest goes.
    CameraStream m_stream;
};

bool PhotoCamera::available()
{
    return true;
}

bool PhotoCamera::open(int rows, Events events)
{
    return m_system->open(rows, std::move(events));
}

void PhotoCamera::shoot(int turn)
{
    m_system->shoot(turn);
}

#else

// The desktop picks a file instead.
class PhotoCamera::System
{
};

bool PhotoCamera::available()
{
    return false;
}

bool PhotoCamera::open(int, Events)
{
    return false;
}

void PhotoCamera::shoot(int) { }

#endif

PhotoCamera::PhotoCamera()
    : m_system(std::make_unique<System>())
{
}

PhotoCamera::~PhotoCamera() = default;
