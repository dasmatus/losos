# The start of the demo's script (demo.nix): what the walk tells the page.
# storage.py, alone.py, nix/tests/swarm-boxes.py and walk.py come next.
import contextlib
import os
from json import dumps, loads
from time import sleep, time as clock

out = laptop.out_dir
paused = os.environ.get("LOSOS_DEMO_PAUSE") == "1"
steps = 0


def tell(kind, **said):
    """One line for the page: run.ts reads them as they come."""
    with open(out / "proof.jsonl", "a") as lines:
        lines.write(dumps({"kind": kind, "t": clock(), **said}) + "\n")


def proved(claim, shown):
    """A claim that held, with what the machines answered."""
    tell("proved", claim=claim, shown=str(shown).strip())


def pause(turn):
    """With --pause, wait until the presenter presses Next step."""
    if paused:
        tell("waiting", n=turn)
        while not (out / f"go-{turn}").exists():
            sleep(0.3)
        tell("going", n=turn)


unwatched = subtest


@contextlib.contextmanager
def subtest(name):
    """A driver subtest that is a step on the page, and waits for a presenter."""
    global steps
    steps += 1
    tell("step", n=steps, title=name[0].upper() + name[1:])
    pause(steps)
    with unwatched(name):
        yield
    tell("held", n=steps)
