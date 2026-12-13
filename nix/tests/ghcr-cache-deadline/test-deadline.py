#!/usr/bin/env python3
"""Stand-alone check of the deadline and cooldown in losos-ghcr-cache.

Runs the proxy's fetch_artifact against a stub `oras` that wedges like the
real one did on the edge LAN (ignores nothing, spins, never exits). The
deadline must fire, the fetch must answer False, and after the limit is
reached further fetches must refuse without touching the stub.

    PATH=<this dir>:$PATH python3 test-deadline.py
"""
import importlib.util
import os
import time

HERE = os.path.dirname(os.path.abspath(__file__))
os.environ["LOSOS_GHCR_CACHE_PULL_TIMEOUT"] = "2"
os.environ["LOSOS_GHCR_CACHE_DIR"] = os.path.join(HERE, "cache")
if HERE not in os.environ.get("PATH", ""):
    os.environ["PATH"] = HERE + ":" + os.environ.get("PATH", "")

spec = importlib.util.spec_from_file_location(
    "ghcr", os.path.join(HERE, "..", "..", "..", "tools", "losos-ghcr-cache.py"))
ghcr = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ghcr)

HASH = "0" * 32
times = []
for _ in range(ghcr.FAILURE_LIMIT):
    t0 = time.time()
    assert ghcr.fetch_artifact(HASH) is False
    times.append(time.time() - t0)
    assert times[-1] < 10, f"the deadline did not fire: {times[-1]:.1f}s"

# The limit is reached: the next fetch refuses without spawning the stub.
t0 = time.time()
assert ghcr.fetch_artifact(HASH) is False
assert time.time() - t0 < 1, "the cooldown did not refuse instantly"

print("deadline and cooldown behave: "
      + ", ".join(f"{t:.1f}s" for t in times)
      + ", then instant refusal")
