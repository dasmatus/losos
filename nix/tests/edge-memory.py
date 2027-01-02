# The script of nix/tests/edge-memory.nix.

# Each process's share of memory in kB, in all and of its own, biggest first.
LARGEST = r"""
for p in /proc/[0-9]*; do
  s=$(awk '/^Pss_Anon/{a=$2} /^Pss:/{t=$2} END{print t+0, a+0}' $p/smaps_rollup 2>/dev/null) || continue
  n=$(tr '\0' ' ' <$p/cmdline 2>/dev/null | cut -c1-150)
  [ -z "$n" ] || echo "$s $n"
done | sort -rn | sed -n 1,20p
grep -E 'MemTotal|MemAvailable|AnonPages|Slab|SwapTotal|SwapFree' /proc/meminfo
cat /sys/block/zram0/mm_stat
"""
# What has to be left at every reading, in kB.
FLOOR = 64 * 1024
DOCKER = "DOCKER_HOST=unix:///run/losos-docker/mesh/docker.sock docker"
PAGE = "https://riverbox.losos.cfd"


def room(name):
    """Prints what holds the memory, and fails when little of it is left."""
    print(f"=== {name}\n" + edge.succeed(LARGEST))
    left = int(edge.succeed("awk '/^MemAvailable/{print $2}' /proc/meminfo"))
    assert left > FLOOR, f"{name}: {left} kB left"
    killed = edge.succeed("grep '^oom_kill ' /proc/vmstat").split()[1]
    assert killed == "0", f"{name}: the kernel killed {killed} programs"


def answered(report, wanted):
    """Checks that hey got `wanted` answers or more, and nothing but 200s."""
    print(report)
    codes = [line.split() for line in report.splitlines() if line.strip().startswith("[")]
    assert [c[0] for c in codes] == ["[200]"], report
    assert int(codes[0][1]) >= wanted and "Error distribution" not in report, report


with subtest("the gateway starts, with one Docker"):
    edge.start()
    edge.wait_for_unit("losos-registrar.service")
    edge.wait_until_succeeds("systemctl is-active losos-mesh-swarm.service", 900)
    edge.wait_until_succeeds("curl -fsS http://127.0.0.1:8443/health", 120)
    dockers = edge.succeed("systemctl list-units --plain --no-legend 'losos-docker-*.service'")
    assert "losos-docker-mesh.service" in dockers, dockers
    assert "notshared" not in dockers, dockers
    edge.succeed("sleep 30")
    room("alone")

with subtest("a box joins its mesh and is reached through it"):
    box.start()
    box.wait_until_succeeds("systemctl is-active losos-mesh-join.service", 1200)
    box.succeed(
        "mkdir -p /srv/front && echo hello > /srv/front/index.html",
        "head -c 16M /dev/zero > /srv/front/big && chmod -R a+rX /srv",
    )
    box.wait_until_succeeds(f"curl -fsSk {PAGE}/ | grep -q hello", 300)
    nodes = edge.succeed(f"{DOCKER} node ls --format '{{{{.Status}}}}'").split()
    assert nodes == ["Ready", "Ready"], nodes
    room("one box")

with subtest("fifty people read a page for twenty seconds"):
    answered(box.succeed(f"hey -z 20s -c 50 -t 60 {PAGE}/"), 50)
    room("fifty people")

with subtest("eight people each download 16 MB"):
    answered(box.succeed(f"hey -n 8 -c 8 -t 600 {PAGE}/big", timeout=900), 8)
    room("eight downloads")

with subtest("nothing failed on the way"):
    failed = edge.succeed("systemctl --failed --no-legend --plain")
    assert not failed.strip(), failed
    edge.succeed("curl -fsS http://127.0.0.1:8443/health")
