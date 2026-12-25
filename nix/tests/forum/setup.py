import json
import re
import shlex

BOX = "192.168.1.1"
SOCKET = "/run/losos-forum/http.sock"
API = "/api/forum/graphql"

start_all()
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("nginx.service")
box.wait_for_open_port(443)
laptop.wait_for_unit("multi-user.target")
social.wait_for_unit("forum-social.service")
social.wait_for_open_port(443)

def curl(args):
    return laptop.succeed(f"curl -sk {args}")

def call(path, extra=""):
    out = curl(f"-w '\\n%{{http_code}}' {extra} 'https://{BOX}{path}'")
    body, code = out.rsplit("\n", 1)
    return int(code), body

def graph(query, variables=None, extra=""):
    """The data, and the first error or None."""
    asked = shlex.quote(json.dumps({"query": query, "variables": variables or {}}))
    code, body = call(API, f"{extra} -H 'Content-Type: application/json' --data-binary {asked}")
    assert code == 200, (code, body)
    answer = json.loads(body)
    return answer.get("data"), next(iter(answer.get("errors", [])), None)

def comments(ref):
    data, error = graph("query($ref: String!) { comments(ref: $ref) { posts { author } } }", {"ref": ref})
    assert error is None, error
    return data["comments"]["posts"]

def sign_in(name, password):
    body = json.dumps({"username": name, "password": password})
    head = curl(
        f"-D - -o /dev/null https://{BOX}/auth/api/firstfactor "
        f"-H 'Content-Type: application/json' -d '{body}'"
    )
    m = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
    assert m, f"no session cookie for {name}: {head}"
    return m.group(1)

def gate(tier):
    if tier is None:
        box.succeed(f"mkdir -p {GATE} && rm -f {GATE}/edge-path.env && touch {GATE}/edge-none")
    else:
        box.succeed(
            f"mkdir -p {GATE} && rm -f {GATE}/edge-none && "
            f"printf 'LOSOS_EDGE_PATH_URL=https://edge.test\\nLOSOS_EDGE_PATH_TIER={tier}\\n' > {GATE}/edge-path.env"
        )

def form(path, cookie, fields, extra=""):
    data = " ".join(f"--data-urlencode {shlex.quote(k + '=' + v)}" for k, v in fields.items())
    out = curl(
        f"-o /dev/null -w '%{{http_code}} %{{redirect_url}}' -H 'Cookie: {cookie}' "
        f"{extra} {data} 'https://{BOX}{path}'"
    )
    code, _, to = out.partition(" ")
    return int(code), to

def capture(plan, who=None):
    sign = f"--user {who[0]} --password '{who[1]}'" if who else ""
    laptop.succeed(
        f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
        f"--out /tmp/screens/{plan} {sign}",
        timeout=2400,
    )
    seen = json.loads(laptop.succeed(f"cat /tmp/screens/{plan}/report.json"))
    for page in seen:
        assert page["pageWidth"] <= page["width"], f"{plan}: a page scrolls sideways: {page}"
        assert page["csp"] == [], f"{plan}: the policy refused something: {page}"

def deliveries():
    return sorted(social.succeed("ls /var/lib/social/inbox").split())

def delivered(kind):
    for name in deliveries():
        out = social.succeed(f"forum-social check /var/lib/social/inbox/{name}")
        activity = json.loads(out)
        if activity["type"] == kind:
            return activity
    return None

gate("tertiary")
box.succeed(f"mkdir -p /var/lib/losos-test && echo '[\"mattbox.test\"]' > {PUBLIC_NAMES}")

with subtest("claim the box, and a second person"):
    claim = json.dumps({"name": USER, "password": PASSWORD})
    code, body = call("/api/setup/claim", f"-X POST -H 'Content-Type: application/json' -d '{claim}'")
    assert code == 200, (code, body)
    box.wait_for_unit("losos-login.service")
    box.systemctl("start losos-identity-setup.service")
    box.wait_until_succeeds("systemctl is-active losos-login.service")
    box.wait_for_open_port(9091)
    MATUS = sign_in(USER, PASSWORD)
    eva = json.dumps({
        "name": "eva", "displayName": "Eva Nová", "email": "eva@mattbox.local",
        "password": "Eva-Long-Password-3", "groups": [],
    })
    code, body = call(
        "/api/people",
        f"-X POST -H 'Cookie: {MATUS}' -H 'Content-Type: application/json' -d '{eva}'",
    )
    assert code == 200, (code, body)
    box.wait_until_succeeds("grep -q eva /var/lib/losos-identity/users.yml")
    EVA = None
    for _ in range(30):
        try:
            EVA = sign_in("eva", "Eva-Long-Password-3")
            break
        except AssertionError:
            box.sleep(2)
    assert EVA, "eva cannot sign in"

with subtest("the service is its own user on a socket only nginx's group opens"):
    box.wait_for_unit("losos-forum.service")
    box.wait_for_file(SOCKET)
    assert box.succeed("systemctl show -p User --value losos-forum.service").strip() == "losos-forum"
    assert box.succeed(f"stat -c '%a %U %G' {SOCKET}").strip() == "660 losos-forum losos-forum"
    assert "losos-forum" in box.succeed("id -nG nginx").split()
    box.fail(f"runuser -u nobody -- curl -sf --unix-socket {SOCKET} http://forum/health")
    box.succeed(f"curl -sf --unix-socket {SOCKET} http://forum/health")
    code, body = call("/api/me", f"-H 'Cookie: {MATUS}'")
    shared = json.loads(body)["shared"]
    assert "forum" in shared and "blog" in shared, shared
    # The page draws lososd's own sidebar for a person of the box: the
    # firewall lets the Forum's user reach the API (modules/daemon.nix).
    code, page = call("/forum/", f"-H 'Cookie: {MATUS}'")
    assert code == 200 and "settings/users" in page, page[:4000]
    box.fail("journalctl -u losos-forum.service | grep -q 'lososd did not say'")
