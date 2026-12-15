# What Klappe Companion contains

Klappe Companion itself is under the MIT licence (`LICENSE` in the repository). The APK also
carries the following, each under its own licence. The texts are in this folder and in the APK
(Qt resources `:/licences`); the fonts' texts are beside the fonts (`app/qml/Kante/fonts`).

| What | Licence | Source |
|---|---|---|
| Qt 6.11.3 (Base, Declarative, Multimedia, ShaderTools, SVG), dynamically linked | LGPL 3 (`LGPL-3.0.txt`, with `GPL-3.0.txt`) | https://download.qt.io/archive/qt/6.11/6.11.3/ |
| KDE Frameworks 6.30.0 (KCoreAddons, Kirigami), dynamically linked | LGPL 3 | https://invent.kde.org/frameworks |
| QtKeychain 0.17.0, statically linked | BSD 3-Clause (`qtkeychain/COPYING`) | https://github.com/frankosterfeld/qtkeychain |
| LLVM's libc++ and libomp, from the Android NDK 27.2 | Apache 2.0 with LLVM exception (`LLVM.txt`) | https://android.googlesource.com/toolchain/llvm-project |
| AndroidX Core 1.17.0 and what it needs | Apache 2.0 (text in `crates.txt`) | https://android.googlesource.com/platform/frameworks/support |
| Rust crates | MIT, Apache 2.0, BSD, ISC, Zlib, Unlicense, Unicode (`crates.txt`) | https://crates.io |
| Rajdhani, JetBrains Mono, Bravura (fonts) | SIL OFL 1.1 | `app/qml/Kante/fonts` |

Qt and KDE Frameworks are unmodified. To run the app with your own build of them, build the APK
with `scripts/build-android.sh` (`RELEASE.md`) and sign it with your own key.
