#!/usr/bin/env bash
# Test of scripts/check-no-demo.sh: it fails on the demo's mark, on the plan's variable and on the
# world file, in a folder and inside an APK (a zip), and passes on a package without them. With a
# built demo and a built plain app (the folders below) it checks the real binaries too.
#
#   scripts/check-no-demo.test.sh
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
check="$root/scripts/check-no-demo.sh"
base="${TMPDIR:-$HOME/.cache/claude/klappe-companion}"
mkdir -p "$base"
work="$(mktemp -d -p "$base" t.XXXXXX)"
trap 'rm -rf "$work"' EXIT

failures=0
expect() {
    local want="$1" what="$2"
    shift 2
    local got=0
    "$@" > /dev/null 2>&1 || got=$?
    if [ "$got" -ne "$want" ]; then
        echo "FAIL: $what (exit $got, wanted $want)"
        failures=$((failures + 1))
        return
    fi
    echo "ok: $what"
}

# The mark is split here, so this file is no hit itself.
mark="COMPANION-DEMO""-BUILD"

mkdir -p "$work/clean" "$work/marked" "$work/plan" "$work/world/demo"
echo "klappe companion" > "$work/clean/libcompanion.so"
echo "x$mark" > "$work/marked/libcompanion.so"
echo "SHOT""_PLAN" > "$work/plan/libcompanion.so"
echo "{}" > "$work/world/demo/world.json"

expect 0 "a clean folder passes" "$check" "$work/clean"
expect 1 "the mark fails" "$check" "$work/marked"
expect 1 "the plan's variable fails" "$check" "$work/plan"
expect 1 "the world file fails" "$check" "$work/world"
expect 1 "one bad of two fails" "$check" "$work/clean" "$work/marked"
expect 2 "a missing path is an error" "$check" "$work/nothing"
expect 2 "no argument is an error" "$check"

if command -v zip > /dev/null; then
    (cd "$work/clean" && zip -q "$work/clean.apk" libcompanion.so)
    (cd "$work/marked" && zip -q "$work/marked.apk" libcompanion.so)
    expect 0 "a clean APK passes" "$check" "$work/clean.apk"
    expect 1 "an APK with the mark fails (compressed)" "$check" "$work/marked.apk"
else
    echo "skip: no zip, APK cases not run"
fi

# The real binaries, when built: cmake -DCOMPANION_DEMO=ON / OFF (see ARCHITECTURE.md).
cache="$HOME/.cache/claude/klappe-companion"
demo="${COMPANION_DEMO_BIN:-$cache/build-demo/companion}"
plain="${COMPANION_PLAIN_BIN:-$cache/build-demo-off/companion}"
if [ -f "$demo" ] && [ -f "$plain" ]; then
    expect 1 "the demo build fails" "$check" "$demo"
    expect 0 "the plain build passes" "$check" "$plain"
else
    echo "skip: no built demo ($demo) and plain app ($plain)"
fi

exit "$failures"
