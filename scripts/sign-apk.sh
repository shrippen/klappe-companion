#!/usr/bin/env bash
# Signs an APK with the owner's key: apart from the build, so nothing the build loads from the
# network ever sees the key (release.yml, RELEASE.md).
# Usage: scripts/sign-apk.sh <unsigned apk> <signed apk>
# Needs COMPANION_KEYSTORE_PATH, COMPANION_KEYSTORE_PASSWORD, COMPANION_KEY_ALIAS and
# COMPANION_KEY_PASSWORD. The passwords stay in the environment, never in a file or an argument.
set -euo pipefail
unsigned="${1:?usage: $0 <unsigned apk> <signed apk>}"
signed="${2:?usage: $0 <unsigned apk> <signed apk>}"
: "${COMPANION_KEYSTORE_PATH:?}" "${COMPANION_KEYSTORE_PASSWORD:?}" "${COMPANION_KEY_ALIAS:?}" "${COMPANION_KEY_PASSWORD:?}"
tools="${ANDROID_SDK_ROOT:-$HOME/android-sdk}/build-tools/36.0.0"

"$tools/zipalign" -f -p 4 "$unsigned" "$signed"
"$tools/apksigner" sign --v4-signing-enabled false --ks "$COMPANION_KEYSTORE_PATH" --ks-key-alias "$COMPANION_KEY_ALIAS" \
    --ks-pass env:COMPANION_KEYSTORE_PASSWORD --key-pass env:COMPANION_KEY_PASSWORD "$signed"
