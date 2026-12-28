# The demo's walk (demo.nix), after tell.py and nix/tests/swarm-boxes.py.
import hashlib
import shutil

by_name = {node.name: node for node in boxes}
volume = "/var/lib/losos-hivemind/volumes/mesh.shared.volume"
sums = {}
heard = 0
late = 0.0


def keys():
    """The way into each box's own pages, for run.ts."""
    ports = {}
    for port, node in enumerate(boxes, 18081):
        laptop.succeed(f"systemctl start door@{node.name}-{port}")
        laptop.forward_port(host_port=port, guest_port=port)
        sealed = "/etc/credstore.encrypted/admin-token"
        ports[node.name] = (port, node.succeed(f"systemd-creds decrypt --name=admin-token {sealed} -").strip())
    with open(out / "keys.json.new", "w") as file:
        json.dump([{"box": box, "port": port, "key": key} for box, (port, key) in ports.items()], file)
    os.replace(out / "keys.json.new", out / "keys.json")


def on():
    return [node for node in boxes if node.booted]


def listen():
    """What the laptop's own questions got since last time, for the page."""
    global heard
    lines = laptop.succeed(f"tail -n +{heard + 1} /tmp/asked 2>/dev/null || true").splitlines()
    heard += len(lines)
    asked = [line.split() for line in lines]
    if asked:
        tell("asked", answers=[[float(at) + late, box, by] for at, box, by in asked])


def look():
    """Each box's disk and its copy of the volume."""
    seen = {}
    for node in boxes:
        if not node.booted:
            seen[node.name] = {"on": False}
            continue
        size, free = node.succeed("df -B1 --output=size,avail /var/lib/losos-hivemind | tail -1").split()
        copy = node.succeed(f"cat {volume}* 2>/dev/null | wc -c").strip()
        seen[node.name] = {"on": True, "size": int(size), "free": int(free), "copy": int(copy)}
    tell("boxes", seen=seen)
    return seen


def wait(what, check, timeout=1800):
    """Like `until`, and the page hears the laptop meanwhile."""
    deadline = time.monotonic() + timeout
    while not (got := check()):
        listen()
        if time.monotonic() > deadline:
            for node in on():
                print(node.name, node.execute(
                    f"{docker} node ls; {docker} service ps files --no-trunc;"
                    "journalctl -b -o cat -u losos-volumes | tail -30;"
                    "journalctl -b -o cat -u 'losos-swarm-*' | tail -20"
                )[1])
            raise AssertionError(f"waited for {what}")
        time.sleep(2)
    listen()
    return got


def runs_at(box):
    """The box the files are served from, asked at `box`'s address."""
    status, by = laptop.execute(f"curl -fsS --max-time 5 http://{box.name}.local:18080/cgi-bin/who")
    return by_name.get(by.strip()) if status == 0 else None


def save(name, box):
    """Send the laptop's file through `box` and remember its checksum."""
    sums[name] = laptop.succeed(f"sha256sum < /root/{name}").split()[0]
    said = laptop.succeed(
        f"curl -fsS --max-time 300 --data-binary @/root/{name} 'http://{box.name}.local:18080/cgi-bin/put?{name}'"
    )
    size = laptop.succeed(f"stat -c %s /root/{name}").strip()
    proved(f"The laptop saves {name} through {box.name}", f"{said}{size} bytes, sha256 {sums[name]}")


def same(name, box):
    """Get the file back through `box`: every byte has to be there."""
    got = f"{box.name}-{name}"
    wait(f"{name} through {box.name}", lambda: laptop.execute(
        f"curl -fsS --max-time 120 -o /tmp/{got} http://{box.name}.local:18080/files/{name}"
    )[0] == 0)
    found = laptop.succeed(f"sha256sum < /tmp/{got}").split()[0]
    assert found == sums[name], (name, box.name, found, sums[name])
    proved(f"{name} comes back whole through {box.name}", f"sha256 {found}")
    if name.endswith(".png"):
        shot = f"{steps}-{got}"
        laptop.copy_from_machine(f"/tmp/{got}", "back")
        shutil.move(out / "back" / got, out / shot)
        assert hashlib.sha256((out / shot).read_bytes()).hexdigest() == sums[name], shot
        tell("picture", box=box.name, src=shot)


def state(box):
    return json.loads(box.succeed(f"{docker} volume inspect shared --format '{{{{json .Status}}}}'"))


def in_step(box):
    now = state(box)
    return now["state"] == "ready" and now


if os.environ.get("LOSOS_DEMO_DOORS") == "1":
    keys()

nodes = alpha.succeed(f"{docker} node ls --format '{{{{.Hostname}}}}: {{{{.Status}}}}, {{{{.ManagerStatus}}}}' | grep Ready")
proved("Docker lists three boxes, all of them managers", nodes)

with subtest("three disks become one storage"):
    joined = wait("the same storage told by every box", lambda: agreed(boxes, "ready"))
    for name, view in joined.items():
        assert view["total"] > 2.5 * one_disk["total"], (one_disk, view)
        proved(f"{name} counts all three disks", told_by(view))

with subtest("one shared volume lies on all three disks"):
    for node in boxes:
        node.succeed(f"{docker} load < {image}")
    more = alpha.fail(f"{docker} volume create -d losos -o size=1G -o copies=4 four 2>&1")
    proved("Three boxes cannot hold four copies: each copy is on a box of its own", more)
    alpha.succeed(
        f"{docker} service create --detach --no-resolve-image --name files --publish 18080:8080"
        " --mount type=volume,src=shared,dst=/data,volume-driver=losos,volume-opt=size=1G,volume-opt=copies=3"
        " --env 'BOX={{.Node.Hostname}}' --restart-condition any files:1"
    )
    for node in boxes:
        wait(f"the file service at {node.name}'s address", lambda: runs_at(node))
    late = time.time() - float(laptop.succeed("date +%s.%N"))
    laptop.succeed("systemctl start ask@alpha ask@beta ask@gamma")
    seen = look()
    assert all(box["copy"] > 0 for box in seen.values()), seen
    home = runs_at(alpha)
    kept = wait("all copies in step", lambda: in_step(home))
    proved("The volume has a copy on every box", json.dumps(kept))

with subtest("files saved through one box are on every box"):
    laptop.succeed("cp /etc/picture.png /root/picture.png")
    laptop.succeed("head -c 16777216 /dev/urandom > /root/big.bin")
    before = look()
    save("picture.png", alpha)
    save("big.bin", alpha)
    for node in boxes:
        same("picture.png", node)
        same("big.bin", node)
    wait("all copies in step", lambda: in_step(home))
    after = look()
    grown = {name: after[name]["copy"] - before[name]["copy"] for name in after}
    assert all(more >= 16777216 for more in grown.values()), grown
    proved("Every disk took the files", ", ".join(f"{name} +{more} bytes" for name, more in grown.items()))

with subtest("the box that serves the files loses power"):
    lost = runs_at(alpha)
    assert lost is not None
    cut = time.time()
    lost.crash()
    tell("power", box=lost.name, on=False)
    left = on()
    look()
    home = wait("the files served by another box", lambda: next(
        (by for by in map(runs_at, left) if by is not None and by is not lost), None
    ))
    proved(f"{home.name} took over from {lost.name}", f"{time.time() - cut:.0f} seconds after the power cut")
    for node in left:
        same("picture.png", node)
        same("big.bin", node)
    laptop.succeed("head -c 4194304 /dev/urandom > /root/later.bin")
    save("later.bin", left[0])
    now = state(home)
    assert now["state"] == "degraded", now
    proved("The volume says that a copy is missing", json.dumps(now))
    short = wait("a storage without the lost box", lambda: agreed(left, "degraded"))
    proved("Both boxes count what is left", told_by(short[left[0].name]))

with subtest("the box comes back and gets what it missed"):
    lost.start()
    tell("power", box=lost.name, on=True)
    boot(lost)
    lost.wait_for_unit("losos-docker-mesh.service")
    kept = wait("all copies in step", lambda: in_step(home))
    proved(f"{lost.name}'s copy has caught up", json.dumps(kept))
    for name in sums:
        same(name, lost)
    look()
    again = wait("the whole storage again", lambda: agreed(boxes, "ready"))
    proved("Every box counts all three disks again", told_by(again[lost.name]))

# The boxes stay on for their pages until the presenter is done with them.
pause(steps + 1)
tell("end")
