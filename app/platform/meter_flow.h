#pragma once

#include <cstdint>
#include <functional>
#include <optional>
#include <vector>

// How the light meter finds its exposure and then measures. Only the steps, no device: it gets each
// picture's grid with what the sensor did for it, asks for exposures through `Ask`, and answers what
// there is to tell. `FixedCamera` does the rest.
//
//   begin() ─► Settle ─► Aim ─► Full ─► Half ─► Run
//              auto      fixed,  the     one     Frame five
//              exposure  until   check   stop    times a second
//                        well lit        less ─► Checked
class MeterFlow
{
public:
    // A cell is Y, Cb, Cr.
    static constexpr int Parts = 3;

    // What the sensor did for a picture.
    struct Exposure {
        double ms = 0;
        double iso = 0;
        bool settled = false;
        // The camera chose it itself and may brighten the picture more than time and ISO say.
        bool automatic = false;

        double light() const { return ms * iso; }
    };
    // The mean of some pictures, taken at `light` (ms times ISO).
    struct Reading {
        std::vector<double> cells;
        double light = 0;
    };
    struct Act {
        enum class Kind {
            None,
            // `full` and `half`: the same picture, the second with half the light. It measures now.
            Checked,
            // `full`: the next measurement.
            Frame,
            // The sensor never took the exposure asked for.
            Disobeyed,
        };
        Kind kind = Kind::None;
        Reading full;
        Reading half;
    };
    // Asks the camera for a fixed exposure; returns the one it was really asked for, within what the
    // sensor can.
    using Ask = std::function<double(double light)>;

    explicit MeterFlow(Ask ask);

    // The camera is on automatic exposure: finds the exposure from there.
    void begin();
    void stop();
    // Measures from now on with so many stops more (or less) light than it found; stays for the next
    // begin(). The exposure is found and checked without it.
    void shift(double stops);
    // Pictures come again after a pause: what was gathered before it does not count.
    void resume();
    // It looks for or checks the exposure, or waits for the sensor to take the one asked for:
    // every picture counts.
    bool finding() const { return m_phase != Phase::Off && (m_phase != Phase::Run || !m_taken); }
    // One picture with its exposure; `now` in ms.
    Act take(const std::vector<double> &cells, const Exposure &exposure, std::int64_t now);

private:
    enum class Phase { Off, Settle, Aim, Full, Half, Run };

    void enter(Phase phase);
    void ask(double light);
    void settle(const Exposure &exposure);
    bool asked(const Exposure &exposure) const;
    bool gather(const std::vector<double> &cells, const Exposure &exposure, int frames);
    double peak() const;
    void aim(double peak);
    Reading reading() const;

    Ask m_ask;
    Phase m_phase = Phase::Off;
    // Frames since the phase began, and the exposures tried.
    int m_frames = 0;
    int m_tries = 0;
    double m_asked = 0;
    // The sensor took it.
    bool m_taken = false;
    // The exposure it found, and how far the person moved it, in stops.
    double m_found = 0;
    double m_shift = 0;
    // The frames gathered for the next answer.
    std::vector<double> m_sum;
    int m_count = 0;
    double m_light = 0;
    std::int64_t m_now = 0;
    // Since the phase began; none before the first picture after a pause.
    std::optional<std::int64_t> m_since;
    Reading m_full;
};
