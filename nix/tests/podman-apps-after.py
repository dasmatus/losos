# nix/tests/podman-apps.nix, part two: statistics, the apps repo, a reboot
# and removal. Runs after podman-apps-install.py in the same script.
with subtest("GET /api/statistics counts what the laptop asked for"):
    notes_front = apps()["notes"]["frontPort"]
    hello_front = apps()["hello"]["frontPort"]
    for _ in range(20):
      laptop.succeed(f"curl -fsS -o /dev/null http://box:{notes_front}/")
    for _ in range(5):
      laptop.succeed(f"curl -fsS -o /dev/null http://box:{hello_front}/word")
    for _ in range(3):
      laptop.fail(f"curl -fsS -o /dev/null http://box:{notes_front}/missing")
    stats = json.loads(box.succeed(f"{api}/api/statistics"))
    print(json.dumps(stats, indent=2))
    assert stats["available"] is True, stats
    assert stats["totals"]["requests"] >= 28, stats["totals"]
    assert stats["codes"]["4xx"] >= 3, stats["codes"]
    routes = {r["name"]: r for r in stats["routes"]}
    assert routes["notes"]["port"] == notes_front and routes["notes"]["host"] is None, routes
    assert routes["notes"]["requests"] >= 23, routes
    assert routes["hello"]["requests"] >= 5, routes
    assert routes["notes"]["bytesOut"] > 0, routes
    # A minute is the difference between two of the plugin's samples,
    # taken once a minute: wait for one that saw the requests above.
    def minutes():
      s = json.loads(box.succeed(f"{api}/api/statistics"))
      return sum(m["requests"] for m in s["perMinute"])
    deadline = time.monotonic() + 240
    while minutes() < 28 and time.monotonic() < deadline:
      laptop.succeed(f"curl -fsS -o /dev/null http://box:{notes_front}/")
      time.sleep(10)
    assert minutes() >= 28, json.loads(box.succeed(f"{api}/api/statistics"))["perMinute"]
    record("statistics", "Traefik's counts, on the Overview and in Settings.", [
      overview("overview-statistics", "text=requests in the last hour"),
      statistics("settings-statistics", "text=notes"),
      # The handbook's Slovak and German pages show the page in their language.
      statistics("settings-statistics-sk", "text=notes", "sk"),
      statistics("settings-statistics-de", "text=notes", "de"),
    ])

with subtest("the apps' Compose files are in notshared's own Git repo"):
    assert box.succeed("stat -c %U /var/lib/losos-podman/notshared/apps/.git").strip() == "notshared"
    assert box.succeed("find /var/lib/losos-podman/notshared/apps ! -user notshared | wc -l").strip() == "0"
    assert repo("log --format=%s").split("\n")[:2] == ["Install hello", "Install notes"], repo("log --format=%s")
    tracked = repo("ls-files").split()
    assert "notes/compose.yaml" in tracked and "hello/compose.yaml" in tracked, tracked
    assert any(f.startswith("notes/files/") for f in tracked), tracked
    assert not any(f.startswith("greedy/") for f in tracked), tracked
    sent = json.loads(box.succeed(f"cat {BODIES}/notes.json"))["compose"]
    assert repo("show HEAD~1:notes/compose.yaml") == sent, "the stored file is not the one sent"
    repo("diff --quiet HEAD")

# Read once while the unit exists: removal deletes it, the store stays.
storage_conf = box.succeed(
  "systemctl show -p Environment losos-app-notes-web.service "
  "| grep -o 'CONTAINERS_STORAGE_CONF=[^ ]*' | cut -d= -f2"
).strip()
podman = (
  "runuser -u notshared -- env XDG_RUNTIME_DIR=/run/user/1000 "
  f"CONTAINERS_STORAGE_CONF={storage_conf} podman"
)

with subtest("nothing an app runs reaches lososd"):
    box.fail(f"{podman} exec losos-app-notes-writer wget -qO- -T 5 http://127.0.0.1:8082/api/health")

with subtest("after a reboot every app is back"):
    box.shutdown()
    box.start()
    box.wait_for_unit("losos-podman-apps.service")
    for release in ["notes", "hello"]:
        box.wait_for_unit(f"losos-podman-app@{release}.service", timeout=900)
    box.wait_for_unit("losos-builtin-welcome.service", timeout=900)
    laptop.wait_until_succeeds("curl -fsS http://box/welcome/ | grep -q \"box's own app\"", timeout=300)
    box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health", timeout=600)
    notes_front = apps()["notes"]["frontPort"]
    laptop.wait_until_succeeds(f"curl -fsS http://box:{notes_front}/ | grep -q 'notes from an app'", timeout=300)
    box.succeed("test -s /home/notshared/data/apps/notes/data/uid")
    record_port(box, 18080, 80)
    record("reboot", "After a reboot every app is back.", [pane("apps-after-reboot", "text=Notes")])

with subtest("removing an app stops it, closes its port and keeps its data"):
    # A container of the app the Compose file no longer names, as an
    # update that renamed a service leaves behind. Removal takes it too.
    box.succeed(
      f"{podman} run --detach --name losos-app-notes-old --network host "
      "--label losos.app=notes localhost/losos-hello:1 sleep 3600"
    )
    out = box.succeed(
      f"{api}/api/apps/remove -X POST -H 'Content-Type: application/json' "
      "--data '{\"release\": \"notes\"}' -w '\\n%{http_code}'"
    )
    assert out.endswith("200"), out
    box.wait_until_succeeds(f"! {api}/api/apps | jq -e '.apps[] | select(.release == \"notes\")'", timeout=300)
    box.fail("systemctl is-active losos-podman-app@notes.service")
    box.fail("ps -o args= -C httpd | grep -q 8097")
    # The port closed with the containers: Traefik still listens there,
    # but routes it nowhere.
    laptop.wait_until_succeeds(
      f"test \"$(curl -s -o /dev/null -w '%{{http_code}}' -m 5 http://box:{notes_front}/)\" = 404", timeout=60
    )
    box.fail(f"curl -fsS {traefik}/api/http/routers/app-notes@docker")
    box.succeed("test -s /home/notshared/data/apps/notes/data/uid")
    box.fail("test -e /var/lib/losos-podman/notshared/projects/notes")
    box.fail("test -e /etc/containers/systemd/losos-apps/notes")
    assert box.succeed(f"{podman} ps --all --quiet --filter label=losos.app=notes").strip() == ""
    assert repo("log -1 --format=%s").strip() == "Remove notes"
    tracked = repo("ls-files").split()
    assert not any(f.startswith("notes/") for f in tracked) and "hello/compose.yaml" in tracked, tracked
    record("removed", "Notes removed: stopped, port closed, data kept.", [pane("apps-removed", "text=Hello")])
