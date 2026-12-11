#!/bin/sh
# The signs before the states of the day close (ClosePage.qml) and the scale of the light meter
# (licht/stops.js, "±⅓" on 11.12.2026) are drawn in Kante's label font,
# JetBrains Mono. A sign it lacks shows as an empty box on Android (Pixel 4, 06.12.2026:
# "✗ fehlgeschlagen"). The check mark is the one exception: the font lacks it, but Android and
# every desktop draw it from their own fonts (seen on the Pixel 4). Needs fontconfig (fc-query),
# iconv and gawk (strtonum).
set -eu
cd "$(dirname "$0")/.."

FONT=app/qml/Kante/fonts/JetBrainsMono-400.ttf
PAGE=app/qml/vfx/ClosePage.qml
SCALE=app/qml/licht/stops.js

# Drawn by the system's fonts, not this one.
ALLOWED=2713

# The font's characters as hex ranges, e.g. "20-7e a0-17f 2013".
ranges=$(fc-query --format '%{charset}' "$FONT")

signs=$(sed -n 's/.*property string sign[A-Za-z]*: "\(.*\) ".*/\1/p' "$PAGE")
# Done, failed, skipped: a renamed property must not pass by finding none.
if [ "$(echo "$signs" | wc -w)" -lt 3 ]; then
    echo "fewer than 3 signs found in $PAGE"
    exit 1
fi

scale=$(sed -n 's/^var SCALE = //p' "$SCALE" | grep -o '[^ -~]' | sort -u)
if [ -z "$scale" ]; then
    echo "no signs found in $SCALE"
    exit 1
fi

missing=0
for sign in $signs $scale; do
    point=$(printf '%s' "$sign" | iconv -f UTF-8 -t UTF-32BE | od -An -tx1 | tr -d ' \n' | sed 's/^0*//')
    if [ "$point" = "$ALLOWED" ]; then
        continue
    fi
    if ! echo "$ranges" | tr ' ' '\n' | awk -v p="$point" '
        BEGIN { n = strtonum("0x" p) }
        { split($0, r, "-"); lo = strtonum("0x" r[1]); hi = (r[2] == "") ? lo : strtonum("0x" r[2]) }
        lo <= n && n <= hi { found = 1 }
        END { exit !found }'; then
        echo "not in $FONT: $sign (U+$point)"
        missing=1
    fi
done
exit $missing
