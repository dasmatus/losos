# The script of nix/tests/mesh-backup.nix, which sets ORDER, EDGE and TOKEN.
import json
import shlex

docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"
LEDGER = "/var/lib/losos-registrar/market-test.json"
REPO = EDGE + "/market/storage/" + ORDER + "/"
VOLUME = ORDER.replace("_", "-")
SERVER = "rest-" + VOLUME
ON_DISK = f"/var/lib/losos-volumes/mesh/{VOLUME}/data"
COPY = f"/var/lib/losos-hivemind/volumes/mesh.{VOLUME}.volume"
NOTE = "the plate of salmon stays in the family"
ROW = "a row the database must keep"

def token():
    return buyer.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()

def api(method, path, body=None, expect=200):
    args = f"-s -o /tmp/api.out -w '%{{http_code}}' -X {method} -H 'Authorization: Bearer {token()}'"
    if body is not None:
        args += f" -H 'Content-Type: application/json' --data-binary {shlex.quote(json.dumps(body))}"
    code = buyer.succeed(f"curl {args} http://127.0.0.1:8082{path}").strip()
    out = buyer.succeed("cat /tmp/api.out")
    assert code == str(expect), f"{method} {path} answered {code}, expected {expect}: {out}"
    return json.loads(out) if out.strip() else None

def wait_job(state, timeout=600):
    buyer.wait_until_succeeds(
        f"curl -fsS -H 'Authorization: Bearer {token()}' http://127.0.0.1:8082/api/backup "
        f"| jq -e '.job.state == \"{state}\" or .job.state == \"failed\"'",
        timeout=timeout,
    )
    job = api("GET", "/api/backup")["job"]
    print("job:", job)
    assert job["state"] == state, f"job ended {job['state']}: {job.get('message')}"
    return job

def sha256(text):
    return buyer.succeed(f"printf %s {shlex.quote(text)} | sha256sum | cut -c1-64").strip()

def set_door(door):
    body = json.dumps({"appliance_id": "mattbox", "token": TOKEN, "order_id": ORDER, "door": door})
    code = buyer.succeed(
        "curl -s -o /tmp/door.out -w '%{http_code}' -H 'Content-Type: application/json' "
        f"--data-binary {shlex.quote(body)} {EDGE}/market/storage-door"
    ).strip()
    assert code == "204", f"storage-door answered {code}: {buyer.succeed('cat /tmp/door.out')}"

def through_door(secret, path="config"):
    return buyer.succeed(
        f"curl -s --path-as-is -o /dev/null -w '%{{http_code}}' -u {ORDER}:{secret} {REPO}{path}"
    ).strip()

def ledger():
    """The order as the edge has it on disk."""
    saved = json.loads(edge.succeed(f"cat {LEDGER}"))
    return saved["orders"][ORDER].get("storage"), saved.get("doors", {}).get(ORDER)

def told(_last=False):
    """What each side says, for a wait that drags on."""
    print(ledger()[0])
    for node, unit in [(edge, "losos-registrar"), (seller, "losos-docker-mesh"), (seller, "losos-volumes")]:
        print(node.execute(f"journalctl -u {unit} -o cat | tail -n 6")[1])
    print(edge.execute(f"{docker} service ps {SERVER} --no-trunc --format '{{{{.CurrentState}}}} {{{{.Error}}}}'")[1])

def stored(what, check, timeout=900):
    """Wait until the ledger's record of the order's server passes `check`."""
    def ready(last):
        done = check(ledger()[0] or {})
        if not done and last:
            told()
        return done
    print(what)
    retry(ready, timeout_seconds=timeout)
