#include "lens_choice.h"

#include <algorithm>
#include <cmath>
#include <limits>

namespace LensChoice {

namespace {

// A measured focal length further from the nominal one than this is a wrong entry.
constexpr double kMeasuredOff = 0.15;

// How much of the world a picture shows across: its width over the focal length.
double view(double widthMm, double focalMm)
{
    return widthMm / focalMm;
}

// The zoom `camera` needs to show the view of `focalMm` on `format`.
double zoomFor(const Camera &camera, Format format, double focalMm)
{
    return view(camera.sensorWidthMm, camera.focalMm) / view(format.widthMm, focalMm);
}

// The camera that comes nearest when none holds the zoom: the widest for a view too wide, the
// longest reach for one too long.
Choice nearest(const std::vector<Camera> &cameras, Format format, double focalMm)
{
    const auto widest = [](const Camera &a, const Camera &b) {
        return view(a.sensorWidthMm, a.focalMm) / a.zoomMin < view(b.sensorWidthMm, b.focalMm) / b.zoomMin;
    };
    const auto longest = [](const Camera &a, const Camera &b) {
        return view(a.sensorWidthMm, a.focalMm) / a.zoomMax > view(b.sensorWidthMm, b.focalMm) / b.zoomMax;
    };
    const Camera &wide = *std::max_element(cameras.begin(), cameras.end(), widest);
    if (zoomFor(wide, format, focalMm) < wide.zoomMin) {
        return {wide.id, wide.zoomMin, Choice::Reach::TooWide, zoomFor(wide, format, focalMm) / wide.zoomMin};
    }
    const Camera &reach = *std::max_element(cameras.begin(), cameras.end(), longest);

    return {reach.id, reach.zoomMax, Choice::Reach::TooLong};
}

} // namespace

Choice choose(const std::vector<Camera> &cameras, Format format, double focalMm)
{
    if (cameras.empty()) {
        return {};
    }
    if (format.widthMm <= 0 || focalMm <= 0) {
        return {cameras.front().id, 1, Choice::Reach::Within};
    }

    // The least crop: the zoom nearest the camera's own minimum.
    const Camera *best = nullptr;
    double bestCrop = std::numeric_limits<double>::max();
    for (const Camera &camera : cameras) {
        const double zoom = zoomFor(camera, format, focalMm);
        if (zoom < camera.zoomMin || zoom > camera.zoomMax) {
            continue;
        }
        const double crop = zoom / camera.zoomMin;
        if (crop < bestCrop) {
            best = &camera;
            bestCrop = crop;
        }
    }
    if (best == nullptr) {
        return nearest(cameras, format, focalMm);
    }

    return {best->id, zoomFor(*best, format, focalMm), Choice::Reach::Within};
}

double focalAt(const Camera &camera, Format format, double zoom)
{
    return format.widthMm * zoom / view(camera.sensorWidthMm, camera.focalMm);
}

double widest(const std::vector<Camera> &cameras, Format format)
{
    double best = 0;
    for (const Camera &camera : cameras) {
        const double mm = focalAt(camera, format, camera.zoomMin);
        best = best == 0 ? mm : std::min(best, mm);
    }
    return best;
}

double span(Format format, double frameRatio, Held held, double pictureRatio)
{
    if (frameRatio <= 0 || pictureRatio <= 0) {
        return format.widthMm;
    }

    const bool wide = frameRatio >= 1;
    const double ratio = wide ? frameRatio : 1 / frameRatio;
    // The frame's long side on the film, and as a part of the picture's long side.
    const double onFilm = std::min(format.widthMm, format.heightMm * ratio);
    const bool along = wide == (held == Held::Lying);
    const double inPicture = along ? std::min(1.0, ratio / pictureRatio) : 1 / pictureRatio;

    return onFilm / inPicture;
}

double measuredFocal(double nominalMm, double sensorWidthMm, double arrayPx, double focalPx)
{
    if (arrayPx <= 0 || focalPx <= 0) {
        return nominalMm;
    }
    const double measured = focalPx * sensorWidthMm / arrayPx;

    return std::abs(measured / nominalMm - 1) <= kMeasuredOff ? measured : nominalMm;
}

} // namespace LensChoice
