#!/usr/bin/env python3
"""The licence texts of the Rust crates in the APK, which MIT, BSD, ISC and Apache-2.0 ask a
binary to carry -> app/third_party/crates.txt. Each text once, with the crates under it.

Run after a change of Cargo.lock; with --check it only compares (the release workflow does).
"""

import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
TARGET = ROOT / "app/third_party/crates.txt"
ANDROID = "aarch64-linux-android"
TEXTS = ("LICEN", "COPYING", "UNLICENSE", "COPYRIGHT", "NOTICE")


def shipped():
    """Names and versions of the crates linked into the app."""
    tree = subprocess.run(
        ["cargo", "tree", "--locked", "-p", "companion_bridge", "--target", ANDROID,
         "-e", "normal", "--prefix", "none", "--format", "{p}"],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout

    return {tuple(line.split()[:2]) for line in tree.splitlines() if line}


def packages():
    meta = subprocess.run(
        ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", ANDROID],
        cwd=ROOT, check=True, capture_output=True, text=True).stdout

    linked = shipped()
    for package in json.loads(meta)["packages"]:
        if package["source"] and (package["name"], "v" + package["version"]) in linked:
            yield package


def licences(package):
    """The licence files beside the crate, else those at the root of its Git workspace."""
    folder = pathlib.Path(package["manifest_path"]).parent
    places = [folder]
    if package["source"].startswith("git+"):
        places += folder.parents
    for place in places:
        files = [f for f in sorted(place.iterdir()) if f.is_file() and f.name.upper().startswith(TEXTS)]
        if files or (place / "Cargo.lock").exists():
            return files

    return []


def collect():
    by_text = {}
    for package in packages():
        title = f"{package['name']} {package['version']} ({package['license']})"
        files = licences(package)
        if not files:
            by_text.setdefault("No licence file in the crate; its licence is named above.", []).append(title)

        for file in files:
            text = file.read_text(errors="replace").replace("\r\n", "\n").strip()
            by_text.setdefault(text, []).append(title)

    parts = ["\n".join(sorted(set(titles))) + "\n\n" + text for text, titles in by_text.items()]
    return ("\n\n" + "=" * 80 + "\n\n").join(sorted(parts)) + "\n"


def main():
    text = collect()
    if sys.argv[1:] != ["--check"]:
        TARGET.write_text(text)
        return 0

    if TARGET.exists() and TARGET.read_text() == text:
        return 0
    print("app/third_party/crates.txt is out of date: run scripts/crate-licences.py", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
