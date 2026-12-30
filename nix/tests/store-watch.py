"""Writes and removes store records the way lososd does and checks that the
box saw each one. Run in the VM of nix/tests/store-watch.nix."""

import os
import pathlib
import subprocess
import time

STORE = pathlib.Path("/var/lib/losos/store")
RECORD = STORE / "installed" / "ins-0123456789abcdef.json"
SEEN = pathlib.Path("/run/seen")
ROUNDS = 40


def write(path, text):
    """A temporary file, synced, then renamed: lososd's `atomic_write`."""
    fresh = path.with_suffix(".tmp")
    with open(fresh, "w") as file:
        file.write(text)
        file.flush()
        os.fsync(file.fileno())
    fresh.rename(path)


def seen():
    return SEEN.exists() and SEEN.read_text().split() == sorted(
        entry.name for entry in RECORD.parent.iterdir()
    )


def state():
    asked = ["systemctl", "show", "-P", "ActiveState", "losos-store-sync"]
    return subprocess.run(asked, capture_output=True, text=True, check=True).stdout.strip()


def waited(limit):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if seen():
            return True
        time.sleep(0.2)
    return False


missed = []
for turn in range(ROUNDS):
    write(STORE / "store.json", str(turn))
    if turn % 2 == 0:
        write(RECORD, str(turn))
    else:
        RECORD.unlink()
    if not waited(60):
        missed.append("install" if turn % 2 == 0 else "removal")
        subprocess.run(["systemctl", "start", "losos-store-sync"], check=True)
    # The worker has ended and the folder is watched again.
    while state() not in ("inactive", "failed"):
        time.sleep(0.2)
    time.sleep(1)

assert not missed, f"the box missed {len(missed)} of {ROUNDS} changes: {missed}"
print(f"the box saw all {ROUNDS} changes")
