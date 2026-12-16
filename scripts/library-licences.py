#!/usr/bin/env python3
"""The licence texts of what is built into Qt and into Rust's standard library, which the APK
carries with them -> app/third_party/qt.txt and rust-std.txt. Each text once, with its parts.

Run on the owner's machine after a new version of Qt (its SBOM names the parts) or Rust. It takes
more parts than a build uses rather than missing one: only those that cannot be in the APK are out.

  Qt's SBOM (~/Qt/<version>/android_arm64_v8a/sbom)       part, version, licence, copyright
  Arch's qt6-base and licenses (/usr/share/licenses)      the licences' texts
  Rust's own list (share/doc/rust/COPYRIGHT.html)         parts of the library with their texts
"""

import html
import json
import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "app/third_party"
HOME = pathlib.Path.home()
QT = HOME / "Qt/6.11.3/android_arm64_v8a/sbom"
QT_MODULES = ("qtbase", "qtdeclarative", "qtmultimedia", "qtsvg")
# Tests, the SQL driver, the FFmpeg backend and spatial audio are not in the APK; Direct3D is Windows'.
QT_OUT = re.compile(r"^(Test|QSQLite|FFmpeg|BundledResonance)|d3d12|cmake")
TEXTS = [pathlib.Path("/usr/share/licenses/qt6-base"), pathlib.Path("/usr/share/licenses/spdx"),
         ROOT / "scripts/licences"]
TOOLCHAIN = HOME / ".local/share/klappe-companion-rust/rustup/toolchains/stable-x86_64-unknown-linux-gnu"
RUST = TOOLCHAIN / "share/doc/rust"
# The crates inside the Android library (lib/rustlib/aarch64-linux-android/lib).
RUST_CRATES = ("addr2line", "adler2", "cfg-if", "gimli", "hashbrown", "libc", "memchr", "miniz_oxide",
               "object", "rustc-demangle")
RULE = "\n\n" + "=" * 80 + "\n\n"


def text_file(name):
    files = (folder / f"{name}.txt" for folder in TEXTS)
    return next((f for f in files if f.exists()), None)


def chosen(licence):
    """The ids that hold of an SPDX expression; of `A OR B` the first whose text is there."""
    for term in re.sub(r"[()]", "", licence).split(" AND "):
        options = term.split(" OR ")
        yield next((o for o in options if text_file(o)), options[0])


def licence_text(name):
    file = text_file(name)
    if not file:
        sys.exit(f"no text of the licence {name}: put it into scripts/licences/{name}.txt")
    return file.read_text(errors="replace").strip()


def qt():
    parts, names = {}, set()
    for module in QT_MODULES:
        sbom = json.loads((QT / f"{module}-6.11.3.spdx.json").read_text())
        for package in sbom["packages"]:
            name = package["name"]
            third_party = "_Attribution_" in name or name.startswith("Bundled")
            if not third_party or QT_OUT.search(name):
                continue
            title = name.split("_Attribution_")[-1].removeprefix("Bundled")
            licence = package["licenseConcluded"]
            names.update(chosen(licence))
            parts[title.lower()] = f"{title} {package['versionInfo']}\n{licence}\n{package['copyrightText'].strip()}"

    head = "What Qt 6.11.3 is built with, its licence and copyright; the licences' texts follow.\n\n"
    texts = [f"{name}\n\n{licence_text(name)}" for name in sorted(names)]
    return head + "\n\n".join(parts[k] for k in sorted(parts)) + RULE + RULE.join(texts) + "\n"


def plain(markup):
    text = html.unescape(re.sub(r"<[^>]+>", "", markup))
    return re.sub(r"\n\s*\n\s*", "\n\n", text).strip()


def newest(page, crate):
    found = re.findall(rf"<h3>📦 {crate}-([\d.]+)</h3>(.*?)(?=<h3>|\Z)", page, re.S)
    if not found:
        sys.exit(f"{crate} is not in Rust's list")
    return max(found, key=lambda f: [int(n) for n in f[0].split(".")])


def rust():
    library = (RUST / "COPYRIGHT-library.html").read_text()
    own = library[library.index("<h2 id=\"in-tree-files\""):library.index("<h2 id=\"out-of-tree-dependencies\"")]
    page = (RUST / "COPYRIGHT.html").read_text()

    by_text = {}
    for crate in RUST_CRATES:
        version, body = newest(page, crate)
        for text in re.findall(r"<pre>(.*?)</pre>", body, re.S):
            by_text.setdefault(html.unescape(text).strip(), []).append(f"{crate} {version}")

    parts = ["\n".join(sorted(set(crates))) + "\n\n" + text for text, crates in by_text.items()]
    names = ("MIT", "Apache-2.0", "Unicode-3.0")
    texts = [f"{name}\n\n{licence_text(name)}" for name in names]
    version = subprocess.run([TOOLCHAIN / "bin/rustc", "--version"], check=True, capture_output=True, text=True).stdout.split()[1]
    return f"The standard library of Rust {version}:\n\n" + plain(own) + RULE + RULE.join(sorted(parts) + texts) + "\n"


def main():
    (OUT / "qt.txt").write_text(qt())
    (OUT / "rust-std.txt").write_text(rust())


if __name__ == "__main__":
    main()
