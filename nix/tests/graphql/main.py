"""The laptop's half of nix/tests/graphql.nix: claims the box, puts things on
it, and holds /api/graphql against the REST routes it stands on. Every fault
is kept and printed at the end, since each one is its own bug to fix."""

import json
import sys
import time
import traceback
from collections import Counter

import changes_apps
import changes_box
import changes_own
import changes_people
import seeds
from asked import Box, sweep_asked, unlisted
from caller import Caller
from compare import held
from partial import in_part
from routes import routes
from shape import INTROSPECTION, Shape
from writes import Writer

PASSWORD = "Correct-Horse-Battery-9"
PEOPLE = {"eva": "Eva-Long-Password-3", "tom": "Tom-Long-Password-4"}
MIB = 1024 * 1024
faults = []


def expect(what, holds, seen):
    print(f"{'ok  ' if holds else 'BAD '} {what}", flush=True)
    if not holds:
        faults.append(f"{what}: {seen!r:.600}")


def ready(visitor):
    """Whether the box takes a claim yet; nginx answers before lososd does."""
    said = visitor.rest("GET", "/api/setup/claim")[1]
    return isinstance(said, dict) and said.get("ready")


def claimed(base):
    """The owner and the other two, signed in on a box just claimed."""
    visitor = Caller(base)
    until = time.monotonic() + 900
    while not ready(visitor):
        assert time.monotonic() < until, "the box never offered the claim"
        time.sleep(3)
    status, said = visitor.rest("POST", "/api/setup/claim", {"name": "matus", "password": PASSWORD})
    assert status == 200, (status, said)
    owner = visitor.signed_in("matus", PASSWORD)
    for name, password in PEOPLE.items():
        person = {"name": name, "displayName": name.title(), "password": password}
        status, said = owner.rest("POST", "/api/people", {**person, "groups": ["losos-account"]})
        assert status == 200, (status, said)
    return visitor, owner, *(visitor.signed_in(name, word) for name, word in PEOPLE.items())


def sweep(shape, caller, who, known):
    """Every Query field without a required argument, against its route."""
    seen, compared = Counter(), 0
    for name in sorted(shape.queries()):
        status, values, notes = held(shape, caller, name, known[name])
        seen[status] += 1
        compared += values
        print(f"{'ok  ' if not notes else 'BAD '} {who} {status} {name}: {values} values", flush=True)
        faults.extend(f"{who}: {note}" for note in notes)
    print(f"{who}: {sum(seen.values())} fields, {compared} values, by status {dict(seen)}")
    expect(f"{who} reads some of them", seen[200] > 5, seen)


def strangers(visitor, owner, eva):
    """Nobody gets in by leaving the sign-in out or making headers up."""
    query = "{ whoami { name } }"
    expect("signed out, POST is 401", visitor.graph(query)[0] == 401, visitor.graph(query))
    expect("signed out, GET is 401", visitor.graph_get(query)[0] == 401, visitor.graph_get(query))
    made_up = {
        "Remote-User": "matus",
        "X-Losos-As": "matus",
        "X-Losos-Via-Edge": "1",
        "X-Losos-Edge": "0" * 64,
    }
    said = visitor.wearing(made_up).graph(query)
    expect("headers alone sign nobody in", said[0] == 401, said)
    said = eva.wearing(made_up).graph(query)
    expect("Eva stays Eva", said[1]["data"] == {"whoami": {"name": "eva"}}, said)
    terminal = owner.wearing({"X-Losos-Terminal": "1"})
    _, said = terminal.graph("{ whoami { name } accessTokens { __typename } }")
    refused = [error["extensions"]["status"] for error in said.get("errors", [])]
    expect("X-Losos-Terminal only takes away", refused == [403], said)
    expect("and leaves the rest", said["data"]["whoami"] == {"name": "matus"}, said)


def changes(owner):
    """A mutation changes the box, and only POST as JSON runs one."""
    save = "mutation($input: PinsSetInput!) { pinsSet(input: $input) { pins { kind app } } }"
    pin = {"kind": "tile", "app": "calendar"}
    _, said = owner.graph(save, {"input": {"pins": [pin]}})
    expect("a mutation answers", said.get("data") == {"pinsSet": {"pins": [pin]}}, said)
    _, said = owner.graph("{ pins { pins { kind app } } }")
    expect("GraphQL reads it back", said.get("data") == {"pins": {"pins": [pin]}}, said)
    _, said = owner.rest("GET", "/api/pins")
    expect("and so does REST", said["pins"] == [pin], said)
    clear = "mutation { pinsSet(input: { pins: [] }) { limit } }"
    said = owner.graph_get(clear)
    expect("a mutation by GET is 405", said[0] == 405, said)
    body = json.dumps({"query": clear}).encode()
    said = owner.send("POST", "/api/graphql", body, "text/plain")
    expect("a POST as text is 415", said[0] == 415, said)
    _, said = owner.rest("GET", "/api/pins")
    expect("and neither changed anything", said["pins"] == [pin], said)


def heavy(owner):
    """A body the size of a mail with its files reaches lososd."""
    query = "{ whoami { name } }"
    said = owner.graph(query, {"pad": "x" * (12 * MIB)})
    expect("12 MiB is read", said[1] == {"data": {"whoami": {"name": "matus"}}}, said)
    said = owner.graph(query, {"pad": "x" * (30 * MIB)})
    expect("30 MiB is refused by lososd", said[0] == 413 and "nginx" not in str(said[1]), said)
    # The same size at the mail's own route. It names nobody to send to, so
    # lososd's refusal is the proof; nginx's own would be a 413 page.
    said = owner.rest("POST", "/api/mail/send", {"to": [], "text": "x" * (12 * MIB)})
    expect("a 12 MiB mail reaches lososd", said[0] in (400, 404) and "error" in said[1], said)


def part(name, run):
    """Runs one part of the test. One that breaks is a fault too, so it does
    not hide what the others found."""
    print(f"\n{name}", flush=True)
    started = time.monotonic()
    try:
        faults.extend(run() or [])
    except Exception as broken:
        traceback.print_exc()
        faults.append(f"{name} broke off: {broken!r:.600}")
    print(f"{name}: {time.monotonic() - started:.0f} s", flush=True)


def written(owner, eva):
    """Every step of the four lists, and which mutations no step runs."""
    yield from eva.run(changes_own.STEPS)
    yield from owner.run(changes_people.STEPS + changes_apps.STEPS)
    yield from owner.run(changes_box.STEPS)
    left = sorted(owner.known.keys() - owner.ran - eva.ran)
    print(f"{len(owner.ran | eva.ran)} mutations ran; not run here: {', '.join(left)}")


def main(base, folder, domain):
    visitor, owner, eva, tom = claimed(base)
    status, told = owner.graph(INTROSPECTION)
    assert status == 200 and not told.get("errors"), (status, str(told)[:2000])
    shape, reads, writes = Shape(told["data"]), routes(folder), routes(folder, "Mutation")
    for root, known in (("Query", reads), ("Mutation", writes)):
        lost = sorted(shape.root(root).keys() - known.keys())
        assert not lost, f"no route found in the .graphql files for {lost}"
    faults.extend(unlisted(shape))
    makes = Writer(shape, owner, "matus", writes)
    reports = Writer(shape, eva, "eva", writes)
    part("strangers", lambda: strangers(visitor, owner, eva))
    part("seeds", lambda: makes.run(seeds.seeds(domain)))
    part("a report", lambda: reports.run([seeds.given("reportCreate", **seeds.REPORT)]))
    part("a chat room", lambda: seeds.friends(makes, reports))
    part("every read, as matus", lambda: sweep(shape, owner, "matus", reads))
    part("every read, as eva", lambda: sweep(shape, eva, "eva", reads))
    box = Box(owner, makes.made)
    both = [("matus", owner), ("eva", eva)]
    part("reads with arguments", lambda: sweep_asked(shape, box, both, reads))
    part("half a request", lambda: in_part(owner, eva, tom, expect))
    part("changes", lambda: changes(owner))
    part("heavy", lambda: heavy(owner))
    part("mutations", lambda: written(makes, reports))
    print(f"\n{len(faults)} faults")
    for fault in faults:
        print(f"  - {fault}")
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main(*sys.argv[1:])
