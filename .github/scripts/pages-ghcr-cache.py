#!/usr/bin/env python3
"""Materialise the GitHub Pages copy of the binary cache at /cache.

Run in ci.yml's publish-cache job, beside the losos-ghcr-cache server
setup-nix already started there: asking it for each closure hash makes it
pull the signed artifact from GHCR (or answer from what the job's builds
already substituted), and this script copies what it stored into a static
tree -- <hash>.narinfo plus nar/<hash>/<file>, the layout its narinfo URL
lines name -- for handbook.yml to deploy under /cache/.

Like the nix-copy version it replaces, paths cache.nixos.org serves are
left to it, and the largest paths are dropped past the size budget
(PAGES_CACHE_BUDGET_MIB, default 800): a Pages site is capped at 1 GiB.
The copy is signed by the publisher, not here: the script serves the
GHCR artifacts' narinfos with only the unsigned URL field rewritten.

    pages-ghcr-cache.py <out-dir> <store-paths-file> <server-cache-dir>
"""
import os
import shutil
import sys
import urllib.error
import urllib.request
from pathlib import Path


def _hashes(paths_file):
    seen, hashes = set(), []
    for line in Path(paths_file).read_text(encoding="utf-8").splitlines():
        name = line.strip().rsplit("/", 1)[-1]
        store_hash = name.split("-", 1)[0]
        if len(store_hash) == 32 and store_hash not in seen:
            seen.add(store_hash)
            hashes.append(store_hash)
    return hashes


def _upstream(store_hash):
    request = urllib.request.Request(
        f"https://cache.nixos.org/{store_hash}.narinfo", method="HEAD")
    try:
        urllib.request.urlopen(request, timeout=30).close()
        return True
    except (urllib.error.HTTPError, urllib.error.URLError):
        return False


def main(argv):
    if len(argv) != 4:
        print("usage: pages-ghcr-cache.py <out-dir> <store-paths-file> <server-cache-dir>",
              file=sys.stderr)
        return 2
    out, server_cache = Path(argv[1]), Path(argv[3])
    if out.exists():
        shutil.rmtree(out)
    out.mkdir(parents=True)
    port = os.environ.get("LOSOS_GHCR_CACHE_PORT") or "8787"
    budget = int(os.environ.get("PAGES_CACHE_BUDGET_MIB") or "800") * 1024 * 1024

    entries, misses = [], []
    for store_hash in _hashes(argv[2]):
        try:
            with urllib.request.urlopen(
                    f"http://127.0.0.1:{port}/{store_hash}.narinfo", timeout=700):
                pass
        except (urllib.error.HTTPError, urllib.error.URLError):
            misses.append(store_hash)
            continue
        source_info = server_cache / f"{store_hash}.narinfo"
        if not source_info.is_file():
            misses.append(store_hash)
            continue
        text = source_info.read_text(encoding="utf-8")
        fields = dict(line.split(": ", 1) for line in text.splitlines() if ": " in line)
        url, size = fields.get("URL", ""), int(fields.get("FileSize") or 0)
        source_nar = server_cache / url
        if not url or not source_nar.is_file():
            misses.append(store_hash)
            continue
        shutil.copyfile(source_info, out / f"{store_hash}.narinfo")
        (out / url).parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source_nar, out / url)
        entries.append({"hash": store_hash, "size": size, "url": url,
                        "name": fields.get("StorePath", "").rsplit("/", 1)[-1] or store_hash})

    def drop(entry):
        for path in (out / f"{entry['hash']}.narinfo", out / entry["url"]):
            path.unlink(missing_ok=True)

    upstream = [e for e in entries if _upstream(e["hash"])]
    for entry in upstream:
        drop(entry)
    kept = [e for e in entries if e not in upstream]
    total = sum(e["size"] for e in kept)
    dropped = []
    for entry in sorted(kept, key=lambda e: e["size"], reverse=True):
        if total <= budget:
            break
        drop(entry)
        total -= entry["size"]
        dropped.append(entry)
    kept = [e for e in kept if e not in dropped]

    (out / "nix-cache-info").write_text(
        "StoreDir: /nix/store\nWantMassQuery: 1\nPriority: 45\n", encoding="utf-8")
    summary = Path(os.environ.get("GITHUB_STEP_SUMMARY") or "/dev/stderr")
    lines = ["## Pages copy of the binary cache (/cache)\n",
             f"{len(kept)} path(s), {total // 1024 // 1024} MiB of NARs; "
             f"{len(upstream)} left to cache.nixos.org; {len(misses)} not pulled from GHCR.\n"]
    if dropped:
        lines.append(f"\nOver the {budget // 1024 // 1024} MiB budget, so these are "
                     "only on the live GHCR cache:\n")
        lines += [f"- {e['name']} ({e['size'] // 1024 // 1024} MiB)" for e in dropped]
    with summary.open("a", encoding="utf-8") as handle:
        handle.write("\n".join(lines) + "\n")
    if dropped:
        print(f"::warning::the Pages copy of the cache left out {len(dropped)} "
              "path(s) over its size budget; see the step summary")
    if misses:
        print(f"::warning::the Pages copy of the cache missed {len(misses)} "
              "path(s) the GHCR server did not answer; see the step summary")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
