#!/bin/sh
# Every page file under app/qml (the Kante copy aside) is listed in app/CMakeLists.txt. The QML
# tests load pages from the source folder, so a file missing there passes every test, but the
# app has no such page (DistanceCell.qml, 05.12.2026: no focus field on the take).
set -eu
cd "$(dirname "$0")/.."

missing=0
for file in $(cd app && find qml -name '*.qml' -o -name '*.js' | grep -v '^qml/Kante/'); do
    if ! grep -q "^ *$file)\{0,1\}$" app/CMakeLists.txt; then
        echo "not in app/CMakeLists.txt: $file"
        missing=1
    fi
done

# The app holds all pages in one module, where a name stands for one file; the tests take the file
# beside the page. So a type of a name two folders have is another one in the app (CameraPage,
# 16.12.2026: the Sucher did not open on the phone). Pages opened by their path may share one.
for name in $(find app/qml -name '*.qml' -exec basename {} .qml \; | sort | uniq -d); do
    if grep -rqE "(^|[^A-Za-z/.])$name \{" app/qml --include='*.qml'; then
        echo "two files of one name, used as a type: $name"
        missing=1
    fi
done
exit $missing
