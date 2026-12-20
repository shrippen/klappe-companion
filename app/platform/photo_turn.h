#pragma once

#include <QString>
#include <optional>
#include <utility>

// Whose photo is on its way, and when the photo camera may stop: the camera sends a photo without a
// name, so only one is asked for at a time, and a page left right after the shutter must not lose
// its own.
//
//   asked ─► close (waits) ─► came ─► { the photo, Camera::Stop }
//
// Only the order, no device: `Capture` does what the answers say.
class PhotoTurn
{
public:
    enum class Camera { Stay, Stop };

    struct Photo {
        int request = -1;
        QString owner;
        // Its file in the outbox.
        QString file;
    };

    void open() { m_wanted = true; }
    Camera close()
    {
        m_wanted = false;
        return settle();
    }
    // A page wants the camera.
    bool wanted() const { return m_wanted; }

    // Only while none is waiting().
    void asked(Photo photo) { m_photo = std::move(photo); }
    bool waiting() const { return m_photo.has_value(); }

    struct Came {
        Photo photo;
        Camera camera;
    };
    // It is here. Only while waiting().
    Came came()
    {
        Photo photo = std::move(*std::exchange(m_photo, std::nullopt));
        return {std::move(photo), settle()};
    }

    // The camera is gone, and with it what it had not sent.
    std::optional<Photo> lost() { return std::exchange(m_photo, std::nullopt); }

private:
    Camera settle() const { return m_wanted || waiting() ? Camera::Stay : Camera::Stop; }

    bool m_wanted = false;
    std::optional<Photo> m_photo;
};
