# nix/tests/app-pool.nix, whose list of checks this follows.
import json
import time

boxes = [alpha, beta, gamma]
sock = "/run/losos-hivemind/control.sock"
data = "/home/notshared/data/apps"
docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
SYSTEM = "/run/current-system"

def ask(node, *words):
    line = "\t".join(words)
    out = node.succeed(f"printf '%s\\n' '{line}' | socat -t 60 - UNIX-CONNECT:{sock}").strip()
    assert out == "ok" or out.startswith("ok\t"), f"{words[0]}: {out}"
    return out[3:]

def until(what, check, timeout=1200):
    deadline = time.monotonic() + timeout
    while True:
        got = check()
        if got:
            return got
        if time.monotonic() > deadline:
            print(alpha.execute("journalctl -o cat -u losos-app-pool -u losos-app-pool-tend -u losos-volumes | tail -60")[1])
            print(alpha.execute(f"{docker} service ls; for c in $({docker} ps -aq); do {docker} logs --tail 5 $c 2>&1; done; tail -n +1 /var/lib/losos-app-pool/*/*")[1])
            raise AssertionError(f"waited for {what}")
        time.sleep(5)

def told(app, page):
    code, out = alpha.execute(f"curl -fsS --max-time 5 http://127.0.0.1:{apps[app][1]}/{page}")
    return int(out) if code == 0 and out.strip() else None

def phase(app):
    return alpha.execute(f"cat /var/lib/losos-app-pool/app-{app}/phase")[1].strip()

def install(app):
    # Removing an app deletes its image, and this one is on no registry.
    alpha.succeed(f"{docker} load --input {image}")
    alpha.succeed(f"{api}/api/apps/compose -f -X POST -H 'Content-Type: application/json' --data @{apps[app][0]}")
    until(f"{app} to answer", lambda: told(app, "count"))
    until(f"{app}'s job to end", lambda: alpha.execute(f"systemctl is-active losos-app-{app}")[0] != 0)

def copies(node):
    return node.execute("find /var/lib/losos-hivemind -name '*box-*.volume'")[1].split()

alpha.start()
alpha.wait_for_unit("lososd.service")
alpha.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
alpha.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
token = alpha.succeed("systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -").strip()
api = f"curl -sS -H 'Authorization: Bearer {token}' http://127.0.0.1:8082"
alpha.wait_until_succeeds(f"{docker} info")

with subtest("with no pool an app runs from the box's own disk"):
    install("old")
    alpha.fail(f"mountpoint {data}/old")
    alpha.succeed(f"grep -q swordfish {data}/old/data/secret")
    before = alpha.succeed(f"stat -c '%u %g %a' {data}/old {data}/old/data {data}/old/data/secret; getfacl -cp {data}/old")

with subtest("three boxes pair, and the app is moved into their pool"):
    beta.start()
    gamma.start()
    for node in boxes:
        node.wait_for_unit("losos-hivemind.service")
    # They only hold copies. Without KVM their Dockers would slow every flush.
    for node in [beta, gamma]:
        node.succeed("systemctl stop losos-docker-notshared losos-docker-shared losos-docker-mesh lososd losos-traefik")
    for shows, types in [(alpha, beta), (alpha, gamma), (beta, gamma)]:
        code = ask(shows, "pair-show")
        name = f"{shows.name}.local"
        assert ask(types, "pair-type", f"ws://{name}:2334", code) == name
    until("a pool of three", lambda: json.loads(alpha.succeed("losos-volumes survey"))["copies"] == 3)
    count = told("old", "count")
    alpha.succeed("systemctl restart losos-app-pool-tend")
    until("old in the pool", lambda: phase("old") == "pooled")
    alpha.succeed(f"mountpoint {data}/old")
    start = until("old to answer", lambda: told("old", "start"))
    print(f"old had told {count}, and went on from {start}")
    assert start >= count, "a number is gone"
    after = alpha.succeed(f"stat -c '%u %g %a' {data}/old {data}/old/data {data}/old/data/secret; getfacl -cp {data}/old")
    assert before == after, (before, after)
    alpha.fail(f"ls -d {data}/.old.*")

with subtest("a new app starts in the pool"):
    install("fresh")
    assert phase("fresh") == "pooled", phase("fresh")
    alpha.succeed(f"mountpoint {data}/fresh")

with subtest("the other boxes cannot read what they hold"):
    alpha.succeed("sync")
    for node in boxes:
        held = copies(node)
        assert len(held) == 2, held
        node.fail("grep -rqa swordfish /var/lib/losos-hivemind")
        node.fail(f"grep -qa lost+found {' '.join(held)}")

with subtest("the volume service dies: the app comes back with every number"):
    count = told("old", "count")
    alpha.succeed("systemctl kill --signal=KILL losos-volumes.service")
    start = until("old to start again", lambda: (told("old", "start") or 0) >= count and told("old", "start"))
    alpha.succeed(f"mountpoint {data}/old")

with subtest("a removed app's files wait for it"):
    count = told("fresh", "count")
    alpha.succeed(f"{api}/api/apps/remove -f -X POST -H 'Content-Type: application/json' -d '{{\"release\":\"fresh\"}}'")
    until("fresh to be gone", lambda: alpha.execute("test -e /var/lib/losos/apps/fresh")[0] != 0)
    alpha.fail(f"test -e {data}/fresh")
    install("fresh")
    assert told("fresh", "start") >= count, "it started empty"

with subtest("the box loses power: its apps go on"):
    counts = {app: told(app, "count") for app in apps}
    alpha.crash()
    alpha.start()
    alpha.wait_for_unit("losos-docker-notshared.service")
    for app, count in counts.items():
        start = until(f"{app} to answer", lambda: told(app, "start"))
        print(f"{app} had told {count}, and went on from {start}")
        assert start >= count, f"{app}: a number is gone"

with subtest("files that cannot be reached hold a switch back"):
    beta.block()
    gamma.block()
    code, out = alpha.execute(f"{SYSTEM}/specialisation/alone/bin/switch-to-configuration switch 2>&1", timeout=1800)
    print(out)
    assert code != 0, "it switched without the files"
    alpha.succeed("systemctl is-active losos-volumes")
    beta.unblock()
    gamma.unblock()

with subtest("a system with no pool has every file back"):
    until("both apps to answer", lambda: told("old", "count") and told("fresh", "count"))
    counts = {app: told(app, "count") for app in apps}
    alpha.succeed(f"{SYSTEM}/specialisation/alone/bin/switch-to-configuration switch 2>&1", timeout=1800)
    for app, count in counts.items():
        alpha.fail(f"mountpoint {data}/{app}")
        start = until(f"{app} to answer", lambda: told(app, "start"))
        assert start >= count, f"{app}: a number is gone"
        alpha.succeed(f"grep -q swordfish {data}/{app}/data/secret")
    alpha.fail("ls /var/lib/losos-app-pool/*/phase")
    for node in boxes:
        until(f"no copy left on {node.name}", lambda: not copies(node), 300)
