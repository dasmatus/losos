# nixos-test-vms config for the limits of containers and Swarm tasks under
# rootless Docker (modules/docker.nix, modules/docker/user-manager.nix).
#
# One box, a Swarm of its own, one busybox image from the store. It checks:
#
#   1. a task over its memory limit is killed;
#   2. a task that would take a whole core is held to its share of one, and
#      the same task without a limit is not;
#   3. a task cannot start more processes than its limit;
#   4. a service update moves the limit;
#   5. the user manager that holds the containers has the daemon's sandbox;
#   6. a daemon that is killed leaves no container running.
{ pkgs }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/sleep"
      "1000000"
    ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-docker-limits";
  nodes.box = {
    imports = [ ../../modules/options.nix ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
    # pasta needs a default route to copy (see docker-accounts.nix).
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
      firewall.enable = false;
    };
    losos.docker.enable = true;
    # The test framework panics on any out-of-memory kill, a container's
    # own limit included; an installed box does not.
    boot.kernel.sysctl."vm.panic_on_oom" = 0;
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
    };
  };
  testScript = ''
    docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"

    def serve(name, limits, command):
        box.succeed(
            f"{docker} service create --detach --no-resolve-image --restart-condition none "
            f"--name {name} --network host {limits} tiny:1 sh -c '{command}'"
        )

    def cgroup(name):
        """The cgroup of the service's one running task."""
        find = f"{docker} ps -q --filter label=com.docker.swarm.service.name={name}"
        pid = f"{docker} inspect -f '{{{{.State.Pid}}}}' $({find} | head -1)"
        pid = box.wait_until_succeeds(f"{pid} | grep '[1-9]'", timeout=300).strip()
        return "/sys/fs/cgroup" + box.succeed(f"cut -d: -f3 /proc/{pid}/cgroup").strip()

    def cores(group):
        """How many cores the cgroup used over ten seconds."""
        used = f"awk '/^usage_usec/ {{print $2}}' {group}/cpu.stat; cut -d' ' -f1 /proc/uptime"
        a, start, b, end = box.succeed(f"{used}; sleep 10; {used}").split()
        return (int(b) - int(a)) / 1e6 / (float(end) - float(start))

    box.start()
    box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)
    box.succeed(f"{docker} load < ${image}")
    ip = box.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip()
    box.succeed(f"{docker} swarm init --listen-addr 0.0.0.0:2377 --advertise-addr {ip}")

    with subtest("a task over its memory limit is killed"):
        serve("hungry", "--limit-memory 64m", "dd if=/dev/zero of=/dev/null bs=300M count=1; exit $?")
        state = f"{docker} service ps hungry --no-trunc --format '{{{{.CurrentState}}}} {{{{.Error}}}}'"
        box.wait_until_succeeds(f"{state} | grep -q '137'", timeout=300)
        serve("fed", "--limit-memory 600m", "dd if=/dev/zero of=/dev/null bs=300M count=1; exit $?")
        box.wait_until_succeeds(f"{docker} service ps fed --format '{{{{.CurrentState}}}}' | grep -q Complete", timeout=300)

    with subtest("a task is held to its share of a core"):
        serve("held", "--limit-cpu 0.25", "while :; do :; done")
        share = cores(cgroup("held"))
        box.succeed(f"{docker} service rm held")
        serve("free", "", "while :; do :; done")
        free = cores(cgroup("free"))
        box.succeed(f"{docker} service rm free")
        print(f"cores used: limited to 0.25 {share:.2f}, without a limit {free:.2f}")
        assert share < 0.3, share
        assert free > 0.5, free

    with subtest("a task cannot start more processes than its limit"):
        serve("forks", "--limit-pids 20", "(for i in $(seq 60); do sleep 1000 & done); exec sleep 1000")
        group = cgroup("forks")
        box.wait_until_succeeds(f"grep -q 'max [1-9]' {group}/pids.events", timeout=120)
        assert int(box.succeed(f"cat {group}/pids.peak")) <= 20

    with subtest("a service update moves the limit"):
        serve("moved", "--limit-memory 64m", "sleep 1000000")
        assert box.succeed(f"cat {cgroup('moved')}/memory.max").strip() == str(64 << 20)
        box.succeed(f"{docker} service update --detach --no-resolve-image --limit-memory 96m moved")
        box.wait_until_succeeds(f"grep -rqx --include=memory.max {96 << 20} /sys/fs/cgroup/user.slice", timeout=300)

    with subtest("the user manager has the daemon's sandbox"):
        uid = box.succeed("id -u docker-notshared").strip()
        shown = "-p DevicePolicy -p RestrictRealtime -p LockPersonality -p ProtectSystem"
        manager = box.succeed(f"systemctl show {shown} user@{uid}.service")
        assert manager == box.succeed(f"systemctl show {shown} losos-docker-notshared.service"), manager
        assert "DevicePolicy=closed" in manager, manager
        run = (
            f"runuser -u docker-notshared -- env XDG_RUNTIME_DIR=/run/user/{uid} "
            "systemd-run --user --quiet --wait ${pkgs.runtimeShell} -c"
        )
        box.succeed(f"{run} ': < /dev/null'")
        box.succeed("test -c /dev/fuse || modprobe fuse", "chmod 666 /dev/fuse")
        box.fail(f"{run} ': < /dev/fuse'")
        if box.execute("test -c /dev/kvm")[0] == 0:
            box.succeed(f"{run} ': < /dev/kvm'")

    with subtest("a killed daemon leaves no container running"):
        box.succeed(f"{docker} run -d --runtime losos-runc --name left --network host tiny:1 sleep 424242")
        box.succeed("pgrep -f 'sleep 424242'")
        box.succeed("systemctl kill -s KILL losos-docker-notshared")
        box.wait_until_fails("pgrep -f '^sleep 424242'", timeout=60)
        box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=300)
  '';
}
