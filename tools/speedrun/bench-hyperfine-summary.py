#!/usr/bin/env python3
"""Markdown table of bench-hyperfine.sh's results.

    bench-hyperfine-summary.py DIR FILES BYTES COLD

DIR holds `order` (one command name per line) and `{warm,cold}-<name>.json`
from hyperfine's --export-json, each with git first and speedrun second.
"""
import json
import statistics
import sys
from pathlib import Path


def stats(result):
    """Mean and spread of wall time, and the largest peak RSS. hyperfine 2
    keeps raw measurements; older versions keep mean and stddev."""
    if "measurements" in result:
        wall = [m["time_wall_clock"]["value"] for m in result["measurements"]]
        rss = max(m["memory_peak_resident"]["value"] for m in result["measurements"])
        return statistics.mean(wall), statistics.pstdev(wall), rss
    return result["mean"], result["stddev"] or 0, max(result.get("memory_usage_byte") or [0])


def fmt(mean, sd):
    return f"{mean * 1e3:.1f} ± {sd * 1e3:.1f} ms" if mean < 1 else f"{mean:.2f} ± {sd:.2f} s"


def main():
    w, files, size, cold = Path(sys.argv[1]), sys.argv[2], int(sys.argv[3]), sys.argv[4] == "1"
    modes = ["warm", "cold"] if cold else ["warm"]
    print(f"Tree: {files} files, {size / 1e6:.1f} MB. Times are mean ± σ; RSS is the peak.\n")
    print("| command | mode | git | speedrun | ratio | git RSS | speedrun RSS |")
    print("|---|---|---|---|---|---|---|")
    slower = []
    for name in (w / "order").read_text().split():
        for m in modes:
            path = w / f"{m}-{name}.json"
            if not path.exists():
                continue
            git, sr = (stats(r) for r in json.loads(path.read_text())["results"])
            ratio = git[0] / sr[0]
            if ratio < 1:
                slower.append(f"{name} ({m})")
            print(
                f"| {name} | {m} | {fmt(git[0], git[1])} | {fmt(sr[0], sr[1])} | {ratio:.2f}x "
                f"| {git[2] / 2**20:.0f} MiB | {sr[2] / 2**20:.0f} MiB |"
            )
    print("\nratio = git time / speedrun time; above 1 means speedrun is faster.")
    print("Slower than git: " + (", ".join(slower) if slower else "none"))


if __name__ == "__main__":
    main()
