"""What an administrator changes about people: Ada comes, holds a role, is
marked, muted, suspended and let back in, and goes."""

from writes import Step, named

ADA = {
    "name": "ada",
    "displayName": "Ada",
    "password": "Ada-Long-Password-5",
    "groups": ["losos-account"],
}
RULE = {"label": "Two digits", "check": {"kind": "count", "of": "digit", "min": 2}}
RULES = {"twoFactor": False, "passwordDays": 365}


def ada(*keys):
    """What the two lists of people say of her."""
    return lambda told: {key: named(told["people"], "ada").get(key) for key in keys}


def held(key):
    """Why she is muted or suspended, or nothing."""
    return lambda told: (named(told["people"], "ada")[key] or {}).get("reason")


def role(owner):
    return owner.made["roleSave"]["id"]


def garden(owner):
    """The role again, by its id, with one more section."""
    sections = ["backup", "storage"]
    return {"input": {"id": role(owner), "name": "Gardeners", "sections": sections}}


def report(owner):
    """The report Eva sent in, still open."""
    reports = owner.get("/api/moderation")["reports"]
    return next(one["id"] for one in reports if one["state"] == "open")


def on_ada(name, read, seen, want, twice=False, **more):
    return Step(name, {"input": {"name": "ada", **more}}, read, seen, want, twice)


PEOPLE, MODERATION = "/api/people", "/api/moderation"
STEPS = [
    Step("personAdd", {"input": ADA}, PEOPLE, ada("displayName"), {"displayName": "Ada"}),
    Step(
        "roleSave",
        {"input": {"name": "Gardeners", "sections": ["backup"]}},
        PEOPLE,
        lambda told: named(told["roles"], "Gardeners").get("sections"),
        ["backup"],
    ),
    Step(
        "roleSave",
        garden,
        PEOPLE,
        lambda told: named(told["roles"], "Gardeners").get("sections"),
        ["backup", "storage"],
        twice=True,
    ),
    Step(
        "personAccess",
        lambda owner: {"input": {"name": "ada", "groups": [f"losos-role-{role(owner)}"]}},
        PEOPLE,
        ada("roleName"),
        {"roleName": "Gardeners"},
        twice=True,
    ),
    Step("personAccess", {"input": {"name": "nobody", "groups": []}}, refused=404),
    on_ada("personPasswordSet", PEOPLE, ada("locked"), {"locked": []}, password="Ada-Other-Word-66"),
    on_ada("personTwoFactorReset", PEOPLE, ada("twoFactor"), {"twoFactor": False}, twice=True),
    on_ada(
        "personAge",
        PEOPLE,
        lambda told: named(told["people"], "ada")["age"]["age"],
        "child",
        twice=True,
        age="child",
    ),
    # A null said out loud takes the mark away; one left out is refused.
    on_ada("personAge", PEOPLE, ada("age"), {"age": None}, twice=True, age=None),
    Step("personAge", {"input": {"name": "ada"}}, refused=400),
    on_ada("moderationMute", MODERATION, held("muted"), "Noise", True, minutes=30, reason="Noise"),
    on_ada("moderationUnmute", MODERATION, held("muted"), None, True),
    on_ada("moderationSuspend", MODERATION, held("suspended"), "Rest", True, reason="Rest"),
    on_ada("moderationUnsuspend", MODERATION, ada("disabled"), {"disabled": False}, True),
    Step("moderationMute", {"input": {"name": "matus"}}, refused=409),
    Step(
        "moderationReport",
        lambda owner: {"id": report(owner), "input": {"action": "dismiss"}},
        MODERATION,
        lambda told: [one["state"] for one in told["reports"]],
        ["dismissed"],
    ),
    Step(
        "passwordRulesSet",
        {"input": {"rules": {"rules": [RULE]}, "example": "Salmon-river-42"}},
        "/api/password-rules",
        lambda told: told["rules"],
        [RULE],
        twice=True,
    ),
    Step("peopleRules", {"input": RULES}, PEOPLE, lambda told: told["rules"], RULES, twice=True),
    Step(
        "roleRemove",
        lambda owner: {"input": {"id": role(owner)}},
        PEOPLE,
        lambda told: named(told["roles"], "Gardeners"),
        {},
    ),
    Step(
        "personProfileClear",
        {"input": {"name": "eva", "kind": "accolades"}},
        "/api/profiles/eva",
        lambda told: told["page"]["accolades"],
        [],
        twice=True,
    ),
    on_ada("personRemove", PEOPLE, lambda told: named(told["people"], "ada"), {}),
]
