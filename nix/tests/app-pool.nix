# The owner's apps with their files in the pool (modules/apps/pool.nix),
# which three paired boxes that share their storage make up.
#
# Alpha runs the apps. Each counts, and says over HTTP which number it last
# put on disk. The test checks:
#
#   1. an app from before the pool runs from alpha's own disk;
#   2. it is moved into the pool with its count, owners and modes, and a new
#      app starts there;
#   3. what the other boxes hold of it is not readable;
#   4. the volume service is killed: the app comes back with every number;
#   5. a removed app's files wait in the pool for its next installation;
#   6. alpha loses power: the apps go on from their numbers;
#   7. a system with no pool brings every file home before it is switched
#      to, and leaves no copy on the other boxes;
#   8. it refuses to when the files are on boxes that are off.
{ pkgs }:

let
  boxes = import ./swarm-box.nix { inherit pkgs; };
  lososPkgs = import ../packages.nix { inherit pkgs; };

  image = pkgs.dockerTools.buildLayeredImage {
    name = "localhost/losos-count";
    tag = "1";
    contents = [ pkgs.busybox ];
    # An app does not run as root, so it cannot make this folder itself.
    extraCommands = "mkdir -m 1777 tmp";
  };

  app =
    name: port:
    pkgs.writeText "${name}.json" (
      builtins.toJSON {
        release = name;
        title = name;
        compose = ''
          x-losos:
            port: ${toString port}
          services:
            web:
              image: localhost/losos-count:1
              command:
                - sh
                - -c
                - |
                  mkdir -p /tmp/www
                  [ -e /data/secret ] || { echo swordfish-${name}-swordfish > /data/secret; chmod 600 /data/secret; }
                  n=$(cat /data/count 2> /dev/null || echo 0)
                  echo "$n" > /tmp/www/start
                  httpd -p ${toString port} -h /tmp/www
                  while true; do
                    n=$((n + 1))
                    echo "$n" > /data/count.new && sync && mv /data/count.new /data/count && sync || exit 1
                    echo "$n" > /tmp/www/count.new && mv /tmp/www/count.new /tmp/www/count
                    sleep 1
                  done
              volumes:
                - data:/data
          volumes:
            data: {}
        '';
      }
    );
in
pkgs.testers.runNixOSTest {
  name = "losos-app-pool";
  nodes = pkgs.lib.genAttrs boxes.names (name: {
    imports = [
      (boxes.box name)
      ../../modules/apps
    ];
    losos.sharingMyStorage = true;
    losos.docker.volumes.package = lososPkgs.losos-volumes;
    specialisation.alone.configuration.losos.apps.pool = false;
    # What modules/configuration.nix gives the real box.
    users.groups.notshared.gid = 1000;
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
      homeMode = "700";
    };
    # The code a box makes itself when it is set up; its volumes are sealed with it.
    systemd.tmpfiles.rules = [
      "f /var/secrets/losos-recovery-code 0600 root root - ABCDE-FGHJK-LMNPQ-RSTUV"
      # Made with this mode, and left as it is after: the real folder is on disk.
      "d /home/notshared/data :0700 notshared notshared -"
    ];
    environment.systemPackages = [
      pkgs.acl
      pkgs.jq
      pkgs.socat
      lososPkgs.losos-volumes
    ];
    virtualisation.memorySize = pkgs.lib.mkForce 2560;
    virtualisation.diskSize = 16384;
  });

  testScript = ''
    image = "${image}"
    apps = {"old": ("${app "old" 8097}", 8097), "fresh": ("${app "fresh" 8096}", 8096)}
  ''
  + builtins.readFile ./app-pool.py;
}
