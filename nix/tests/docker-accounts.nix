# nixos-test-vms config for rootless Docker per account (modules/docker.nix).
#
# Two boxes on one LAN: `a` shares its storage in a mesh (the shared side is
# live), `b` shares nothing and runs docker-mesh only on demand. Nothing comes
# from a registry: one busybox image, built here, is loaded from the store.
# The test checks:
#
#   1. each box runs a daemon for exactly the accounts that are live: `a`
#      for notshared, shared and the mesh, `b` for notshared alone, none
#      for kindashared;
#   2. each daemon runs as its homeless docker-<account> user (no home, no
#      login shell), and so do containerd and the containers' own
#      processes: a container's root is that user, never the host's root;
#   3. the socket is in a 0700 folder of the daemon user's: root opens it,
#      another user and the account itself do not;
#   4. a container on the host network answers on the box's LAN address;
#   5. the mesh daemons of the two boxes form a Swarm (a manager, a
#      worker) and run a global service that answers on both boxes;
#   6. a daemon restarted keeps its images (state under /var/lib);
#   7. b, outside the mesh, has docker-mesh set up but not running; once
#      started in a Swarm marked as the LAN's, a joins it through b's firewall (ports
#      open only while the daemon runs), b's path unit brings it back after
#      a stop and after a reboot, and after leaving the Swarm it stays down;
#   8. krun is offered and is the default only where KVM can run it (the
#      daemon user opens /dev/kvm, not in an emulator; losos-runc otherwise); the
#      daemon's unit admits only its two devices.
#
# Slow without KVM: containerd's first start under TCG takes minutes.
{ pkgs }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [
      "/bin/httpd"
      "-f"
      "-p"
      "18080"
      "-h"
      "/"
    ];
  };

  box = shares: _: {
    imports = [
      ../../modules/options.nix
      ../../modules/credentials.nix
      ./patient.nix
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
    # pasta copies the default route's interface: make that the LAN, as on a box.
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
      # b keeps its firewall, so a join proves the Swarm ports it opens.
      firewall.enable = !shares;
      firewall.allowedTCPPorts = [ 18080 ];
    };
    losos = {
      docker.enable = true;
      docker.mesh = shares;
      sharingMyStorage = shares;
      cluster.enable = shares;
    };
    # The account itself, to show it cannot reach its daemon either.
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
    };
    environment.systemPackages = [ pkgs.curl ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-docker-accounts";
  nodes = {
    a = box true;
    b = box false;
  };
  testScript = builtins.readFile ./patient-boot.py + ''
    def at(account):
        return f"DOCKER_HOST=unix:///run/losos-docker/{account}/docker.sock docker"

    def lan(m):
        return m.succeed("ip -4 -o addr show eth1 | awk '{print $4}' | cut -d/ -f1").strip()

    # Boot one at a time: two containerd first starts at once crawl.
    for m in (a, b):
        boot(m)
        m.wait_for_unit("multi-user.target")
        m.wait_until_succeeds(f"{at('notshared')} info >/dev/null", timeout=900)
    a.wait_until_succeeds(f"{at('mesh')} info >/dev/null", timeout=900)
    a.wait_until_succeeds(f"{at('shared')} info >/dev/null", timeout=900)

    with subtest("a daemon for each live account and no other"):
        a.succeed("systemctl is-active losos-docker-notshared losos-docker-shared losos-docker-mesh")
        a.fail("systemctl cat losos-docker-kindashared")
        b.succeed("systemctl is-active losos-docker-notshared")
        b.fail("systemctl cat losos-docker-shared")
        b.fail("id docker-shared")

    with subtest("the daemon users are homeless and cannot log in"):
        for acct in ("notshared", "shared", "mesh"):
            entry = a.succeed(f"getent passwd docker-{acct}").strip().split(":")
            assert entry[5] == "/var/empty", entry
            assert entry[6].endswith("nologin"), entry
            assert int(entry[2]) < 1000, entry
        a.fail("test -e /home/docker-notshared")

    with subtest("only root opens the socket"):
        for acct in ("notshared", "shared", "mesh"):
            out = a.succeed(f"stat -c '%a %U' /run/losos-docker/{acct}").strip()
            assert out == f"700 docker-{acct}", out
        a.succeed(f"{at('notshared')} version")
        a.fail(f"runuser -u notshared -- env {at('notshared')} version")
        a.fail(f"runuser -u nobody -- env {at('shared')} version")
        a.succeed(f"{at('notshared')} info --format '{{{{.SecurityOptions}}}}' | grep -q rootless")

    with subtest("a container on the host network answers on the LAN"):
        for m in (a, b):
            m.succeed(f"{at('notshared')} load < ${image}")
        # losos-runc, so the process is on the box to look at; krun has its own subtest.
        a.succeed(f"{at('notshared')} run -d --runtime losos-runc --name hello --network host tiny:1")
        ip = lan(a)
        b.wait_until_succeeds(f"curl -s -o /dev/null -w '%{{http_code}}' http://{ip}:18080/ | grep -q 404", timeout=300)
        users = a.succeed("ps -eo user:20,comm | awk '/dockerd|containerd/ {print $1}' | sort -u").split()
        assert set(users) <= {"docker-mesh", "docker-notshared", "docker-shared"}, users
        # The container's root is the daemon user, not the host's root.
        owner = a.succeed("ps -o user:20= -C httpd | head -1").strip()
        assert owner == "docker-notshared", owner
        a.succeed(f"{at('notshared')} rm -f hello")

    # Before the mesh Swarm of both boxes, which holds the same ports.
    with subtest("outside the mesh, docker-mesh runs only while it holds a Swarm"):
        b.fail("systemctl is-active losos-docker-mesh")
        b.succeed("systemctl is-active losos-docker-mesh.path")
        b.succeed("mkdir -p /var/lib/losos && touch /var/lib/losos/swarm-lan && systemctl start losos-docker-mesh")
        b.wait_until_succeeds(f"{at('mesh')} info >/dev/null", timeout=900)
        b.succeed(f"{at('mesh')} swarm init --listen-addr 0.0.0.0:2377 --advertise-addr {lan(b)}")
        b.succeed("test -e /var/lib/losos-docker/mesh/data/swarm/docker-state.json")
        b.succeed("${pkgs.iptables}/bin/iptables -w -S losos-mesh-in | grep -q 2377")
        token = b.succeed(f"{at('mesh')} swarm join-token -q worker").strip()
        a.succeed(f"{at('mesh')} swarm join --listen-addr 0.0.0.0:2377 --advertise-addr {lan(a)} --token {token} {lan(b)}:2377")
        b.wait_until_succeeds(f"{at('mesh')} node ls | grep -c Ready | grep -qx 2", timeout=300)
        b.succeed("systemctl stop losos-docker-mesh")
        b.wait_until_succeeds(f"{at('mesh')} info >/dev/null", timeout=900)
        b.shutdown()
        b.start()
        b.wait_until_succeeds(f"{at('mesh')} node ls | grep -c Ready | grep -qx 2", timeout=900)
        a.succeed(f"{at('mesh')} swarm leave --force")
        b.succeed(f"{at('mesh')} swarm leave --force")
        b.succeed("systemctl stop losos-docker-mesh; sleep 10")
        b.fail("systemctl is-active losos-docker-mesh")
        b.fail("${pkgs.iptables}/bin/iptables -w -S losos-mesh-in | grep -q 2377")

    with subtest("the mesh daemons of two boxes form a Swarm"):
        b.succeed("systemctl start losos-docker-mesh")
        for acct in ("notshared", "mesh"):
            b.wait_until_succeeds(f"{at(acct)} info >/dev/null", timeout=900)
        for m in (a, b):
            m.succeed(f"{at('mesh')} load < ${image}")
        ip, bip = lan(a), lan(b)
        flags = "--listen-addr 0.0.0.0:2377"
        a.succeed(f"{at('mesh')} swarm init {flags} --advertise-addr {ip}")
        token = a.succeed(f"{at('mesh')} swarm join-token -q worker").strip()
        b.succeed(f"{at('mesh')} swarm join {flags} --advertise-addr {bip} --token {token} {ip}:2377")
        a.wait_until_succeeds(f"{at('mesh')} node ls | grep -c Ready | grep -qx 2", timeout=300)
        a.succeed(f"{at('mesh')} service create --detach --no-resolve-image --name web --mode global --network host tiny:1")
        a.wait_until_succeeds(f"{at('mesh')} service ls | grep -q '2/2'", timeout=900)
        for where in (ip, bip):
            a.wait_until_succeeds(f"curl -s -o /dev/null -w '%{{http_code}}' http://{where}:18080/ | grep -q 404", timeout=300)

    with subtest("a restarted daemon keeps its images"):
        a.succeed(f"{at('shared')} load < ${image}")
        a.succeed("systemctl restart losos-docker-shared")
        a.wait_until_succeeds(f"{at('shared')} image inspect tiny:1 >/dev/null", timeout=600)

    with subtest("krun is the default only where KVM can run it"):
        runtimes = a.succeed(f"{at('notshared')} info --format '{{{{json .Runtimes}}}}'")
        assert '"krun"' in runtimes, runtimes
        # Under TCG the VM has an emulated AMD-V and a /dev/kvm that cannot
        # run libkrun's guest, so the daemon keeps losos-runc and says why.
        emulated = a.succeed("systemd-detect-virt --vm || true").strip() == "qemu"
        usable = a.execute("runuser -u docker-notshared -- sh -c 'test -c /dev/kvm -a -r /dev/kvm -a -w /dev/kvm'")[0] == 0
        default = a.succeed(f"{at('notshared')} info --format '{{{{.DefaultRuntime}}}}'").strip()
        assert default == ("krun" if usable and not emulated else "losos-runc"), (default, emulated, usable)
        a.succeed(f"journalctl -b -u losos-docker-notshared | grep -q 'default runtime: {default}'")
        unit = a.succeed("systemctl show -p DevicePolicy -p DeviceAllow losos-docker-notshared")
        assert "DevicePolicy=closed" in unit, unit
        assert "/dev/kvm rw" in unit and "/dev/net/tun rw" in unit, unit
  '';
}
