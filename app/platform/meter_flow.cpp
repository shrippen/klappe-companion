#include "meter_flow.h"

#include <algorithm>
#include <cmath>
#include <utility>

namespace {

constexpr int kSettleFrames = 20;           // the automatic exposure needs about that long
constexpr int kSettleMax = 75;              // it never says it is settled: go on
constexpr int kAimFrames = 3;
constexpr int kAimTries = 6;
constexpr int kCheckFrames = 6;
constexpr int kMissedMax = 90;              // the exposure asked for never came
constexpr int kFrameMs = 200;

// The bright part of the picture goes here, of 255: room for the grey card and a hot spot, about a
// stop and a half, and enough light in the dark corners.
constexpr double kPeak = 80;
constexpr double kPeakPart = 0.9;           // not the brightest: a lamp in the picture is no wall
constexpr double kClipped = 240;
constexpr double kNearEnough = 0.4;         // stops
constexpr double kSameLight = 0.06;         // stops; the sensor rounds its gain

double stops(double a, double b)
{
    return std::log2(a / b);
}

} // namespace

MeterFlow::MeterFlow(Ask ask)
    : m_ask(std::move(ask))
{
}

void MeterFlow::begin()
{
    m_tries = 0;
    enter(Phase::Settle);
}

void MeterFlow::stop()
{
    enter(Phase::Off);
}

void MeterFlow::shift(double stops)
{
    if (stops == m_shift) {
        return;
    }
    m_shift = stops;
    if (m_phase == Phase::Run) {
        ask(m_found * std::exp2(m_shift));
        enter(Phase::Run);
    }
}

void MeterFlow::resume()
{
    if (m_phase == Phase::Run) {
        enter(Phase::Run);
        m_since.reset();
    }
}

// The step the phase is at.
MeterFlow::Act MeterFlow::take(const std::vector<double> &cells, const Exposure &exposure, std::int64_t now)
{
    m_now = now;
    ++m_frames;
    if (m_phase == Phase::Off) {
        return {};
    }
    if (m_phase == Phase::Settle) {
        settle(exposure);
        return {};
    }
    if (!asked(exposure)) {
        const bool never = m_frames > kMissedMax && m_count == 0;
        return {never ? Act::Kind::Disobeyed : Act::Kind::None, {}, {}};
    }
    m_taken = true;

    switch (m_phase) {
    case Phase::Aim:
        if (gather(cells, exposure, kAimFrames)) {
            aim(peak());
        }
        return {};
    case Phase::Full:
        if (gather(cells, exposure, kCheckFrames)) {
            m_full = reading();
            ask(m_asked / 2);
            enter(Phase::Half);
        }
        return {};
    case Phase::Half:
        if (gather(cells, exposure, kCheckFrames)) {
            Act act{Act::Kind::Checked, m_full, reading()};
            m_found = m_asked * 2;
            ask(m_found * std::exp2(m_shift));
            enter(Phase::Run);
            return act;
        }
        return {};
    default:
        break;
    }

    gather(cells, exposure, 0);
    m_since = m_since.value_or(m_now);
    if (m_now - *m_since < kFrameMs) {
        return {};
    }
    Act act{Act::Kind::Frame, reading(), {}};
    enter(Phase::Run);
    return act;
}

void MeterFlow::enter(Phase phase)
{
    m_phase = phase;
    m_frames = 0;
    m_sum.clear();
    m_count = 0;
    m_light = 0;
    m_since = m_now;
}

void MeterFlow::ask(double light)
{
    m_asked = m_ask(light);
    m_taken = false;
}

// Waits for the automatic exposure and starts from what it found.
void MeterFlow::settle(const Exposure &exposure)
{
    if (m_frames < kSettleFrames || (!exposure.settled && m_frames < kSettleMax)) {
        return;
    }
    ask(exposure.light());
    enter(Phase::Aim);
}

// False for a picture on its way when the exposure changed.
bool MeterFlow::asked(const Exposure &exposure) const
{
    return !exposure.automatic && exposure.light() > 0 && std::abs(stops(exposure.light(), m_asked)) <= kSameLight;
}

// Adds a picture to the sum; true once there are `frames`.
bool MeterFlow::gather(const std::vector<double> &cells, const Exposure &exposure, int frames)
{
    if (m_sum.empty()) {
        m_sum.assign(cells.size(), 0.0);
    }
    for (std::size_t i = 0; i < m_sum.size(); ++i) {
        m_sum[i] += cells[i];
    }
    ++m_count;
    m_light = exposure.light();

    return m_count >= frames;
}

// How bright the bright part of the gathered picture is: the brightest channel of each cell, which
// clips first, on a green wall long before the sum does.
double MeterFlow::peak() const
{
    std::vector<double> lights;
    for (std::size_t i = 0; i < m_sum.size(); i += Parts) {
        const double y = m_sum[i] / m_count;
        const double cb = m_sum[i + 1] / m_count - 128;
        const double cr = m_sum[i + 2] / m_count - 128;
        lights.push_back(std::max({y + 1.402 * cr, y - 0.344136 * cb - 0.714136 * cr, y + 1.772 * cb}));
    }
    const auto at = lights.begin() + std::ptrdiff_t(double(lights.size() - 1) * kPeakPart);
    std::nth_element(lights.begin(), at, lights.end());

    return *at;
}

// `peak`: how bright the bright part of the picture is at the exposure asked for.
void MeterFlow::aim(double peak)
{
    const double factor = peak > kClipped ? 0.25 : std::clamp(kPeak / std::max(peak, 1.0), 0.125, 8.0);
    const double before = m_asked;
    if (std::abs(std::log2(factor)) > kNearEnough && ++m_tries < kAimTries) {
        ask(m_asked * factor);
        // The sensor is at its end: this is as good as it gets.
        if (std::abs(stops(m_asked, before)) > kSameLight) {
            enter(Phase::Aim);
            return;
        }
    }
    enter(Phase::Full);
}

MeterFlow::Reading MeterFlow::reading() const
{
    Reading mean{m_sum, m_light};
    for (double &value : mean.cells) {
        value /= std::max(1, m_count);
    }
    return mean;
}
