"""What the owner changes on the box itself: pages, settings, what LosOS Tag
may read, mail folders, joined computers and what the store shared."""

from writes import Step, named

AREA = {"kind": "cloud", "owner": "matus", "ref": "/Documents", "level": "private"}
SKILL = {"slug": "gardener", "display": "Gardener", "prompt": "Name plants.", "owner": "matus"}
FILTER = {
    "name": "From Eva",
    "enabled": True,
    "match": "any",
    "conditions": [{"field": "from", "value": "eva"}],
    "moveTo": None,
    "markRead": True,
    "flag": False,
}
PAGES, ABOUT, TAG, MAIL = "/api/pages", "/api/pages/settings.about", "/api/tag", "/api/mail"
FOLDER = "mailFolderCreate"


def about(owner):
    """The About page with a line of the owner's under it."""
    source = owner.get(ABOUT)["default"] + "\nAsk Matus.\n"
    return {"page": "settings.about", "input": {"source": source}}


def folder(owner):
    """The mail folder made here, by the name it has now."""
    return {"id": owner.made[FOLDER]["id"]}


def made_folder(told):
    return sorted(box["name"] for box in told["mailboxes"] if box["name"] in ("Garden", "Beds"))


def trash_days(told):
    return named(told["options"], "cloud.trashDays").get("set")


STEPS = [
    Step(
        "pageSave",
        about,
        PAGES,
        lambda told: "Ask Matus." in told["pages"]["settings.about"]["html"],
        True,
    ),
    Step(
        "pageSave",
        {"page": "settings.about", "input": {"source": "# Hi\n\n<Nope />\n"}},
        ABOUT,
        lambda told: "Ask Matus." in told["source"],
        True,
        refused=400,
    ),
    Step("pageSave", {"page": "nowhere", "input": {"source": "# Hi\n"}}, refused=404),
    Step("pageReset", {"page": "settings.about"}, ABOUT, lambda told: told["custom"], False),
    Step(
        "pagesStyleSet",
        {"input": {"source": ".mdx-page-text { color: teal; }"}},
        PAGES,
        lambda told: isinstance(told["style"], str),
        True,
    ),
    Step("pagesStyleRemove", {}, PAGES, lambda told: told["style"], None, twice=True),
    Step(
        "tagArea",
        {"input": AREA},
        TAG,
        lambda told: named(told["areas"], "/Documents", "ref"),
        AREA,
        twice=True,
    ),
    Step("tagArea", {"input": {**AREA, "kind": "fridge"}}, refused=400),
    Step(
        "tagSkill",
        {"input": SKILL},
        TAG,
        lambda told: named(told["skills"], "gardener", "slug"),
        {**SKILL, "builtin": False},
        twice=True,
    ),
    Step(
        "tagSkillRemove",
        {"slug": "gardener"},
        TAG,
        lambda told: named(told["skills"], "gardener", "slug"),
        {},
    ),
    Step("tagSkillRemove", {"slug": "gardener"}, refused=400),
    Step(
        "tagAskStop",
        lambda owner: {"id": owner.made["tagAsk"]["id"]},
        TAG,
        lambda told: [job["state"] for job in told["jobs"]],
        ["stopped"],
    ),
    Step(FOLDER, {"input": {"name": "Garden"}}, MAIL, made_folder, ["Garden"]),
    Step(
        "mailFolderUpdate",
        lambda owner: {**folder(owner), "input": {"name": "Beds"}},
        MAIL,
        made_folder,
        ["Beds"],
        twice=True,
    ),
    Step("mailFolderRemove", folder, MAIL, made_folder, []),
    Step(
        "mailFiltersSet",
        {"input": {"filters": [FILTER]}},
        "/api/mail/filters",
        lambda told: told["filters"],
        [FILTER],
        twice=True,
    ),
    Step(
        "joinedComputerRemove",
        lambda owner: {"id": owner.made["joinedComputerAdd"]["computer"]["id"]},
        "/api/devices/directory",
        lambda told: told["computers"],
        [],
    ),
    Step(
        "storeShareRevoke",
        lambda owner: {"token": owner.made["storeShare"]["token"]},
        "/api/store/shares",
        lambda told: told["shares"],
        [],
    ),
    Step(
        "problemDismiss",
        lambda owner: {"id": owner.get("/api/problems")["problems"][0]["id"]},
        "/api/problems",
        lambda told: any(one["dismissed"] for one in told["problems"]),
        True,
    ),
    Step(
        "siteSettingsSet",
        {"input": {"set": {"hostName": '"other"'}}},
        "/api/options",
        lambda told: named(told["options"], "hostName").get("set"),
        None,
        refused=400,
    ),
    # Last: it starts a rebuild, which fails by itself, for want of a flake.
    Step(
        "siteSettingsSet",
        {"input": {"set": {"cloud.trashDays": "14"}}},
        "/api/site",
        trash_days,
        "14",
    ),
]
