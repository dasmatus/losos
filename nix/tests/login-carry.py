# The steps of nix/tests/login-carry.nix.
import base64
import hashlib
import hmac
import json
import re
import struct
import time

PASSWORD = "Correct-Horse-Battery-9"
EVAS = "Eva-Long-Password-33"
PEOPLE = "/var/lib/losos-identity/users.yml"
OLD = "/var/lib/losos-login/sessions.sqlite3"
MARK = "losos-two-factor"
used_steps = {}


class Box:
    """One box, asked over the LAN from the other: nginx refuses the admin
    pages to a request from the box itself."""

    def __init__(self, machine, laptop, address):
        self.machine = machine
        self.laptop = laptop
        self.address = address

    def ask(self, path, cookie="", method="GET", data=None, extra=""):
        """The answer's code, its JSON and the session cookie to go on with."""
        args = f"-X {method} https://{self.address}{path} -H 'Cookie: {cookie}' {extra}"
        if data is not None:
            args += f" -H 'Content-Type: application/json' -d '{json.dumps(data)}'"
        out = self.laptop.succeed(f"curl -sk -D /tmp/head -w '\\n%{{http_code}}' {args}")
        body, code = out.rsplit("\n", 1)
        head = self.laptop.succeed("cat /tmp/head")
        found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
        body = json.loads(body) if body.strip().startswith("{") else {}
        return int(code), body, found.group(1) if found else cookie

    def sign_in(self, name, password):
        data = {"username": name, "password": password}
        code, body, cookie = self.ask("/auth/api/firstfactor", method="POST", data=data)
        assert code == 200 and cookie, (code, body)
        return cookie

    def code(self, secret):
        """A code for `secret` by the box's clock, never one used before."""
        key = base64.b32decode(secret + "=" * (-len(secret) % 8))
        while True:
            step = int(self.machine.succeed("date +%s")) // 30
            want = max(step, used_steps.get(secret, -1) + 1)
            if want <= step + 1:
                break
            time.sleep(5)
        used_steps[secret] = want
        mac = hmac.new(key, struct.pack(">Q", want), hashlib.sha1).digest()
        at = mac[-1] & 0x0F
        return f"{(struct.unpack('>I', mac[at:at + 4])[0] & 0x7FFFFFFF) % 1000000:06d}"

    def add_app(self, name, password):
        """Add an authenticator app as the account page does; its secret."""
        register = "/auth/api/secondfactor/totp/register"
        cookie = self.sign_in(name, password)
        code, body, cookie = self.ask(register, cookie, "PUT")
        if code == 403:
            elevation = "/auth/api/user/session/elevation"
            code, body, cookie = self.ask(elevation, cookie, "POST", {"password": password})
            assert code == 200, (code, body)
            code, body, cookie = self.ask(register, cookie, "PUT")
        assert code == 200, (code, body)
        secret = body["data"]["base32_secret"]
        code, body, _ = self.ask(register, cookie, "POST", {"token": self.code(secret)})
        assert code == 200, (code, body)
        self.wait_mark(name, True)
        return secret

    def wait_mark(self, name, asked):
        """Until lososd's mark says a second step is asked of `name`, or not."""
        self.machine.wait_until_succeeds(
            f"jq -e '.users.{name}.groups | (index(\"{MARK}\") != null) == {json.dumps(asked)}' {PEOPLE}",
            timeout=120,
        )

    def opens(self, cookie):
        """Whether the session gets past nginx to lososd."""
        return self.ask("/api/me", cookie)[0] == 200

    def takes(self, name, password, secret):
        """A password alone is refused, and with a code of `secret` it opens."""
        cookie = self.sign_in(name, password)
        assert not self.opens(cookie), f"{name}'s password alone opened the box"
        data = {"token": self.code(secret)}
        code, body, cookie = self.ask("/auth/api/secondfactor/totp", cookie, "POST", data)
        assert code == 200, (code, body)
        assert self.opens(cookie), name
        return cookie

    def claim(self):
        """Claimed by Matus, with Eva beside; an app each, on the old store."""
        self.machine.wait_for_unit("lososd.service")
        self.machine.wait_for_open_port(443)
        data = {"name": "matus", "password": PASSWORD}
        host = f"-H 'Host: {self.address}'"
        code, body, _ = self.ask("/api/setup/claim", method="POST", data=data, extra=host)
        assert code == 200, (code, body)
        self.ready()
        eva = {"name": "eva", "displayName": "Eva", "password": EVAS, "groups": ["losos-account"]}
        code, body, _ = self.ask("/api/people", self.sign_in("matus", PASSWORD), "POST", eva)
        assert code == 200, (code, body)
        self.apps = [self.add_app("matus", PASSWORD), self.add_app("eva", EVAS)]
        self.takes("matus", PASSWORD, self.apps[0])
        self.machine.fail("systemctl cat losos-login-rqlite.service")

    def ready(self):
        self.machine.wait_for_unit("losos-login.service")
        self.machine.wait_for_open_port(9091)
        health = f"curl -skf https://{self.address}/auth/api/health"
        self.laptop.wait_until_succeeds(health, timeout=120)

    def update(self, build):
        switch = f"/run/booted-system/specialisation/{build}/bin/switch-to-configuration"
        self.machine.succeed(f"{switch} test >&2")
        self.ready()
        # The new service answers, not the old one the path unit brought back.
        pid = self.machine.succeed("systemctl show -P MainPID losos-login.service").strip()
        self.machine.succeed(f"tr '\\0' ' ' < /proc/{pid}/cmdline | grep -q -- --rqlite")

    def old_factors(self):
        """Every factor in the old file, as SQLite prints it."""
        return self.machine.succeed(
            f"sqlite3 {OLD} 'SELECT name, hex(sealed), created, used_step FROM totp ORDER BY name'"
        )


start_all()
pair = (box, late)  # noqa: F821
box = Box(*pair, "192.168.1.1")
late = Box(*reversed(pair), "192.168.1.2")

with subtest("two boxes on the older store, with an authenticator app each"):
    for machine in pair:
        machine.wait_for_unit("multi-user.target")
    box.claim()
    late.claim()

with subtest("an update carries the apps over and leaves the old file"):
    kept = box.old_factors()
    box.update("update")
    box.machine.succeed("systemctl is-active losos-login-rqlite.service")
    box.wait_mark("matus", True)
    box.takes("matus", PASSWORD, box.apps[0])
    box.takes("eva", EVAS, box.apps[1])
    now = box.old_factors()
    assert now == kept, f"the old file changed from {kept} to {now}"
    marker = box.machine.succeed("stat -c '%U %a' /var/lib/losos-login/carried").strip()
    assert marker == "losos-login 600", marker

with subtest("the second step is still asked for while rqlite is down"):
    since = box.machine.succeed("date +%s").strip()
    # The path unit would bring both services back.
    box.machine.succeed("systemctl stop losos-login.path losos-login-rqlite.service")
    # lososd looks at the marks every ten seconds.
    warned = "second factors could not be read"
    box.machine.wait_until_succeeds(
        f"journalctl -u lososd.service --since @{since} | grep -q '{warned}'", timeout=120
    )
    box.wait_mark("matus", True)

with subtest("without the carry-over a password alone opens the box"):
    late.update("without-carry")
    late.wait_mark("matus", False)
    late.wait_mark("eva", False)
    alone = late.sign_in("matus", PASSWORD)
    assert late.opens(alone), "the loss this test is about did not happen"
    newer = late.add_app("eva", EVAS)

with subtest("the next update brings the lost app back and keeps the newer one"):
    late.update("update")
    late.wait_mark("matus", True)
    assert not late.opens(alone), "a session from before still opens the box"
    owner = late.takes("matus", PASSWORD, late.apps[0])
    late.takes("eva", EVAS, newer)

with subtest("a reset afterwards is not undone by a restart"):
    code, body, _ = late.ask("/api/people/two-factor/reset", owner, "POST", {"name": "eva"})
    assert code == 200, (code, body)
    late.machine.succeed("systemctl restart losos-login-carry.service losos-login.service")
    late.ready()
    late.wait_mark("eva", False)
    assert late.opens(late.sign_in("eva", EVAS)), "the reset app came back"
