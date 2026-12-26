# The script of nix/tests/t3code-edge.nix.
import json
import shlex

home = "/var/lib/losos-t3code"
tokens = {
    "den": "den-token-0123456789abcdef0123456789abcd",
    "attic": "attic-token-0123456789abcdef0123456789",
}
jobs = 0


def report(box):
    """What the edge tells a box about T3 Code."""
    body = json.dumps({"appliance_id": box.name, "token": tokens[box.name]})
    return json.loads(box.succeed(
        "curl -fsS -H 'Content-Type: application/json' "
        f"--data {shlex.quote(body)} http://edge:8443/t3code"
    ))


def start(script):
    """Hand a script to T3's terminal, and say where its answer will be."""
    global jobs
    jobs += 1
    name = f"{home}/jobs/{jobs}"
    edge.succeed(
        f"printf '%s\\n' {shlex.quote(script)} >{name}.tmp && "
        f"chown losos-t3code: {name}.tmp && mv {name}.tmp {name}.sh"
    )
    return name


def answer(name, timeout=120):
    edge.wait_for_file(f"{name}.code", timeout=timeout)
    return int(edge.succeed(f"cat {name}.code")), edge.succeed(f"cat {name}.out")


def inside(script):
    code, out = answer(start(script))
    assert code == 0, f"{script}: {code}: {out}"
    return out


def reaches(address):
    host, port = address.rsplit(":", 1)
    return f"timeout 5 bash -c '</dev/tcp/{host}/{port}'"


internet.start()
internet.wait_for_unit("nginx.service")
edge.start()
edge.wait_for_unit("losos-registrar.service")
den.start()
attic.start()
for box in [den, attic]:
    box.wait_for_unit("worker.service")
    box.wait_for_unit("losos-registrar-announce.service")

with subtest("a listed box gets the sign-in code, and the journal does not"):
    edge.wait_for_unit("losos-t3code.service")
    edge.wait_until_succeeds("grep -q waiting /run/losos-t3code/status.json", timeout=120)
    seen = report(den)
    assert seen["hosted"] and seen["state"] == "waiting" and seen["code"] == "TCDE-TEST", seen
    assert report(attic)["code"] == "TCDE-TEST"
    edge.fail("journalctl --no-pager | grep -F TCDE-TEST")

with subtest("signed in, the code is gone"):
    internet.succeed("mkdir -p /srv && touch /srv/approved")
    edge.wait_until_succeeds("grep -q connected /run/losos-t3code/status.json", timeout=60)
    seen = report(den)
    assert seen["state"] == "connected" and not seen.get("code"), seen
    edge.fail("grep -rF TCDE-TEST /run/losos-t3code/status.json")

with subtest("T3's server answers in its own network and nowhere else"):
    edge.wait_for_file(f"{home}/jobs", timeout=60)
    # Without KVM the real server takes about two minutes to start.
    up = start("until curl -fsS -o /dev/null http://127.0.0.1:3773/; do sleep 1; done")
    assert answer(up, timeout=600)[0] == 0
    edge.fail("curl -fsS -m 5 http://127.0.0.1:3773/")
    # Its pairing code is as secret as the sign-in code.
    edge.fail("journalctl --no-pager | grep -F 'Pairing URL'")

with subtest("a new agent starts on the less busy box"):
    inside("mkdir -p ~/project && cd ~/project && git init -q")
    den.succeed("systemd-run --unit=busy --setenv=PATH sh -c 'yes >/dev/null & yes >/dev/null & wait'")

    def den_is_busier(last):
        loads = [report(box)["box"].get("load") for box in [den, attic]]
        return None not in loads and loads[0] > loads[1] + 60

    retry(den_is_busier, timeout_seconds=600)
    out = inside("cd ~/project && echo from the edge | codex write made && cat made")
    assert "written on attic" in out and "from the edge" in out, out
    owner = edge.succeed(f"stat -c %U {home}/project/made").strip()
    assert owner == "losos-t3code", owner

with subtest("a box loses its power: its agent ends, the next goes elsewhere"):
    staying = start("cd ~/project && codex stay")
    edge.wait_until_succeeds(f"grep -q 'staying on attic' {staying}.out", timeout=60)
    attic.crash()
    code, out = answer(staying, timeout=300)
    assert code != 0 and "codex:" in out, (code, out)
    out = inside("cd ~/project && echo again | codex write made")
    assert "written on den" in out, out

with subtest("T3 reaches the internet"):
    inside(reaches("9.9.9.9:80"))

lan = edge.succeed("ip -4 -o address show dev eth1 | sed -n 's|.*inet \\([0-9.]*\\)/.*|\\1|p'").split()[0]
neighbour = den.succeed("ip -4 -o address show dev eth1 | sed -n 's|.*inet \\([0-9.]*\\)/.*|\\1|p'").split()[0]
# Each is there for the edge itself, so the refusal is the sandbox's.
places = {
    "the registrar on the edge's loopback": "127.0.0.1:8443",
    "the tunnel to a box": "127.0.0.1:26000",
    "an open port on the edge's own address": f"{lan}:8443",
    "the edge at its end of the wire": "198.18.22.1:8443",
    "a computer on the edge's network": f"{neighbour}:80",
    "the metadata address of a cloud host": "169.254.169.254:80",
}
for what, address in places.items():
    with subtest(f"T3 does not reach {what}"):
        edge.succeed(reaches(address))
        inside(f"! {reaches(address)}")

hidden = {
    "the registrar's files": "/var/lib/losos-registrar",
    "the boxes' tokens": "/var/secrets",
    "the edge's sealed secrets": "/etc/credstore.encrypted /run/credentials",
    "systemd's sockets": "/run/systemd",
    "the system bus": "/run/dbus",
    "the disks": "/dev/vda",
}
for what, paths in hidden.items():
    with subtest(f"T3 does not see {what}"):
        inside(f"! ls -d {paths}")

refused = {
    "read the edge's passwords": "cat /etc/shadow",
    "change what the edge gives it": "touch /etc/x || touch /nix/x || touch /run/losos-t3code/x",
    "write the status": "echo x >/run/losos-t3code/status.json",
    "change the kernel's settings": "echo 0 >/proc/sys/kernel/randomize_va_space",
    "make a namespace": "unshare --user true",
    "read the kernel's log": "dmesg",
    "become root": "find / -xdev -perm /6000 -type f 2>/dev/null | grep .",
    "have a capability": "grep '^Cap' /proc/self/status | grep -v '0000000000000000$'",
    "start on agents that have no shim": "command -v cursor-agent",
}
# Without them a refusal would prove nothing.
inside("command -v unshare dmesg find ps")
for what, script in refused.items():
    with subtest(f"T3 cannot {what}"):
        inside(f"! ( {script} )")

with subtest("T3 sees its own processes alone"):
    assert "losos-registrar" in edge.succeed("ps -e -o args")
    out = inside("ps -e -o args")
    assert "t3" in out and "losos-registrar" not in out and "traefik" not in out, out

with subtest("stopped, it says so"):
    edge.succeed("systemctl stop losos-t3code.service")
    edge.wait_until_succeeds("grep -q failed /run/losos-t3code/status.json", timeout=30)
    edge.succeed("systemctl start losos-t3code.service")
    edge.wait_until_succeeds("grep -q connected /run/losos-t3code/status.json", timeout=60)
