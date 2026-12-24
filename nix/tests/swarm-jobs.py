# The script of nix/tests/swarm-jobs.nix: jobs on two boxes of one Swarm.
# `image` (the test image's tarball) is set by the Nix file.
import json
import shlex
import time

token = "systemd-creds decrypt --name=admin-token /etc/credstore.encrypted/admin-token -"
docker = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"


def api(node, method, path, body=None):
    """One call to lososd: the status and the document."""
    data = "" if body is None else f"--data {shlex.quote(json.dumps(body))}"
    out = node.succeed(
        f"curl -sS -w '\\n%{{http_code}}' -X {method} -H \"Authorization: Bearer $({token})\""
        f" -H 'Content-Type: application/json' {data} http://127.0.0.1:8082{path}"
    )
    text, status = out.rstrip("\n").rsplit("\n", 1)
    return int(status), json.loads(text or "null")


def run(command, node="beta", seconds=600):
    ask = {"image": "tiny:1", "vcpu": 1, "memoryMib": 64, "maxSeconds": seconds}
    status, job = api(alpha, "POST", "/api/jobs", {"node": node, "command": command, **ask})
    assert status == 200, job
    return job["id"]


def wait(job, *states, timeout=300):
    deadline = time.monotonic() + timeout
    while True:
        jobs = api(alpha, "GET", "/api/jobs")[1]["jobs"]
        seen = next(one for one in jobs if one["id"] == job)
        if seen["state"] in states:
            return seen
        if time.monotonic() > deadline:
            print(alpha.execute(f"{docker} service ps --no-trunc {job}")[1])
            raise AssertionError(f"{job} never became {states}: {seen}")
        time.sleep(3)


def output(job):
    status, seen = api(alpha, "GET", f"/api/jobs/{job}/logs")
    assert status == 200, seen
    return seen["logs"]


def gone(job):
    alpha.wait_until_fails(f"{docker} service inspect {job}", timeout=60)
    beta.wait_until_succeeds(f"test -z \"$({docker} ps -q)\"", timeout=120)


start_all()
for box in [alpha, beta]:
    box.wait_for_unit("losos-docker-mesh.service")
    box.wait_for_unit("lososd.service")
    box.wait_for_open_port(8082)
    # The unit is up before Docker has its socket.
    box.wait_until_succeeds(f"{docker} info", timeout=300)
    box.succeed(f"{docker} load < {image}")

with subtest("beta joins alpha's Swarm, and alpha offers both boxes"):
    status, swarm = api(alpha, "POST", "/api/swarm/init", {})
    assert status == 200, swarm
    ask = {"manager": swarm["managers"][0], "token": swarm["workerToken"]}
    status, joined = api(beta, "POST", "/api/swarm/join", ask)
    assert status == 200, joined
    boxes = api(alpha, "GET", "/api/jobs")[1]["boxes"]
    assert {one["node"] for one in boxes} == {"alpha", "beta"}, boxes

with subtest("a job runs on beta, and its output and exit code come back"):
    job = run(["sh", "-c", "echo out; echo err >&2; exit 3"])
    ended = wait(job, "done", "failed")
    assert (ended["state"], ended["exitCode"]) == ("failed", 3), ended
    assert sorted(output(job).split()) == ["err", "out"]
    gone(job)

with subtest("it has no network, no root and nothing to write but /tmp"):
    # docker-mesh's own namespace reaches the box's loopback ports, lososd's
    # among them. A job is in a namespace of its own and must not.
    job = run(["sh", "-c", "ls /sys/class/net; id -u; echo x > /x || echo closed; echo y > /tmp/y && cat /tmp/y;"
        " nc -w 3 127.0.0.1 8082 < /dev/null && echo reached || echo alone"])
    ended = wait(job, "done", "failed")
    said = output(job)
    assert ended["state"] == "done", (ended, said)
    lines = said.split("\n")
    assert "lo" in lines and not any(line.startswith("eth") for line in lines), said
    assert "65534" in lines and "closed" in lines and "y" in lines, said
    assert "alone" in lines, said

with subtest("a job over its time and a stopped one lose their containers"):
    late = run(["sleep", "600"], seconds=5)
    assert wait(late, "interrupted")["outcome"] == "timedout"
    gone(late)
    long = run(["sh", "-c", "echo started; sleep 600"])
    wait(long, "running")
    alpha.wait_until_succeeds(f"{docker} service logs {long} 2>&1 | grep -q started", timeout=60)
    assert output(long) == "started\n"
    # Its limits hold, in the folder the idle meter (idle/owner.rs) takes the
    # mesh's CPU time from.
    uid = beta.succeed("id -u docker-mesh").strip()
    mesh = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/user.slice"
    group = beta.succeed(f"echo {mesh}/docker-*.scope").strip()
    assert beta.succeed(f"cat {group}/memory.max").strip() == str(64 << 20), group
    assert beta.succeed(f"cat {group}/cpu.max").strip() == "100000 100000", group
    beta.succeed(f"grep -q '^usage_usec [1-9]' {mesh}/cpu.stat")
    assert api(alpha, "POST", f"/api/jobs/{long}/stop", {})[1]["outcome"] == "stopped"
    gone(long)

with subtest("the records outlive lososd"):
    alpha.succeed("systemctl restart lososd")
    alpha.wait_for_open_port(8082)
    assert len(api(alpha, "GET", "/api/jobs")[1]["jobs"]) == 4
    assert output(long) == "started\n"

with subtest("a worker runs none of its own"):
    assert api(beta, "GET", "/api/jobs")[1] == {"boxes": None, "jobs": []}
    ask = {"node": "beta", "image": "tiny:1", "vcpu": 1, "memoryMib": 64, "maxSeconds": 60}
    assert api(beta, "POST", "/api/jobs", ask)[0] == 409
