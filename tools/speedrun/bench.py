#!/usr/bin/env python3
"""Median-of-N comparison: speedrun vs git on a generated tree.

Phases per fresh copy: initial commit (git add+commit / speedrun
status auto-snapshot), a no-op status, a one-line edit + commit,
and the sync of that one-line edit (speedrun push bytes vs the
git bare remote's pack-size delta).
"""
import os
import shutil
import statistics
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


SPEEDRUN = find_speedrun()
REPS = int(os.environ.get("BENCH_REPS", "25"))
FILES = 300
SIZE = 16 * 1024


def run(cmd, cwd, check=True):
    out = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True)
    if check and out.returncode != 0:
        raise RuntimeError(f"{cmd} failed:\n{out.stdout}\n{out.stderr}")
    return out


def percentile(samples, pct):
    ordered = sorted(samples)
    rank = max(1, -(-pct * len(ordered) // 100))
    return ordered[min(rank, len(ordered)) - 1]


def median_ms(fn):
    samples = []
    for _ in range(REPS):
        start = time.perf_counter()
        fn()
        samples.append((time.perf_counter() - start) * 1000)
    return statistics.median(samples)


def make_tree(base: Path):
    base.mkdir(parents=True)
    words = ("alpha beta gamma delta epsilon zeta eta theta iota kappa "
             "lambda mu nu xi omicron pi rho sigma tau upsilon").split()
    state = 12345
    for i in range(FILES):
        lines = [f"file {i}"]
        size = len(lines[0])
        while size < SIZE:
            picked = []
            for _ in range(9):
                state = (state * 6364136223846793005 + 1) % (1 << 64)
                picked.append(words[(state >> 33) % len(words)])
            line = " ".join(picked)
            lines.append(line)
            size += len(line) + 1
        (base / f"f{i:03d}.txt").write_text("\n".join(lines) + "\n")


def git_pack_kib(bare: Path) -> int:
    out = run(["git", "-C", str(bare), "count-objects", "-v"], Path("."))
    for line in out.stdout.splitlines():
        if line.startswith("size-pack:"):
            return int(line.split()[1])
    return 0


def main():
    root = Path(tempfile.mkdtemp(prefix="speedrun-bench-"))
    fixture = root / "fixture"
    make_tree(fixture)
    edit_target = fixture / "f042.txt"

    results = {}

    def git_phase():
        work = root / "git-work"
        if work.exists():
            shutil.rmtree(work)
        shutil.copytree(fixture, work)
        run(["git", "init", "-q"], work)
        run(["git", "config", "user.email", "b@e.st"], work)
        run(["git", "config", "user.name", "Bench"], work)
        t0 = time.perf_counter()
        run(["git", "add", "-A"], work)
        run(["git", "commit", "-qm", "initial"], work)
        results["git_initial_ms"] = (time.perf_counter() - t0) * 1000
        t0 = time.perf_counter()
        run(["git", "status", "--porcelain"], work)
        results["git_noop_status_ms"] = (time.perf_counter() - t0) * 1000
        # Cold status: every mtime moves, so git must re-hash every
        # file to prove the index still matches (the analogue of a
        # deleted speedrun stat-cache).
        for f in work.rglob("*"):
            if f.is_file() and ".git" not in f.parts:
                f.touch()
        t0 = time.perf_counter()
        run(["git", "status", "--porcelain"], work)
        results["git_cold_status_ms"] = (time.perf_counter() - t0) * 1000
        bare = root / "git-bare.git"
        if bare.exists():
            shutil.rmtree(bare)
        run(["git", "init", "-q", "--bare", str(bare)], work)
        run(["git", "push", "-q", str(bare), "HEAD:refs/heads/main"], work)
        before = git_pack_kib(bare)
        text = edit_target.read_text()
        (work / "f042.txt").write_text("ONE LINE EDIT\n" + text)
        run(["git", "add", "-A"], work)
        run(["git", "commit", "-qm", "edit"], work)
        t0 = time.perf_counter()
        run(["git", "push", "-q", str(bare), "HEAD:refs/heads/main"], work)
        results["git_edit_push_ms"] = (time.perf_counter() - t0) * 1000
        results["git_edit_push_kib"] = git_pack_kib(bare) - before
        # Cold push: bare remote wiped, full history re-sent.
        shutil.rmtree(bare)
        run(["git", "init", "-q", "--bare", str(bare)], work)
        t0 = time.perf_counter()
        run(["git", "push", "-q", str(bare), "HEAD:refs/heads/main"], work)
        results["git_cold_push_ms"] = (time.perf_counter() - t0) * 1000

    def sr_phase():
        work = root / "sr-work"
        if work.exists():
            shutil.rmtree(work)
        shutil.copytree(fixture, work)
        run([SPEEDRUN, "init"], work)
        t0 = time.perf_counter()
        run([SPEEDRUN, "status"], work)
        results["sr_initial_ms"] = (time.perf_counter() - t0) * 1000
        t0 = time.perf_counter()
        run([SPEEDRUN, "status"], work)
        results["sr_noop_status_ms"] = (time.perf_counter() - t0) * 1000
        # Cold status: stat-cache deleted, so every file is
        # re-read, re-chunked and re-hashed (objects already exist).
        cache_file = work / ".speedrun" / "workspaces" / "main" / "stat-cache"
        if cache_file.exists():
            cache_file.unlink()
        t0 = time.perf_counter()
        run([SPEEDRUN, "status"], work)
        results["sr_cold_status_ms"] = (time.perf_counter() - t0) * 1000
        bare = root / "sr-bare"
        if bare.exists():
            shutil.rmtree(bare)
        run([SPEEDRUN, "sync", "push", str(bare)], work)
        text = edit_target.read_text()
        (work / "f042.txt").write_text("ONE LINE EDIT\n" + text)
        run([SPEEDRUN, "status"], work)
        t0 = time.perf_counter()
        out = run([SPEEDRUN, "sync", "push", str(bare)], work)
        results["sr_edit_push_ms"] = (time.perf_counter() - t0) * 1000
        # "pushed main 7 object(s), 1234 byte(s) to ..."
        parts = out.stdout.replace(",", " ").split()
        for i, tok in enumerate(parts):
            if tok == "byte(s)":
                results["sr_edit_push_bytes"] = int(parts[i - 1])
            if tok == "object(s)":
                results["sr_edit_push_objects"] = int(parts[i - 1])
        # Cold push: bare remote wiped, full history re-sent.
        shutil.rmtree(bare)
        t0 = time.perf_counter()
        run([SPEEDRUN, "sync", "push", str(bare)], work)
        results["sr_cold_push_ms"] = (time.perf_counter() - t0) * 1000

    keys = [
        "git_initial_ms", "sr_initial_ms",
        "git_noop_status_ms", "sr_noop_status_ms",
        "git_cold_status_ms", "sr_cold_status_ms",
        "git_edit_push_ms", "sr_edit_push_ms",
        "git_cold_push_ms", "sr_cold_push_ms",
    ]
    collected = {k: [] for k in keys}
    extra = {}
    for _ in range(REPS):
        git_phase()
        sr_phase()
        for k in keys:
            collected[k].append(results[k])
        extra = {k: results[k] for k in results if k.endswith(("kib", "bytes", "objects"))}

    for k in keys:
        s = collected[k]
        print(
            f"{k}: p25={percentile(s, 25):.1f} ms p50={percentile(s, 50):.1f} ms "
            f"p98={percentile(s, 98):.1f} ms p99={percentile(s, 99):.1f} ms "
            f"min={min(s):.1f} max={max(s):.1f} (n={len(s)})"
        )
    print(f"git one-line push: ~{extra.get('git_edit_push_kib', '?')} KiB pack delta")
    print(f"speedrun one-line push: {extra.get('sr_edit_push_objects', '?')} object(s), "
          f"{extra.get('sr_edit_push_bytes', '?')} byte(s)")
    shutil.rmtree(root, ignore_errors=True)


if __name__ == "__main__":
    main()
