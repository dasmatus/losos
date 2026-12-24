# Docker volumes with copies on paired boxes (modules/volumes.nix,
# backend/volumes), under a Swarm service that keeps data.
#
# Three boxes form one Swarm (swarm-box.nix) and share their storage. One
# service counts on a `losos` volume and tells over HTTP which number it
# last put on disk. The test checks:
#
#   1. the volume has a copy on every box, and only the box the service runs
#      on may mount it, and only for the account it belongs to;
#   2. the volume service is killed under it: Docker restarts with it and the
#      service goes on from its last number;
#   3. the box the service runs on loses power mid-count: Swarm starts it on
#      another box, where every number it had told is there, and so is a file
#      of 24 MiB, whole;
#   4. the box that was off comes back and its copy catches up;
#   5. then the second box loses power too, and the service goes on where it
#      was on the box that had been off;
#   6. deleting the volume deletes the copies on all three;
#   7. an account that gets a Docker later is answered without a restart;
#   8. an account that loses its Docker loses its volumes too, one that is in
#      use included, and the disk is free for others only once it is let go.
{ pkgs }:

let
  boxes = import ./swarm-box.nix { inherit pkgs; };
  lososPkgs = import ../packages.nix { inherit pkgs; };

  count = pkgs.writeScript "count" ''
    #!/bin/sh
    # Tell $2 as the page $1, whole or not at all.
    tell() { echo "$2" > /www/new && mv /www/new "/www/$1"; }
    mkdir -p /www
    /bin/httpd -p 18080 -h /www
    if [ -e /data/file.sum ]; then
      tell file "$(cd /data && sha256sum -c file.sum 2>&1)"
    else
      head -c 25165824 /dev/urandom > /data/file
      (cd /data && sha256sum file > file.sum) && sync
      tell file new
    fi
    n=$(cat /data/count 2>/dev/null || echo 0)
    tell start "$n"
    while true; do
      n=$((n + 1))
      echo "$n" > /data/count.new && sync && mv /data/count.new /data/count && sync || exit 1
      tell count "$n"
      sleep 1
    done
  '';
  image = pkgs.dockerTools.buildImage {
    name = "count";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [ "${count}" ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-swarm-volumes";
  nodes = pkgs.lib.genAttrs boxes.names (name: {
    imports = [ (boxes.box name) ];
    losos.sharingMyStorage = true;
    losos.docker.volumes.package = lososPkgs.losos-volumes;
    virtualisation.memorySize = pkgs.lib.mkForce 2560;
  });

  testScript = ''
    image = "${image}"
  ''
  + builtins.readFile ./swarm-boxes.py
  + builtins.readFile ./swarm-volumes.py;
}
