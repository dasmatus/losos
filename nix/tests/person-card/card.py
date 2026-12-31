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
    written = '{ writtenBy(name: "eva") { kind title } }'
    wrote = graph(written, matus)[0]["writtenBy"]
    assert [(i["kind"], i["title"]) for i in wrote] == [("topic", "Who has the big ladder?")], wrote
    for path in ("/api/chat/rooms?with=eva", "/api/mail/with?person=eva"):
        assert ask(path)[0] == 401, path
    assert graph(written)[1]["extensions"]["status"] == 401

with subtest("Eva's page is hers to write, and an administrator can take it down"):
    page = call("/api/profiles/eva", matus)["page"]
    assert page == {"accolades": ACCOLADES, "words": WORDS, "showcases": ["accolades", "words", "forum"]}, page
    code, said = ask("/api/account/page", eva, method="POST", data={"accolades": [{"emblem": "gold", "title": "Won"}]})
    assert code == 400 and "one emoji" in said, (code, said)
    assert ask("/api/people/profile/clear", eva, method="POST", data={"name": "matus", "kind": "accolades"})[0] == 403
    MINE = [{"emblem": "🔧", "title": "Fixed the printer by looking at it", "note": ""}]
    call("/api/account/page", matus, method="POST", data={"accolades": MINE})
    call("/api/people/profile/clear", matus, method="POST", data={"name": "matus", "kind": "accolades"})
    assert call("/api/profiles/matus", eva)["page"]["accolades"] == []
    call("/api/account/page", matus, method="POST", data={"accolades": MINE})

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

def pages():
    """The same three pages, with Eva's card open in each."""
    def opened(name):
        return [
            {"click": {"selector": name}},
            {"waitFor": {"selector": "[data-testid=person-card] :text('Who has the big ladder?')"}, "timeout": 120000},
            {"waitFor": {"selector": "[data-testid=person-card-add]:enabled"}, "timeout": 120000},
            # Pictures come last on an emulated box.
            {"sleep": 5000},
        ]
    letter = f"/mail?message={letters['Plan for the lake']}"
    return [
        shot("chat", f"/chat/#/room/{trip}", "[data-event-id]:has-text('I will bring the maps.')", opened(f"[data-event-id] {FROM_EVA}")),
        shot("mail", letter, "text=Plan for the lake >> visible=true", opened(FROM_EVA)),
        shot("people", "/settings/users", "[data-person=eva]", opened("[data-person=eva] [data-testid=person-name]")),
    ]

with subtest("Eva's name opens her card in Chat, Mail and Settings"):
    capture("after", pages(), LOOKS)

with subtest("Eva's page shows what she put on it, and Matus arranges his"):
    capture("page", [
        shot("eva", "/people/eva", "[data-testid=showcase-forum] a", []),
        shot("arranging", "/people/matus?edit", "[data-testid=accolade]", []),
        shot("writing", "/people/matus?edit", "[data-testid=accolade]", [
            {"click": {"selector": "[data-testid=accolade-add]"}},
            {"waitFor": {"selector": "[data-testid=accolade-title]"}},
        ]),
    ], LOOKS)

def own():
    """Where Matus finds his own page: Your account, and the menu on his name."""
    return [
        shot("account", "/settings/account", "[data-testid=profile-card]", []),
        shot("menu", "/", "[data-testid=signed-in-as] >> visible=true", [
            {"click": {"selector": "[data-testid=signed-in-as]"}},
            {"waitFor": {"selector": "[data-slot=person-menu]"}},
        ]),
    ]

with subtest("Matus finds his page from Your account and from his name"):
    # Each link opens his page, or the wait for it fails.
    account, menu = own()
    opened = {"waitFor": {"selector": "[data-testid=profile-arrange]"}, "timeout": 120000}
    capture("found", [
        {**account, "steps": [{"click": {"selector": "[data-testid=profile-arrange-link]"}}, opened]},
        {**menu, "steps": [*menu["steps"], {"click": {"selector": "[data-testid=person-menu-profile]"}}, opened]},
    ], LOOKS[:1])
    capture("own", own(), LOOKS[:1])

with subtest("one press puts Eva in the address book"):
    cards = Contacts(lambda args: laptop.succeed(f"curl -sk {args}"), f"{BASE}/cloud/api/graphql")
    assert cards.all(matus) == {"contacts": []}
    capture("added", [shot("added", "/settings/users", "[data-person=eva]", [
        {"click": {"selector": "[data-person=eva] [data-testid=person-name]"}},
        {"click": {"selector": "[data-testid=person-card-add]"}},
        {"waitFor": {"selector": "[data-testid=person-card-in-book]"}, "timeout": 120000},
    ])], LOOKS[:1])
    book = cards.all(matus)["contacts"]
    assert len(book) == 1, book
    assert (book[0]["name"], book[0]["matrix"], book[0]["emails"][0]["value"]) == ("Eva Novak", EVA_ID, "eva@mattbox.home.arpa"), book
    assert book[0].get("photo"), book

if BEFORE:
    with subtest("the same pages from before this change"):
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)
        cards.remove(matus, book[0]["id"])
        capture("before", pages(), LOOKS)
        capture("before-own", own(), LOOKS[:1])
