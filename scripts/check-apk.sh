#!/usr/bin/env bash
# Checks an APK before it is published: signed with the owner's key, the right app,
# not debuggable, and none of the repository's working files in it.
# Usage: scripts/check-apk.sh <apk>
set -euo pipefail
apk="${1:?usage: $0 <apk>}"
tools="${ANDROID_SDK_ROOT:-$HOME/android-sdk}/build-tools/36.0.0"
app_id="io.github.shrippen.KlappeCompanion"
# The owner's certificate (public). Another key would lock every installed app out of updates.
signer="be9440f33f4cf2e072b0d43d6cd31f2abd2f1a5deb156c6d7ab81897145dec28"

fail() { echo "check-apk: $*" >&2; exit 1; }

certs="$("$tools/apksigner" verify --print-certs "$apk")" || fail "the signature does not verify"
grep -qF "certificate SHA-256 digest: $signer" <<< "$certs" || fail "not signed with the owner's key"

badging="$("$tools/aapt2" dump badging "$apk")"
grep -qF "package: name='$app_id' " <<< "$badging" || fail "not $app_id"
grep -q "^application-debuggable" <<< "$badging" && fail "debuggable"

# Files for the work on the code stay out (skill release-changelog).
working='(^|/)(CLAUDE|agent|RULES|REVIEW|RELEASE|AUDIT|ARCHITECTURE|PERSONAS|QA)\.md$|\.coderabbit\.yaml$|structure\.baseline$|structure-check\.py$|qactl\.py$|qa-session\.sh$'
files="$(unzip -Z1 "$apk")"
grep -E "$working" <<< "$files" && fail "working files in the package (above)"

grep -E "^package:|^sdkVersion|^targetSdkVersion" <<< "$badging"
grep "SHA-256 digest" <<< "$certs"
