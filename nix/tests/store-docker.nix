# nixos-test-vms config for the store's services as Swarm stacks on their
# account's Docker (modules/store/, modules/stacks.nix).
#
# One box, the owner's account only. Nothing comes from a registry: a busybox
# image and one that stands in for the postgres image (its user, its
# `POSTGRES_PASSWORD_FILE` and its `pg_isready`), both built here, are loaded
# into docker-notshared's daemon, and records ask for them as lososd would
# write them. The test checks:
#
#   1. the sync turns a record into the stack store-<id>, whose service runs
#      on docker-notshared's daemon and answers on the box's loopback, so
#      the Traefik route the sync writes reaches it;
#   2. its /data is the install's folder: a file the owner put there is
#      served, a file the container writes there is readable by the
#      owner, and the owner's home opens to docker-notshared for search alone;
#   3. a database runs as its image's own user, reads its password from a
#      Swarm secret, and is called running once its own check passes; the
#      password is in nothing the box keeps;
#   4. a sync with nothing new replaces nothing, a changed record replaces
#      the service, and a restarted daemon brings it back;
#   5. removing the record removes the stack, and the data stays.
{ pkgs }:

let
  image = pkgs.dockerTools.buildImage {
    name = "tiny";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
  };
  # What the box counts on in the postgres image, and nothing else of it.
  postgres = pkgs.dockerTools.buildImage {
    name = "postgres";
    tag = "17-alpine";
    copyToRoot = [
      pkgs.busybox
      (pkgs.writeTextDir "etc/passwd" "root:x:0:0::/:/bin/sh\npostgres:x:70:70::/:/bin/sh\n")
      (pkgs.writeTextDir "etc/group" "root:x:0:\npostgres:x:70:\n")
      (pkgs.writeShellScriptBin "pg_isready" "exec /bin/nc -z -w 5 \"$2\" \"$4\"")
    ];
    config.Cmd = [
      "/bin/sh"
      "-c"
      "mkdir -p $PGDATA && chmod 700 $PGDATA && id -u > $PGDATA/uid && cat $POSTGRES_PASSWORD_FILE > $PGDATA/seen && exec /bin/httpd -f -p $PGPORT -h $PGDATA"
    ];
  };
  database = pkgs.writeText "svc-db.json" (
    builtins.toJSON {
      id = "svc-db";
      kind = "service";
      name = "Postgres";
      source = "dockerhub";
      installRef = "postgres:17-alpine";
      target = "box";
      runAs = "notshared";
      values = {
        port = 18091;
        POSTGRES_PASSWORD = "sword$fish";
      };
    }
  );
  record = greeting: port: program: pkgs.writeText "svc-web.json" (
    builtins.toJSON {
      id = "svc-web";
      kind = "service";
      name = "Web";
      source = "dockerhub";
      installRef = "tiny:1";
      target = "box";
      runAs = "notshared";
      values = {
        inherit port;
        frontPort = 30050;
        GREETING = greeting;
        command = [
          program
          "-f"
          "-p"
          (toString port)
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
    held = "/var/lib/losos-stacks/held"
    data = "/home/notshared/data/store/svc-web"
    installed = "/var/lib/losos/store/installed"

    def one(stack):
        return box.succeed(f"{docker} ps --quiet --filter name={stack}_service").strip()

    def deployed(stack):
        box.wait_until_succeeds(f"test -e {held}/{stack}/current/stack.json -a ! -e {held}/{stack}/next", timeout=1200)

    box.start()
    box.wait_for_unit("multi-user.target")
    box.wait_until_succeeds(f"{docker} info >/dev/null", timeout=900)
    box.succeed(f"{docker} load < ${image}")
    box.succeed(f"{docker} load < ${postgres}")

    with subtest("a record becomes a stack on the account's Docker"):
        box.succeed("install -m 0644 ${record "hunter2" 18090 "/bin/httpd"} /var/lib/losos/store/installed/svc-web.json")
        box.succeed("systemctl restart losos-store-sync")
        deployed("store-svc-web")
        box.succeed("pgrep -u docker-notshared -x httpd")
        box.succeed(f"{docker} exec {one('store-svc-web')} sh -c 'test \"$GREETING\" = hunter2'")
        assert box.succeed(f"stat -c %U:%a {held}").strip() == "root:700"

    with subtest("it answers on loopback, from the owner's folder"):
        box.succeed(f"echo hello > {data}/hello.txt && chown notshared:notshared {data}/hello.txt")
        box.wait_until_succeeds("curl -fs http://127.0.0.1:18090/hello.txt | grep -qx hello", timeout=300)
        box.succeed("test -e /var/lib/losos-apps/traefik/losos-store-svc-web.yml")

    with subtest("the container's files stay the owner's to read"):
        box.succeed(f"{docker} exec {one('store-svc-web')} sh -c 'echo made > /data/made.txt'")
        assert box.succeed(f"stat -c %U {data}/made.txt").strip() == "docker-notshared"
        box.succeed(f"runuser -u notshared -- cat {data}/made.txt | grep -qx made")
        # The home keeps 700 for its owner, group and others; the access list
        # adds search alone for docker-notshared (stat shows that mask as 710).
        acl = box.succeed("getfacl -cp /home/notshared").split()
        for entry in ("user::rwx", "group::---", "other::---", "user:docker-notshared:--x"):
            assert entry in acl, acl
        box.fail(f"runuser -u nobody -- ls {data}")

    with subtest("a database runs as its own user, with its password a secret"):
        box.succeed(f"install -m 0644 ${database} {installed}/svc-db.json")
        web = one("store-svc-web")
        box.succeed("systemctl restart losos-store-sync")
        deployed("store-svc-db")
        db = one("store-svc-db")
        assert box.succeed(f"{docker} inspect --format '{{{{.State.Health.Status}}}}' {db}").strip() == "healthy"
        assert box.succeed(f"{docker} exec {db} cat /data/pgdata/uid").strip() == "70"
        assert box.succeed(f"{docker} exec {db} cat /data/pgdata/seen") == "sword$fish"
        box.fail(f"grep -rF 'sword$fish' {held} /var/lib/losos/store/services")
        box.fail(f"{docker} inspect {db} | grep -F 'sword$fish'")
        # The other service was left alone.
        assert one("store-svc-web") == web

    with subtest("a changed record replaces its service"):
        box.succeed(f"install -m 0644 ${record "swordfish" 18090 "/bin/httpd"} {installed}/svc-web.json")
        box.succeed("systemctl restart losos-store-sync")
        box.wait_until_succeeds(f"grep -q swordfish {held}/store-svc-web/current/stack.json", timeout=900)
        assert one("store-svc-web") != web
        box.succeed("curl -fs http://127.0.0.1:18090/hello.txt | grep -qx hello")

    with subtest("an update that fails leaves the old service and its route"):
        # As a save cut short left it: the route is not the working version's.
        box.succeed("sed -i s/18090/18099/ /var/lib/losos-apps/traefik/losos-store-svc-web.yml")
        box.succeed(f"install -m 0644 ${record "swordfish" 18099 "/bin/false"} {installed}/svc-web.json")
        box.succeed("systemctl restart losos-store-sync")
        box.wait_until_succeeds("journalctl -u losos-store-stack@svc-web | grep -q 'went back to the one before'", timeout=1200)
        box.succeed("grep -q 18090 /var/lib/losos-apps/traefik/losos-store-svc-web.yml")
        box.wait_until_succeeds("curl -fs http://127.0.0.1:18090/hello.txt | grep -qx hello", timeout=300)

    with subtest("a restarted daemon brings the services back"):
        box.succeed("systemctl restart losos-docker-notshared")
        box.wait_until_succeeds("curl -fs http://127.0.0.1:18090/hello.txt | grep -qx hello", timeout=900)
        box.wait_until_succeeds("curl -fs http://127.0.0.1:18091/uid | grep -qx 70", timeout=900)

    with subtest("removing the record removes the stack and keeps the data"):
        box.succeed(f"rm {installed}/svc-web.json")
        box.succeed("systemctl restart losos-store-sync")
        box.wait_until_fails(f"test -e {held}/store-svc-web", timeout=300)
        assert "svc-web" not in box.succeed(f"{docker} service ls")
        box.fail("test -e /var/lib/losos-apps/traefik/losos-store-svc-web.yml")
        box.succeed(f"test -s {data}/hello.txt")
  '';
}
