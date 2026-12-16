#!/usr/bin/env bash
# Tests scripts/check-version.sh and scripts/check-apk.sh, which stand between a wrong package and
# the phones: what they must let through and what they must refuse. The Android tools are doubles
# that print what the files in $WORK say, so no APK and no SDK are needed.
set -euo pipefail
cd "$(dirname "$0")/.."

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
failed=0

# passes|refuses <what> <command...>
passes() {
    local what="$1"; shift
    "$@" > /dev/null 2>&1 || { echo "refused, must pass: $what" >&2; failed=1; }
}
refuses() {
    local what="$1"; shift
    if "$@" > /dev/null 2>&1; then echo "passed, must be refused: $what" >&2; failed=1; fi
}

version="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
passes "the version of this tree" scripts/check-version.sh "$version"
refuses "another version" scripts/check-version.sh 99.0.0

# One file that names another version is enough.
mkdir -p "$WORK/tree/scripts" "$WORK/tree/app/android"
for file in scripts/check-version.sh Cargo.toml app/CMakeLists.txt app/android/AndroidManifest.xml; do
    cp "$file" "$WORK/tree/$file"
done
passes "a copy of this tree" "$WORK/tree/scripts/check-version.sh" "$version"
sed -i 's/android:versionCode="/&9/' "$WORK/tree/app/android/AndroidManifest.xml"
refuses "a manifest with another version code" "$WORK/tree/scripts/check-version.sh" "$version"

tools="$WORK/sdk/build-tools/36.0.0"
mkdir -p "$tools" "$WORK/bin"
for double in "$tools/apksigner certs" "$tools/aapt2 badging" "$WORK/bin/unzip files"; do
    read -r path file <<< "$double"
    printf '#!/bin/sh\ncat "%s"\n' "$WORK/$file" > "$path"
    chmod +x "$path"
done
check() { PATH="$WORK/bin:$PATH" ANDROID_SDK_ROOT="$WORK/sdk" scripts/check-apk.sh any.apk; }

signer="$(sed -n 's/^signer="\(.*\)"/\1/p' scripts/check-apk.sh)"
# good: the three answers of a package that may go out.
good() {
    echo "Signer #1 certificate SHA-256 digest: $signer" > "$WORK/certs"
    printf "%s\n" "package: name='io.github.shrippen.KlappeCompanion' versionCode='100'" \
        "targetSdkVersion:'35'" > "$WORK/badging"
    echo "AndroidManifest.xml" > "$WORK/files"
}

good
passes "a good package" check

good; echo "Signer #1 certificate SHA-256 digest: 00ff" > "$WORK/certs"
refuses "another key" check

good; sed -i 's/shrippen\.Klappe/shrippenXKlappe/' "$WORK/badging"
refuses "another app" check

good; echo "application-debuggable" >> "$WORK/badging"
refuses "a debuggable package" check

good; echo "assets/agent.md" >> "$WORK/files"
refuses "a working file in the package" check

# check-rust.sh: only the Rust whose licences are listed.
listed="$(sed -n '1s/.*Rust \(.*\):$/\1/p' app/third_party/rust-std.txt)"
rust() { printf '#!/bin/sh\necho "rustc %s (abc 2026-01-01)"\n' "$1" > "$WORK/bin/rustc"; chmod +x "$WORK/bin/rustc"; }
check_rust() { PATH="$WORK/bin:$PATH" scripts/check-rust.sh; }
rust "$listed"
passes "the Rust whose licences are listed" check_rust
rust 1.999.0
refuses "another Rust" check_rust

exit "$failed"
