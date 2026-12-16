#!/bin/sh
# Klappe Companion with the Studio Weber demo data (demo/world.json, section `set`): crates/demo
# writes the project through the app's session into scratch folders, then the app starts on them.
#   demo/start.sh [de|en]
# With SHOT_DIR and SHOT_PLAN (demo/tools/screenshots.py in shrippen.github.io) it takes the shots
# of demo/shots.json offscreen at phone size and quits. The demo build never ships:
# COMPANION_DEMO is off by default and every release package is checked (scripts/check-no-demo.sh).
set -eu
cd "$(dirname "$0")/.."
cache=${TMPDIR:-$HOME/.cache/claude/klappe-companion}
build=${COMPANION_DEMO_BUILD:-$cache/build-demo}
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$cache/target-demo}"

cmake -S app -B "$build" -G Ninja -DCMAKE_BUILD_TYPE=RelWithDebInfo -DCOMPANION_DEMO=ON >/dev/null
cmake --build "$build" >/dev/null
cargo build -q -p companion-demo

lang="${1:-${DEMO_LANG:-de}}"
scratch=$(mktemp -d -p "$cache" demo.XXXXXX)
trap 'rm -rf "$scratch"' EXIT
export XDG_CONFIG_HOME="$scratch/config" XDG_DATA_HOME="$scratch/data" XDG_CACHE_HOME="$scratch/cache"
export LANGUAGE="$lang"

# The folder the app reads (Platform::dataDir: <XDG_DATA_HOME>/<organisation>/<application>/data).
data="$XDG_DATA_HOME/shrippen/klappe-companion/data"
mkdir -p "$data"
DEMO_UTC_OFFSET=$(python3 -c 'import time; print(-(time.altzone if time.localtime().tm_isdst > 0 else time.timezone))') \
    "$CARGO_TARGET_DIR/debug/companion-demo" demo/world.json "$lang" "$data"

# Shots: offscreen, phone size, twice the pixels.
if [ -n "${SHOT_PLAN:-}" ]; then
    export QT_QPA_PLATFORM="${QT_QPA_PLATFORM:-offscreen}" QT_SCALE_FACTOR="${QT_SCALE_FACTOR:-2}"
fi
"$build/companion"
