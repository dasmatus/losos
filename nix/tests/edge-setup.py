# The script of edge-setup.nix; what it checks is listed there.
import base64
import hashlib
import hmac
import json
import shlex
import struct

state = "/var/lib/losos-registrar"


def app_code(secret, later=0):
    """What the authenticator app shows, by the gateway's clock."""
    now = int(edge.succeed("date +%s").strip()) // 30 + later
    key = base64.b32decode(secret + "=" * (-len(secret) % 8))
    made = hmac.new(key, struct.pack(">Q", now), hashlib.sha1).digest()
    start = made[-1] & 15
    return f"{(struct.unpack('>I', made[start:start + 4])[0] & 0x7FFFFFFF) % 1000000:06}"


def ask(method, path, body=None, token=""):
    sent = "" if body is None else f"-H 'Content-Type: application/json' -d {shlex.quote(json.dumps(body))} "
    auth = f"-H 'Authorization: Bearer {token}' " if token else ""
    code = edge.succeed(
        f"curl -s -o /tmp/body -w '%{{http_code}}' -X {method} {auth}{sent}http://localhost:8443/manage/api/{path}"
    )
    said = edge.succeed("cat /tmp/body")
    return code.strip(), json.loads(said) if said.startswith("{") else said


def screen(shows):
    edge.wait_until_succeeds(f"grep -qF {shlex.quote(shows)} /dev/vcs1")
    return edge.succeed("cat /dev/vcs1")


edge.start()
edge.wait_for_open_port(8443)
key = edge.succeed(f"cat {state}/manage-key").strip()

with subtest("the screen shows the host's code and no key"):
    text = screen("ABCD-2345")
    assert "http://edge.local:8443/manage/" in text and key[:16] not in text, text
    edge.screenshot("before")
    assert edge.succeed(f"stat -c %a {state}/setup-code").strip() == "600"
    assert ask("GET", "sign-in") == ("200", {"named": False, "setup": True, "boxes": []})
    assert "<html" in edge.succeed("curl -fsS http://localhost:8443/manage/")

first = {"code": "ABCD-2345", "name": "eva", "password": "Correct-horse-42"}

with subtest("a wrong code makes nobody"):
    code, said = ask("POST", "setup", {**first, "code": "ZZZZ-9999"})
    assert code == "403", (code, said)
    edge.fail(f"grep -q eva {state}/admins.json")

with subtest("the code makes the first administrator"):
    assert ask("POST", "setup/code", {"code": "abcd2345"})[0] == "204"
    code, begun = ask("POST", "setup", first)
    assert code == "200" and begun["key"] == key, (code, begun)
    typed = {"ticket": begun["ticket"], "code": app_code(begun["app"]["secret"])}
    code, session = ask("POST", "sign-in/code", typed)
    assert code == "200", (code, session)
    assert ask("GET", "boxes", token=session["token"])[0] == "200"

with subtest("the setup is over, also after a restart"):
    for _ in range(2):
        edge.fail(f"test -e {state}/setup-code")
        assert ask("POST", "setup", {**first, "name": "mallory"})[0] == "409"
        assert ask("GET", "sign-in") == ("200", {"named": True, "setup": False, "boxes": []})
        edge.succeed("systemctl restart losos-registrar.service")
        edge.wait_for_open_port(8443)
    text = screen("Set up by eva on ")
    assert key[:16] in text and "ABCD-2345" not in text, text
    edge.screenshot("after")

with subtest("with nobody left it opens again, with a new code"):
    assert ask("DELETE", "admins/eva", token=key)[0] == "200"
    fresh = edge.wait_until_succeeds(f"cat {state}/setup-code").strip()
    assert fresh != "ABCD-2345", fresh
    screen(fresh)
