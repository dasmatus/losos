"""Things on the box to ask about, each made by a mutation, so the lists the
sweep compares are not all empty."""

WIDGET = {
    "name": "Tides",
    "span": "half",
    "files": [{"name": "index.html", "content": "<p>High at six</p>"}],
}
PINS = [
    {"kind": "tile", "app": "files"},
    {"kind": "repo", "owner": "matus", "name": "site"},
    {"kind": "file", "id": 42, "path": "/Documents/plan.pdf", "folder": False},
]
# What Eva sends in about Tom.
REPORT = {"app": "profile", "ref": "banner", "reason": "spam", "about": "tom", "note": "Again."}


def seeds(domain):
    """The owner's mutations: what each needs, and what it is sent."""
    return [
        ("pinsSet", "PinsSetInput", {"pins": PINS}),
        ("roleSave", "RoleSaveInput", {"name": "Helpers", "sections": ["backup", "account"]}),
        ("picturesTrust", "PicturesTrustInput", {"id": "news@example.org", "trusted": True}),
        ("lookWidgetSave", "HandWidgetDraftInput", WIDGET),
        ("joinedComputerAdd", "JoinedComputerInput", {"device": "desk"}),
        (
            "userAppSave",
            "UserAppSaveInput",
            {"name": "List", "source": "function App() { return <p>Milk</p>; }"},
        ),
        ("moderationMute", "HoldInput", {"name": "tom", "minutes": 600, "reason": "spam"}),
        (
            "mailSend",
            "MailDraftInput",
            {"to": [f"matus@{domain}"], "cc": [], "subject": "Lunch", "text": "At noon."},
        ),
    ]


def seed(shape, caller, rows):
    """Runs each mutation with every field of its answer; says which failed."""
    failed = []
    mutations = {field["name"]: field["type"] for field in shape.types["Mutation"]["fields"]}
    for name, kind, sent in rows:
        asked = shape.selection(mutations[name])
        _, answer = caller.graph(
            f"mutation($input: {kind}!) {{ {name}(input: $input){asked} }}", {"input": sent}
        )
        if not isinstance(answer, dict) or answer.get("errors"):
            failed.append(f"{name}: {answer!r:.500}")
    return failed
