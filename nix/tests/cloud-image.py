# The script of nix/tests/cloud-image.nix. It asserts that:
#   1. the box copies a person's own file to the edge whole, by itself;
#   2. somebody else on the box can neither name that file nor reach it by a
#      path out of their own folder, and nothing goes to the edge;
#   3. a file that is no QCOW2 is refused, and the edge keeps nothing of it;
#   4. a copy called off leaves nothing on the edge;
#   5. the Machines page picks a file, copies it and shows it arrived, with a
#      picture of each step.
import json

BASE = "https://mattbox.local"
PASSWORD = "Correct-Horse-Battery-9"
IMAGES = "/var/lib/losos-registrar/vm-images"
COPY = "/api/vms/images/cloud"

for machine in [edge, box, laptop]:
    machine.start()
    machine.succeed("true")
edge.wait_for_unit("losos-registrar.service")
edge.wait_for_open_port(8444)
box.wait_for_unit("lososd.service")
trust(edge, box)
box.wait_for_unit("losos-cloud.service")
box.wait_for_unit("nginx.service")


def call(path, cookie="", method="GET", data=None):
    args = f"-sk -X {method} -w '\\n%{{http_code}}' '{BASE}{path}' -H 'Cookie: {cookie}'"
    if data is not None:
        args += f" -H 'Content-Type: application/json' -d '{json.dumps(data)}'"
    body, code = laptop.succeed(f"curl {args}").rsplit("\n", 1)
    return int(code), json.loads(body) if body.strip().startswith("{") else body


def ok(path, cookie="", method="GET", data=None):
    code, body = call(path, cookie, method, data)
    assert code < 300, (method, path, code, body)
    return body


def sign_in(name):
    data = json.dumps({"username": name, "password": PASSWORD})
    ask = f"curl -sk -D - -o /dev/null {BASE}/auth/api/firstfactor -H 'Content-Type: application/json' -d '{data}'"
    laptop.wait_until_succeeds(f"{ask} | grep -qi '^set-cookie: losos_session='", timeout=300)
    lines = laptop.succeed(ask).splitlines()
    return next(line.split(": ", 1)[1].split(";")[0] for line in lines if line.lower().startswith("set-cookie: losos_session="))


def put(cookie, source, path):
    laptop.succeed(
        f"curl -sk -T {source} -H 'Cookie: {cookie}' -o /dev/null -w '%{{http_code}}'"
        f" '{BASE}/cloud/api/files/content?path={path}' | grep -q '^2'"
    )


def on_edge():
    return edge.succeed(f"ls {IMAGES} 2>/dev/null || true").split()


def ended(cookie):
    laptop.wait_until_succeeds(
        f"curl -sk {BASE}{COPY} -H 'Cookie: {cookie}' | jq -e '.copy.state != \"copying\"'", timeout=600
    )
    return ok(COPY, cookie)["copy"]


def throttle(on):
    box.succeed("tc qdisc del dev eth1 root 2>/dev/null || true")
    if on:
        box.succeed("tc qdisc add dev eth1 root tbf rate 8mbit burst 64kb latency 400ms")


def pictures(name, shots):
    plan = {"width": 1280, "height": 900, "variants": [{"colorScheme": "light", "dpr": 2, "hideCaret": True}], "shots": shots}
    laptop.succeed(f"cat > /tmp/{name}.json <<'PLAN'\n{json.dumps(plan)}\nPLAN")
    laptop.succeed(
        f"losos-capture --base {BASE} --plan /tmp/{name}.json --out /tmp/{name} --user matus --password '{PASSWORD}'",
        timeout=1800,
    )
    laptop.copy_from_machine(f"/tmp/{name}", "")


def button(name):
    return {"role": "button", "name": name}


with subtest("the owner claims a box that shares its disk, and Eva may use the market"):
    laptop.wait_until_succeeds(f"curl -sfk {BASE}/api/setup/claim | jq -e .ready", timeout=900)
    ok("/api/setup/claim", method="POST", data={"name": "matus", "password": PASSWORD})
    box.wait_for_unit("losos-login.service")
    matus = sign_in("matus")
    people = {"name": "eva", "displayName": "Eva", "password": PASSWORD, "groups": ["losos-account", "losos-market"]}
    ok("/api/people", matus, "POST", people)
    eva = sign_in("eva")
    box.succeed("systemctl stop lososd.service")
    box.succeed("cd /var/lib/losos && jq '.sharing = true | .mode = \"mesh\"' state.json > s && cat s > state.json && rm s")
    box.succeed("systemctl start lososd.service")
    laptop.wait_until_succeeds(f"curl -sk {BASE}/api/vms -H 'Cookie: {matus}' | jq -e .available", timeout=300)

with subtest("the image is among the owner's files"):
    put(matus, "/etc/router.qcow2", "router.qcow2")

if BEFORE:
    pictures("before", [{"name": "start", "path": "/machines", "waitFor": {"selector": "[data-testid=machines-images]"}}])
else:
    with subtest("the box copies the owner's file to the edge whole"):
        ok(COPY, matus, "POST", {"path": "router.qcow2", "name": "By hand", "efi": True})
        copy = ended(matus)
        assert copy["state"] == "stored", copy
        assert "path" not in copy, copy
        kept = edge.succeed(f"sha256sum {IMAGES}/{copy['upload_id']}.qcow2").split()[0]
        assert kept == laptop.succeed("sha256sum /etc/router.qcow2").split()[0]
        edge.succeed(f"test $(stat -c %a {IMAGES}/{copy['upload_id']}.qcow2) = 600")
        stored = on_edge()

    with subtest("Eva cannot send the owner's file, by its name or by a way around"):
        for path in ["router.qcow2", "../notshared/files/router.qcow2", "/var/lib/losos-cloud/notshared/files/router.qcow2"]:
            code, body = call(COPY, eva, "POST", {"path": path, "name": "Taken"})
            assert code == 400, (path, code, body)
        code, body = call(COPY, "", "POST", {"path": "router.qcow2", "name": "Taken"})
        assert code in (401, 403), (code, body)
        assert on_edge() == stored, on_edge()

    with subtest("Eva's own file that is no disk image is refused here"):
        laptop.succeed("echo 'not a disk' > /tmp/notes.qcow2")
        put(eva, "/tmp/notes.qcow2", "notes.qcow2")
        code, body = call(COPY, eva, "POST", {"path": "notes.qcow2", "name": "Notes"})
        assert code == 415, (code, body)
        assert on_edge() == stored, on_edge()
        put(eva, "/etc/router.qcow2", "mine.qcow2")

    with subtest("a copy called off leaves nothing on the edge"):
        throttle(True)
        started = ok(COPY, matus, "POST", {"path": "router.qcow2", "name": "Never mind"})["copy"]
        edge.wait_until_succeeds(f"ls {IMAGES} | grep -q part")
        code, body = call(COPY, eva, "POST", {"path": "mine.qcow2", "name": "Second"})
        assert code == 409, (code, body)
        assert ok(f"{COPY}?id=older", matus, "DELETE")["copy"]["state"] == "copying"
        stopping = ok(f"{COPY}?id={started['id']}", matus, "DELETE")["copy"]
        assert stopping is None or stopping["state"] == "stopping", stopping
        laptop.wait_until_succeeds(f"curl -sk {BASE}{COPY} -H 'Cookie: {matus}' | jq -e '.copy == null'", timeout=300)
        edge.wait_until_succeeds(f"test $(ls {IMAGES} | wc -l) = {len(stored)}", timeout=300)
        uploads = ok("/api/vms", matus)["account"]["uploads"]
        assert [upload["name"] for upload in uploads] == ["By hand"], uploads
        ok("/api/vms/images/remove", matus, "POST", {"upload_id": uploads[0]["id"]})

    with subtest("the Machines page picks the file, says who can read it and shows the copy"):
        page = {"path": "/machines", "waitFor": button("From LosOS Cloud")}
        picker = [{"click": button("From LosOS Cloud")}, {"click": {"text": "router.qcow2"}}]
        asking = [*picker, {"click": button("Use this")}, {"waitFor": button("Send a copy")}]
        copying = [
            *asking,
            {"click": button("Send a copy")},
            {"waitFor": {"selector": "[data-testid=machines-start] [data-testid=machines-cloud-copy]"}},
            {"sleep": 8000},
        ]
        pictures("during", [
            {"name": "start", **page},
            {"name": "picker", **page, "steps": picker},
            {"name": "asking", **page, "steps": asking},
            {"name": "copying", **page, "steps": copying},
        ])
        throttle(False)
        assert ended(matus)["state"] == "stored"
        pictures("after", [{"name": "stored", **page, "steps": [{"sleep": 5000}]}])
        names = [upload["name"] for upload in ok("/api/vms", matus)["account"]["uploads"]]
        assert names == ["router"], names
