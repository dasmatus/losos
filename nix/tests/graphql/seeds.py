"""Things on the box to ask about, each made by a mutation, so the lists the
sweep compares are not all empty."""

from urllib.parse import quote

from writes import Step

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
APP = {"name": "List", "source": "function App() { return <p>Milk</p>; }"}
MILK = {"op": "add", "collection": "notes", "value": {"text": "Milk", "done": False}}
# What Eva sends in about Tom.
REPORT = {"app": "profile", "ref": "banner", "reason": "spam", "about": "tom", "note": "Again."}


def given(name, /, **sent):
    return Step(name, {"input": sent})


def link(owner):
    """A signed link to the first template the store offers."""
    item = owner.get("/api/store/templates")["items"][0]["id"]
    return {"input": {"itemId": item, "mode": "link"}}


def seeds(domain):
    """What the owner makes."""
    return [
        given("pinsSet", pins=PINS),
        given("roleSave", name="Helpers", sections=["backup", "account"]),
        given("picturesTrust", id="news@example.org", trusted=True),
        given("lookWidgetSave", **WIDGET),
        given("joinedComputerAdd", device="desk"),
        given("userAppSave", **APP),
        Step(
            "userAppDataWrite",
            lambda owner: {"id": owner.made["userAppSave"]["app"]["id"], "input": MILK},
        ),
        given("moderationMute", name="tom", minutes=600, reason="spam"),
        Step("pageSave", {"page": "overview", "input": {"source": "# Welcome\n"}}),
        Step("storeShare", link),
        given("mailSend", to=[f"matus@{domain}"], cc=[], subject="Lunch", text="At noon."),
        # No model answers on this box, so each of these waits or fails.
        given("tagAsk", question="When is lunch?"),
        given("assistantAsk", question="When is lunch?", context="office"),
        given("builderBuildStart", prompt="A clock", kind="widget"),
    ]


def friends(owner, eva):
    """A chat room both are in, made as any Matrix app would, with a session
    each from GraphQL; says what went wrong."""
    faults = [fault for one in (owner, eva) for fault in one.run([given("chatSession")])]
    if faults:
        return faults

    def matrix(one, method, path, body):
        token = one.made["chatSession"]["accessToken"]
        caller = one.caller.wearing({"Authorization": f"Bearer {token}"})
        status, said = caller.rest(method, f"/_matrix/client/v3/{path}", body)
        if status != 200:
            faults.append(f"{one.who}: {method} {path}: {status} {said!r:.300}")
        return said if isinstance(said, dict) else {}

    invited = [eva.made["chatSession"]["userId"]]
    room = {"name": "Garden", "preset": "private_chat", "invite": invited}
    owner.made["room"] = matrix(owner, "POST", "createRoom", room).get("room_id", "")
    path = f"rooms/{quote(owner.made['room'], safe='')}"
    matrix(eva, "POST", f"{path}/join", {})
    hello = {"msgtype": "m.text", "body": "Is the shed open?"}
    matrix(eva, "PUT", f"{path}/send/m.room.message/hello", hello)
    return faults
