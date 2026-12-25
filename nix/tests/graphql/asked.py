"""The reads that need an argument, each with one found on the box. A field in
neither table is a fault, so a new one cannot be left out unnoticed."""

import time

from compare import held

# Asked too, though each answers without an argument.
FOUND = {
    "contactsSuggest": lambda box: {"q": "ev", "limit": 3},
    "mailWith": lambda box: {"person": "matus"},
    "reposList": lambda box: {"q": "garden"},
    # Needing one.
    "assistantAskRead": lambda box: {"id": box.made["assistantAsk"]["id"]},
    "builderBuildRead": lambda box: {"id": box.made["builderBuildStart"]["id"]},
    "chatSharedRooms": lambda box: {"with": box.someone()},
    # The box has indexed no file yet, so this one answers with no hit.
    "cloudSearchText": lambda box: {"q": "garden", "limit": 5},
    "mailFindKeys": lambda box: {"email": box.get("/api/mail")["address"]},
    "mailRead": lambda box: {"id": box.message()},
    "mailReadHtml": lambda box: {"id": box.message()},
    "mailReadRaw": lambda box: {"id": box.message()},
    "mailSearch": lambda box: {"mailbox": box.inbox(), "q": "Lunch", "position": 0},
    "pageRead": lambda box: {"page": next(iter(box.get("/api/pages")["pages"]))},
    "picturesSender": lambda box: {"id": box.get("/api/pictures")["trusted"][0]},
    "problemRead": lambda box: {"id": box.problem()},
    "problemSendPreview": lambda box: {"id": box.problem()},
    "profileRead": lambda box: {"name": box.someone()},
    # The README the test starts the repository with holds its name.
    "reposSearchCode": lambda box: {"q": "garden"},
    "search": lambda box: {"q": "garden"},
    "storeShareRead": lambda box: {"token": box.get("/api/store/shares")["shares"][0]["token"]},
    "tagAskRead": lambda box: {"id": box.get("/api/tag")["jobs"][0]["id"]},
    "tagSuggest": lambda box: {"room": box.made["room"]},
    "userAppData": lambda box: {"id": box.get("/api/user-apps")["apps"][0]["id"]},
    "userAppRead": lambda box: {"id": box.get("/api/user-apps")["apps"][0]["id"]},
}
# Nothing on this box answers these, so only the refusals are compared.
REFUSED = {
    "ciJobLog": ({"id": "1", "from": 0}, "Mesh CI needs an edge (nix/tests/mesh-ci.nix)"),
    "ciRunRead": ({"id": "1"}, "Mesh CI needs an edge (nix/tests/mesh-ci.nix)"),
    "ciWorkflows": (
        {"owner": "notshared", "repo": "garden"},
        "Mesh CI needs an edge (nix/tests/mesh-ci.nix)",
    ),
    "jobLogs": ({"id": "job-1"}, "a job needs a Docker Swarm (nix/tests/swarm-jobs.nix)"),
    "marketJobLogs": ({"input": {"job": "job-1"}}, "a rented job needs an edge"),
    "sdsmmMessages": ({"kind": "contact", "id": 1}, "SDSMM is off, and needs SimpleX relays"),
}


def unlisted(shape):
    """What the tables lack, and what they still name that is gone."""
    listed, asking = FOUND.keys() | REFUSED.keys(), shape.asking()
    yield from (
        f"{name}: needs an argument; give it one in FOUND (nix/tests/graphql/asked.py), "
        "or a line with the reason in REFUSED"
        for name in sorted(asking - listed)
    )
    gone = sorted(listed - shape.root("Query").keys())
    yield from (f"{name}: named in nix/tests/graphql/asked.py, not in the schema" for name in gone)


class Box:
    """What the owner sees on the box, asked for once."""

    def __init__(self, caller, made, patience=180):
        self.caller = caller
        self.made = made
        self.known = {}
        self.until = time.monotonic() + patience

    def get(self, path):
        if path not in self.known:
            self.known[path] = self.caller.rest("GET", path)[1]
        return self.known[path]

    def someone(self):
        people = self.get("/api/people")
        return next(one["name"] for one in people["people"] if one["name"] != people["you"])

    def inbox(self):
        folders = self.get("/api/mail")["mailboxes"]
        return next(folder["id"] for folder in folders if folder["role"] == "inbox")

    def message(self):
        return self.get(f"/api/mail/messages?mailbox={self.inbox()}")["messages"][0]["id"]

    def problem(self):
        return self.get("/api/problems")["problems"][0]["id"]

    def arguments(self, name):
        """The arguments for `name`; a mail still on its way, or a problem the
        next scan finds, is waited for, all of them together for `patience`."""
        while True:
            try:
                return FOUND[name](self)
            except (IndexError, KeyError, StopIteration, TypeError):
                if time.monotonic() > self.until:
                    raise
            self.known.clear()
            time.sleep(5)


def sweep_asked(shape, box, callers, known):
    """Every one of them, as each of `callers`, the owner first: the others
    ask for the owner's things. Gives the faults."""
    faults = []
    for name in sorted((FOUND.keys() | REFUSED.keys()) & shape.root("Query").keys()):
        try:
            sent = REFUSED[name][0] if name in REFUSED else box.arguments(name)
        except (IndexError, KeyError, StopIteration, TypeError) as missing:
            faults.append(f"{name}: nothing on the box to ask it about: {missing!r:.200}")
            continue
        for who, caller in callers:
            status, values, notes = held(shape, caller, name, known[name], sent)
            if caller is box.caller and name in REFUSED and status == 200:
                notes.append(f"{name}: answers now, so it belongs in FOUND")
            if caller is box.caller and name in FOUND and status != 200:
                notes.append(f"{name}: {status} for {sent!r:.200}")
            print(f"{'ok  ' if not notes else 'BAD '} {who} {status} {name}: {values} values", flush=True)
            faults.extend(f"{who}: {note}" for note in notes)
    return faults
