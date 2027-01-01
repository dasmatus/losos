# The script of docker-apparmor.nix: `box` runs AppArmor, `plain` does not.
DOCKER = "env DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
RUN = f"{DOCKER} run --rm --network host"
LABEL = "/proc/self/attr/apparmor/current"


def refusals(profile):
    return box.succeed(
        f"journalctl -b | grep 'apparmor=\"DENIED\"' | grep 'profile=\"{profile}\"' || true"
    )


def open_files(limits):
    """The soft and the hard limit in a copy of /proc/PID/limits."""
    words = box.succeed(f"grep '^Max open files' {limits}").split()
    return int(words[3]), int(words[4])


# One at a time: two first starts of containerd at once crawl under TCG.
for machine in (box, plain):
    boot(machine)
    machine.wait_for_unit("multi-user.target")
    machine.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    machine.succeed(f"{DOCKER} load < {image}")

with subtest("the host has loaded both profiles, and they are enforced"):
    loaded = box.succeed("cat /sys/kernel/security/apparmor/profiles")
    assert "losos-container (enforce)" in loaded, loaded
    assert "losos-container-vm (enforce)" in loaded, loaded

with subtest("a container is confined without asking for it, and so is an exec"):
    box.succeed(f"{DOCKER} run -d --network host --name app tiny:1")
    for command in (f"{DOCKER} exec app", RUN + " tiny:1"):
        label = box.succeed(f"{command} cat {LABEL}").strip()
        assert label == "losos-container (enforce)", label

with subtest("ordinary work goes on: files, programs, sockets, stopping"):
    box.succeed(f"{DOCKER} exec app sh -c 'echo hi >/tmpfile && chown 5:5 /tmpfile && cat /tmpfile'")
    box.succeed(f"{DOCKER} exec app sh -c 'cat /proc/meminfo /proc/sys/kernel/osrelease'")
    box.succeed(f"{DOCKER} exec -d app httpd -f -p 18081 -h /proc/self")
    box.wait_until_succeeds(f"{DOCKER} exec app wget -q -O /dev/null http://127.0.0.1:18081/comm", timeout=60)
    assert refusals("losos-container") == "", refusals("losos-container")
    box.succeed(f"{DOCKER} exec app sh -c 'sleep 500 & kill $!'")
    box.succeed(f"{DOCKER} rm -f app")

with subtest("no-new-privileges and no capabilities still start confined"):
    flags = "--security-opt no-new-privileges --cap-drop ALL"
    label = box.succeed(f"{RUN} {flags} tiny:1 cat {LABEL}").strip()
    assert label == "losos-container (enforce)", label

with subtest("even a privileged container cannot leave its box"):
    # --privileged drops Docker's seccomp filter and gives every capability,
    # so what is refused here is refused by the profile alone.
    for escape in (
        "mkdir -p /mnt && mount -t tmpfs none /mnt",
        "unshare -r true",
        "cat /proc/kallsyms",
        "echo x > /proc/sys/kernel/domainname",
        "ls /sys/kernel/security",
        "echo changeprofile unconfined > /proc/self/attr/apparmor/current",
    ):
        box.fail(f"{RUN} --privileged tiny:1 sh -c '{escape}'")
    said = refusals("losos-container")
    assert 'operation="mount"' in said and 'operation="userns_create"' in said, said

with subtest("the profile is what refused it: without AppArmor the mount works"):
    plain.fail("grep -q Y /sys/module/apparmor/parameters/enabled")
    plain.succeed(f"{RUN} --privileged tiny:1 sh -c 'mkdir -p /mnt && mount -t tmpfs none /mnt'")

with subtest("a Swarm service's task is confined"):
    box.succeed(f"{DOCKER} swarm init --listen-addr 0.0.0.0:2377 --advertise-addr 192.168.1.1")
    box.succeed(
        f"{DOCKER} service create --detach --no-resolve-image --name web --network host"
        " tiny:1 httpd -f -p 18080 -h /"
    )
    box.wait_until_succeeds("curl -s http://192.168.1.1:18080/ | grep -q 404", timeout=300)
    label = box.succeed("cat /proc/$(pgrep -x httpd)/attr/apparmor/current").strip()
    assert label == "losos-container (enforce)", label
    box.succeed(f"{DOCKER} service rm web")

with subtest("a container made with the runtime of an older LosOS is confined from the next start"):
    box.succeed(f"{DOCKER} create --network host --runtime runc --name old tiny:1")
    box.succeed("systemctl restart losos-docker-notshared")
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    box.succeed(f"{DOCKER} start old")
    label = box.succeed(f"{DOCKER} exec old cat {LABEL}").strip()
    assert label == "losos-container (enforce)", label
    box.succeed(f"{DOCKER} rm -f old")

with subtest("krun's monitor runs in its own profile, which refuses it nothing"):
    # The daemon's unit admits /dev/kvm only if it is there when the unit
    # starts; an emulated box does not wait for it (start.nix).
    box.wait_until_succeeds("test -c /dev/kvm", timeout=120)
    box.succeed("systemctl restart losos-docker-notshared")
    box.wait_until_succeeds(f"{DOCKER} info >/dev/null", timeout=900)
    # Emulated KVM ends the machine within seconds, so the watch starts first.
    # Its limits are read at once: one file is open for each the machine uses.
    seen = "ps -eo pid,label:40,comm | grep -m1 'losos-container-vm (enforce) *VM:'"
    limits = "cat /proc/$1/limits >/tmp/vm-limits && touch /tmp/vm-seen"
    box.succeed(f"(until found=$({seen}) && set -- $found && {limits}; do sleep 0.1; done) >/dev/null 2>&1 &")
    box.succeed(f"{DOCKER} run -d --network host --runtime krun --name vm tiny:1")
    box.wait_until_succeeds("test -e /tmp/vm-seen", timeout=60)
    soft, hard = open_files("/tmp/vm-limits")
    assert soft == hard >= 524288, (soft, hard)
    assert refusals("losos-container-vm") == "", refusals("losos-container-vm")
    box.fail(f"{DOCKER} exec vm true")
    box.succeed(f"{DOCKER} rm -f vm")

with subtest("a container given /dev/kvm is not put inside another machine"):
    box.succeed(
        f"{DOCKER} run -d --network host --runtime krun --name machine -v /dev/kvm:/dev/kvm tiny:1"
    )
    for command in ("cat", "sh -c 'cat \"$0\"'"):
        label = box.succeed(f"{DOCKER} exec machine {command} {LABEL}").strip()
        assert label == "losos-container (enforce)", label
    box.succeed(f"{DOCKER} exec machine sh -c ': <>/dev/kvm'")
    box.succeed(f"{DOCKER} exec machine cat /proc/1/limits > /tmp/machine-limits")
    assert open_files("/tmp/machine-limits")[0] == 1024, open_files("/tmp/machine-limits")
    box.succeed(f"{DOCKER} rm -f machine")
    box.wait_until_fails(
        "ls -d /sys/fs/cgroup/user.slice/*/user@*.service/user.slice/docker-*.scope", timeout=60
    )

with subtest("a profile that is missing stops the container"):
    box.succeed("systemctl stop apparmor.service")
    box.fail(f"{RUN} tiny:1 true")
    box.succeed("systemctl start apparmor.service")
    box.succeed(f"{RUN} tiny:1 true")
