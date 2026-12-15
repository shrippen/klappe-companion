#!/usr/bin/env bash
# Puts in place what scripts/build-android.sh expects, each in a fixed version, and skips what is
# there: Qt for Android and its host tools (~/Qt), the private Rust (RUST_DIR there), and the KF6
# prefix (~/kf6-android): extra-cmake-modules, KCoreAddons, Kirigami and QtKeychain (static).
# The release workflow runs it; on the owner's machine the same prefix comes from Mitori.
# Needs the NDK, aqtinstall (aqt), rustup, cmake, ninja and the network.
set -euo pipefail

QT_VERSION="6.11.3"
# Its licences are in app/third_party/rust-std.txt (scripts/library-licences.py).
RUST_VERSION="1.100.1"
KF6_VERSION="6.30.0"
QTKEYCHAIN_VERSION="0.17.0"
NDK_VERSION="27.2.12479018"
API_LEVEL=28

SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/android-sdk}"
NDK="$SDK_ROOT/ndk/$NDK_VERSION"
QT="$HOME/Qt/$QT_VERSION"
PREFIX="${KF6_ANDROID:-$HOME/kf6-android}"
RUST_DIR="${COMPANION_RUST:-$HOME/.local/share/klappe-companion-rust}"

[ -d "$NDK" ] || { echo "missing: $NDK" >&2; exit 1; }

# Kirigami needs ShaderTools, the camera and voice notes Multimedia.
if [ ! -d "$QT/android_arm64_v8a/lib/cmake/Qt6Multimedia" ]; then
    aqt install-qt all_os android "$QT_VERSION" android_arm64_v8a -m qtshadertools qtmultimedia -O "$HOME/Qt"
fi
if [ ! -d "$QT/gcc_64/lib/cmake/Qt6Multimedia" ]; then
    aqt install-qt linux desktop "$QT_VERSION" linux_gcc_64 -m qtshadertools qtmultimedia -O "$HOME/Qt"
fi

if [ ! -d "$RUST_DIR/rustup/toolchains" ]; then
    RUSTUP_HOME="$RUST_DIR/rustup" CARGO_HOME="$RUST_DIR/cargo" \
        rustup toolchain install "$RUST_VERSION" --profile minimal -c rustfmt,clippy -t aarch64-linux-android
fi

if grep -qs "\"$KF6_VERSION\"" "$PREFIX/lib/cmake/KF6Kirigami/KF6KirigamiConfigVersion.cmake" \
    && grep -qs "\"$QTKEYCHAIN_VERSION\"" "$PREFIX/lib/cmake/Qt6Keychain/Qt6KeychainConfigVersion.cmake"; then
    echo "$PREFIX is complete"
    exit 0
fi

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
# Another version, or half a build, must not mix with this one; another app may still use it.
if [ -e "$PREFIX" ]; then
    echo "$PREFIX holds other versions: move it away, or set KF6_ANDROID" >&2
    exit 1
fi

CROSS=(
    -DCMAKE_TOOLCHAIN_FILE="$NDK/build/cmake/android.toolchain.cmake"
    -DANDROID_ABI=arm64-v8a -DANDROID_PLATFORM="android-$API_LEVEL"
    -DCMAKE_PREFIX_PATH="$QT/android_arm64_v8a;$PREFIX"
    -DCMAKE_FIND_ROOT_PATH_MODE_PACKAGE=BOTH
    -DQT_HOST_PATH="$QT/gcc_64"
    -DECM_DIR="$PREFIX/share/ECM/cmake"
    -DBUILD_QCH=OFF
)

# build <name> <repository> <tag> [cmake arguments]
build() {
    local name="$1" url="$2" tag="$3"
    shift 3
    git clone --quiet -c advice.detachedHead=false --depth 1 --branch "$tag" "$url" "$WORK/$name"
    cmake -G Ninja -S "$WORK/$name" -B "$WORK/$name/build" -Wno-dev \
        -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX="$PREFIX" -DBUILD_TESTING=OFF "$@"
    cmake --build "$WORK/$name/build"
    cmake --install "$WORK/$name/build"
}

KDE="https://invent.kde.org/frameworks"
build extra-cmake-modules "$KDE/extra-cmake-modules.git" "v$KF6_VERSION" \
    -DBUILD_HTML_DOCS=OFF -DBUILD_MAN_DOCS=OFF -DBUILD_QTHELP_DOCS=OFF
build kcoreaddons "$KDE/kcoreaddons.git" "v$KF6_VERSION" "${CROSS[@]}"
build kirigami "$KDE/kirigami.git" "v$KF6_VERSION" "${CROSS[@]}" -DBUILD_EXAMPLES=OFF -DDESKTOP_ENABLED=OFF
build qtkeychain https://github.com/frankosterfeld/qtkeychain.git "$QTKEYCHAIN_VERSION" "${CROSS[@]}" \
    -DBUILD_SHARED_LIBS=OFF -DBUILD_TRANSLATIONS=OFF
