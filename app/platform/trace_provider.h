#pragma once

#include <QImage>
#include <QMutex>
#include <QQuickImageProvider>

// Hands the latest traces to QML as `image://traces/wave/<n>` and `image://traces/scope/<n>`.
// `TraceStore` is the one place both sides meet: FixedCamera puts images in, the provider reads
// them, so neither knows the other. Thread-safe: pictures arrive off the GUI thread.
class TraceStore
{
public:
    enum class Kind { Wave, Scope };

    static TraceStore &instance();
    void put(Kind kind, const QImage &image);
    QImage get(Kind kind);

private:
    QMutex m_lock;
    QImage m_wave;
    QImage m_scope;
};

class TraceProvider : public QQuickImageProvider
{
public:
    TraceProvider();
    // `wave/<n>` or `scope/<n>`; the number only makes QML load the image again.
    QImage requestImage(const QString &id, QSize *size, const QSize &requested) override;
};
