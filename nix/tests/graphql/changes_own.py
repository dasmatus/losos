"""What a person with nothing but their own account changes: their profile,
their pictures, their background and what their AI tools may do."""

from writes import Step

PAGE = {
    "accolades": [{"emblem": "\N{WATER WAVE}", "title": "Swam the bay", "note": "Twice."}],
    "words": {"title": "Hello", "body": "Tides and boats.\nIn that order."},
    "showcases": ["words", "accolades"],
}
MINE = {"pronouns": "she/her", "about": "Tides", "accent": "teal"}
SENDER = "@bo:elsewhere.example"
PROFILE, PICTURES, LOOK = "/api/profiles/eva", "/api/pictures", "/api/look"


def picked(*keys):
    return lambda told: {key: told[key] for key in keys}


STEPS = [
    Step("accountProfileUpdate", {"input": MINE}, PROFILE, picked(*MINE), MINE, twice=True),
    # A null said out loud gives the colour back to the box.
    Step(
        "accountProfileUpdate",
        {"input": {"accent": None}},
        PROFILE,
        picked("accentChosen", "about"),
        {"accentChosen": False, "about": "Tides"},
        twice=True,
    ),
    Step("accountProfileUpdate", {"input": {"accent": "beige"}}, refused=400),
    Step("accountPageUpdate", {"input": PAGE}, PROFILE, lambda told: told["page"], PAGE, twice=True),
    Step(
        "accountPageUpdate",
        {"input": {"accolades": [{"emblem": "no emoji", "title": "Late"}]}},
        PROFILE,
        lambda told: told["page"],
        PAGE,
        refused=400,
    ),
    Step(
        "picturesSettingsSet",
        {"input": {"blur": "strangers", "nudityCheck": True}},
        PICTURES,
        picked("blur", "nudityCheck", "detailsCheck"),
        {"blur": "strangers", "nudityCheck": True, "detailsCheck": True},
        twice=True,
    ),
    Step(
        "picturesSettingsSet",
        {"input": {"blur": "nobody"}},
        PICTURES,
        picked("blur"),
        {"blur": "strangers"},
        refused=403,
    ),
    Step(
        "picturesTrust",
        {"input": {"id": SENDER, "trusted": True}},
        PICTURES,
        lambda told: told["trusted"],
        [SENDER],
        twice=True,
    ),
    Step(
        "lookUpdate",
        {"input": {"background": {"kind": "shipped", "name": "tide"}, "veil": 70}},
        LOOK,
        lambda told: (told["background"]["name"], told["veil"]),
        ("tide", 70),
        twice=True,
    ),
    Step(
        "lookBackgroundPlain",
        read=LOOK,
        seen=lambda told: (told["background"]["kind"], told["veil"]),
        want=("none", 70),
        twice=True,
    ),
    Step(
        "agentGrantsSet",
        {"input": {"write": True}},
        "/api/agents/grants",
        picked("write", "admin", "secure"),
        {"write": True, "admin": False, "secure": False},
        twice=True,
    ),
    Step("agentGrantsSet", {"input": {"admin": True}}, refused=403),
    Step(
        "tagClearanceSet",
        {"input": {"level": "public"}},
        "/api/tag",
        lambda told: told["clearance"],
        "public",
        twice=True,
    ),
    Step("tagClearanceSet", {"input": {"level": "secret"}}, refused=400),
    # Not hers to change at all.
    Step("userAppSave", {"input": {"name": "Hers", "source": ""}}, refused=403),
]
