#pragma once

#include <string>
#include <vector>

// Which of the phone's back cameras shows what a lens of a focal length shows on a film camera's
// format, and at which zoom (E-30: every lens of the phone, on any phone). Only the sums, no
// device: `FinderCamera` reads the cameras from the system and opens the one chosen.
//
// The width of the picture decides: a lens shows sensor width / focal length of the world.
//
//   film camera: Super 35 (24.89 mm wide), 50 mm     phone: main lens 5.64 mm wide, 4.38 mm
//   24.89 / 50 = 0.50                                 5.64 / 4.38 = 1.29 at zoom 1
//   zoom = 1.29 / 0.50 = 2.6 ─► the camera whose zoom range holds 2.6 with the least crop
namespace LensChoice {

// A back camera Android lets the app open. A logical camera (several lenses behind one id) gives
// the values of its zoom 1 and the zoom range across all its lenses; Android picks the lens.
struct Camera {
    std::string id;
    double sensorWidthMm = 0;
    double focalMm = 0;
    double zoomMin = 1;
    double zoomMax = 1;
};

// The film camera's picture area.
struct Format {
    double widthMm = 0;
    double heightMm = 0;
};

struct Choice {
    // Empty when there is no camera.
    std::string id;
    double zoom = 1;
    // The format and focal length show more than the widest lens can, or less than the longest
    // can reach: the phone shows as near as it can.
    enum class Reach { Within, TooWide, TooLong };
    Reach reach = Reach::Within;
};

// The camera and zoom for `focalMm` on `format`. Among the cameras whose range holds the zoom,
// the one that crops least (its zoom nearest its own minimum); the first on a tie, so a logical
// camera listed first wins over a lone lens of the same view.
Choice choose(const std::vector<Camera> &cameras, Format format, double focalMm);

// The focal length on `format` that a camera at `zoom` shows: the way back for a pinch.
double focalAt(const Camera &camera, Format format, double zoom);

} // namespace LensChoice
