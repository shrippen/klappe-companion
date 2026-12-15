#pragma once

#include <QObject>
#include <QThreadPool>
#include <functional>

// Draws the traces of a picture off the Qt thread (on the Pixel 4 they took ~18 % of it, 15.12.2026).
// One at a time: a picture that comes while one is drawn is dropped, the next one is drawn.
//
//   Qt thread: submit(work, done) ──► pool thread: work() ──► Qt thread: done()
//
// Plain Qt without a device, so it is tested (traces_test.cpp). The pool is the worker's own and
// waits for its work when the worker goes, so no work outlives what it draws for.
class TraceWorker : public QObject
{
public:
    TraceWorker()
    {
        m_pool.setMaxThreadCount(1);
    }

    ~TraceWorker() override
    {
        m_pool.waitForDone();
    }

    // Runs `work` on the pool and then `done` on this object's thread; false if one still runs.
    bool submit(std::function<void()> work, std::function<void()> done)
    {
        if (m_busy) {
            return false;
        }
        m_busy = true;
        m_pool.start([this, work = std::move(work), done = std::move(done)] {
            work();
            QMetaObject::invokeMethod(this, [this, done] {
                m_busy = false;
                done();
            }, Qt::QueuedConnection);
        });

        return true;
    }

private:
    QThreadPool m_pool;
    bool m_busy = false;
};
