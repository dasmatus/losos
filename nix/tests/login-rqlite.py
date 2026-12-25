# The script of login-rqlite.nix, which sets PASSWORD and ONE_CERT.
import json
import re

ONE, TWO = "192.168.1.1", "192.168.1.3"
UNIT = "losos-login-rqlite.service"
RUN = "/run/losos-login-rqlite"
CA = f"--cacert {RUN}/cert.pem"
API = "https://127.0.0.1:4001"
COMMAND = "tr '\\0' ' ' < /proc/$(systemctl show -P MainPID {})/cmdline"
OWNER = "Correct-Horse-Battery-9"

# One at a time: all at once is slow without KVM.
for machine in (one, stranger, two):
    machine.start()
    machine.wait_for_unit("multi-user.target", timeout=900)


def claim(machine, address):
    machine.wait_for_unit("nginx.service")
    machine.wait_for_open_port(8082)
    body = json.dumps({"name": "matus", "password": OWNER})
    stranger.wait_until_succeeds(
        f"curl -skf https://{address}/api/setup/claim -H 'Host: {address}'"
        f" -H 'Content-Type: application/json' -d '{body}'",
        timeout=120,
    )
    machine.wait_for_unit("losos-login.service", timeout=300)
    machine.wait_for_open_port(9091)


def status(machine, args):
    return machine.succeed(f"curl -s -o /dev/null -w '%{{http_code}}' {args}").strip()


def me(address, cookie):
    return status(stranger, f"-k https://{address}/api/me -H 'Cookie: {cookie}'")


with subtest("two boxes form one cluster"):
    claim(one, ONE)
    claim(two, TWO)
    nodes = json.loads(
        two.succeed(f"curl -sf {CA} -u losos:{PASSWORD} '{API}/nodes?ver=2'")
    )["nodes"]
    assert {node["id"]: node["reachable"] for node in nodes} == {"one": True, "two": True}, nodes

with subtest("the certificate is the one its key always gives"):
    one.succeed(f"cmp {RUN}/cert.pem {ONE_CERT}")

with subtest("a sign-in on one box holds on the other"):
    form = f"--data-urlencode username=matus --data-urlencode password={OWNER}"
    head = stranger.succeed(
        f"curl -sk -D - -o /dev/null https://{ONE}/auth/ -H 'Origin: https://{ONE}' {form}"
    )
    found = re.search(r"(?im)^set-cookie: (losos_session=[^;]+)", head)
    assert found, head
    cookie = found.group(1)
    assert me(ONE, "losos_session=made-up") == "401"
    assert me(ONE, cookie) == "200"
    stranger.wait_until_succeeds(
        f"curl -skf https://{TWO}/api/me -H 'Cookie: {cookie}'", timeout=60
    )

with subtest("a program on the box needs the password"):
    for path in ("status", "readyz", "nodes", "db/query?q=SELECT+1", "db/backup"):
        assert status(one, f"{CA} '{API}/{path}'") == "401", path
        assert status(one, f"{CA} -u losos:guess '{API}/{path}'") == "401", path
    assert status(one, "http://127.0.0.1:4001/status") == "400"

with subtest("the secrets are for rqlite alone"):
    for name in ("auth.json", "key.pem", "trusted.pem"):
        mode = one.succeed(f"stat -c '%a %U' {RUN}/{name}").strip()
        assert mode == "600 losos-login", f"{name}: {mode}"
    one.fail(f"runuser -u nobody -- cat {RUN}/auth.json")
    one.succeed(f"runuser -u nobody -- cat {RUN}/cert.pem")
    # Written so that the search does not find its own command line.
    pattern = f"[{PASSWORD[0]}]{PASSWORD[1:]}"
    one.fail(f"grep -a '{pattern}' /proc/[0-9]*/cmdline")
    one.fail(f"journalctl -b --no-pager | grep '{pattern}'")

with subtest("the LAN reaches the node port alone, and only with a known certificate"):
    stranger.fail(f"curl -sk --max-time 5 https://{ONE}:4001/")
    trust = f"-connect {ONE}:4002 -CAfile {ONE_CERT}"
    for shown in ("", "-cert /etc/rqlite/cert.pem -key /etc/rqlite/key.pem"):
        said = stranger.succeed(
            f"(printf '\\2'; sleep 3) | openssl s_client {trust} {shown} 2>&1 || true"
        )
        assert "alert" in said, said

with subtest("the password alone does not let a stranger join"):
    stranger.succeed(f"cat /etc/rqlite/cert.pem {ONE_CERT} > /tmp/trusted.pem")
    refused = stranger.fail(
        "timeout 60 rqlited -node-id stranger -http-addr 127.0.0.1:4001"
        " -raft-addr 0.0.0.0:4002 -raft-adv-addr 192.168.1.2:4002"
        " -auth /etc/rqlite/auth.json -node-cert /etc/rqlite/cert.pem"
        " -node-key /etc/rqlite/key.pem -node-ca-cert /tmp/trusted.pem"
        " -node-verify-client -node-verify-server-name losos-rqlite"
        f" -join-as losos -join {ONE}:4002 -join-attempts 2 -join-interval 1s /tmp/data 2>&1"
    )
    assert "failed to join" in refused, refused

with subtest("a restart keeps the sessions"):
    one.succeed(f"systemctl restart {UNIT} losos-login.service")
    stranger.wait_until_succeeds(
        f"curl -skf https://{ONE}/api/me -H 'Cookie: {cookie}'", timeout=120
    )

with subtest("rqlite does not start without its secrets"):
    two.succeed("systemctl stop losos-login.path losos-login.service")
    two.succeed(f"systemctl stop {UNIT}")
    two.succeed("mv /etc/credstore.encrypted/rqlite-password /root/")
    two.fail(f"systemctl start {UNIT}")
    two.succeed(f"systemctl stop {UNIT}")
    two.fail("ss -tln | grep -E ':(4001|4002) '")
    two.succeed("mv /root/rqlite-password /etc/credstore.encrypted/")
    two.succeed("systemctl start losos-login.service")

with subtest("a member does not need the box it joined through to start again"):
    ran = two.succeed(COMMAND.format(UNIT))
    assert "-auth " in ran and "-join " not in ran, ran

with subtest("an update puts the password on an older box's rqlite, renamed since"):
    one.shutdown()
    two.shutdown()
    updated.start()
    updated.wait_for_unit("multi-user.target", timeout=900)
    switch = "/bin/switch-to-configuration test >&2"
    updated.succeed(f"/run/booted-system/specialisation/older{switch}")
    updated.succeed("rm -f /etc/credstore.encrypted/rqlite-*")
    claim(updated, "192.168.1.4")
    kept = "http://127.0.0.1:4001/db/execute"
    updated.wait_until_succeeds(
        f"curl -sf {kept} -H 'Content-Type: application/json'"
        " -d '[\"CREATE TABLE kept (word TEXT)\"]' | grep -v error",
        timeout=60,
    )
    updated.succeed(f"/run/booted-system/specialisation/renamed{switch}")

    updated.wait_until_succeeds(
        f"systemctl is-active {UNIT} losos-login.service lososd.service", timeout=120
    )
    ran = updated.succeed(COMMAND.format(UNIT))
    assert "-auth " in ran and "-node-verify-client" in ran, ran
    ran = updated.succeed(COMMAND.format("losos-login.service"))
    assert "--rqlite https://" in ran, ran
    assert status(updated, "http://127.0.0.1:4001/status") == "400"
    assert status(updated, f"{CA} {API}/status") == "401"
    given = "$(systemd-creds decrypt --name=rqlite-password /etc/credstore.encrypted/rqlite-password -)"
    names = updated.succeed(
        f"curl -sf {CA} -u losos:{given} '{API}/db/query?q=SELECT+name+FROM+sqlite_master'"
    )
    assert "kept" in names, names

with subtest("a box renamed again still opens its database"):
    updated.succeed(f"/run/booted-system{switch}")
    environment = updated.succeed(f"systemctl show -P Environment {UNIT}")
    assert "NODE_ID=renamed" not in environment, environment
    updated.wait_until_succeeds(f"systemctl is-active {UNIT} losos-login.service", timeout=120)
    ran = updated.succeed(COMMAND.format(UNIT))
    assert "-node-id renamed " in ran, ran
    assert status(updated, f"{CA} -u losos:{given} {API}/readyz") == "200"

with subtest("clustering switched on later keeps the data and gives out the new address"):
    updated.succeed(f"/run/booted-system/specialisation/clustered{switch}")
    updated.wait_until_succeeds(f"systemctl is-active {UNIT} losos-login.service", timeout=120)
    nodes = updated.succeed(f"curl -sf {CA} -u losos:{given} '{API}/nodes?ver=2'")
    assert [node["addr"] for node in json.loads(nodes)["nodes"]] == ["192.168.1.4:4002"], nodes
    names = updated.succeed(
        f"curl -sf {CA} -u losos:{given} '{API}/db/query?q=SELECT+name+FROM+sqlite_master'"
    )
    assert "kept" in names, names
