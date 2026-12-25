"""One request with several fields, some refused: the rest still answer, and
each refusal carries its own field's status."""


def refusals(said):
    """The status each refused field came back with, by its name here."""
    errors = said.get("errors", []) if isinstance(said, dict) else []
    return {
        (error.get("path") or ["?"])[0]: error.get("extensions", {}).get("status")
        for error in errors
    }


def answers(said):
    """What the fields that were not refused answered."""
    data = said.get("data") if isinstance(said, dict) else None
    return {name: value for name, value in (data or {}).items() if value is not None}


def closed(eva, expect):
    """Parts of the box she does not hold, beside what she may read."""
    query = """{ whoami { name } boxState { mode }
      people: peopleList { __typename } backup: backupStatus { __typename } }"""
    status, said = eva.graph(query)
    got = answers(said)
    mode = (got.get("boxState") or {}).get("mode")
    seen = (status, got.get("whoami"), type(mode))
    expect("Eva gets what she may read", seen == (200, {"name": "eva"}, str), said)
    expect("and a 403 for the rest", refusals(said) == {"people": 403, "backup": 403}, said)


def missing(owner, expect):
    """One field asked four times: each answer is its own route's."""
    query = """query($gone: String!) {
      eva: profileRead(name: "eva") { name } gone: profileRead(name: $gone) { name }
      odd: picturesSender(id: "nobody at all") { shown } tom: profileRead(name: "tom") { name }
    }"""
    status, said = owner.graph(query, {"gone": "no-one"})
    names = {"eva": {"name": "eva"}, "tom": {"name": "tom"}}
    expect("the people who are there are read", (status, answers(said)) == (200, names), said)
    routes = {"gone": "/api/profiles/no-one", "odd": "/api/pictures/sender?id=nobody%20at%20all"}
    by_rest = {name: owner.rest("GET", path)[0] for name, path in routes.items()}
    expect("a 404 and a 400 beside them", refusals(said) == {"gone": 404, "odd": 400}, said)
    expect("as their routes answer", refusals(said) == by_rest, by_rest)


def changing(tom, expect):
    """A muted person's changes run in turn, over the ones they may not make."""
    query = """mutation {
      first: picturesTrust(input: { id: "@bo:elsewhere.example", trusted: true }) { trusted }
      profile: accountProfileUpdate(input: { about: "Loud" }) { about }
      page: pageReset(page: "overview") { style }
      last: picturesSettingsSet(input: { blur: "strangers" }) { blur trusted }
    }"""
    _, said = tom.graph(query)
    trusted = ["@bo:elsewhere.example"]
    done = {"first": {"trusted": trusted}, "last": {"blur": "strangers", "trusted": trusted}}
    expect("Tom's own changes are made in turn", answers(said) == done, said)
    expect("around the two refused", refusals(said) == {"profile": 403, "page": 403}, said)
    _, kept = tom.rest("GET", "/api/pictures")
    seen = (kept["blur"], kept["trusted"])
    expect("REST shows the ones made", seen == ("strangers", trusted), kept)
    _, kept = tom.rest("GET", "/api/profiles/tom")
    expect("and not the refused profile", kept["about"] == "", kept)
    _, kept = tom.rest("GET", "/api/pages")
    expect("nor the refused page", "overview" in kept["pages"], kept)


def in_part(owner, eva, tom, expect):
    closed(eva, expect)
    missing(owner, expect)
    changing(tom, expect)
