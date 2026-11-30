#!/usr/bin/env python3
# /// script
# dependencies = ["pyyaml"]
# ///
"""Loads the exports a test wrote with PyYAML, as the VFX pipeline does (Lastenheft, Abnahme).

Usage: EXPORT_DIR=<dir> cargo test -p companion-vfx -- --ignored
       pipx run scripts/check-take-yaml.py <dir>
Free text must load as text: YAML 1.1 turns `no`, `1:30` or a date into other types.
"""
import glob
import sys
import zipfile

import yaml


def text_fields(doc):
    setup = doc["einstellung"]
    return [setup["szene"], setup["einstellung"], doc["hero"]["shutter"], doc["notizen"]]


def main():
    folder = sys.argv[1]
    files = glob.glob(f"{folder}/*.yaml")
    if not files:
        sys.exit(f"no take.yaml in {folder}")

    for path in files:
        with open(path, encoding="utf-8") as f:
            doc = yaml.safe_load(f)
        for value in text_fields(doc):
            if not isinstance(value, str):
                sys.exit(f"{path}: {value!r} loads as {type(value).__name__}")

    with zipfile.ZipFile(f"{folder}/run.zip") as zf:
        bad = zf.testzip()
        if bad:
            sys.exit(f"run.zip: broken entry {bad}")
        for name in zf.namelist():
            if name.endswith("take.yaml"):
                yaml.safe_load(zf.read(name))

    print(f"check-take-yaml: {len(files)} files and run.zip load")


if __name__ == "__main__":
    main()
