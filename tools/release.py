"""The release steps for Prism Power.

    python tools/release.py check          the version is the same everywhere it is written
    python tools/release.py bump 0.2.0     set a new version everywhere
    python tools/release.py build          run every check, then make an installer that isn't signed
    python tools/release.py build --sign   the same, with the program and the installer signed and timestamped
    python tools/release.py try            only an installer that isn't signed, from the files as they are, for testing

`make-release.bat`, beside this file, runs the last one with a double-click.

`build` works only from a commit that is on GitHub's main branch, with nothing changed since, so that the installer is
always the published source. It stops at the first failure, and writes to release/<version>/:

    Prism-Power-<version>-windows-x64-setup.exe, the same name with .sha256, and RELEASE-NOTES.md

Then it prints the address of a filled-in GitHub release form. Nothing is published until a person attaches the two files
there and chooses Publish.

Only --sign signs, through tools/sign_windows.py. The signing account comes from the environment and `az login`, so nothing
about it is in the repository.
"""

import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path
from urllib.parse import urlencode

ROOT = Path(__file__).resolve().parent.parent
APP = ROOT / "app" / "src-tauri"
UI = ROOT / "app" / "ui"
SIGN = ROOT / "tools" / "sign_windows.py"
CHANGELOG = ROOT / "CHANGELOG.md"
CITATION = ROOT / "CITATION.cff"
PAGE = "https://github.com/jasonswrench-beep/Prism-Power"
# Where the version is written, and how. The first match in each file is the one.
WRITTEN = {
    ROOT / "Cargo.toml": r'^(version = ")([^"]+)(")',
    APP / "Cargo.toml": r'^(version = ")([^"]+)(")',
    APP / "tauri.conf.json": r'("version": ")([^"]+)(")',
    UI / "package.json": r'("version": ")([^"]+)(")',
    CITATION: r'^(version: ")([^"]+)(")',
}


def read(path):
    return path.read_text(encoding="utf-8")


def write(path, text):
    path.write_text(text, encoding="utf-8", newline="\n")


def run(title, command, cwd=ROOT, env=None):
    print(f"\n== {title}", flush=True)
    # npm is a .cmd file on Windows, which only starts by its full name.
    command = [shutil.which(command[0]) or command[0], *map(str, command[1:])]
    if subprocess.run(command, cwd=cwd, env=env).returncode:
        sys.exit(f"Stopped: {title} failed.")


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True, text=True, encoding="utf-8").stdout.strip()


def check():
    found = {p.relative_to(ROOT).as_posix(): re.search(how, read(p), re.M)[2] for p, how in WRITTEN.items()}
    if len(set(found.values())) > 1:
        sys.exit("The version differs:\n" + "\n".join(f"  {v}  {p}" for p, v in found.items()) + "\nRun: python tools/release.py bump <version>")
    version = next(iter(found.values()))
    notes(version)
    print(f"Version {version} everywhere, with its notes in CHANGELOG.md.")
    return version


def notes(version):
    found = re.search(rf"^## {re.escape(version)}\b[^\n]*\n(.*?)(?=^## |\Z)", read(CHANGELOG), re.M | re.S)
    if not found:
        sys.exit(f"CHANGELOG.md has no '## {version}' section. Write it first.")
    return found[1].strip() + "\n"


def bump(new):
    if not re.fullmatch(r"\d+\.\d+\.\d+", new):
        sys.exit(f"{new} isn't a version like 1.2.3.")
    for path, how in WRITTEN.items():
        write(path, re.sub(how, lambda m: m[1] + new + m[3], read(path), count=1, flags=re.M))
    run("Core lock file", ["cargo", "update", "--workspace", "--offline"])
    run("App lock file", ["cargo", "update", "--workspace", "--offline"], cwd=APP)
    run("Interface lock file", ["npm", "install", "--package-lock-only", "--silent"], cwd=UI)
    check()


def published_source():
    if git("status", "--porcelain"):
        sys.exit("Not built: some files have changes that aren't committed. Run `git status` to see them.")
    git("fetch", "--quiet", "origin", "main")
    head = git("rev-parse", "HEAD")
    if head != git("rev-parse", "origin/main"):
        sys.exit("Not built: this copy isn't the same as main on GitHub. Run: git checkout main, then git pull")
    return head


def without_paths():
    """Tells the compiler to leave this computer's folder names out of the program."""
    home = Path.home()
    places = {home: "home", Path(os.environ.get("CARGO_HOME", home / ".cargo")): "cargo", ROOT: "src"}
    flags = [f"--remap-path-prefix={place}={name}" for place, name in places.items()]  # the last match wins
    return {**os.environ, "CARGO_ENCODED_RUSTFLAGS": "\x1f".join(flags)}


def check_no_paths(program):
    data = program.read_bytes().lower()
    for place in (Path.home(), ROOT):
        for form in (str(place), place.as_posix()):
            if any(form.lower().encode(code) in data for code in ("utf-8", "utf-16-le")):
                sys.exit(f"Stopped: {program.name} contains the name of a folder on this computer ({form}).")
    print("No folder names from this computer are in the program.")


def make(version, sign):
    config = {}
    if sign:
        config = {"bundle": {"windows": {"signCommand": {"cmd": sys.executable, "args": ["-I", str(SIGN), "--description", "Prism Power", "%1"]}}}}
    made = APP / "target" / "release"
    shutil.rmtree(made / "bundle" / "nsis", ignore_errors=True)  # an older installer must not be picked up
    settings = ROOT / "target" / "release-settings.json"
    settings.parent.mkdir(exist_ok=True)
    write(settings, json.dumps(config))
    # Started through node: node_modules/.bin holds a different file for Windows than for other systems.
    run("Installer", ["node", UI / "node_modules" / "@tauri-apps" / "cli" / "tauri.js", "build", "--bundles", "nsis", "--config", settings, "--", "--locked"], cwd=APP, env=without_paths())
    check_no_paths(made / "prism-power-app.exe")

    out = ROOT / "release" / version
    out.mkdir(parents=True, exist_ok=True)
    setup = out / f"Prism-Power-{version}-windows-x64-setup.exe"
    [built] = (made / "bundle" / "nsis").glob("*-setup.exe")
    shutil.copy2(built, setup)
    if sign:
        # Only the installer: Tauri signs the program, packs it, then puts an unsigned copy back in the build folder.
        run("Signature", [sys.executable, "-I", SIGN, "--check", setup])
    digest = hashlib.sha256(setup.read_bytes()).hexdigest()
    write(out / f"{setup.name}.sha256", f"{digest}  {setup.name}\n")
    write(out / "RELEASE-NOTES.md", notes(version))
    print(f"\n{'Signed' if sign else 'NOT SIGNED, for testing only'}: {setup}\nSHA-256: {digest}")
    return out


def build(sign):
    version = check()
    head = published_source()
    if sign:
        run("Everything signing needs", [sys.executable, "-I", SIGN, "--ready"])
    run("Core tests, against R", ["cargo", "test", "--locked"])
    run("Interface packages", ["npm", "ci", "--no-audit", "--no-fund"], cwd=UI)
    run("Interface tests", ["npm", "test"], cwd=UI)
    run("App tests", ["cargo", "test", "--locked"], cwd=APP)
    run("License notices", [sys.executable, "tools/notices.py", "--check"])
    out = make(version, sign)
    if git("status", "--porcelain"):
        sys.exit("Stopped: the build changed files in the repository, so the installer may not match the source.")
    if sign:
        form = urlencode({"tag": f"v{version}", "target": head, "title": f"Prism Power {version}", "body": notes(version)})
        print(f"\nTo publish, open this address, attach the .exe and .sha256 files from {out}, and choose Publish release:\n{PAGE}/releases/new?{form}")


if __name__ == "__main__":
    match sys.argv[1:]:
        case ["check"]:
            check()
        case ["bump", new]:
            bump(new)
        case ["build"]:
            build(sign=False)
        case ["build", "--sign"]:
            build(sign=True)
        case ["try"]:
            make(check(), sign=False)
        case _:
            sys.exit(__doc__)
