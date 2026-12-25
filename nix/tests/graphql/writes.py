"""Mutations, one after another: each runs by GraphQL, REST reads back what
it changed, and one that may be sent twice also runs as its REST route, whose
answer must be the same."""

from collections.abc import Callable
from dataclasses import dataclass, field
from typing import Any

from compare import Compared, sentence
from routes import request

# When something happened: one second later on the second run.
CLOCKS = {"at", "handledAt", "since", "until", "updatedAt"}


@dataclass
class Step:
    """`sent` and `want` may be functions of the Writer, for what an earlier
    step made; `seen` picks what matters out of the answer of `read`."""

    name: str
    sent: Any = field(default_factory=dict)
    read: Any = None
    seen: Callable | None = None
    want: Any = None
    twice: bool = False
    refused: int | None = None


def unclocked(value):
    """The answer without its times, so no two are held against each other."""
    if isinstance(value, dict):
        return {key: unclocked(item) for key, item in value.items() if key not in CLOCKS}
    return [unclocked(item) for item in value] if isinstance(value, list) else value


def named(rows, name, key="name"):
    """The row of that name, or an empty one."""
    return next((row for row in rows if row.get(key) == name), {})


class Writer:
    """One person who changes things, and every fault that came of it."""

    def __init__(self, shape, caller, who, known, made=None):
        self.shape = shape
        self.caller = caller
        self.who = who
        self.known = known
        self.made = {} if made is None else made
        self.ran = set()

    def get(self, path):
        return self.caller.rest("GET", path)[1]

    def told(self, value):
        return value(self) if callable(value) else value

    def run(self, steps):
        """Every step, whatever became of the one before it."""
        faults = []
        for step in steps:
            try:
                notes = list(self.step(step))
            except (AttributeError, IndexError, KeyError, StopIteration, TypeError) as missing:
                notes = [f"the step could not be made or read: {missing!r:.300}"]
            print(f"{'ok  ' if not notes else 'BAD '} {self.who} {step.name}", flush=True)
            faults.extend(f"{self.who}: {step.name}: {note}" for note in notes)
        return faults

    def step(self, step):
        sent = self.told(step.sent)
        document = self.shape.document("Mutation", step.name, sent)
        _, answer = self.caller.graph(document, sent)
        if not isinstance(answer, dict):
            yield f"GraphQL answered {answer!r:.300}"
            return
        errors = answer.get("errors", [])
        if step.refused:
            yield from self.refusal(step, sent, errors)
        elif errors:
            yield f"{errors!r:.500}"
            return
        else:
            self.made[step.name] = answer["data"][step.name]
            self.ran.add(step.name)
        if step.read:
            path = self.told(step.read)
            told = self.get(path)
            seen, want = step.seen(told), self.told(step.want)
            if seen != want:
                yield f"GET {path} shows {seen!r:.300}, not {want!r:.300}"
        if step.twice:
            yield from self.again(step.name, sent, answer["data"][step.name])

    def refusal(self, step, sent, errors):
        """The route refuses the same, in the same words."""
        status, rest = self.caller.rest(*request(self.known[step.name], sent))
        said = [(one["message"], one.get("extensions", {}).get("status")) for one in errors]
        if said != [(sentence(rest, None), status)] or status != step.refused:
            yield f"{step.refused} expected, {status} {rest!r:.300} by REST, {errors!r:.300}"

    def again(self, name, sent, graph):
        """The same change by REST, held against what GraphQL answered."""
        status, rest = self.caller.rest(*request(self.known[name], sent))
        if not 200 <= status < 300:
            yield f"{status} {rest!r:.300} by REST, after GraphQL did it"
            return
        compared = Compared(self.shape, "answer")
        kind = self.shape.root("Mutation")[name]["type"]
        compared.walk(kind, rest, unclocked(rest), graph)
        yield from sorted(compared.notes)
