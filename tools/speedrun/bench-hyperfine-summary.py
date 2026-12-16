#!/usr/bin/env python3
"""Markdown table of bench-hyperfine.sh's results, by percentile.

    bench-hyperfine-summary.py DIR FILES BYTES COLD

DIR holds `order` (one command name per line) and `{warm,cold}-<name>.json`
from hyperfine's --export-json, each with git first and speedrun second.
Every cell is git's time against speedrun's at one percentile of the runs.
"""
import json
import sys
from pathlib import Path

PERCENTILES = (25, 50, 98, 99)


def walls(result):
    """Wall times of every run. hyperfine 2 keeps raw measurements; older
    versions keep `times`."""
    if "measurements" in result:
        return sorted(m["time_wall_clock"]["value"] for m in result["measurements"])
    return sorted(result["times"])


def peak_rss(result):
    if "measurements" in result:
        return max(m["memory_peak_resident"]["value"] for m in result["measurements"])
    return max(result.get("memory_usage_byte") or [0])


def percentile(xs, p):
    """Linear interpolation between closest ranks, numpy's default. With
    few runs the high percentiles are close to the slowest run."""
    at = (len(xs) - 1) * p / 100
    lo = int(at)
    hi = min(lo + 1, len(xs) - 1)
    return xs[lo] + (xs[hi] - xs[lo]) * (at - lo)


def fmt(t):
    return f"{t * 1e3:.1f} ms" if t < 1 else f"{t:.2f} s"


def main():
    w, files, size, cold = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3]), sys.argv[4] == "1"
    modes = ["warm", "cold"] if cold else ["warm"]
    print(f"Tree: {files} files, {size / 1e6:.1f} MB. Each cell is git / speedrun at that percentile.\n")
    heads = " | ".join(f"p{p}" for p in PERCENTILES)
    print(f"| command | mode | runs | {heads} | git RSS | speedrun RSS |")
    print("|---|---|---|" + "---|" * len(PERCENTILES) + "---|---|")
    slower = []
    for name in (w / "order").read_text().split():
        for m in modes:
            path = w / f"{m}-{name}.json"
            if not path.exists():
                continue
            git, sr = json.loads(path.read_text())["results"]
            gw, sw = walls(git), walls(sr)
            cells = []
            for p in PERCENTILES:
                g, s = percentile(gw, p), percentile(sw, p)
                if s >= g:
                    slower.append(f"{name} {m} p{p}")
                cells.append(f"{fmt(g)} / {fmt(s)}")
            print(
                f"| {name} | {m} | {len(sw)} | " + " | ".join(cells)
                + f" | {peak_rss(git) / 2**20:.0f} MiB | {peak_rss(sr) / 2**20:.0f} MiB |"
            )
    print("\nA speedrun time at or above git's at any percentile counts as slower.")
    print("Slower than git: " + (", ".join(slower) if slower else "none"))


if __name__ == "__main__":
    main()
