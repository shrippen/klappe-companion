#!/usr/bin/env bash
# Checks an APK before it is published: signed (and not with Android's debug key), the right app,
# not debuggable, and none of the repository's working files in it.
# Usage: scripts/check-apk.sh <apk>
set -euo pipefail
apk="${1:?usage: $0 <apk>}"
tools="${ANDROID_SDK_ROOT:-$HOME/android-sdk}/build-tools/36.0.0"
app_id="io.github.shrippen.KlappeCompanion"

fail() { echo "check-apk: $*" >&2; exit 1; }

certs="$("$tools/apksigner" verify --print-certs "$apk")" || fail "the signature does not verify"
grep -q "CN=Android Debug" <<< "$certs" && fail "signed with the debug key"

badging="$("$tools/aapt2" dump badging "$apk")"
grep -q "^package: name='$app_id' " <<< "$badging" || fail "not $app_id"
grep -q "^application-debuggable" <<< "$badging" && fail "debuggable"

# Files for the work on the code stay out (skill release-changelog).
working='(^|/)(CLAUDE|agent|RULES|REVIEW|RELEASE|AUDIT|ARCHITECTURE|PERSONAS|QA)\.md$|\.coderabbit\.yaml$|structure\.baseline$|structure-check\.py$|qactl\.py$|qa-session\.sh$'
files="$(unzip -Z1 "$apk")"
grep -E "$working" <<< "$files" && fail "working files in the package (above)"

grep -E "^package:|^sdkVersion|^targetSdkVersion" <<< "$badging"
grep "SHA-256 digest" <<< "$certs"
