#!/usr/bin/env bash
# Builds the APK: Rust (private rustup with aarch64-linux-android, see RUST_DIR), Qt 6.11 for Android, KF6 Kirigami
# (built by mitori-app/scripts/build-kf6-android.sh into ~/kf6-android), NDK r27c, Gradle.
# Usage: scripts/build-android.sh [debug|release] [messung]   -> dist/android/klappe-companion-<mode>.apk
# `messung` builds "Companion Messung" (id ...KlappeCompanion.messung, own data) for
# scripts/measure-android.sh -> dist/android/klappe-companion-messung-<mode>.apk
# A release APK is signed when COMPANION_KEYSTORE_PATH, COMPANION_KEYSTORE_PASSWORD,
# COMPANION_KEY_ALIAS and COMPANION_KEY_PASSWORD are set, else it stays unsigned.
set -euo pipefail
MODE="${1:-debug}"
VARIANT="${2:-}"
NAME="klappe-companion"
if [ "$VARIANT" = "messung" ]; then
    NAME="klappe-companion-messung"
    export COMPANION_VARIANT="$VARIANT"
elif [ -n "$VARIANT" ]; then
    echo "unknown variant: $VARIANT" >&2
    exit 1
fi
REPO_DIR="$(cd "$(dirname "$0")/.." && pwd)"
CACHE="$HOME/.cache/claude/klappe-companion"
BUILD_DIR="$CACHE/build-android-$MODE${VARIANT:+-$VARIANT}"
SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/android-sdk}"
NDK_VERSION="27.2.12479018"
BUILD_TOOLS_VERSION="36.0.0"
NDK="$SDK_ROOT/ndk/$NDK_VERSION"
QT="$HOME/Qt/6.11.3"
KF6="${KF6_ANDROID:-$HOME/kf6-android}"
API_LEVEL=29

# A private rustup carries the Android std; the system Rust does not. It lives apart from
# ~/.cargo so other repos keep the system Rust.
RUST_DIR="${COMPANION_RUST:-$HOME/.local/share/klappe-companion-rust}"
export RUSTUP_HOME="$RUST_DIR/rustup" CARGO_HOME="$RUST_DIR/cargo"
export PATH="$CARGO_HOME/bin:$PATH"
export CARGO_TARGET_DIR="$CACHE/target-android"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$NDK/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android$API_LEVEL-clang"
export ANDROID_SDK_ROOT="$SDK_ROOT"

for dir in "$NDK" "$QT/android_arm64_v8a" "$QT/gcc_64" "$KF6/lib/qml/org/kde/kirigami"; do
    [ -d "$dir" ] || { echo "missing: $dir" >&2; exit 1; }
done

cmake -S "$REPO_DIR/app" -B "$BUILD_DIR" -G Ninja -Wno-dev \
    -DCMAKE_TOOLCHAIN_FILE="$NDK/build/cmake/android.toolchain.cmake" \
    -DCMAKE_BUILD_TYPE="${MODE^}" \
    -DANDROID_ABI=arm64-v8a \
    -DANDROID_PLATFORM="android-$API_LEVEL" \
    -DCMAKE_PREFIX_PATH="$QT/android_arm64_v8a;$KF6" \
    -DCMAKE_FIND_ROOT_PATH_MODE_PACKAGE=BOTH \
    -DQT_HOST_PATH="$QT/gcc_64" \
    -DANDROID_SDK_ROOT="$SDK_ROOT"
cmake --build "$BUILD_DIR" --target apk

APK=$(find "$BUILD_DIR/android-build/build/outputs/apk" -name "*.apk" | head -1)
[ -n "$APK" ] || { echo "no APK in $BUILD_DIR" >&2; exit 1; }
mkdir -p "$REPO_DIR/dist/android"
OUT="$REPO_DIR/dist/android/$NAME-$MODE.apk"
cp "$APK" "$OUT"

# Signed here, not by Gradle: androiddeployqt fails when it finds no unsigned APK. The passwords
# stay in the environment, never in a file or an argument.
if [ "$MODE" = "release" ] && [ -n "${COMPANION_KEYSTORE_PATH:-}" ]; then
    : "${COMPANION_KEYSTORE_PASSWORD:?}" "${COMPANION_KEY_ALIAS:?}" "${COMPANION_KEY_PASSWORD:?}"
    TOOLS="$SDK_ROOT/build-tools/$BUILD_TOOLS_VERSION"
    "$TOOLS/zipalign" -f -p 4 "$APK" "$OUT"
    "$TOOLS/apksigner" sign --v4-signing-enabled false --ks "$COMPANION_KEYSTORE_PATH" --ks-key-alias "$COMPANION_KEY_ALIAS" \
        --ks-pass env:COMPANION_KEYSTORE_PASSWORD --key-pass env:COMPANION_KEY_PASSWORD "$OUT"
fi
echo "APK: $OUT"
