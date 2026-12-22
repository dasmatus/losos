# What nix/tests/home.nix checks, after home-seed.py; each @name@ is filled in
# by the Nix file.

with subtest("the Overview greets Matus with their own things, with and without a script"):
    # Synapse's first directory search is slow under TCG; the no-JS page
    # reads the same list inside the plugin's 30 s budget, so warm it first.
    laptop.wait_until_succeeds(
        f"curl -sfk -m 10 -H 'Cookie: {matus}' {BASE}/api/chat/people | jq -e .people", timeout=900)
    capture("@overview@", "after")
    capture("@noScript@", "after-no-js")
    if BEFORE:
        box.succeed("/run/booted-system/specialisation/before/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)
        capture("@overviewBefore@", "before")
        capture("@noScriptBefore@", "before-no-js")
        box.succeed("/run/booted-system/bin/switch-to-configuration test >&2")
        box.wait_for_open_port(8082)

with subtest("a quick message reaches Eva, end-to-end encrypted"):
    capture("@message@", "message")
    e = call("/api/chat/session", eva, method="POST", data={})
    sync = call("/_matrix/client/v3/sync?timeout=0", eva, token=f"Bearer {e['accessToken']}")
    rooms = sync["rooms"].get("invite", {})
    assert rooms, sync
    room = next(iter(rooms))
    call(f"/_matrix/client/v3/rooms/{room}/join", eva, method="POST", data={}, token=f"Bearer {e['accessToken']}")
    msgs = call(f"/_matrix/client/v3/rooms/{room}/messages?dir=b&limit=20", eva, token=f"Bearer {e['accessToken']}")
    sent = [m for m in msgs["chunk"] if m["sender"] == "@matus:mattbox.local" and m["type"] in ("m.room.encrypted", "m.room.message")]
    assert sent, msgs
    assert all(m["type"] == "m.room.encrypted" for m in sent), sent
