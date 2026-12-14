"""Generate THIRD_PARTY_NOTICES.txt for binary distributions.

Collects every third-party Rust crate linked into the Windows and Android builds (via
`cargo metadata`), groups them by licence text found in each crate's source directory
(LICENSE*, COPYING*, NOTICE*), and appends the bundled fonts and Android libraries.

Usage: python scripts/gen-third-party-notices.py [output]   (default: THIRD_PARTY_NOTICES.txt)
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PLATFORMS = ["x86_64-pc-windows-msvc", "aarch64-linux-android"]
PREFIXES = ("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE")


MIT_TEXT = """MIT License

Copyright (c) the respective crate authors (see each crate's Cargo.toml / repository)

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and
associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT
NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES
OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN
CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE."""


def metadata(platform):
    out = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--filter-platform", platform],
        cwd=ROOT, capture_output=True, check=True,
    ).stdout
    return json.loads(out)


def main():
    output = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "THIRD_PARTY_NOTICES.txt"
    packages = {}
    for platform in PLATFORMS:
        m = metadata(platform)
        used = {n["id"] for n in m["resolve"]["nodes"]}
        for p in m["packages"]:
            if p["id"] in used and p["source"] is not None:  # skip workspace crates
                packages[(p["name"], p["version"])] = p

    groups = {}  # licence text -> list of "name version (SPDX)"
    missing = []
    for (name, version), p in sorted(packages.items()):
        pdir = pathlib.Path(p["manifest_path"]).parent
        texts = []
        for f in sorted(pdir.iterdir()):
            if f.is_file() and f.name.upper().startswith(PREFIXES):
                texts.append(f"--- {f.name} ---\n" + f.read_text(encoding="utf-8", errors="replace").strip())
        label = f"{name} {version} ({p.get('license') or 'see licence file'})"
        if texts:
            groups.setdefault("\n\n".join(texts), []).append(label)
        else:
            missing.append(label)

    lines = [
        "THIRD-PARTY NOTICES - Gloamgrid",
        "=" * 72,
        "Gloamgrid includes the third-party software and assets listed below.",
        "Each is used under the licence reproduced with it.",
        "",
        "FONTS",
        "-----",
        "VT323 - Copyright 2011, The VT323 Project Authors (Peter Hull). SIL Open Font License 1.1.",
        "Silkscreen - Copyright 2001 The Silkscreen Project Authors (Jason Kottke). SIL Open Font License 1.1.",
        "Atkinson Hyperlegible - Copyright 2020 Braille Institute of America, Inc. SIL Open Font License 1.1.",
        "Full licence texts: OFL-VT323.txt, OFL-Silkscreen.txt and OFL-Atkinson.txt (shipped alongside / in assets/fonts).",
        "",
        "ANDROID LIBRARIES (APK only)",
        "----------------------------",
        "AndroidX (games-activity, appcompat, core, lifecycle, etc.) and Kotlin standard library -",
        "Copyright The Android Open Source Project / JetBrains s.r.o.; Apache License 2.0",
        "(https://www.apache.org/licenses/LICENSE-2.0).",
        "",
        f"RUST CRATES ({len(packages)} packages)",
        "-" * 72,
    ]
    for text, labels in sorted(groups.items(), key=lambda kv: kv[1][0]):
        lines.append("")
        lines.append("=" * 72)
        lines.extend(labels)
        lines.append("=" * 72)
        lines.append(text)
    if missing:
        lines.append("")
        lines.append("=" * 72)
        lines.append("Crates without a licence file in their published source (licensed as declared, SPDX):")
        lines.extend(missing)
    # Standard licence texts for crates that declare SPDX licences without shipping the files.
    apache = next((t for t in groups if "Apache License" in t and "Version 2.0" in t and "TERMS AND CONDITIONS" in t), None)
    lines += ["", "=" * 72, "STANDARD LICENCE TEXTS (apply to the crates listed above without licence files)", "=" * 72, MIT_TEXT]
    if apache:
        lines += ["", apache]
    output.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{output}: {len(packages)} crates, {len(groups)} distinct licence texts, {len(missing)} without files")


if __name__ == "__main__":
    main()
