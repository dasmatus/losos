# The machines of nix/tests/deployed.nix, started and claimed. deployed.nix
# puts AFTER above it.
import json

BOX = "192.168.1.1"
PASSWORD = "Correct-Horse-Battery-9"
DOCKER = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"

boot(internet)
internet.wait_for_unit("nginx.service")
internet.wait_for_open_port(443)
boot(box)
box.wait_for_unit("lososd.service")
box.wait_for_open_port(8082)
box.wait_for_unit("nginx.service")
box.wait_for_open_port(443)
boot(laptop)
laptop.wait_for_unit("multi-user.target")

claim = json.dumps({"name": "matus", "password": PASSWORD})
answer = laptop.succeed(
    f"curl -sk -X POST https://{BOX}/api/setup/claim -H 'Host: {BOX}' "
    f"-H 'Content-Type: application/json' -d '{claim}'"
)
TOKEN = json.loads(answer)["token"]
box.wait_for_unit("losos-login.service")
box.systemctl("start losos-identity-setup.service")
box.wait_until_succeeds("systemctl is-active losos-login.service")
box.wait_for_open_port(9091)


def capture(plan):
    # Once more on a slow machine, where the browser can give up on a page.
    laptop.wait_until_succeeds(
        f"losos-capture --base https://{BOX} --plan /etc/losos-test/plan-{plan}.json "
        f"--out /tmp/screens/{plan} --user matus --password '{PASSWORD}'",
        timeout=1800,
    )
    laptop.copy_from_machine(f"/tmp/screens/{plan}", "screens")
    for page in json.loads(laptop.succeed(f"cat /tmp/screens/{plan}/report.json")):
        assert page["csp"] == [], f"{plan}: the policy refused something: {page}"


def api(method, path, body=None):
    data = f"-H 'Content-Type: application/json' -d '{json.dumps(body)}'" if body else ""
    out = box.succeed(
        f"curl -s --max-time 300 -w '\\n%{{http_code}}' -X {method} 'http://127.0.0.1:8082{path}' "
        f"-H 'Authorization: Bearer {TOKEN}' {data}",
        timeout=400,
    )
    text, code = out.rsplit("\n", 1)
    assert int(code) == 200, (path, code, text)
    return json.loads(text)


def install(item):
    return api("POST", "/api/store/install", {"itemId": item, "target": "box"})
