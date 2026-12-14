#!/usr/bin/env python3
"""Cold recreation benchmark: rebuild this repository's full history
from scratch, git vs speedrun, percentile-reporting.

Two recreations per rep, order alternated between reps:
  full:   git clone --mirror --no-local (every ref, bare)
          vs speedrun init + import-git (every branch a workspace,
          every workspace checked out)
  single: git clone --no-local (main + worktree)
          vs speedrun init + import-git of a single-branch bare
          fixture (main + worktree)

Every rep starts from wiped destinations (cold store, cold cache,
no reuse). BENCH_REPS (default 13) sets the rep count; percentiles
are nearest-rank, so at small n p95/p99 approach the max.
"""
import os
import shutil
import subprocess
import sys
import tempfile
import time
from pathlib import Path

def find_speedrun() -> str:
    """argv[1], else $SPEEDRUN, else this checkout's release build, else
    `speedrun` on PATH."""
    if len(sys.argv) > 1:
        return sys.argv[1]
    if os.environ.get("SPEEDRUN"):
        return os.environ["SPEEDRUN"]
    built = Path(__file__).resolve().parent / "speedrun" / "target" / "release" / "speedrun"
    if built.is_file():
        return str(built)
    found = shutil.which("speedrun")
    if found:
        return found
    sys.exit(
        "speedrun not found: run `cargo build --release` in tools/speedrun/speedrun, "
        "or pass the binary as the first argument or in $SPEEDRUN"
    )


# The repository this script sits in, unless BENCH_SRC names another.
SRC = os.environ.get("BENCH_SRC", str(Path(__file__).resolve().parents[2]))
SPEEDRUN = find_speedrun()
REPS = int(os.environ.get("BENCH_REPS", "13"))
WORK = Path(os.environ.get("BENCH_WORK", str(Path(tempfile.gettempdir()) / "speedrun-recreate-bench")))


def run(cmd, cwd=None):
    out = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if out.returncode != 0:
        raise RuntimeError(f"{cmd} failed:\n{out.stdout[-2000:]}\n{out.stderr[-2000:]}")
    return out


def timed(fn):
    start = time.perf_counter()
    fn()
    return (time.perf_counter() - start) * 1000


def percentile(samples, pct):
    ordered = sorted(samples)
    rank = max(1, -(-pct * len(ordered) // 100))
    return ordered[min(rank, len(ordered)) - 1]


def dir_bytes(path: Path) -> int:
    total = 0
    for root, _dirs, files in os.walk(path):
        for f in files:
            try:
                total += os.path.getsize(os.path.join(root, f))
            except OSError:
                pass
    return total


def wipe(path: Path):
    if path.exists():
        shutil.rmtree(path)


def main():
    WORK.mkdir(parents=True, exist_ok=True)
    # Built fresh each run: a fixture left by a failed push (or from
    # another BENCH_SRC) would be empty or stale.
    single_bare = WORK / "single.git"
    wipe(single_bare)
    run(["git", "init", "-q", "--bare", "--initial-branch=main", str(single_bare)])
    run(["git", "-C", SRC, "push", "-q", str(single_bare), "main:main"])

    keys = ["git_full_ms", "sr_full_ms", "git_single_ms", "sr_single_ms"]
    collected = {k: [] for k in keys}
    sizes = {}

    def git_full():
        dst = WORK / "git-full.git"
        wipe(dst)
        run(["git", "clone", "-q", "--mirror", "--no-local", SRC, str(dst)])
        if "git_full" not in sizes:
            sizes["git_full"] = dir_bytes(dst)
        wipe(dst)

    def sr_full():
        dst = WORK / "sr-full"
        wipe(dst)
        dst.mkdir(parents=True)
        run([SPEEDRUN, "init"], cwd=dst)
        out = run([SPEEDRUN, "import-git", SRC], cwd=dst)
        assert "16 branch" in out.stdout or "branch" in out.stdout, out.stdout[-500:]
        if "sr_full" not in sizes:
            sizes["sr_full"] = dir_bytes(dst)
        wipe(dst)

    def git_single():
        dst = WORK / "git-single"
        wipe(dst)
        run(["git", "clone", "-q", "--no-local", SRC, str(dst)])
        if "git_single" not in sizes:
            sizes["git_single"] = dir_bytes(dst)
        wipe(dst)

    def sr_single():
        dst = WORK / "sr-single"
        wipe(dst)
        dst.mkdir(parents=True)
        run([SPEEDRUN, "init"], cwd=dst)
        run([SPEEDRUN, "import-git", str(single_bare)], cwd=dst)
        if "sr_single" not in sizes:
            sizes["sr_single"] = dir_bytes(dst)
        wipe(dst)

    pairs = [(git_full, "git_full_ms"), (sr_full, "sr_full_ms")]
    singles = [(git_single, "git_single_ms"), (sr_single, "sr_single_ms")]
    for rep in range(REPS):
        full = pairs if rep % 2 == 0 else pairs[::-1]
        single = singles if rep % 2 == 1 else singles[::-1]
        for fn, key in full + single:
            ms = timed(fn)
            collected[key].append(ms)
            print(f"rep {rep + 1}/{REPS} {key}: {ms:.0f} ms", flush=True)

    for k in keys:
        s = collected[k]
        print(
            f"{k}: p25={percentile(s, 25):.0f} ms p50={percentile(s, 50):.0f} ms "
            f"p95={percentile(s, 95):.0f} ms p99={percentile(s, 99):.0f} ms "
            f"min={min(s):.0f} max={max(s):.0f} (n={len(s)})"
        )
    for name, size in sorted(sizes.items()):
        print(f"{name} size: {size / 1e9:.2f} GB")


if __name__ == "__main__":
    main()
