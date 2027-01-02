# Read into nix/tests/edge-people.nix, which says what each step asserts,
# after edge-people-start.py.
with subtest("a box that joins keeps its people while the gateway has none"):
    # A box with an owner joins by itself, so it leaves first to be on its own.
    code, body = api("/api/edge/path", spare, "POST", {"url": None})
    assert code == 200, (code, body)
    data = {"name": "mina", "displayName": "Mina", "password": FIRST, "groups": ["losos-backup"]}
    code, body = api("/api/people", spare, "POST", data)
    assert code == 200, (code, body)
    code, body = api("/api/edge/path", spare, "POST", {"url": "http://edge:8443"})
    assert code == 200, (code, body)
    edge.wait_until_succeeds(
        f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/people"
        " | jq -e '.boxes[0].state == \"inStep\" and (.elsewhere | length) == 2'",
        timeout=300,
    )
    assert signs_in("mina", FIRST), "mina is locked out by joining"
    on_box(".shared == null")

with subtest("someone added at the gateway signs in on the box"):
    eva = {"name": "eva", "displayName": "Eva K", "password": FIRST, "groups": ["losos-account", "losos-backup"]}
    manage("POST", "/people", eva)
    on_box(".users.eva != null")
    cookie = signs_in("eva", FIRST)
    assert cookie, box.succeed(f"cat {PEOPLE}")
    code, body = api("/api/me", cookie)
    assert code == 200 and "backup" in json.loads(body)["sections"], (code, body)

with subtest("the box does not change people itself, and keeps the hashes"):
    code, body = api("/api/people/remove", spare, "POST", {"name": "eva"})
    assert code == 409 and json.loads(body)["managedByEdge"] is True, (code, body)
    owner = signs_in("matus", OWNER)
    code, body = api("/api/people", owner, "POST", {"name": "adam", "password": FIRST, "groups": []})
    assert code == 409, (code, body)
    for who in (spare, owner):
        code, body = api("/api/people/managed/eva", who)
        assert code in (403, 404) and "argon2id" not in body, (code, body)

with subtest("a password changed on the box goes to the gateway"):
    code, body = api("/api/set-password", cookie, "POST", {"password": SECOND})
    assert code == 200, (code, body)
    saved = box.succeed(f"jq -r .users.eva.password {PEOPLE}").strip()
    edge.wait_until_succeeds(f"grep -qF {shlex.quote(saved)} /var/lib/losos-registrar/people.json", timeout=120)
    assert edge.succeed("stat -c %a /var/lib/losos-registrar/people.json").strip() == "600"
    assert signs_in("eva", SECOND) and not signs_in("eva", FIRST)

with subtest("an account of the box goes on every box with its password"):
    page = manage("POST", "/people/mina/adopt", {"box": "office-box"})
    assert [one["name"] for one in page["people"]] == ["eva", "mina"], page
    assert page["people"][1]["groups"] == ["losos-backup"], page
    on_box(".users.mina.shared != null")
    assert signs_in("mina", FIRST)

with subtest("a suspension and a removal end the access"):
    manage("POST", "/people/eva", {"suspended": True})
    on_box(".users.eva.disabled == true")
    assert not signs_in("eva", SECOND)
    manage("POST", "/people/eva", {"suspended": False})
    on_box(".users.eva.disabled == false")
    session = signs_in("eva", SECOND)
    assert session and api("/api/me", session)[0] == 200
    manage("DELETE", "/people/eva")
    on_box(".users.eva == null")
    # Not a third refused password: LosOS Login would ban this address.
    code, body = api("/api/me", session)
    assert code == 401, (code, body)
    assert signs_in("matus", OWNER)

with subtest("once the box left, its people are its own"):
    code, body = api("/api/edge/path", spare, "POST", {"url": None})
    assert code == 200, (code, body)
    on_box(".users.mina.shared == null")
    code, body = api("/api/people/remove", spare, "POST", {"name": "mina"})
    assert code == 200, (code, body)
    assert not signs_in("mina", FIRST)
