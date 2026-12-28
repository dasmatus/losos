# The steps of nix/tests/mesh-backup.nix, after what helpers.py defines.
start_all()
edge.wait_for_unit("losos-registrar.service")
edge.wait_for_unit("nginx.service")
edge.wait_for_open_port(9443)
buyer.wait_for_unit("multi-user.target")
buyer.wait_until_succeeds("curl -fsS 127.0.0.1:8082/api/health")
buyer.wait_until_succeeds("test -s /etc/credstore.encrypted/admin-token")
buyer.wait_until_succeeds(f"curl -fsS {EDGE}/health")

with subtest("the seller's box joins with the server's image and the volume driver"):
    # Docker's first start can fail on a slow box. Both units go down with it
    # and come back with the next start, which wait_for_unit takes for the end.
    for unit in ("losos-mesh-join.service", "losos-storage-image.service"):
        seller.wait_until_succeeds(f"systemctl is-active {unit}", timeout=900)

with subtest("the edge makes the order's server on the seller's box"):
    stored("the server to answer", lambda storage: storage.get("answered") is True)
    storage, door = ledger()
    slot, port = storage["berth"]["slot"], storage["berth"]["edge_port"]
    assert door["key"] == "" and len(door["upstream"]) == 64
    spec = json.loads(edge.succeed(f"{docker} service inspect {SERVER}"))[0]["Spec"]
    assert door["upstream"] not in json.dumps(spec), "the password is in the service's spec"
    # On the seller's box, where the volume is as large as what was bought.
    volume = json.loads(seller.succeed(f"{docker} volume inspect {VOLUME}"))[0]
    assert volume["Driver"] == "losos" and volume["Options"]["size"] == "1G", volume
    size = int(seller.succeed(f"df -B1 --output=size {ON_DISK} | tail -n 1"))
    assert 900 << 20 < size <= 1 << 30, size
    task = seller.succeed(f"{docker} ps -q --filter name={SERVER}").strip()
    pid = seller.succeed(f"{docker} inspect {task} --format '{{{{.State.Pid}}}}'").strip()
    status = seller.succeed(f"cat /proc/{pid}/status")
    assert "CapEff:\t0000000000000000" in status and "NoNewPrivs:\t1" in status, status
    # Neither end lets anyone in without the edge's password.
    for node, at in [(edge, port), (seller, 22300 + slot)]:
        code = node.succeed(f"curl -s -o /dev/null -w '%{{http_code}}' http://127.0.0.1:{at}/config").strip()
        assert code == "401", f"{node.name}:{at} answered {code}"
    # And the seller's network cannot reach the port at all.
    edge.succeed("ping -c 1 seller")
    edge.fail(f"curl -s --max-time 5 http://seller:{22300 + slot}/config")

with subtest("the box holds an owner's data"):
    buyer.succeed(
        "install -d /var/lib/losos-cloud/notshared/files",
        f"echo '{NOTE}' > /var/lib/losos-cloud/notshared/files/note.txt",
        "install -d /var/lib/losos-repos",
        f"sqlite3 /var/lib/losos-repos/git.db \"create table notes (body text); insert into notes values ('{ROW}');\" && chown 1003:1003 /var/lib/losos-repos/git.db",
    )

code = api("GET", "/api/recovery")["code"]

with subtest("choosing the bought storage keeps no secret on the box"):
    api("POST", "/api/backup/target/bought", {"order": "ord_NOT_HEX"}, expect=400)
    out = api("POST", "/api/backup/target/bought", {"order": ORDER})
    print("bought:", out)
    assert out["target"]["bought"] == {"order": ORDER, "edge": EDGE}, out
    # A VM has no TPM-attested gateway, so no official edge: the choice
    # is kept and the door is not keyed from here.
    assert out["keyed"] is False, out
    sealed = buyer.succeed("systemd-creds decrypt --name=backup-bucket /etc/credstore.encrypted/backup-bucket -")
    assert f"RESTIC_REPOSITORY=rest:{REPO}" in sealed, sealed
    assert f"LOSOS_DOOR_ORDER={ORDER}" in sealed, sealed
    assert "PASSWORD" not in sealed and code not in sealed, sealed
    assert api("GET", "/api/backup")["target"]["bought"]["order"] == ORDER

# What lososd's relay sends once an official edge answers: the SHA-256
# of the secret the backup job makes from the recovery code.
secret = sha256(f"losos-backup-door\n{ORDER}\n{code}")
door = sha256(secret)

with subtest("the door opens only to the key the recovery code makes"):
    assert through_door(secret) == "401", "the door opened before it was keyed"
    set_door(door)
    assert through_door("0" * 64) == "401"
    # Through the door the repository answers: there is none yet.
    assert through_door(secret) == "404"
    # A path that climbs out of the repository is refused before the
    # server is asked, whichever way it is spelled.
    assert through_door(secret, "%2e%2e/%2e%2e/etc/passwd") == "404"
    assert through_door(secret, "data/%2e%2e/config") == "404"

with subtest("a backup reaches the bought volume as ciphertext"):
    edge.succeed("systemd-run --unit=capture tcpdump -i lo -U -w /tmp/hop.pcap 'tcp port " + str(port) + "'")
    edge.sleep(2)
    api("POST", "/api/backup/run")
    wait_job("done")
    last = api("GET", "/api/backup")["last"]
    assert last and len(last["snapshot"]) == 64, last
    edge.succeed("systemctl stop capture")
    seller.succeed(f"test -s {ON_DISK}/config", f"ls {ON_DISK}/data | grep -c .")
    # Positive controls first, so a grep that cannot read proves nothing.
    buyer.succeed(f"grep -rqF '{NOTE}' /var/lib/losos-cloud")
    buyer.succeed(f"grep -rqaF '{ROW}' /var/lib/losos-repos")
    edge.succeed("grep -qai 'authorization: basic' /tmp/hop.pcap")
    edge.succeed("grep -qa 'POST /data/' /tmp/hop.pcap")
    for text in (NOTE, ROW):
        seller.fail(f"grep -rqaF '{text}' {ON_DISK} /var/lib/losos-hivemind/volumes")
        edge.fail(f"grep -qaF '{text}' /tmp/hop.pcap")
    seller.succeed(f"grep -rqa . {ON_DISK} && test -s {COPY}")
    seller.fail(f"grep -rqaF '{code}' {ON_DISK}")
    edge.fail(f"grep -rqaF '{code}' /var/lib/losos-registrar /tmp/hop.pcap")
    edge.fail(f"grep -rqaF '{secret}' /var/lib/losos-registrar")
    edge.succeed(f"grep -qF '{door}' /var/lib/losos-registrar/market-test.json")

with subtest("a door keyed to another code turns the backup away"):
    set_door("ab" * 32)
    api("POST", "/api/backup/run")
    job = wait_job("failed", timeout=1200)
    assert job["message"] == "the edge does not open this storage to this recovery code", job
    set_door(door)

with subtest("the recovery code brings the files back"):
    buyer.succeed("rm /var/lib/losos-cloud/notshared/files/note.txt")
    api("POST", "/api/backup/restore", {"code": code})
    wait_job("done")
    buyer.succeed(f"grep -qF '{NOTE}' /var/lib/losos-cloud/notshared/files/note.txt")
    row = buyer.succeed("sqlite3 /var/lib/losos-repos/git.db 'select body from notes'")
    assert row.strip() == ROW, row

with subtest("a month that is over ends the server and keeps the buyer's data"):
    edge.succeed(
        "systemctl stop losos-registrar",
        f"jq '.orders[].expires_at = 1760000200' {LEDGER} > /tmp/ledger && cp /tmp/ledger {LEDGER}",
        "systemctl start losos-registrar",
    )
    stored("the server to stop", lambda storage: storage["stage"] == "stopped")
    assert ledger()[1] is None, "the door is still on record"
    assert through_door(secret) == "401"
    assert seller.succeed(f"{docker} ps -q --filter name={SERVER}").strip() == ""
    seller.succeed(f"{docker} volume inspect {VOLUME}", f"test -s {COPY}")

    # The operator removes the service: the room is the seller's again, and
    # the volume is theirs to delete.
    edge.succeed(f"{docker} service rm {SERVER}")
    stored("the room to be free", lambda storage: storage["stage"] == "removed")
    assert SERVER not in edge.succeed(f"{docker} secret ls --format '{{{{.Name}}}}'")
    seller.succeed(f"test -s {COPY}")
    seller.wait_until_succeeds(f"{docker} volume rm {VOLUME}", timeout=60)
    seller.fail(f"test -e {COPY}")
