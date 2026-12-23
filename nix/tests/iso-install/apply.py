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


def print_rebuild_log(auth):
    """What the rebuild printed, from Settings › Logs: the box has no shell."""
    path = "/api/logs/download?unit=rebuilds&priority=7&span=boot"
    answer(path, lambda _status, body: print(body), 60, auth)


def ready(status, body):
    assert status == 200, status
    assert json.loads(body)["ready"] is True, body


def configured(status, body):
    assert status == 200, status
    assert json.loads(body)["enabled"] is True, body


def apply_settings(settings):
    """Apply `settings` as the first owner; the rebuild's last message."""
    answer("/api/setup/claim", ready, 1800)
    owner = json.dumps({"name": "owner", "password": "Correct-horse-9-battery"})
    token = post("/api/setup/claim", owner, {"Content-Type": "application/json"})["token"]
    auth = {"Authorization": f"Bearer {token}"}
    # Pressed at once, as a new owner does. The first copy of the whole tree
    # to LosOS Repos is usually still running, minutes under TCG.
    print(answer("/api/config", configured, 600, auth))
    pressed = time.monotonic()
    job = post("/api/apply", settings, {**auth, "Content-Type": "text/plain"})["job"]
    waited = time.monotonic() - pressed
    print(f"Apply answered after {waited:.0f} s")
    assert waited < 300, waited
    message = ""

    def settled(status, body):
        nonlocal message
        assert status == 200, status
        state = json.loads(body)
        assert state["state"] in ("done", "failed"), state["state"]
        message = f"{state['state']}: {state['message']}"

    answer("/api/status", settled, 3600, auth)
    print(f"{job}: {message}")
    if message.startswith("failed: "):
        print_rebuild_log(auth)
    return message
