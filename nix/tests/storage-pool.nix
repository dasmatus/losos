# Boxes behind one edge gateway share their storage without a pairing code
# (modules/docker/storage-pool.nix, edge/registrar/src/pool.rs).
#
# Five VMs on one LAN: `gateway`, a LosOS edge gateway as its image has it;
# `alpha`, `beta` and `gamma`, boxes nobody paired, with the switch "Share
# with this network's edge gateways" on; and `laptop`, someone's browser.
# The script (storage-pool.py) checks, in order:
#   1. each box lists the two others, and none of them is paired;
#   2. the storage of all three is one sum, the same on each box;
#   3. alpha's Mesh and Storage pages draw them;
#   4. a box switched off stays on the list and is back by itself;
#   5. a box whose owner turns sharing off is gone from the others' lists.
{
  pkgs,
  before ? null,
}:
let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  withoutLab = import ./admin-ui-without-lab.nix;
  ui = withoutLab lososPkgs.losos-admin-ui;
  uiBefore = withoutLab (lososPkgs.losos-admin-ui.overrideAttrs { src = before; });

  # Only what a box needs here: lososd compiles each plugin at its start.
  few =
    names:
    pkgs.runCommand "losos-plugins-few" { } ''
      mkdir $out
      cp ${lososPkgs.losos-plugins}/{hive,${names}}.{json,wasm} $out/
    '';

  lan = {
    imports = [ ./patient.nix ];
    networking = {
      useDHCP = false;
      interfaces.eth0.useDHCP = false;
      # As on a real machine: pasta takes the default route's interface.
      defaultGateway = {
        address = "192.168.1.254";
        interface = "eth1";
      };
    };
    time.timeZone = "UTC";
    virtualisation = {
      memorySize = 2048;
      cores = 2;
      vlans = [ 1 ];
    };
  };

  box =
    name:
    { lib, ... }:
    {
      imports = [
        lan
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/credentials.nix
        ../../modules/config-repo.nix
        ../../modules/mdns.nix
        ../../modules/hivemind.nix
      ]
      ++ lib.optionals (name == "alpha") [
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/identity.nix
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        sharingLocally = lib.mkDefault true;
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = few (if name == "alpha" then "swarmnet,look,pages,pins" else "swarmnet");
        hivemind.package = lososPkgs.losos-hivemind;
        docker.enable = true;
        docker.volumes.package = lososPkgs.losos-volumes;
        mdns.enable = true;
      }
      // lib.optionalAttrs (name == "alpha") {
        admin.ui = ui;
        git.enable = false;
      };
      specialisation.alone.configuration.losos.sharingLocally = false;
      systemd.services.lososd.after = [ "backdoor.service" ];
      environment.systemPackages = [
        pkgs.curl
        pkgs.jq
        lososPkgs.losos-hivemind
      ];
      virtualisation.memorySize = lib.mkForce 2560;
    };
in
pkgs.testers.nixosTest {
  name = "losos-storage-pool";
  globalTimeout = 4 * 3600;

  nodes =
    lib.genAttrs [
      "alpha"
      "beta"
      "gamma"
    ] box
    // {
      gateway = {
        imports = [
          lan
          ../../modules/options.nix
          ../../modules/edge.nix
          ../../modules/edge-gateway.nix
        ];
        _module.args.self.packages.x86_64-linux = {
          inherit (lososPkgs) losos-registrar;
        };
        users.users.root.initialPassword = lib.mkForce null;
        losos.edgeGateway = {
          appliance.enable = true;
          manage.ui = null;
          registrarApiPort = 8443;
          tunnelPortRange = "50000-50010";
        };
        environment.systemPackages = [ pkgs.jq ];
      };
      laptop = {
        imports = [ screens.browser ];
        environment.systemPackages = [ pkgs.curl ];
        time.timeZone = "UTC";
        virtualisation.vlans = [ 1 ];
      };
    };

  testScript = ''
    UI = "${ui}"
    UI_BEFORE = [${lib.optionalString (before != null) ''"${uiBefore}"''}]
  ''
  + builtins.readFile ./patient-boot.py
  + builtins.readFile ./storage-pool.py;
}
