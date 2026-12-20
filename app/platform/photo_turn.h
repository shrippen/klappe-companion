#pragma once

#include <QString>
#include <deque>
#include <utility>
#include <vector>

// Which photo is whose, and when the photo camera may stop: the camera sends the photos asked for
// in their order and without a name, and a page left right after the shutter must not lose its own.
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

    void asked(Photo photo) { m_waiting.push_back(std::move(photo)); }
    bool waiting() const { return !m_waiting.empty(); }

    struct Came {
        Photo photo;
        Camera camera;
    };
    // The oldest one asked for is here. Only while waiting().
    Came came()
    {
        Photo photo = std::move(m_waiting.front());
        m_waiting.pop_front();
        return {std::move(photo), settle()};
    }

    // The camera is gone, and with it what it had not sent.
    std::vector<Photo> lost()
    {
        const std::deque<Photo> gone = std::exchange(m_waiting, {});
        return {gone.begin(), gone.end()};
    }

private:
    Camera settle() const { return m_wanted || waiting() ? Camera::Stay : Camera::Stop; }

    bool m_wanted = false;
    std::deque<Photo> m_waiting;
};
