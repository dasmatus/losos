# A box LosOS Login signs people in to, asked over the LAN. Joined in front of
# the steps of nix/tests/{login-carry,login-import,no-js-code}.nix.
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
RQLITE = "/var/lib/losos-login-rqlite"
UNITS = "losos-login.path losos-login.service losos-login-rqlite.service"
MARK = "losos-two-factor"
used_steps = {}


class Box:
    """One box, asked from another machine over the LAN: nginx refuses the
    admin pages to a request from the box itself."""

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
        """Claimed by Matus, with Eva beside; an app each."""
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

    def back_to_the_old_store(self):
        """As the older build left them: in its own file, with no rqlite."""
        self.machine.succeed(f"systemctl stop {UNITS}")
        tables = " ".join(f"'.dump {name}'" for name in ("totp", "passkeys", "passkey_people"))
        self.machine.succeed(
            f"sqlite3 {RQLITE}/db.sqlite {tables} | sqlite3 {OLD}",
            f"sqlite3 {OLD} 'PRAGMA journal_mode = WAL; CREATE TABLE sessions (digest TEXT)'",
            f"chown losos-login:losos-login {OLD}*",
            f"rm -rf {RQLITE} /var/lib/losos-login/carried",
        )

    def ready(self):
        self.machine.wait_for_unit("losos-login.service")
        self.machine.wait_for_open_port(9091)
        health = f"curl -skf https://{self.address}/auth/api/health"
        self.laptop.wait_until_succeeds(health, timeout=120)

    def start(self, build=""):
        switch = f"/run/booted-system{build}/bin/switch-to-configuration"
        self.machine.succeed(f"{switch} test >&2", f"systemctl start {UNITS}")
        self.ready()
        pid = self.machine.succeed("systemctl show -P MainPID losos-login.service").strip()
        self.machine.succeed(f"tr '\\0' ' ' < /proc/{pid}/cmdline | grep -q -- --rqlite")

    def old_factors(self):
        """Every factor in the old file, as SQLite prints it."""
        columns = "name, hex(sealed), created, used_step"
        return self.machine.succeed(f"sqlite3 {OLD} 'SELECT {columns} FROM totp ORDER BY name'")
