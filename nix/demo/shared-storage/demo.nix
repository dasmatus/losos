# Three LosOS boxes with one shared storage, and a laptop that checks it.
#
# The boxes are the ones the Swarm tests boot (nix/tests/swarm-box.nix), with
# their admin pages: each has its own disk, they pair over hivemind and form
# one Swarm by themselves. A small file service runs on that Swarm with its
# files on a `losos` volume (modules/volumes.nix). The laptop is outside the
# mesh and only ever speaks HTTP to a box's address. The walk checks:
#
#   1. a box alone is refused a volume with three copies;
#   2. once joined, the three disks count as one storage on every box, a
#      volume lies on all three, and four copies are refused;
#   3. files saved through one box come back whole through every box;
#   4. the box that runs the service loses power: the files come back through
#      the two that are left, new ones can be saved, and the storage says
#      that a copy is missing;
#   5. the box comes back and gets what it missed.
#
# run.ts shows a run in the browser while it happens; as a flake check
# (losos-shared-storage) it is the same walk with nobody watching. What it saw
# is in proof.jsonl in its output, with the pictures the laptop got back.
{ pkgs }:

let
  boxes = import ../../tests/swarm-box.nix { inherit pkgs; };
  lososPkgs = import ../../packages.nix { inherit pkgs; };
  inherit (pkgs) lib;

  image = pkgs.dockerTools.buildImage {
    name = "files";
    tag = "1";
    copyToRoot = [
      pkgs.busybox
      (pkgs.runCommand "file-service" { } ''
        install -Dm755 ${./files}/start $out/start
        install -Dm755 -t $out/www/cgi-bin ${./files}/{put,who}
        ln -s /data/files $out/www/files
      '')
    ];
    config.Cmd = [ "/start" ];
  };

  box = name: {
    imports = [
      (boxes.box name)
      ../../../modules/containers.nix
      ../../tests/patient.nix
    ];
    losos = {
      sharingMyStorage = true;
      backend.plugins = lososPkgs.losos-plugins;
      docker.volumes.package = lososPkgs.losos-volumes;
      admin.ui = lososPkgs.losos-admin-ui;
      # The pages are opened with the box's spare key.
      identity.enable = false;
    };
    # The same two settings where the box's own pages read them.
    systemd.services.config-tree.script = lib.mkAfter ''
      sed -i '$i\  losos.sharingMyStorage = true;\n  losos.cluster.enable = true;' modules/overrides.nix
      git -c user.name=LosOS -c user.email=losos@box.local commit -qam "Share storage and join the mesh"
    '';
    # The kernel the box runs (modules/boot.nix).
    boot.kernelPackages = pkgs.linuxPackages_latest;
    virtualisation = {
      memorySize = lib.mkForce 2560;
      diskSize = 8192;
    };
  };

  laptop =
    { nodes, ... }:
    {
      imports = [ ../../tests/patient.nix ];
      environment.systemPackages = [ pkgs.curl ];
      environment.etc."picture.png".source = ../../../admin-ui/themes/brand/plate.png;
      networking.extraHosts = lib.concatMapStrings (name: ''
        ${nodes.${name}.networking.primaryIPAddress} ${name}.local
      '') boxes.names;
      # The way from the computer that runs the demo to each box's pages.
      systemd.services."door@" = {
        scriptArgs = "%i";
        script = ''
          box=''${1%-*} port=''${1#*-}
          exec ${lib.getExe pkgs.socat} "TCP-LISTEN:$port,fork,reuseaddr" "TCP:$box.local:80"
        '';
      };
      networking.firewall.allowedTCPPorts = [
        18081
        18082
        18083
      ];
      systemd.services."ask@" = {
        description = "Ask %i every second which box has the files";
        scriptArgs = "%i";
        path = [ pkgs.curl ];
        script = ''
          while true; do
            at=$(date +%s.%N)
            by=$(curl -fsS --max-time 3 "http://$1.local:18080/cgi-bin/who") || by=-
            echo "$at $1 $by" >> "/tmp/asked"
            sleep 1
          done
        '';
      };
      virtualisation.memorySize = 512;
    };
in
pkgs.testers.runNixOSTest {
  name = "losos-shared-storage";
  # A presenter may let the boxes wait for hours; each wait of the walk has
  # its own limit.
  globalTimeout = 24 * 3600;
  nodes = lib.genAttrs boxes.names box // {
    inherit laptop;
  };
  testScript = lib.concatStrings [
    ''
      image = "${image}"
    ''
    (builtins.readFile ../../tests/patient-boot.py)
    (builtins.readFile ./tell.py)
    (builtins.readFile ./storage.py)
    (builtins.readFile ./alone.py)
    (builtins.readFile ../../tests/swarm-boxes.py)
    (builtins.readFile ./walk.py)
  ];
}
