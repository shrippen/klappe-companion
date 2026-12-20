#pragma once

#include "sensor_light.h"

#include <QSize>
#include <QVideoFrame>
#include <camera/NdkCameraMetadata.h>
#include <camera/NdkCaptureRequest.h>
#include <media/NdkImage.h>
#include <vector>

// How the users of camera2 read and write its data (camera_stream.cpp, camera_device.cpp,
// finder_device_android.cpp). Android only.
namespace AndroidCamera {

// The entry of a tag; false without one.
bool entry(const ACameraMetadata *facts, uint32_t tag, ACameraMetadata_const_entry *e);

// Whether `value` is one of those of a tag.
bool has(const ACameraMetadata *facts, uint32_t tag, uint8_t value);

// The 4:3 sizes in which the camera gives pictures of `format` (AIMAGE_FORMATS).
std::vector<QSize> sizes(const ACameraMetadata *facts, int32_t format);

// What the sensor can, for an exposure of ours; false for a camera that takes none.
bool sensorLight(const ACameraMetadata *facts, SensorLight *sensor);

// Asks for an exposure of ours in place of the automatic one.
void setLight(ACaptureRequest *request, const SensorLight::Split &split);

// The picture as Qt shows it: Y, then Cb and Cr as the camera lays them out. Two lie in turn in one
// plane on most phones (NV21 or NV12), copied row by row; else each is gathered. Invalid if it
// cannot be read.
QVideoFrame frame(AImage *image, QSize size);

} // namespace AndroidCamera
