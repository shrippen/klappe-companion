#!/usr/bin/env bash
# Refuses a Rust other than the one whose licences are in app/third_party/rust-std.txt: its
# standard library goes into the APK, with parts that may have changed.
set -euo pipefail
cd "$(dirname "$0")/.."

listed="$(sed -n '1s/^The standard library of Rust \(.*\):$/\1/p' app/third_party/rust-std.txt)"
used="$(rustc --version | cut -d' ' -f2)"
if [ "$listed" != "$used" ]; then
    echo "this build uses Rust $used, the licences are those of $listed: run scripts/library-licences.py with Rust $used" >&2
    exit 1
fi
