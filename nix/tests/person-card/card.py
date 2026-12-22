# nix/tests/person-card.nix, second half: what the box answers about Eva,
# and the card in a browser.

with subtest("the box says what the two share, to the one who asks"):
    rooms = call("/api/chat/rooms?with=eva", matus)["rooms"]
    assert {r["id"]: (r["name"], r["direct"]) for r in rooms} == {direct: (None, True), trip: ("Lake trip", False)}, rooms
    assert rooms[0]["id"] == direct, rooms
    assert call("/api/chat/rooms?with=nobody", matus) == {"rooms": []}
    mail = call("/api/mail/with?person=eva", matus)
    assert mail["address"] == "eva@mattbox.home.arpa", mail
    assert [m["subject"] for m in mail["messages"]] == ["Plan for the lake"], mail
    # Eva's own mailbox answers Eva: she sent both and binned neither.
    theirs = call("/api/mail/with?person=matus", eva)["messages"]
    assert {m["subject"] for m in theirs} == {"Plan for the lake", "Old plan"}, theirs
    wrote = call("/api/forum/people/eva", matus)["items"]
    assert [(i["kind"], i["title"]) for i in wrote] == [("topic", "Who has the big ladder?")], wrote
    for path in ("/api/chat/rooms?with=eva", "/api/mail/with?person=eva", "/api/forum/people/eva"):
        assert ask(path)[0] == 401, path

def capture(out, shots, looks):
    folder = os.path.join(laptop.out_dir, out)
    os.makedirs(folder, exist_ok=True)
    plan = os.path.join(folder, "plan.json")
    with open(plan, "w") as file:
        json.dump({"variants": looks, "shots": shots}, file)
    run = subprocess.run(
        [CAPTURE, "--base", BASE, "--plan", plan, "--out", folder, "--user", "matus", "--password", PASSWORD,
         "--proxy", "socks5://127.0.0.1:1080"],
        capture_output=True, text=True, timeout=3600,
    )
    print(run.stdout, run.stderr)
    assert run.returncode == 0, f"{out}: {run.stderr[-2000:]}"
    with open(os.path.join(folder, "report.json")) as file:
        for page in json.load(file):
            assert page["csp"] == [], f"the policy refused something: {page}"
            assert page["pageWidth"] <= page["width"], f"a page scrolls sideways: {page}"

LOOKS = [
    {"suffix": "light", "width": 1280, "height": 860, "colorScheme": "light", "dpr": 2, "hideCaret": True},
    {"suffix": "dark-phone", "width": 390, "height": 844, "colorScheme": "dark", "dpr": 2, "hideCaret": True},
]
SEEN = {"losos-tour": "seen", "losos-tour:matus": "seen"}
FROM_EVA = "[data-testid=person-name]:has-text('Eva')"

def shot(name, path, ready, steps):
    return {"name": name, "path": path, "live": True, "settle": 2500, "storage": SEEN,
            "waitFor": {"selector": ready}, "steps": steps}

def pages(card):
    """The same three pages, with Eva's card open in each when `card`."""
    def opened(name):
        return [
            {"click": {"selector": name}},
            {"waitFor": {"selector": "[data-testid=person-card] :text('Who has the big ladder?')"}, "timeout": 120000},
            {"waitFor": {"selector": "[data-testid=person-card-add]:enabled"}, "timeout": 120000},
            # Pictures come last on an emulated box.
            {"sleep": 5000},
        ] if card else []
    letter = f"/mail?message={letters['Plan for the lake']}" if card else "/mail"
    read = [] if card else [{"click": {"text": "Plan for the lake"}}, {"waitFor": {"selector": "text=Two canoes, lunch on the far shore, back by five. >> visible=true"}}]
    return [
        shot("chat", f"/chat/#/room/{trip}", "[data-event-id]:has-text('I will bring the maps.')", opened(f"[data-event-id] {FROM_EVA}")),
        shot("mail", letter, "text=Plan for the lake >> visible=true", read + opened(FROM_EVA)),
        shot("people", "/settings/users", "[data-person=eva]", opened("[data-person=eva] [data-testid=person-name]")),
    ]

with subtest("Eva's name opens her card in Chat, Mail and Settings"):
    capture("after", pages(True), LOOKS)

with subtest("one press puts Eva in the address book"):
    assert call("/cloud/api/contacts", matus) == {"contacts": []}
    capture("added", [shot("added", "/settings/users", "[data-person=eva]", [
        {"click": {"selector": "[data-person=eva] [data-testid=person-name]"}},
        {"click": {"selector": "[data-testid=person-card-add]"}},
        {"waitFor": {"selector": "[data-testid=person-card-in-book]"}, "timeout": 120000},
    ])], LOOKS[:1])
    book = call("/cloud/api/contacts", matus)["contacts"]
    assert len(book) == 1, book
    assert (book[0]["name"], book[0]["matrix"], book[0]["emails"][0]["value"]) == ("Eva Novak", EVA_ID, "eva@mattbox.home.arpa"), book
    assert book[0].get("photo"), book

if BEFORE:
    with subtest("the same pages from before a name opened anything"):
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)
        capture("before", pages(False), LOOKS)
