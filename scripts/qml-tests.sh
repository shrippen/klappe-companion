#!/bin/sh
# QML tests (app/tests) against the bridge double, offscreen. Needs qt6-declarative and kirigami.
# Qt 6's runner is not on PATH (/usr/bin/qmltestrunner may be Qt 5's).
set -eu
cd "$(dirname "$0")/.."
scripts/qml-files.test.sh
scripts/glyphs.test.sh
scripts/release.test.sh
export QT_QPA_PLATFORM=offscreen
exec /usr/lib/qt6/bin/qmltestrunner -import app/qml -import app/tests -input app/tests "$@"
