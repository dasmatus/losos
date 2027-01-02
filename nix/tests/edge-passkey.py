# Read into nix/tests/edge-people.nix, after edge-people-start.py. What it
# checks is listed in edge-passkey.nix.
import base64
import hashlib
import hmac
import struct
import time

ADMIN = "Salmon-Ladder-Spring-5"
used_steps = {}

def app_code(secret):
    """What the app shows, by both machines' clocks, never the same one twice."""
    key = base64.b32decode(secret + "=" * (-len(secret) % 8))
    while (step := int(box.succeed("date +%s")) // 30) <= used_steps.get(secret, -1):
        time.sleep(5)
    used_steps[secret] = step
    made = hmac.new(key, struct.pack(">Q", step), hashlib.sha1).digest()
    at = made[-1] & 15
    return f"{(struct.unpack('>I', made[at:at + 4])[0] & 0x7FFFFFFF) % 1000000:06d}"

def page(method, path, data=None, token=None):
    """A call of the gateway's page; it is signed in only with a token."""
    auth = [f"Authorization: Bearer {token}"] if token else []
    code, body = call(edge, f"http://127.0.0.1:8443/manage/api{path}", method, data, auth)
    return code, json.loads(body) if body.startswith("{") else body

def login(path, cookie, method="POST", data=None):
    """LosOS Login's own API, and the cookie it leaves the browser with."""
    sent = "" if data is None else f"-H 'Content-Type: application/json' -d {shlex.quote(json.dumps(data))}"
    said = edge.succeed(
        f"curl -sk -D /tmp/head -w '\\n%{{http_code}}' -X {method} -H {shlex.quote(cookie[0])} {sent}"
        f" https://{LAN}/auth/api{path}"
    )
    new = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", edge.succeed("cat /tmp/head"))
    body, code = said.rsplit("\n", 1)
    return int(code), (json.loads(body) if body.strip() else {}), ([f"Cookie: {new.group(1)}"] if new else cookie)

def add_app(cookie, password):
    """An authenticator app of their own, as Your account adds it."""
    code, body, cookie = login("/secondfactor/totp/register", cookie, "PUT")
    if code == 403:
        code, body, cookie = login("/user/session/elevation", cookie, data={"password": password})
        assert code == 200, (code, body)
        code, body, cookie = login("/secondfactor/totp/register", cookie, "PUT")
    assert code == 200, (code, body)
    secret = body["data"]["base32_secret"]
    code, body, _ = login("/secondfactor/totp/register", cookie, data={"token": app_code(secret)})
    assert code == 200, (code, body)
    return secret

def asked(path, token=None):
    """The ask that the gateway sends the person to the box with."""
    code, body = page("POST", path, {"id": "office-box"}, token)
    assert code == 200, (code, body)
    start, ask = body["url"].split("#")
    assert start == "https://office-box.local/gateway", body
    return ask

def approval(ask, headers):
    code, body = api("/api/edge/approval", headers, "POST", {"ask": ask})
    return code, json.loads(body)

def answer(url, token=None):
    start, back = url.split("/manage/#box/")
    assert start == "http://edge:8443", url
    ask, signed, account = back.split("/")
    return page("POST", "/sign-in/box/approval", {"ask": ask, "approval": signed, "account": account}, token)

joined = f"curl -fsS -H 'Authorization: Bearer {key}' 127.0.0.1:8443/manage/api/admins | jq -e '.boxes[0].name == \"office-box\"'"
edge.wait_until_succeeds(joined, timeout=300)

# The administrator has another name here than on the box.
assert page("POST", "/admins", {"name": "eva", "password": ADMIN}, key)[0] == 200
code, begun = page("POST", "/sign-in", {"name": "eva", "password": ADMIN})
code, session = page("POST", "/sign-in/code", {"ticket": begun["ticket"], "code": app_code(begun["app"]["secret"])})
assert code == 200, (code, session)
eva = session["token"]

with subtest("the box approves only a person with a second step behind them"):
    assert page("GET", "/sign-in")[1]["boxes"] == []
    ask = asked("/me/box", eva)
    weak = signs_in("matus", OWNER)
    assert weak, "the owner cannot sign in"
    for who in (weak, spare):
        code, said = approval(ask, who)
        assert (code, said.get("code")) == (409, "secondStep"), (code, said)
    assert api("/api/edge/approval", [], "POST", {"ask": ask})[0] == 401

with subtest("an administrator links the account they have on the box"):
    app = add_app(weak, OWNER)
    code, body, strong = login("/secondfactor/totp", signs_in("matus", OWNER), data={"token": app_code(app)})
    assert code == 200, (code, body)
    code, said = approval(ask, strong)
    assert code == 200, (code, said)
    assert answer(said["url"], eva) == (200, {"linked": "office-box"})
    assert page("GET", "/sign-in")[1]["boxes"] == [{"id": "office-box", "name": "office-box"}]

with subtest("the box's approval opens the gateway's page, once"):
    url = approval(asked("/sign-in/box"), strong)[1]["url"]
    code, said = answer(url)
    assert (code, said.get("name")) == (200, "eva"), (code, said)
    assert page("GET", "/boxes", token=said["token"])[0] == 200
    assert answer(url)[0] == 403

with subtest("a made up approval opens nothing"):
    url = approval(asked("/sign-in/box"), strong)[1]["url"]
    start, signed, account = url.rsplit("/", 2)
    assert answer(f"{start}/{'0' * 64}/{account}")[0] == 403
    url = approval(asked("/sign-in/box"), strong)[1]["url"]
    assert answer(url.rsplit("/", 1)[0] + "/mina")[0] == 403

with subtest("a box that left vouches for nobody"):
    code, body = api("/api/edge/path", strong, "POST", {"url": None})
    assert code == 200, (code, body)
    edge.wait_until_succeeds(
        "curl -fsS 127.0.0.1:8443/manage/api/sign-in | jq -e '.boxes == []'", timeout=120
    )
    assert page("POST", "/sign-in/box", {"id": "office-box"})[0] == 409
    assert approval("k" * 43, strong)[0] == 409
