#pragma once

#include <QImage>
#include <QSize>
#include <QVideoFrame>
#include <vector>

// What the light meter's picture is made of and what is read from it. Plain Qt without a device, so
// it is tested (tests/camera_picture_test.cpp).
//
//   sensor (linear) ─► toneCurve() in the camera ─► YUV frame ─┬─► screen, as it is (the GPU turns it to RGB)
//                                                              ├─► grid(): back to linear light, for measuring
//                                                              └─► sample(): small RGB, for the traces
//
// The camera's chip encodes for the screen, as a linear picture of 8 bits has too few steps in the
// dark and would need a pass of its own. grid() undoes exactly the curve the camera was given.
namespace CameraPicture {

// The curve for camera2: points in, out, in, out ... from 0 to 1.
std::vector<float> toneCurve();
// Light, 0 to 1, of an encoded value, 0 to 1.
double light(double encoded);

// The smallest of `sizes` at least `rows` high, so each pixel of the screen gets one of the
// camera; the largest if none is. Two rows short is enough: Qt rounds the screen's size, so 1080
// rows at 2.75 read 1081. Invalid without sizes.
QSize sizeFor(const std::vector<QSize> &sizes, int rows);

// Means of an even grid in linear light, row by row, each Y, Cb, Cr (0 to 255, full range,
// BT.601). The same number of pixels is read whatever the frame's size. Empty if it cannot be read.
std::vector<double> grid(const QVideoFrame &frame, int columns, int rows);

// The picture as the screen shows it, every nth pixel, `width` wide. Null if it cannot be read.
QImage sample(const QVideoFrame &frame, int width);

} // namespace CameraPicture
