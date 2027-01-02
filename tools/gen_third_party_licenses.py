#!/usr/bin/env python3
"""Collect the licences of everything linked into the `openstar` binary.

    python tools/gen_third_party_licenses.py <target triple> <out dir>

Writes to <out dir>, which the release workflow puts in each package:

- `THIRD-PARTY-LICENSES.txt`: every third-party crate the client links for that
  target, with its version, licence expression and source, then the full text of
  each licence and notice file the crates ship. A text several crates share is
  printed once, under the names of all of them.
- `RUST-STANDARD-LIBRARY-LICENSES.html`: the notices of the Rust standard
  library, copied from the toolchain that is active.

Crates published without their licence file take it from `tools/licenses`, where
the files are copies from the crates' own repositories. The script fails when a
crate has no text in either place, so a new dependency cannot be missed.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
TEXTS = ROOT / "tools" / "licenses"
CLIENT = "openstar-client"

# Crates published without a licence file -> its copy in tools/licenses.
MISSING = {
    "clipboard-win": "clipboard-win.txt",
    "dasp_sample": "dasp_sample.txt",
    "ecolor": "egui.txt",
    "egui": "egui.txt",
    "egui-winit": "egui.txt",
    "emath": "egui.txt",
    "epaint": "egui.txt",
    "epaint_default_fonts": "egui.txt",
    "gilrs": "gilrs.txt",
    "gilrs-core": "gilrs.txt",
    "mlua-sys": "mlua-sys.txt",
    "profiling": "profiling.txt",
    "spirv": "spirv.txt",
}

# Build dependencies whose source ends up in the binary: lua-src holds the Lua C code.
LINKED_BUILD_DEPS = {"lua-src"}

# Licence files the name patterns below do not find.
EXTRA_FILES = {"epaint_default_fonts": ["fonts/Hack-Regular.txt"]}

LICENSE_NAME = re.compile(r"^(un)?licen[cs]e|^copying|^copyright|^notice|^(ofl|ufl)\b|[-_]licen[cs]e\b", re.I)
TEXT_SUFFIXES = {".txt", ".md", ".lib", ".lesser"}
CODE_SUFFIXES = {".rs", ".c", ".h", ".toml", ".html", ".svg", ".py", ".json", ".yml", ".yaml", ".sh"}
NOT_LINKED_DIRS = {"tests", "test", "examples", "benches", "target"}


def cargo_metadata(target):
    command = ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", target]
    return json.loads(subprocess.run(command, cwd=ROOT, check=True, stdout=subprocess.PIPE).stdout)


def linked_crates(metadata):
    """The third-party packages reachable from the client, sorted by name and version."""
    packages = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    pending = [i for i, p in packages.items() if p["name"] == CLIENT]
    seen = set()
    while pending:
        package = pending.pop()
        if package in seen:
            continue
        seen.add(package)
        if packages[package]["name"] in LINKED_BUILD_DEPS:
            continue  # its own dependencies only compile the C code
        for dep in nodes[package]["deps"]:
            kinds = {k["kind"] for k in dep["dep_kinds"]}
            # kind None is a normal dependency, the others are "build" and "dev".
            if None in kinds or ("build" in kinds and packages[dep["pkg"]]["name"] in LINKED_BUILD_DEPS):
                pending.append(dep["pkg"])
    crates = [packages[i] for i in seen if packages[i]["source"]]
    return sorted(crates, key=lambda p: (p["name"], p["version"]))


def license_files(crate):
    """The licence and notice files of a crate, nested ones (bundled code, fonts) included."""
    folder = Path(crate["manifest_path"]).parent
    files = []
    for path in sorted(folder.rglob("*")):
        relative = path.relative_to(folder)
        if not path.is_file() or NOT_LINKED_DIRS & {part.lower() for part in relative.parts[:-1]}:
            continue
        if path.suffix.lower() in CODE_SUFFIXES:
            continue
        in_licenses_dir = "licenses" in {part.lower() for part in relative.parts[:-1]}
        if LICENSE_NAME.search(path.name) or (in_licenses_dir and path.suffix.lower() in TEXT_SUFFIXES):
            files.append(path)
    files += [folder / name for name in EXTRA_FILES.get(crate["name"], [])]
    # A crate that ships no licence of its own at the top: nested files only cover what it bundles.
    if not any(path.parent == folder for path in files) and crate["name"] in MISSING:
        files.insert(0, TEXTS / MISSING[crate["name"]])
    return files


def read_text(path):
    text = path.read_bytes().decode("utf-8-sig", errors="replace").replace("\r\n", "\n")
    return "\n".join(line.rstrip() for line in text.split("\n")).strip("\n")


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    target, out = sys.argv[1], Path(sys.argv[2])
    crates = linked_crates(cargo_metadata(target))

    # Whitespace-normalised text -> (text as first seen, crates using it).
    texts = {}
    without = []
    for crate in crates:
        label = f"{crate['name']} {crate['version']}"
        contents = [text for text in map(read_text, license_files(crate)) if text]
        if not contents:
            without.append(f"{label} ({crate['license']}, {crate['repository']})")
        for text in contents:
            users = texts.setdefault(" ".join(text.split()), (text, []))[1]
            if label not in users:
                users.append(label)
    if without:
        sys.exit(
            "No licence text for:\n  " + "\n  ".join(without)
            + "\nAdd a copy from the crate's repository to tools/licenses and list it in MISSING."
        )

    rule = "=" * 80
    lines = [
        "Third-party licences",
        "",
        f"Openstar for {target} contains the crates listed here. Their licence and notice",
        "texts follow the list. Where a crate offers a choice of licences, all of the",
        "texts it ships are included. The Rust standard library's notices are in",
        "RUST-STANDARD-LIBRARY-LICENSES.html, and Openstar's own in LICENSE and NOTICE.md.",
        "",
    ]
    for crate in crates:
        source = crate["repository"] or f"https://crates.io/crates/{crate['name']}"
        lines.append(f"- {crate['name']} {crate['version']}: {crate['license'] or 'see its text'} ({source})")
    for text, users in texts.values():
        lines += ["", rule, "Used by: " + ", ".join(users), rule, "", text]

    out.mkdir(parents=True, exist_ok=True)
    (out / "THIRD-PARTY-LICENSES.txt").write_text("\n".join(lines) + "\n", encoding="utf-8", newline="\n")

    sysroot = subprocess.run(["rustc", "--print", "sysroot"], cwd=ROOT, check=True, stdout=subprocess.PIPE, text=True)
    notices = Path(sysroot.stdout.strip()) / "share" / "doc" / "rust" / "COPYRIGHT-library.html"
    if not notices.is_file():
        sys.exit(f"The toolchain has no standard library notices at {notices}")
    (out / "RUST-STANDARD-LIBRARY-LICENSES.html").write_bytes(notices.read_bytes())
    print(f"{len(crates)} crates, {len(texts)} licence texts written to {out}")


if __name__ == "__main__":
    main()
