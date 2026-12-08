#!/usr/bin/env bash
# NF-08 on the phone, in the measuring app only: "Companion Messung" (own id, own data), built by
# `scripts/build-android.sh release messung` (release: NF-08 holds for what ships). Installs it, starts it cold N times (TotalTime of
# `am start -W -S`), then follows the log for the `timing <what> <ms>` lines (Timing.qml) while you
# use the app by hand; Ctrl-C prints min/median/max per <what>. Never taps, never touches the real
# app (io.github.shrippen.KlappeCompanion).
# Start: `timing start` counts from main(), after Android loaded the process and libraries (a
# lower bound); TotalTime of `am start -W` ends at the activity's first frame. NF-08's 1.5 s
# needs both read together.
# Usage: scripts/measure-android.sh [runs]   (env: COMPANION_MODE=release|debug, ADB_SERIAL)
set -eu
RUNS="${1:-5}"
MODE="${COMPANION_MODE:-release}"
REPO_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APK="$REPO_DIR/dist/android/klappe-companion-messung-$MODE.apk"
PKG="io.github.shrippen.KlappeCompanion.messung"
ACTIVITY="$PKG/org.qtproject.qt.android.bindings.QtActivity"
OUT="$HOME/.cache/claude/klappe-companion/messung"
STAMP="$(date +%Y%m%d-%H%M%S)"
LOG="$OUT/timing-$STAMP.log"
COLD="$OUT/cold-$STAMP.txt"
SETTLE=3   # seconds the app gets to reach its start page before it is stopped

[ -f "$APK" ] || { echo "missing: $APK (scripts/build-android.sh $MODE messung)" >&2; exit 1; }
mkdir -p "$OUT"
adb_() { adb ${ADB_SERIAL:+-s "$ADB_SERIAL"} "$@"; }

# min/median/max per <what> from lines "timing <what> <ms>" on stdin.
summary() {
    awk '/timing [^ ]+ [0-9]+ *$/ {
            n = split($0, f, " "); what = f[n - 1]; ms = f[n]
            vals[what] = vals[what] " " ms
        }
        END {
            printf "%-34s %5s %6s %6s %6s\n", "what", "n", "min", "median", "max"
            fflush()
            for (w in vals) {
                c = split(vals[w], v, " ")
                for (i = 1; i <= c; i++) for (j = i + 1; j <= c; j++) if (v[j] + 0 < v[i] + 0) { t = v[i]; v[i] = v[j]; v[j] = t }
                med = (c % 2) ? v[(c + 1) / 2] : (v[c / 2] + v[c / 2 + 1]) / 2
                printf "%-34s %5d %6d %6d %6d\n", w, c, v[1], med, v[c] | "sort"
            }
        }'
}

# An unsigned release build is signed with the debug key, as the phone's own builds are.
BT="$(ls -d "$HOME"/android-sdk/build-tools/* | tail -1)"
if ! "$BT/apksigner" verify "$APK" > /dev/null 2>&1; then
    "$BT/zipalign" -f -p 4 "$APK" "$OUT/aligned.apk"
    "$BT/apksigner" sign --ks "$HOME/.android/debug.keystore" --ks-pass pass:android \
        --out "$OUT/signed.apk" "$OUT/aligned.apk"
    APK="$OUT/signed.apk"
fi

adb_ install -r "$APK"
adb_ logcat -c
adb_ logcat -v brief > "$LOG" &
LOGCAT=$!
trap 'kill $LOGCAT 2> /dev/null || true; echo; echo "log: $LOG"; summary < "$LOG"' EXIT
trap 'exit 0' INT TERM

# Cold start: force-stop, start, wait for the activity.
: > "$COLD"
for i in $(seq "$RUNS"); do
    total="$(adb_ shell am start -W -S -n "$ACTIVITY" | tr -d '\r' | awk '/TotalTime/ {print $2}')"
    echo "cold $i: ${total:-?} ms"
    echo "timing cold $total" >> "$COLD"
    sleep "$SETTLE"
done
echo "cold start:"
summary < "$COLD"

echo "Follow the log now; use the app by hand, Ctrl-C ends and prints the summary."
wait "$LOGCAT" || true
