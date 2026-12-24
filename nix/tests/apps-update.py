# The script of nix/tests/apps-update.nix. BODIES comes from the Nix file.
import json
import time

docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
held = "/var/lib/losos-stacks/held"

box.wait_for_unit("lososd.service")
box.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
box.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health", timeout=1500)
token = box.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
api = f"curl -sS -H 'Authorization: Bearer {token}' http://127.0.0.1:8082"


def app(release):
    listing = json.loads(box.succeed(f"{api}/api/apps"))["apps"]
    return {one["release"]: one for one in listing}.get(release)


def install(body, wanted, timeout=2400, release="board"):
    out = box.succeed(
        f"{api}/api/apps/compose -X POST -H 'Content-Type: application/json' "
        f"--data @{BODIES}/{body}.json -w '\\n%{{http_code}}'"
    )
    assert out.endswith("200"), out
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        board = app(release)
        if board and board["phase"] in ("running", "failed"):
            if board["phase"] != wanted:
                print(box.succeed(f"cat /var/lib/losos/apps/{release}/job.log || true"))
            assert board["phase"] == wanted, board
            return board
        time.sleep(5)
    raise Exception(f"{release} never reached {wanted}")


def version():
    return box.succeed("curl -fsS http://127.0.0.1:8095/").strip()


def names(kind):
    return box.succeed(f"{docker} {kind} ls --format '{{{{.Name}}}}'").split()


with subtest("an app from before Docker moves over with its data"):
    box.wait_until_succeeds("test -e /var/lib/old-app-laid -a ! -e /var/lib/losos-podman/held", timeout=1800)
    box.wait_until_succeeds("systemctl show -P ActiveState losos-apps-from-podman | grep -qx inactive")
    print(box.succeed("journalctl -u losos-apps-from-podman --no-pager"))
    assert box.succeed("curl -fsS http://127.0.0.1:8094/notes") == "kept\nagain\n"
    data = "/home/notshared/data/apps/legacy/data"
    assert box.succeed(f"stat -c %u {data}/notes").strip() == "500999"
    # The app's own file modes stay, so what it kept private still is.
    assert box.succeed(f"stat -c %a {data}/notes").strip() == "600"
    box.succeed(f"runuser -u notshared -- cat {data}/open")
    box.fail("test -e /var/lib/losos-podman/held")
    box.fail("test -e /etc/containers/systemd/losos-apps")
    assert app("legacy")["phase"] == "running"

with subtest("a secret and a config are Swarm's, and reach the service"):
    install("first", "running")
    assert version() == "one"
    data = "/home/notshared/data/apps/board/data"
    assert box.succeed(f"cat {data}/seen") == "swordfish"
    assert "blue" in box.succeed(f"cat {data}/settings")
    web = box.succeed(f"{docker} ps --quiet --filter name=app-board_web").strip()
    mode = box.succeed(f"{docker} exec {web} stat -c %u:%a /run/secrets/pw").strip()
    assert mode == "1000:400", mode
    assert box.succeed(f"{docker} inspect --format '{{{{.State.Health.Status}}}}' {web}").strip() == "healthy"
    box.fail(f"grep -r swordfish {held}")
    box.fail(f"{docker} inspect {web} | grep swordfish")
    first_secret = [one for one in names("secret") if one.startswith("app-board-")]
    assert len(first_secret) == 1, first_secret

with subtest("an update that does not work goes back"):
    # What a build before the box's own tags saved: only the app's own tag.
    box.succeed(f"sed -i 's#losos-held:app-board[.][0-9a-f]*#localhost/losos-hello:1#' {held}/app-board/current/stack.json")
    box.succeed(f"grep -q localhost/losos-hello:1 {held}/app-board/current/stack.json")
    board = install("sick", "failed")
    print(board["message"])
    assert "went back" in board["message"], board
    box.wait_until_succeeds("curl -fsS http://127.0.0.1:8095/ | grep -qx one", timeout=600)
    # The worker beside it, which would have worked, is the old one too.
    worker = box.succeed(f"{docker} service inspect --format '{{{{json .Spec.TaskTemplate.ContainerSpec.Env}}}}' app-board_worker")
    assert "VERSION=one" in worker, worker
    # On the image that ran, although its tag is another image's now.
    web = box.succeed(f"{docker} ps --quiet --filter name=app-board_web").strip()
    box.succeed(f"{docker} run --rm localhost/losos-hello:1 test -e /moved")
    box.fail(f"{docker} exec {web} test -e /moved")

with subtest("an update with a new secret, and the old one goes"):
    install("third", "running")
    assert version() == "three"
    assert box.succeed("cat /home/notshared/data/apps/board/data/seen") == "hunter2"
    secret = [one for one in names("secret") if one.startswith("app-board-")]
    assert len(secret) == 1 and secret != first_secret, secret

with subtest("a service with no port and no data is replaced start first"):
    update = json.loads(box.succeed(f"{docker} service inspect app-board_worker"))[0]
    assert update["Spec"]["UpdateConfig"]["Order"] == "start-first", update["Spec"]
    tasks = box.succeed(f"{docker} service ps --quiet app-board_worker").split()[:2]
    new, old = [json.loads(box.succeed(f"{docker} inspect {one}"))[0] for one in tasks]
    assert new["Status"]["State"] == "running", new["Status"]
    assert new["CreatedAt"] < old["Status"]["Timestamp"], (new["Status"], old["Status"])

with subtest("a service that keeps ending does not count as running"):
    # Well before the fifteen minutes a slow start may take.
    install("ends", "failed", timeout=700, release="ends")

with subtest("a service that may end counts as done"):
    install("once", "running", release="once")
    assert box.succeed("wc -l < /home/notshared/data/apps/once/tries/tries").strip() == "3"

with subtest("one of the box's own apps that is no longer listed goes"):
    # Marked as one, on a box that lists none.
    box.succeed(f"touch {held}/app-board/builtin")
    box.succeed("systemctl restart losos-builtin-gone")
    box.wait_until_fails(f"{docker} ps --format '{{{{.Names}}}}' | grep app-board", timeout=300)
    box.fail(f"test -e {held}/app-board")
    box.fail(f"{docker} image ls --format '{{{{.Tag}}}}' losos-held | grep app-board")
    box.succeed(f"{docker} ps --format '{{{{.Names}}}}' | grep app-legacy")
