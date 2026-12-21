# Claim the installed box and press Apply on it, as the owner's browser does.
# Spliced into iso-install.nix's test script after `answer` and `box`.
#
# This is the one test where `nixos-rebuild` reads the /etc/nixos the real
# installer laid. The box is offline and its flake inputs are not in its
# store, so the rebuild has to fail; the check is where. Reaching for
# github.com means the installed tree is a flake Nix can open and read.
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


def apply_settings(settings):
    """Apply `settings` as the first owner; the rebuild's last message."""
    answer("/api/setup/claim", ready, 1800)
    owner = json.dumps({"name": "owner", "password": "Correct-horse-9-battery"})
    token = post("/api/setup/claim", owner, {"Content-Type": "application/json"})["token"]
    auth = {"Authorization": f"Bearer {token}"}
    job = post("/api/apply", settings, {**auth, "Content-Type": "text/plain"})["job"]
    message = ""

    def settled(status, body):
        nonlocal message
        assert status == 200, status
        state = json.loads(body)
        assert state["state"] in ("done", "failed"), state["state"]
        message = f"{state['state']}: {state['message']}"

    answer("/api/status", settled, 1800, auth)
    print(f"{job}: {message}")
    return message
