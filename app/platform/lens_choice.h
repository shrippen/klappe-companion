#pragma once

#include <string>
#include <vector>

// Which of the phone's back cameras shows what a lens of a focal length shows on a film camera's
// format, and at which zoom (E-30: every lens of the phone, on any phone). Only the sums, no
// device: `FinderDevice` reads the cameras from the system and opens the one chosen.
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
    // How much of the view asked for the phone shows, along an edge: under 1 when too wide, and the
    // picture is shown that much smaller.
    double share = 1;
};

// How the picture stands before the person.
enum class Held { Lying, Upright };

// The camera and zoom for `focalMm` on `format`. Among the cameras whose range holds the zoom,
// the one that crops least (its zoom nearest its own minimum); the first on a tie, so a logical
// camera listed first wins over a lone lens of the same view.
Choice choose(const std::vector<Camera> &cameras, Format format, double focalMm);

// The focal length on `format` that a camera at `zoom` shows: the way back for a pinch.
double focalAt(const Camera &camera, Format format, double zoom);

// The shortest focal length on `format` that one of the cameras shows whole; 0 without one.
double widest(const std::vector<Camera> &cameras, Format format);

// How much of the film's long side the long side of the phone's picture stands for, in mm, so that
// the frame lines drawn in the picture hold what the film camera records in them. `frameRatio` is
// width to height, 0 without a frame: then the whole picture stands for the film's width.
// `pictureRatio` is the phone's picture, long to short side.
//
//   Super 35 (24.89 wide), 2.39 : 1     phone on its side:  frame as wide as the picture ─► 24.89
//                                       phone upright:      frame as wide as its short side,
//                                                           3/4 of the long one          ─► 33.19
// A frame higher than wide is a film camera on its side, however the phone is held.
double span(Format format, double frameRatio, Held held, double pictureRatio);

// The focal length as the maker measured it for this lens: `focalPx` on a sensor `arrayPx` wide.
// The one it is sold with is rounded (Pixel 4: 4.38 mm, measured 4.51). Too far off, or not told
// (0), `nominalMm` holds.
double measuredFocal(double nominalMm, double sensorWidthMm, double arrayPx, double focalPx);

} // namespace LensChoice
