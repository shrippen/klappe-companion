#include "lens_choice.h"

#include <algorithm>
#include <limits>

namespace LensChoice {

namespace {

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
        return {wide.id, wide.zoomMin, Choice::Reach::TooWide};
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

} // namespace LensChoice
