#!/usr/bin/env bash
# Fails when a built package carries the internal demo (demo/start.sh, -DCOMPANION_DEMO=ON): a demo
# build has the mark COMPANION-DEMO-BUILD in its binary (app/main.cpp) and reads SHOT_PLAN
# (app/demo/demo.cpp); the world and the shot list must not be in the package either.
# Usage: scripts/check-no-demo.sh <apk|unpacked package dir|file>...
# scripts/build-android.sh release runs it on the APK it builds.
set -euo pipefail
[ $# -gt 0 ] || { echo "usage: $0 <apk|dir|file>..." >&2; exit 2; }

# What only a demo build or its data carries: the mark, the plan's variable, the world file.
MARKS=(COMPANION-DEMO-BUILD SHOT_PLAN)
NAMES='(^|/)(world|shots)\.json$'

base="${TMPDIR:-$HOME/.cache/claude/klappe-companion}"
mkdir -p "$base"
work="$(mktemp -d -p "$base" check-no-demo.XXXXXX)"
trap 'rm -rf "$work"' EXIT

found=0
n=0
for target in "$@"; do
    if [ -f "$target" ] && [[ "$target" == *.apk ]]; then
        # An APK is a zip: its libraries are compressed, so look inside.
        n=$((n + 1))
        unpacked="$work/$n"
        mkdir -p "$unpacked"
        unzip -q "$target" -d "$unpacked"
        target="$unpacked"
    fi
    [ -e "$target" ] || { echo "check-no-demo: $target does not exist" >&2; exit 2; }

    for mark in "${MARKS[@]}"; do
        if grep -rlaF -- "$mark" "$target"; then
            found=1
        fi
    done
    if [ -d "$target" ] && find "$target" -type f | grep -E "$NAMES"; then
        found=1
    fi
done

if [ "$found" -ne 0 ]; then
    echo "check-no-demo: demo code or data in the package (files above)" >&2
    exit 1
fi
echo "check-no-demo: no demo in $*"
