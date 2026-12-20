#pragma once

#include "camera_device.h"
#include "camera_hold.h"
#include "meter_flow.h"
#include "trace_worker.h"
#include "traces.h"

#include <QImage>
#include <QObject>
#include <QPointer>
#include <QString>
#include <QVariantMap>
#include <QVideoSink>
#include <QtQml/qqmlregistration.h>
#include <map>
#include <memory>

// The back camera as a light meter: exposure, gain and white balance stand still and the tone curve
// is known and undone for the grid, so twice the light is twice the number. Qt Multimedia cannot
// hold them on Android, so this has the system's camera (`CameraDevice`) do it. It knows no module:
// a page gets a coarse grid of each picture and hands it to the bridge.
//
//   CameraDevice ── picture, exposure ─► FixedCamera ─► MeterFlow (finds the exposure, checks it)
//        ▲                                                  │
//        └── exposure asked for ────────────────────────────┤
//                          response(full, half), then       │
//                          frame(json) five times a second ◄┘
//
// The grid comes as the sensor sees it, which is upright when the phone lies on its left side; a page
// in portrait turns its content.
class FixedCamera : public QObject
{
    Q_OBJECT
    QML_ELEMENT
    QML_SINGLETON
    Q_PROPERTY(bool available READ available CONSTANT)
    Q_PROPERTY(bool hasPreview READ available CONSTANT)
    Q_PROPERTY(bool locked READ locked NOTIFY lockedChanged)
    Q_PROPERTY(QVideoSink *videoSink READ videoSink WRITE setVideoSink)
    Q_PROPERTY(QString error READ error NOTIFY errorChanged)
    Q_PROPERTY(bool measuring READ measuring WRITE setMeasuring NOTIFY measuringChanged)
    Q_PROPERTY(int traceNumber READ traceNumber NOTIFY tracesChanged)

public:
    explicit FixedCamera(QObject *parent = nullptr);
    ~FixedCamera() override;

    // A camera this can hold: on a phone.
    bool available() const;
    // The exposure is found and fixed; `frame` comes.
    bool locked() const;
    // The catalogue key of why it does not work, empty while it does.
    QString error() const;
    // Somebody reads `frame`. While nobody does, only the exposure is found.
    bool measuring() const;
    void setMeasuring(bool measuring);
    QVideoSink *videoSink() const;
    void setVideoSink(QVideoSink *sink);

    // Asks for the permission, starts the camera and finds the exposure. Called by the tap that opens
    // the page. The screen stays on until close().
    Q_INVOKABLE void open();
    Q_INVOKABLE void close();
    // Finds the exposure again, for another picture or other light; opens a camera that was lost.
    Q_INVOKABLE void relock();
    // So many stops more or less light than it found by itself.
    Q_INVOKABLE void setExposure(double stops);
    // Writes the last picture as a JPEG into the outbox; its name, empty without a picture.
    Q_INVOKABLE QString takePicture();
    // Which traces to draw for each picture (served as image://traces/wave/<n>, scope/<n>):
    // `wave` "luma"|"parade"|"red"|"green"|"blue"|"" (none), `scope` bool, `gain` 1|2, `bright` bool,
    // `colors` {luma, red, green, blue}, `turn` 0|90|180|270 (how the page turns the picture: the
    // waveform follows it). Only what is asked for is drawn.
    Q_INVOKABLE void setTraces(const QVariantMap &settings);
    // Counts the traces drawn; the image ids carry it so QML loads them again.
    int traceNumber() const;

Q_SIGNALS:
    // JSON {columns, exposure, cells}: `exposure` in ms times ISO, `cells` the means of an even
    // grid, row by row, each Y, Cb, Cr.
    void frame(const QString &json);
    // Two frames of the same picture, the second with less exposure.
    void response(const QString &full, const QString &half);
    void lockedChanged();
    void measuringChanged();
    void errorChanged();
    void tracesChanged();

private:
    void hold();
    void start();
    void stop();
    void fail(const char *key);
    void lose();
    void setLocked(bool locked);
    void onPicture(qint64 time, CameraDevice::Picture picture);
    void onExposure(qint64 time, MeterFlow::Exposure exposure);
    void join(qint64 time);
    void drawTraces(const QVideoFrame &frame);
    void tell(const MeterFlow::Act &act);
    void wantGrids();

    std::unique_ptr<CameraDevice> m_device;
    MeterFlow m_flow;
    QPointer<QVideoSink> m_sink;
    QVideoFrame m_last;
    QString m_error;
    QVariantMap m_traces;
    int m_traceNumber = 0;

    // Counts the starts: what an earlier camera still sends is dropped.
    int m_run = 0;
    bool m_wanted = false;
    bool m_locked = false;
    bool m_measuring = true;
    bool m_granted = false;
    // A picture came since the start.
    bool m_seen = false;
    PhoneCamera::CameraHold::Backlog m_pictureBacklog;
    PhoneCamera::CameraHold::Backlog m_exposureBacklog;
    // A picture and what the sensor did for it come apart, in either order, under one time.
    std::map<qint64, std::vector<double>> m_cells;
    std::map<qint64, MeterFlow::Exposure> m_exposures;
    // Declared last: it goes first and waits for a drawing that still runs.
    TraceWorker m_traceWorker;
};
