#pragma once

#include <utility>

// Who has the capture session: Qt gives camera and microphone the same one, and stopping the
// camera ends whatever it records. So the camera goes first, then the note begins; and the camera
// goes only once the photo just taken is there.
//
//   photoAsked ─► close ─► noteAsked (waits) ─► photoKept ─► { stopCamera, beginNote }
//                                           └─► photoLost ─► { stopCamera }
//
// Only the order, no device: `Capture` does what the answers say.
class CameraTurn
{
public:
    struct Act {
        bool stopCamera = false;
        bool beginNote = false;
    };

    // The camera is wanted again: an earlier close does not count any more.
    void wanted() { m_closing = false; }
    void started() { m_running = true; }

    void photoAsked() { m_photo = true; }
    Act photoKept()
    {
        m_photo = false;
        return settle();
    }
    // It will not come any more. The failure is told, which ends the waiting note as well.
    Act photoLost()
    {
        m_photo = false;
        m_note = false;
        return settle();
    }

    Act close()
    {
        m_closing = true;
        return settle();
    }

    // Whether a note may begin now; else it waits for the camera.
    bool noteAsked()
    {
        m_note = m_closing;
        return !m_note;
    }
    void noteDropped() { m_note = false; }
    bool noteWaits() const { return m_note; }

private:
    Act settle()
    {
        if (m_photo || !m_closing) {
            return {};
        }
        m_closing = false;
        // Once only: a second close must not end a note that runs by now.
        return {std::exchange(m_running, false), std::exchange(m_note, false)};
    }

    bool m_running = false;
    bool m_photo = false;
    bool m_closing = false;
    bool m_note = false;
};
