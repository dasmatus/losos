with subtest("a visitor reads, and is sent to LosOS Login to write"):
    code, page = call("/forum/")
    assert code == 200 and 'data-forum="index"' in page, (code, page[:500])
    assert "data-forum-sign-in" in page, page[:2000]
    assert "General" in page and "Lounge" in page, page[:4000]
    out = curl(f"-o /dev/null -w '%{{http_code}} %{{redirect_url}}' -d 'title=x&body=y' https://{BOX}/forum/c/general/topics")
    assert out.startswith("303 ") and "/auth/" in out, out
    # Headers naming a person are nginx's to set.
    code, page = call("/forum/", "-H 'X-Losos-Forum-User: matus' -H 'X-Losos-Forum-Groups: losos-admins'")
    assert "data-forum-sign-in" in page, page[:2000]
    code, body = call("/api/forum/status", "-H 'X-Losos-Forum-User: matus'")
    assert json.loads(body)["me"] is None, body

with subtest("people start topics, reply and talk in a channel"):
    code, to = form("/forum/c/general/topics", MATUS, {
        "title": "Welcome to the box",
        "body": "This is **our** forum. Say hello below.",
    })
    assert code == 303 and "/forum/t/1" in to, (code, to)
    code, to = form("/forum/t/1/replies", EVA, {"body": "Hello from Eva!"})
    assert code == 303, (code, to)
    code, to = form("/forum/c/general/topics", EVA, {
        "title": "Printer on the LAN", "body": "Does anyone share one?",
    })
    assert code == 303, (code, to)
    for who, text in [(MATUS, "Morning, everyone."), (EVA, "Coffee is on."), (MATUS, "Thanks!")]:
        code, _ = form("/forum/c/lounge/messages", who, {"body": text})
        assert code == 303, code
    code, page = call("/forum/t/1")
    assert code == 200 and "<strong>our</strong>" in page and "Hello from Eva!" in page, page[:3000]
    code, page = call("/forum/latest")
    assert "Printer on the LAN" in page and "Welcome to the box" in page
    code, body = call("/api/forum/c/lounge")
    code, frag = call("/forum/c/lounge/messages?after=0")
    ids = re.findall(r'data-message="(\d+)"', frag)
    assert len(ids) == 3, frag
    code, frag = call(f"/forum/c/lounge/messages?after={ids[0]}")
    assert re.findall(r'data-message="(\d+)"', frag) == ids[1:], frag
    # Only an administrator announces.
    code, to = form("/forum/c/announcements/topics", EVA, {"title": "x", "body": "y"})
    assert "failed=" in to, to

with subtest("a form from another site is refused"):
    for extra in ["-H 'Sec-Fetch-Site: cross-site'", "-H 'Origin: https://evil.example'"]:
        code, _ = form("/forum/t/1/replies", MATUS, {"body": "forged"}, extra)
        assert code == 403, (extra, code)
    assert "forged" not in call("/forum/t/1")[1]

with subtest("behind a local gateway, or with no edge, the Forum is read-only"):
    for tier, reason in [("secondary", "secondaryPath"), (None, "noEdge")]:
        gate(tier)
        code, page = call("/forum/t/1", f"-H 'Cookie: {MATUS}'")
        assert code == 200 and "data-forum-closed" in page, page[:3000]
        assert 'name="body"' not in page, "a reply form is still shown"
        code, body = call(
            "/api/forum/topics",
            f"-H 'Cookie: {MATUS}' -H 'Content-Type: application/json' "
            "-d '{\"category\":\"general\",\"title\":\"x\",\"body\":\"y\"}'",
        )
        assert code == 409 and json.loads(body)["reason"] == reason, (code, body)
        code, _ = form("/forum/t/1/replies", MATUS, {"body": "while closed"})
        assert code == 409, code
        code, _ = call("/.well-known/webfinger?resource=acct:matus@mattbox.test")
        assert code == 404, code
    capture("closed", who=(USER, PASSWORD))
    gate("tertiary")
