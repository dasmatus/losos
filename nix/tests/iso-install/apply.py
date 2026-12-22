# Claim the installed box and press Apply on it, as the owner's browser does.
# Spliced into iso-install.nix's test script after `answer` and `box`.
#
# This is the one test where `nixos-rebuild` reads the /etc/nixos the real
# installer laid. The installer left everything that tree is built from in
# the box's store, so the same settings applied again rebuild offline.
import ssl


def post(path, body, headers):
    unverified = ssl.create_default_context()
    unverified.check_hostname = False
    unverified.verify_mode = ssl.CERT_NONE
    request = urllib.request.Request(
        f"https://127.0.0.1:18443{path}", data=body.encode(), headers=headers
    )
    try:
        with urllib.request.urlopen(request, timeout=900, context=unverified) as reply:
            return json.loads(reply.read())
    except urllib.error.HTTPError as refused:
        raise Exception(f"POST {path}: {refused.code} {refused.read()!r}") from refused


def ready(status, body):
    assert status == 200, status
    assert json.loads(body)["ready"] is True, body


def pushed(status, body):
    # The first push to LosOS Repos carries the whole tree and holds the
    # lock an Apply needs: minutes under TCG, past nginx's timeout.
    assert status == 200, status
    sync = json.loads(body)["sync"]
    assert sync["state"] == "ok", sync


def apply_settings(settings):
    """Apply `settings` as the first owner; the rebuild's last message."""
    answer("/api/setup/claim", ready, 1800)
    owner = json.dumps({"name": "owner", "password": "Correct-horse-9-battery"})
    token = post("/api/setup/claim", owner, {"Content-Type": "application/json"})["token"]
    auth = {"Authorization": f"Bearer {token}"}
    answer("/api/config", pushed, 3600, auth)
    job = post("/api/apply", settings, {**auth, "Content-Type": "text/plain"})["job"]
    message = ""

    def settled(status, body):
        nonlocal message
        assert status == 200, status
        state = json.loads(body)
        assert state["state"] in ("done", "failed"), state["state"]
        message = f"{state['state']}: {state['message']}"

    answer("/api/status", settled, 3600, auth)
    print(f"{job}: {message}")
    return message
