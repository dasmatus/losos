# nixos-test-vms config for a store service on its account's Docker
# (modules/store/docker-service.nix, losos-store-sync in modules/quadlets.nix).
#
# One box, the owner's account only. Nothing comes from a registry: one
# busybox image, built here, is loaded into docker-notshared's daemon, and
# a store record asks for it as lososd would write it. The test checks:
#
#   1. the sync turns the record into losos-store-service-<id>.service,
#      which runs the container on docker-notshared's daemon, as that user;
#   2. the service answers on the box's loopback at its port, so the
#      Traefik route the sync writes reaches it;
#   3. its /data is the install's folder: a file the owner put there is
#      served, a file the container writes there is readable by the
#      owner, and the owner's home opens to docker-notshared for search alone;
#   4. the record's values reach the container as a credential, never in
#      the unit;
#   5. removing the record stops the unit and removes it and its container.
{ pkgs }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
  };
  record = pkgs.writeText "svc-web.json" (
    builtins.toJSON {
      id = "svc-web";
      kind = "service";
      name = "Web";
      source = "dockerhub";
      installRef = "tiny:1";
      target = "box";
      runAs = "notshared";
      values = {
        port = 18090;
        frontPort = 30050;
        GREETING = "hunter2";
        command = [
          "/bin/httpd"
          "-f"
          "-p"
          "18090"
          "-h"
          "/data"
        ];
      };
    }
  );
in
pkgs.testers.runNixOSTest {
  name = "losos-store-docker";
  nodes.box = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/apps
      ../../modules/quadlets.nix
    ];
    virtualisation = {
      memorySize = 2048;
      cores = 2;
    };
    users.users.notshared = {
      isNormalUser = true;
      uid = 1000;
      group = "notshared";
    };
    users.groups.notshared.gid = 1000;
    losos = {
      store.enable = true;
      docker.enable = true;
    };
    # Traefik's route folder, which the apps module's Traefik makes on a box.
    systemd.tmpfiles.rules = [ "d /var/lib/losos-apps/traefik 0755 root root -" ];
    environment.systemPackages = [
      pkgs.curl
      pkgs.acl
    ];
  };
  testScript = ''
    docker = "DOCKER_HOST=unix:///run/losos-docker/notshared/docker.sock docker"
    unit = "losos-store-service-svc-web.service"
    data = "/home/notshared/data/store/svc-web"

    box.start()
    box.wait_for_unit("multi-user.target")
    box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)
    box.succeed(f"{docker} load < ${image}")

    with subtest("a record becomes a unit on the account's Docker"):
        box.succeed("install -m 0644 ${record} /var/lib/losos/store/installed/svc-web.json")
        box.succeed("systemctl restart losos-store-sync")
        box.wait_for_unit(unit, timeout=600)
        box.succeed(f"systemctl show -p User --value {unit} | grep -qx docker-notshared")
        box.wait_until_succeeds("pgrep -u docker-notshared -x httpd", timeout=300)

    with subtest("it answers on loopback, from the owner's folder"):
        box.succeed(f"echo hello > {data}/hello.txt && chown notshared:notshared {data}/hello.txt")
        box.wait_until_succeeds("curl -fs http://127.0.0.1:18090/hello.txt | grep -qx hello", timeout=300)
        box.succeed("test -e /var/lib/losos-apps/traefik/losos-store-svc-web.yml")

    with subtest("the container's files stay the owner's to read"):
        box.succeed(f"{docker} exec losos-store-service-svc-web sh -c 'echo made > /data/made.txt'")
        assert box.succeed(f"stat -c %U {data}/made.txt").strip() == "docker-notshared"
        box.succeed(f"runuser -u notshared -- cat {data}/made.txt | grep -qx made")
        # The home keeps 700 for its owner, group and others; the access list
        # adds search alone for docker-notshared (stat shows that mask as 710).
        acl = box.succeed("getfacl -cp /home/notshared").split()
        for entry in ("user::rwx", "group::---", "other::---", "user:docker-notshared:--x"):
            assert entry in acl, acl
        box.fail(f"runuser -u nobody -- ls {data}")

    with subtest("values are a credential, not unit text"):
        box.succeed(f"{docker} exec losos-store-service-svc-web sh -c 'test \"$GREETING\" = hunter2'")
        box.fail(f"systemctl cat {unit} | grep -q hunter2")

    with subtest("removing the record removes the unit and the container"):
        box.succeed("rm /var/lib/losos/store/installed/svc-web.json")
        box.succeed("systemctl restart losos-store-sync")
        box.wait_until_fails(f"systemctl is-active {unit}", timeout=120)
        box.fail(f"test -e /run/systemd/system/{unit}")
        box.wait_until_fails(f"{docker} inspect losos-store-service-svc-web", timeout=120)
  '';
}
