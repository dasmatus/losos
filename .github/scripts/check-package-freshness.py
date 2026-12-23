#!/usr/bin/env python3
"""Check upstream release freshness against the nixpkgs pinned in flake.lock.

The lockfile-update workflow moves the nixpkgs pin on a schedule, but
nixos-unstable itself can lag behind upstream on packages where a delay
matters. This script compares the version the pin provides for a curated set
of system packages with the latest stable upstream release and reports
anything that is behind.

It is a monitor, not an auto-bumper: a lag is usually fixed by a newer nixpkgs
pin, sometimes by an override while nixpkgs catches up. The report is the
input to that decision, and says how old the pin is, because an old pin means
the weekly update stopped.

    check-package-freshness.py            print a markdown report to stdout
    check-package-freshness.py --json     machine-readable report
    check-package-freshness.py --strict   exit 1 if any tracked package lags

Exit status: 0 on success (or no lag without --strict), 1 when --strict finds
lag, 2 on a usage/fetch/evaluation failure.
"""

import argparse
import json
import subprocess
import sys
import time
import urllib.error
import urllib.request
from dataclasses import asdict, dataclass
from pathlib import Path

from package_versions import compare, newest, releases

UA = "losos-package-freshness/1 (+https://github.com/)"

# The pin moves weekly and nixos-unstable's own commit can be a few days old.
STALE_DAYS = 21


@dataclass
class Package:
    attr: str  # nixpkgs attribute
    name: str
    git: str  # upstream repository; its tags are the list of releases
    prefix: str  # what a release tag starts with, before the version
    # Compare within the major.minor line nixpkgs ships. For a project that
    # maintains several lines at once, where nixpkgs picks the long-term one.
    line: bool = False


# Keep this list to packages where a quicker update cycle has clear security or
# stability value on an appliance: the kernel, the init system, core
# crypto/TLS, and core system plumbing. Broader stacks (desktop, language
# runtimes) belong in their own review, not in this daily signal.
KERNEL = Package("linuxPackages_latest.kernel", "Linux kernel", "", "")
PACKAGES = [
    KERNEL,
    Package("systemd", "systemd", "https://github.com/systemd/systemd", "v"),
    Package("openssl", "OpenSSL", "https://github.com/openssl/openssl", "openssl-", line=True),
    Package("curl", "curl", "https://github.com/curl/curl", "curl-"),
    Package("openssh", "OpenSSH", "https://github.com/openssh/openssh-portable", "V_"),
    Package("glibc", "glibc", "https://sourceware.org/git/glibc.git", "glibc-"),
    Package("dbus", "D-Bus", "https://gitlab.freedesktop.org/dbus/dbus.git", "dbus-"),
    Package("util-linux", "util-linux", "https://github.com/util-linux/util-linux", "v"),
    Package("cryptsetup", "cryptsetup", "https://gitlab.com/cryptsetup/cryptsetup.git", "v"),
    Package("kmod", "kmod", "https://github.com/kmod-project/kmod", "v"),
    Package("linux-firmware", "linux-firmware", "https://gitlab.com/kernel-firmware/linux-firmware.git", ""),
]


@dataclass
class Row:
    attr: str
    name: str
    nixpkgs: str | None
    upstream: str | None
    status: str  # up-to-date | behind | ahead | unknown
    note: str = ""


class Failure(Exception):
    pass


def kernel_release() -> str | None:
    """The newest stable kernel, which kernel.org names itself."""
    url = "https://www.kernel.org/releases.json"
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    try:
        with urllib.request.urlopen(req, timeout=30) as r:
            data = json.load(r)
    except (urllib.error.URLError, TimeoutError, json.JSONDecodeError) as e:
        raise Failure(f"fetch {url}: {e}") from e
    return next((r["version"] for r in data["releases"] if r["moniker"] == "stable"), None)


def tags(url: str) -> list[str]:
    """Every tag of a repository, over git: no API, token or rate limit."""
    try:
        p = subprocess.run(
            ["git", "ls-remote", "--tags", "--refs", url],
            capture_output=True,
            text=True,
            timeout=60,
        )
    except subprocess.TimeoutExpired as e:
        raise Failure(f"tags of {url}: no answer in {e.timeout:.0f} s") from e
    if p.returncode != 0:
        raise Failure(f"tags of {url}: {p.stderr.strip()[-200:]}")
    return [line.split("refs/tags/", 1)[1] for line in p.stdout.splitlines()]


def upstream(package: Package, nixpkgs: str | None) -> str | None:
    if package is KERNEL:
        return kernel_release()
    found = releases(tags(package.git), package.prefix)
    version = newest(found, nixpkgs if package.line else None)
    if version is None:
        raise Failure(f"no release tag at {package.git}")
    return version


def nixpkgs_pin(repo: Path) -> tuple[str, int]:
    """The pinned nixpkgs revision and how many days old it is."""
    lock = json.loads((repo / "flake.lock").read_text())
    locked = lock["nodes"]["nixpkgs"]["locked"]
    return locked["rev"], int((time.time() - locked["lastModified"]) // 86400)


def nixpkgs_versions(rev: str, attrs: list[str]) -> dict[str, str | None]:
    # Resolve every requested version in one evaluation so nixpkgs is fetched
    # once, not once per package.
    def nix_get(a: str) -> str:
        # Kernel packages expose the version on .kernel; most others on .version.
        # Quote attr components so names like `linux-firmware` are not parsed as
        # subtraction by Nix.
        path = ".".join(f'"{part}"' for part in a.split("."))
        return (
            f'"{a}" = '
            f'(let p = pkgs.{path}; in p.version or p.kernel.version or "");'
        )

    expr = (
        'let flake = builtins.getFlake "github:NixOS/nixpkgs/' + rev + '"; '
        "pkgs = flake.legacyPackages.x86_64-linux; in { "
        + " ".join(nix_get(a) for a in attrs)
        + " }"
    )
    p = subprocess.run(
        [
            "nix",
            "eval",
            "--json",
            "--extra-experimental-features",
            "nix-command flakes",
            "--expr",
            expr,
        ],
        capture_output=True,
        text=True,
    )
    if p.returncode != 0:
        raise Failure(f"nix eval failed: {p.stderr[-2000:].strip()}")
    try:
        data = json.loads(p.stdout)
    except json.JSONDecodeError as e:
        raise Failure(f"nix eval returned non-JSON: {e}") from e
    return {a: (data.get(a) or None) for a in attrs}


def render_markdown(rows: list[Row], rev: str, age: int) -> str:
    behind = [r for r in rows if r.status == "behind"]
    unknown = [r for r in rows if r.status == "unknown"]
    lines = [
        "## System package freshness",
        "",
        f"Compared the nixpkgs pin in `flake.lock` (`{rev[:12]}`, {age} days old) with current "
        "upstream stable releases for packages where a lag matters on this appliance.",
        "",
        f"**Behind upstream:** {len(behind)}  |  **Unknown/unresolved:** {len(unknown)}  |  **Checked:** {len(rows)}",
        "",
        "| Package | nixpkgs | upstream (stable) | status |",
        "|---|---:|---:|---|",
    ]
    icons = {"up-to-date": "ok", "behind": "**behind**", "ahead": "ahead of check", "unknown": "unknown"}
    for r in rows:
        lines.append(
            f"| `{r.name}` (`{r.attr}`) | `{r.nixpkgs or '?'}` | `{r.upstream or '?'}` | {icons.get(r.status, r.status)}{(' — ' + r.note) if r.note else ''} |"
        )
    lines += [
        "",
        "A `behind` result means the pin carries an older release than upstream. "
        + (
            "The pin itself is old, so start there: the weekly lockfile update "
            "(`lockfile-updates.yml`) has not landed. "
            if age > STALE_DAYS
            else "The pin is recent, so nixos-unstable has most likely not packaged the "
            "release yet, and the next weekly lockfile update picks it up. "
        )
        + "When an update cannot wait, carry a targeted override and drop it once "
        "nixpkgs catches up.",
        "OpenSSL is compared within the release line nixpkgs ships.",
        "",
        "_Generated by `.github/workflows/package-freshness.yml` / `.github/scripts/check-package-freshness.py`._",
    ]
    return "\n".join(lines) + "\n"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--repo", default=".", help="repository root (default: .)")
    ap.add_argument("--json", action="store_true", help="emit JSON instead of markdown")
    ap.add_argument("--strict", action="store_true", help="exit 1 if any package is behind upstream")
    args = ap.parse_args()
    repo = Path(args.repo).resolve()

    try:
        rev, age = nixpkgs_pin(repo)
    except Exception as e:
        print(f"package-freshness: cannot read nixpkgs rev: {e}", file=sys.stderr)
        return 2

    attrs = [p.attr for p in PACKAGES]
    nix_note = ""
    try:
        nix_versions = nixpkgs_versions(rev, attrs)
    except Exception as e:
        nix_versions = {a: None for a in attrs}
        nix_note = f"nix eval failed: {e}"

    rows: list[Row] = []
    for package in PACKAGES:
        attr, name = package.attr, package.name
        note = nix_note
        nix_ver = nix_versions.get(attr)
        try:
            up_ver = upstream(package, nix_ver)
        except Failure as e:
            up_ver = None
            note = (note + "; " if note else "") + str(e)
        if nix_ver and up_ver:
            status = compare(nix_ver, up_ver)
        else:
            status = "unknown"
            if not nix_ver and not nix_note:
                note = (note + "; " if note else "") + f"no version from nixpkgs attr {attr}"
        rows.append(Row(attr=attr, name=name, nixpkgs=nix_ver, upstream=up_ver, status=status, note=note))
        print(f"{name}: nixpkgs={nix_ver} upstream={up_ver} -> {status}{(' ('+note+')') if note else ''}", file=sys.stderr)

    payload = {"nixpkgs_rev": rev, "nixpkgs_age_days": age, "rows": [asdict(r) for r in rows]}
    if args.json:
        print(json.dumps(payload, indent=2))
    else:
        print(render_markdown(rows, rev, age))

    if args.strict and any(r.status == "behind" for r in rows):
        return 1
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except Failure as e:
        print(f"package-freshness: {e}", file=sys.stderr)
        raise SystemExit(2)
