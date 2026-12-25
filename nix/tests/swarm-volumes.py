# The script of nix/tests/swarm-volumes.nix, after swarm-boxes.py. `image`
# (the counting service's tarball) is set by the Nix file.
by_name = {node.name: node for node in boxes}

def told():
    """What every box that is on says, for a failed wait."""
    for node in boxes:
        if not node.booted:
            continue
        for command in [
            "journalctl -u losos-volumes -o cat | tail -40",
            "journalctl -u losos-hivemind -o cat | tail -10",
            "journalctl -u losos-docker-mesh -o cat | grep -i volume | tail -10",
            f"{docker} service ps count --no-trunc",
        ]:
            print(node.name, node.execute(command)[1])

def wait(what, check, timeout=900):
    try:
        return until(what, check, timeout)
    except AssertionError:
        told()
        raise

def runs_on(asked):
    """The box a running count task is on, as `asked` knows it."""
    out = asked.execute(
        f"{docker} service ps count -f desired-state=running --format '{{{{.Node}}}} {{{{.CurrentState}}}}'"
    )[1].split()
    return by_name.get(out[0]) if len(out) > 1 and out[1] == "Running" else None

def page(node, name):
    """One of the service's pages on `node`, asked for on that box."""
    status, out = node.execute(f"curl -fsS --max-time 5 http://{address(node)}:18080/{name}")
    return out.strip() if status == 0 else ""

def status_of(node):
    out = node.succeed(f"{docker} volume inspect counted --format '{{{{json .Status}}}}'")
    return json.loads(out)

def copies(node):
    return node.succeed("ls /var/lib/losos-hivemind/volumes").split()

def moved_from(old, asked):
    """The new home of the service once `old` is off, counting again."""
    now = wait("the service on another box", lambda: (runs_on(asked) or old) is not old and runs_on(asked))
    wait(f"the count on {now.name}", lambda: page(now, "count"))
    return now

with subtest("every Docker knows the volume driver"):
    for node in boxes:
        wait(
            f"the driver on {node.name}",
            lambda: "losos" in json.loads(node.succeed(f"{docker} info --format '{{{{json .Plugins.Volume}}}}'")),
        )
        node.succeed(f"{docker} load < {image}")

with subtest("a service counts on a volume with three copies"):
    alpha.succeed(
        f"{docker} service create --detach --no-resolve-image --name count --network host"
        " --mount type=volume,src=counted,dst=/data,volume-driver=losos,volume-opt=size=256M,volume-opt=copies=3"
        " --restart-condition any count:1"
    )
    first = wait("the service", lambda: runs_on(alpha))
    wait("a few numbers", lambda: int(page(first, "count") or 0) >= 5)
    status = status_of(first)
    print("the volume on", first.name, status)
    assert status["state"] == "ready" and status["copies"] == 3, status
    assert all("mesh.counted.volume" in copies(node) for node in boxes)
    print(first.succeed("findmnt -t ext4 /var/lib/losos-volumes/mesh/counted"))

with subtest("another account on the same box cannot reach it"):
    owners = "docker -H unix:///run/losos-docker/notshared/docker.sock"
    wait("the owner's Docker", lambda: first.execute(f"{owners} info")[0] == 0)
    assert "counted" not in first.succeed(f"{owners} volume ls -q")
    code, out = first.execute(f"{owners} volume inspect counted 2>&1")
    print(out)
    assert code != 0, out
    first.succeed("runuser -u docker-mesh -- test -e /var/lib/losos-volumes/mesh/counted/data/count")
    first.fail("runuser -u docker-notshared -- ls /var/lib/losos-volumes/mesh")
    # Its own Docker may enter, but not choose where root mounts a volume.
    first.fail("runuser -u docker-mesh -- touch /var/lib/losos-volumes/mesh/planted")

with subtest("another box may not mount it meanwhile"):
    second = next(node for node in boxes if node is not first)
    code, out = second.execute(
        f"{docker} run --rm --network host"
        " --mount type=volume,src=counted,dst=/data,volume-driver=losos count:1 true 2>&1",
        timeout=300,
    )
    print(out)
    assert code != 0 and "has it mounted" in out, out

with subtest("the volume service dies: Docker follows and the service goes on"):
    before = int(page(first, "count"))
    first.succeed("systemctl kill --signal=KILL losos-volumes.service")
    wait("the count anywhere", lambda: any(int(page(node, "start") or 0) >= before for node in boxes))
    first = wait("the service", lambda: runs_on(alpha))
    wait(f"the count on {first.name}", lambda: page(first, "count"))
    first.succeed("journalctl -u losos-volumes | grep -q 'counted: mounted'")

with subtest("its box loses power: the service goes on elsewhere with every number"):
    before = int(page(first, "count"))
    first.crash()
    others = [node for node in boxes if node is not first]
    now = moved_from(first, others[0])
    start = int(page(now, "start"))
    print(f"{first.name} had told {before}; {now.name} started from {start}")
    assert start >= before, "a number that was on disk is gone"
    assert page(now, "file") == "file: OK", page(now, "file")
    status = status_of(now)
    print("the volume on", now.name, status)
    assert status["state"] == "degraded" and first.name + ".local" not in status["current"], status

with subtest("the box comes back and its copy catches up"):
    first.start()
    first.wait_for_unit("losos-docker-mesh.service")
    wait("all three copies in step", lambda: status_of(now)["state"] == "ready")
    wait(f"{first.name} in the Swarm", lambda: len([n for n in nodes_seen(now) if n["Status"] == "Ready"]) == 3)

with subtest("the second box loses power: the one that was off carries on"):
    third = next(node for node in boxes if node not in (first, now))
    third.succeed(f"{docker} node update --availability drain {third.name}")
    before = int(page(now, "count"))
    now.crash()
    back = moved_from(now, third)
    assert back is first, back.name
    start = int(page(back, "start"))
    print(f"{now.name} had told {before}; {back.name} started from {start}")
    assert start >= before, "a number that was on disk is gone"
    assert page(back, "file") == "file: OK", page(back, "file")

with subtest("deleting the volume deletes every copy"):
    now.start()
    now.wait_for_unit("losos-docker-mesh.service")
    wait("all three copies in step", lambda: status_of(back)["state"] == "ready")
    back.succeed(f"{docker} service rm count")
    wait("the volume deleted", lambda: back.execute(f"{docker} volume rm counted")[0] == 0, 300)
    for node in boxes:
        # A box too slow to answer the delete clears its copy by itself.
        wait(f"{node.name}'s copy gone", lambda: "mesh.counted.volume" not in copies(node))
        assert "/nbd" not in node.succeed("cat /proc/mounts")

with subtest("an account that gets a Docker later is answered without a restart"):
    listed = "/etc/losos/volume-accounts"
    kept = back.succeed(f"readlink {listed}").strip()
    back.succeed(f"grep -v notshared {kept} > /root/fewer; ln -sfn /root/fewer {listed}")
    back.succeed("systemctl restart losos-volumes.service")
    run = back.succeed("systemctl show -P InvocationID losos-volumes.service").strip()
    said = f"journalctl _SYSTEMD_INVOCATION_ID={run} -o cat"
    wait("the mesh's account", lambda: "the Docker of mesh" in back.execute(said)[1])
    assert "the Docker of notshared" not in back.succeed(said)
    back.succeed(f"ln -sfn {kept} {listed}")
    wait("the owner's account", lambda: "the Docker of notshared" in back.execute(said)[1], 60)
    assert run == back.succeed("systemctl show -P InvocationID losos-volumes.service").strip()

with subtest("an account that is switched off loses a volume still in use"):
    at = "/var/lib/losos-volumes/mesh/kept"
    # The restart above took every Docker on this box with it.
    wait("Docker again", lambda: back.execute(f"{docker} volume ls")[0] == 0, 300)
    use = "--mount type=volume,src=kept,dst=/data,volume-driver=losos,volume-opt=size=64M,volume-opt=copies=1"
    back.succeed(f"{docker} run -d --name holds --network none {use} count:1 sleep 3600", timeout=300)
    beat = "while sleep 1; do date > beat && sync beat && echo wrote || echo refused; done"
    back.succeed(
        "systemd-run --unit=holder --uid=docker-mesh --setenv=PATH=/run/current-system/sw/bin"
        f" --working-directory={at}/data /run/current-system/sw/bin/sh -c '{beat}'"
    )
    holder = "journalctl -u holder -o cat -n 3"
    wait("the leftover process writing", lambda: "wrote" in back.execute(holder)[1], 60)
    disk = back.succeed(f"findmnt -no SOURCE {at}").strip()
    back.succeed(f"grep -v mesh {kept} > /root/fewer; ln -sfn /root/fewer {listed}")
    wait("its disk gone", lambda: back.execute(f"findmnt {at}")[0] != 0, 120)
    wait("its writes refused", lambda: "wrote" not in back.succeed(holder), 60)
    print(back.succeed("journalctl -u losos-volumes -o cat | grep 'taken away in use'"))
    back.succeed(f"ln -sfn {kept} {listed}")
    wait("the volume again", lambda: back.execute(f"{docker} rm -f holds; {docker} volume inspect kept")[0] == 0, 120)
    back.succeed(f"{docker} run -d --name again --network none {use} count:1 sleep 3600", timeout=300)
    back.succeed(f"{docker} exec again test -s /data/beat")
    fresh = back.succeed(f"findmnt -no SOURCE {at}").strip()
    print(f"the leftover process still has {disk}; the volume is on {fresh}")
    assert fresh != disk, "a disk still in use was given out"
    assert "wrote" not in back.succeed(holder)
