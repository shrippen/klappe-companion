#!/usr/bin/env bash
# The app's version is the one given, in every file that names it.
# Usage: scripts/check-version.sh X.Y.Z
set -euo pipefail
version="${1:?usage: $0 X.Y.Z}"
cd "$(dirname "$0")/.."

IFS=. read -r major minor patch <<< "$version"
code=$((major * 10000 + minor * 100 + patch))

failed=0
# expect <file> <text>: the line must be there as given.
expect() {
    if ! grep -qF -- "$2" "$1"; then
        echo "$1: no $2" >&2
        failed=1
    fi
}

expect Cargo.toml "version = \"$version\""
expect app/CMakeLists.txt "QT_ANDROID_VERSION_NAME \"$version\""
expect app/CMakeLists.txt "QT_ANDROID_VERSION_CODE \"$code\""
expect app/android/AndroidManifest.xml "android:versionName=\"$version\""
expect app/android/AndroidManifest.xml "android:versionCode=\"$code\""
exit "$failed"
