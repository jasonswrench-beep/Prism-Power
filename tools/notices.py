"""Collects the licenses of everything built into the Windows app, in docs/third-party-notices.txt.

    python tools/notices.py            write the file
    python tools/notices.py --check    fail if the file is out of date

It reads the packages Cargo and npm have already fetched, and stops at a license that isn't on the permissive list below.
The installer puts the file beside the program.
"""

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "docs" / "third-party-notices.txt"
UI = ROOT / "app" / "ui"
# MPL-2.0 covers its own files only: they are used unchanged, and their source is public at the address given.
FINE = {"MIT", "MIT-0", "Apache-2.0", "BSD-1-Clause", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0", "0BSD", "CC0-1.0", "Unlicense", "BSL-1.0", "MPL-2.0"}
TEXTS = re.compile(r"^(licen[sc]e|copying|unlicense|notice)", re.I)


def allowed(expression):
    """Whether the license can be met with permissive terms alone. OR needs one side, AND needs both."""
    words = re.findall(r"\(|\)|[^\s()]+", expression.replace("/", " OR "))
    python = " ".join({"OR": "or", "AND": "and", "(": "(", ")": ")"}.get(w, str(w in FINE)) for w in words if w not in ("WITH", "LLVM-exception"))
    return eval(python)  # only True, False, and, or and brackets can be in it


def texts(folder, named=None):
    files = {p for p in folder.iterdir() if p.is_file() and TEXTS.match(p.name)}
    if named:
        files.add(folder / named)
    return [p.read_text(encoding="utf-8", errors="replace").replace("\r\n", "\n").strip() for p in sorted(files)]


def crates():
    asked = ["cargo", "metadata", "--locked", "--format-version", "1", "--filter-platform", "x86_64-pc-windows-msvc"]
    data = json.loads(subprocess.run(asked, cwd=ROOT / "app" / "src-tauri", check=True, capture_output=True, text=True, encoding="utf-8").stdout)
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    todo, seen = [data["resolve"]["root"]], set()
    while todo:
        this = todo.pop()
        if this not in seen:
            seen.add(this)
            # What only builds or tests the app isn't in it.
            todo += [d["pkg"] for d in nodes[this]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]
    for p in data["packages"]:
        if p["id"] in seen and "Jason S. Wrench" not in p["authors"]:
            yield p["name"], p["version"], p["license"] or "", p["repository"] or "", texts(Path(p["manifest_path"]).parent, p["license_file"])


def packages():
    lock = json.loads((UI / "package-lock.json").read_text(encoding="utf-8"))["packages"]
    for place, p in lock.items():
        if place and not p.get("dev"):
            folder = UI / place
            about = json.loads((folder / "package.json").read_text(encoding="utf-8"))
            where = about.get("repository", "")
            yield about["name"], about["version"], about["license"], where if isinstance(where, str) else where.get("url", ""), texts(folder)


def notices():
    found = sorted({(n, v): (n, v, lic, url, tuple(t)) for n, v, lic, url, t in [*crates(), *packages()]}.values())
    bad = [f"{n} {v}: {lic or 'no license named'}" for n, v, lic, _, _ in found if not allowed(lic or "none")]
    if bad:
        sys.exit("Not on the permissive list:\n  " + "\n  ".join(bad))
    font = (UI / "src/assets/fonts/Inter-OFL.txt").read_text(encoding="utf-8").replace("\r\n", "\n").strip()
    # Most packages share a few texts, so each text is printed once, after the packages that use it.
    users = {}
    for n, v, *_, own in found:
        for t in own:
            users.setdefault(t, []).append(f"{n} {v}")
    out = ["Prism Power includes the work of others. Each part is listed with its license, and the license texts follow.", ""]
    out += [f"{n} {v} | {lic} | {url}" for n, v, lic, url, _ in found]
    out += ["Inter font | OFL-1.1 | https://github.com/rsms/inter"]
    for t, who in [*sorted(users.items(), key=lambda x: x[1]), (font, ["Inter font"])]:
        out += ["", "=" * 100, ", ".join(who), "", t]
    return "\n".join(line.rstrip() for line in "\n".join(out).split("\n")) + "\n", len(found)


if __name__ == "__main__":
    text, count = notices()
    if sys.argv[1:] == ["--check"]:
        if OUT.read_text(encoding="utf-8") != text:
            sys.exit("docs/third-party-notices.txt is out of date. Run: python tools/notices.py")
    else:
        OUT.write_text(text, encoding="utf-8", newline="\n")
    print(f"{count} packages, all under permissive licenses.")
