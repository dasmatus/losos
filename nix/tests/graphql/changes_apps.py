"""The owner's own widgets and apps: made, changed, checked, written to and
taken away."""

from writes import Step, named

LOOK, APPS = "/api/look", "/api/user-apps"
FILES = [
    {"name": "index.html", "content": "<p id='speed'></p><script src='wind.js'></script>"},
    {"name": "wind.js", "content": "document.getElementById('speed').textContent = '4 m/s';"},
]
COUNT = "function App() { return <p>{['one', 'two'].length}</p>; }"


def widget(owner):
    return owner.made["lookWidgetSave"]["widget"]["id"]


def app(owner):
    return owner.made["userAppSave"]["app"]["id"]


def data(owner):
    return f"{APPS}/{app(owner)}/data"


def write(**sent):
    return lambda owner: {"id": app(owner), "input": sent}


STEPS = [
    Step(
        "lookWidgetSave",
        {"input": {"name": "Wind", "span": "half", "files": FILES}},
        LOOK,
        lambda told: named(told["widgets"], "Wind").get("files"),
        FILES,
    ),
    Step(
        "lookWidgetSave",
        lambda owner: {
            "input": {"id": widget(owner), "name": "Gusts", "span": "full", "files": FILES}
        },
        LOOK,
        lambda told: [(one["name"], one["span"]) for one in told["widgets"]],
        [("Tides", "half"), ("Gusts", "full")],
        twice=True,
    ),
    Step("lookWidgetSave", {"input": {"name": " ", "files": FILES}}, refused=400),
    Step(
        "lookWidgetRemove",
        lambda owner: {"id": widget(owner)},
        LOOK,
        lambda told: [one["name"] for one in told["widgets"]],
        ["Tides"],
    ),
    Step(
        "userAppSave",
        {"input": {"name": "Count", "summary": "Counts.", "source": COUNT}},
        APPS,
        lambda told: named(told["apps"], "Count").get("summary"),
        "Counts.",
    ),
    Step(
        "userAppSave",
        lambda owner: {"input": {"id": app(owner), "name": "Tally", "source": COUNT}},
        APPS,
        lambda told: [one["name"] for one in told["apps"]],
        ["List", "Tally"],
    ),
    Step("userAppSave", {"input": {"name": "Broken", "source": "function App( {"}}, refused=400),
    Step("userAppCheck", {"input": {"source": COUNT}}, twice=True),
    Step("userAppCheck", {"input": {"source": "function App( {"}}, twice=True),
    Step(
        "userAppDataWrite",
        write(op="set", key="count", value={"now": 3, "was": [1, 2.5, None, "x"]}),
        data,
        lambda told: told["stored"],
        {"count": {"now": 3, "was": [1, 2.5, None, "x"]}},
        twice=True,
    ),
    Step(
        "userAppDataWrite",
        write(op="replace", collection="cards", items=[{"id": "keep", "turn": 1}]),
        data,
        lambda told: told["collections"],
        {"cards": [{"id": "keep", "turn": 1}]},
        twice=True,
    ),
    Step(
        "userAppDataWrite",
        write(op="update", collection="cards", id="keep", value={"turn": 2}),
        data,
        lambda told: told["collections"]["cards"],
        [{"id": "keep", "turn": 2}],
        twice=True,
    ),
    Step("userAppDataWrite", write(op="shake"), refused=400),
    Step(
        "userAppRemove",
        lambda owner: {"id": app(owner)},
        APPS,
        lambda told: [one["name"] for one in told["apps"]],
        ["List"],
    ),
]
