#include "trace_provider.h"

#include <QMutexLocker>

TraceStore &TraceStore::instance()
{
    static TraceStore store;

    return store;
}

void TraceStore::put(Kind kind, const QImage &image)
{
    QMutexLocker locker(&m_lock);
    (kind == Kind::Wave ? m_wave : m_scope) = image;
}

QImage TraceStore::get(Kind kind)
{
    QMutexLocker locker(&m_lock);

    return kind == Kind::Wave ? m_wave : m_scope;
}

TraceProvider::TraceProvider()
    : QQuickImageProvider(QQuickImageProvider::Image)
{
}

QImage TraceProvider::requestImage(const QString &id, QSize *size, const QSize &)
{
    const auto kind = id.startsWith(QLatin1String("scope/")) ? TraceStore::Kind::Scope : TraceStore::Kind::Wave;
    QImage image = TraceStore::instance().get(kind);
    if (image.isNull()) {
        image = QImage(1, 1, QImage::Format_ARGB32_Premultiplied);
        image.fill(Qt::transparent);
    }
    if (size) {
        *size = image.size();
    }

    return image;
}
