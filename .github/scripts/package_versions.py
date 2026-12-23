"""Upstream version numbers: read them out of tags and put them in order.

Used by check-package-freshness.py. A project's tags carry its name, release
candidates, development markers and side projects beside its releases, so each
package names the text its release tags start with, and only that text followed
by a plain version counts as a release.
"""

import re

# A development snapshot: glibc tags the start of 2.45's development as
# 2.44.9000.
SNAPSHOT = 9000


def releases(tags: list[str], prefix: str) -> list[str]:
    """The versions of the release tags among `tags`, dotted, in any order.

    OpenSSH writes 10.6p2 as V_10_6_P2 and curl 8.24.0 as curl-8_24_0.
    """
    pattern = re.compile(re.escape(prefix) + r"(\d+(?:[._]\d+)*)(?:_P(\d+))?")
    found = []
    for tag in tags:
        match = pattern.fullmatch(tag)
        if not match:
            continue
        version = match[1].replace("_", ".")
        if match[2]:
            version += f"p{match[2]}"
        if SNAPSHOT not in key(version):
            found.append(version)
    return found


def key(version: str) -> tuple[int, ...]:
    """Every number of a version, so 7.3.10 sorts after 7.3.9 and p2 after p1.

    Trailing zeros go: 263 and 263.0 are one release.
    """
    numbers = [int(n) for n in re.findall(r"\d+", version)]
    while numbers and numbers[-1] == 0:
        numbers.pop()
    return tuple(numbers)


def newest(versions: list[str], line_of: str | None = None) -> str | None:
    """The newest version, or the newest in the major.minor line of `line_of`."""
    if line_of is not None:
        line = re.findall(r"\d+", line_of)[:2]
        versions = [v for v in versions if re.findall(r"\d+", v)[:2] == line]
    return max(versions, key=key, default=None)


def compare(nixpkgs: str, upstream: str) -> str:
    """Where nixpkgs' version stands against upstream's."""
    ours, theirs = key(nixpkgs), key(upstream)
    if ours == theirs:
        return "up-to-date"
    return "behind" if ours < theirs else "ahead"
