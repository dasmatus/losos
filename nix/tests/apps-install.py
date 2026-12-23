# nix/tests/apps.nix, part one: the box, its helpers and the installs.
# BODIES and GIT come from the Nix file.
import json
import time

start_all()
box.wait_for_unit("lososd.service")
box.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
# The owner claimed this box in the first-run wizard; here the claim is
# stated, so the admin UI opens on its panes rather than the wizard.
box.succeed(
  "systemctl stop lososd.service; install -d -m 0700 /var/lib/losos;"
  " printf '%s' '{\"mode\":\"local\",\"sharing\":false,\"rebuild\":null,\"claimed\":true}'"
  " > /var/lib/losos/state.json; systemctl start lososd.service"
)
box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
token = box.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
api = f"curl -sS -H 'Authorization: Bearer {token}' http://127.0.0.1:8082"

# What the recorder photographs: the Apps pane, the box's own app on its
# path, and an installed app's page on its LAN port.
record_note("box.token", token)
record_port(box, 18080, 80)

def pane(name, wait=None):
    return {"name": name, "port": 18080, "path": "/apps", "token": "box.token", "wait": wait}

# The Overview with the Statistics tile on its board, which a browser
# keeps in localStorage (src/lib/widgets.ts).
board = json.dumps({"version": 1, "widgets": [
  {"id": "w-stats", "source": {"kind": "builtin", "id": "statistics"}},
  {"id": "w-apps", "source": {"kind": "builtin", "id": "apps"}},
]})

def overview(name, wait=None):
    return {"name": name, "port": 18080, "path": "/", "token": "box.token", "wait": wait,
            "local": {"losos-widgets": board}}

def statistics(name, wait=None, lang=None):
    shot = {"name": name, "port": 18080, "path": "/settings/statistics", "token": "box.token", "wait": wait}
    if lang:
        shot["local"] = {"losos-lang": lang}
    return shot

traefik = "http://127.0.0.1:8089"
docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
# The account's uid inside a container, outside: its Docker's sub-ids start
# at 500000 for uid 1.
INSIDE = "500999"

def router(name):
    return json.loads(box.succeed(f"curl -fsS {traefik}/api/http/routers/{name}"))

def listener(port):
    """The process that listens on a TCP port, by name."""
    return box.succeed(f"ss -Hltnp 'sport = :{port}'")

def page(name, host_port, path="/"):
    return {"name": name, "port": host_port, "path": path}

def post(path, body):
    return box.succeed(
      f"{api}{path} -X POST -H 'Content-Type: application/json' "
      f"--data @{BODIES}/{body} -w '\\n%{{http_code}}'"
    )

def apps():
    return {a["release"]: a for a in json.loads(box.succeed(f"{api}/api/apps"))["apps"]}

def repo(cmd):
    return box.succeed(
      "runuser -u notshared -- env HOME=/var/lib/losos-podman/notshared "
      f"{GIT} -C /var/lib/losos-podman/notshared/apps {cmd}"
    )

def wait_phase(release, phase, timeout=1200):
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        app = apps().get(release)
        if app and app["phase"] == phase:
            return app
        if app and app["phase"] == "failed" and phase != "failed":
            print(box.succeed(f"cat /var/lib/losos/apps/{release}/job.log || true"))
            raise Exception(f"{release} failed: {app['message']}")
        time.sleep(5)
    print(box.succeed(f"cat /var/lib/losos/apps/{release}/job.log || true"))
    raise Exception(f"{release} never reached {phase}")

with subtest("no cluster on this box"):
    box.fail("systemctl cat k3s.service")

with subtest("the box's own app starts at boot and serves its path"):
    box.wait_for_unit("losos-builtin-welcome.service", timeout=900)
    assert "1/1" in box.succeed(f"{docker} service ls --filter name=app-welcome_web")
    laptop.wait_until_succeeds("curl -fsS http://box/welcome/ | grep -q \"box's own app\"", timeout=300)
    # LAN only: the box itself is turned away, as on the admin routes.
    box.fail("curl -fsS http://127.0.0.1/welcome/")
    record("builtin", "No cluster on the box. Its own app runs and installs are open.", [
      pane("apps-empty", "text=Store"),
      page("welcome", 18080, "/welcome/"),
    ])

with subtest("installs are offered without a cluster, and no chart route is left"):
    listing = json.loads(box.succeed(f"{api}/api/apps"))
    assert listing["available"] is True, listing
    for route in ["/api/apps/search?q=hello", "/api/apps/chart?repo=x&name=y&version=1"]:
      code = box.succeed(f"{api}'{route}' -o /dev/null -w '%{{http_code}}'").strip()
      assert code == "404", (route, code)
    assert post("/api/apps/install", "hello.json").endswith("404")

with subtest("an app in the LosOS app format runs as notshared"):
    out = post("/api/apps/compose", "notes.json")
    assert out.endswith("200"), out
    app = wait_phase("notes", "running")
    assert app["kind"] == "compose" and app["runAs"] == "notshared", app
    assert app["appPort"] == 8097, app
    front = app["frontPort"]
    laptop.wait_until_succeeds(f"curl -fsS http://box:{front}/ | grep -q 'notes from an app'", timeout=120)
    data = "/home/notshared/data/apps/notes/data"
    # The writer reached the web service by its name, and wrote as uid 1000
    # inside, which is nobody outside; the account reads it all the same.
    box.wait_until_succeeds(f"grep -q 'notes from an app' {data}/from-web", timeout=300)
    assert box.succeed(f"cat {data}/uid").strip() == "1000"
    assert box.succeed(f"stat -c %u {data}/from-web").strip() == INSIDE
    box.succeed(f"runuser -u notshared -- cat {data}/from-web")
    box.fail(f"runuser -u nobody -- cat {data}/from-web")
    users = box.succeed("ps -o uid= -C httpd | sort -u").split()
    assert users == [INSIDE], users
    record_port(box, 18097, front)

    # Each service is one of the stack's, in a Swarm of the account's own.
    for svc in ["web", "writer"]:
      out = box.succeed(f"{docker} service ls --filter name=app-notes_{svc} --format '{{{{.Replicas}}}}'")
      assert out.strip() == "1/1", (svc, out)
    ports = box.succeed("ss -Hltnu | awk '{print $5}'")
    for port in [2377, 2471, 4789, 7946]:
      assert f":{port}\n" not in ports, ports
    # The box's own loopback ports are not the app's to reach.
    web = box.succeed(f"{docker} ps --quiet --filter name=app-notes_web").strip()
    box.succeed("curl -fsS http://127.0.0.1:8082/api/health")
    box.fail(f"{docker} exec {web} wget -T 20 -qO- http://127.0.0.1:8082/api/health")
    r = router("app-notes@file")
    assert r["entryPoints"] == [f"port-{front}"] and r["status"] == "enabled", r
    assert "lan-only@file" in r["middlewares"], r
    # Traefik holds the port, nginx no longer does, and no nginx file
    # was written for the app.
    assert "traefik" in listener(front), listener(front)
    assert "nginx" not in listener(front), listener(front)
    box.fail("test -e /var/lib/losos-apps/nginx")
    assert box.succeed("ps -o user= -C traefik").split() == ["losos-traefik"]
    # LAN only: the box itself is turned away, the laptop is not.
    code = box.succeed(f"curl -s -o /dev/null -w '%{{http_code}}' http://127.0.0.1:{front}/").strip()
    assert code == "403", code
    # IPv4 only, as nginx's forwards were: the laptop's IPv6 address
    # could not be told from the internet's, so the firewall resets it.
    # curl exits 7 on a refused connection.
    status, _ = laptop.execute(f"curl -6 -sS -m 5 -o /dev/null http://box:{front}/")
    assert status == 7, status
    laptop.succeed(f"curl -4 -fsS http://box:{front}/ | grep -q 'notes from an app'")
    # The API and metrics answer on loopback only.
    laptop.fail("curl -fsS -m 5 http://box:8089/ping")
    box.succeed(f"curl -fsS {traefik}/ping")

    record("compose", "An app in the LosOS app format runs as notshared.", [
      pane("apps-made", "text=Notes"),
      page("notes", 18097),
    ])

with subtest("an app that asks for privileges is refused, with the reason"):
    out = post("/api/apps/compose", "greedy.json")
    assert out.endswith("200"), out
    app = wait_phase("greedy", "failed", timeout=300)
    assert "privileged" in app["message"], app
    assert "greedy" not in box.succeed(f"{docker} stack ls")
    record("refused", "An app that asks for privileges is refused with the reason.", [
      pane("apps-refused", "text=privileged"),
    ])

with subtest("a second app runs beside the first"):
    out = post("/api/apps/compose", "hello.json")
    assert out.endswith("200"), out
    app = wait_phase("hello", "running")
    assert app["appPort"] == 8096, app
    front = app["frontPort"]
    laptop.wait_until_succeeds(f"curl -fsS http://box:{front}/ | grep -q 'hello from a second app'", timeout=300)
    assert laptop.succeed(f"curl -fsS http://box:{front}/word").strip() == "swordfish"
    record_port(box, 18096, front)
    assert router("app-hello@file")["entryPoints"] == [f"port-{front}"]
    record("second", "A second app runs beside the first.", [
      pane("apps-second", "text=Hello"),
      page("hello", 18096),
    ])
