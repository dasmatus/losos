# nixos-test-vms config for the Storage page's Combined storage section
# (admin-ui/app/src/screens/settings/mesh-storage.tsx, GET /api/hive/storage,
# backend/volumes-core/src/survey.rs).
#
# Three boxes pair and form one Swarm (swarm-box.nix), each sharing its
# storage. alpha also serves the admin pages, and a laptop on the LAN has
# the browser. Nobody sets anything up for the section. The test checks:
#
#   1. every box tells the same boxes, volumes and sums, and a volume that a
#      container on beta fills shows what it takes on all three;
#   2. alpha's page draws it, and the route is closed without a sign-in;
#   3. gamma loses power: the volume stays usable on two copies, gamma adds
#      nothing, and there is no room for new data in three copies;
#   4. gamma comes back and its copy catches up, and all is as before.
#
# The output holds the pull request's pictures. The Before one is the page
# of `before`, a path to an earlier admin-ui/app, on the same box in the
# same state:
#
#   nix build --impure --expr '(import ./nix/tests/combined-storage.nix {
#     pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
#     before = /path/to/main/admin-ui/app; })'
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  boxes = import ./swarm-box.nix { inherit pkgs; };
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  withoutLab = import ./admin-ui-without-lab.nix;
  ui = withoutLab lososPkgs.losos-admin-ui;
  uiBefore = withoutLab (lososPkgs.losos-admin-ui.overrideAttrs { src = before; });

  # Only the plugins a box needs here: lososd compiles each one when it
  # starts, which takes a minute apiece without KVM.
  only =
    plugins:
    pkgs.runCommand "losos-plugins-few" { } ''
      mkdir $out
      cp ${lososPkgs.losos-plugins}/{${lib.concatStringsSep "," plugins}}.{json,wasm} $out/
    '';

  image = pkgs.dockerTools.buildImage {
    name = "tools";
    tag = "1";
    copyToRoot = [ pkgs.busybox ];
    config.Cmd = [ "/bin/sh" ];
  };
in
pkgs.testers.runNixOSTest {
  name = "losos-combined-storage";

  nodes =
    lib.genAttrs boxes.names (name: {
      imports = [
        (boxes.box name)
      ]
      ++ lib.optionals (name == "alpha") [
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/identity.nix
      ];
      losos = {
        sharingMyStorage = true;
        docker.volumes.package = lososPkgs.losos-volumes;
        backend.plugins = only (
          [
            "hive"
            "swarmnet"
          ]
          ++ lib.optionals (name == "alpha") [
            "look"
            "pages"
            "pins"
          ]
        );
      }
      // lib.optionalAttrs (name == "alpha") {
        admin.ui = ui;
        git.enable = false;
      };
      # The test's shell first: the driver gives it five minutes.
      systemd.services.lososd.after = [ "backdoor.service" ];
      virtualisation = {
        memorySize = lib.mkForce 2560;
        diskSize = 4096;
      };
    })
    // {
      laptop = {
        imports = [ screens.browser ];
        environment.systemPackages = [ pkgs.curl ];
      };
    };

  testScript = ''
    image = "${image}"
    UI = "${ui}"
    UI_BEFORE = [${lib.optionalString (before != null) ''"${uiBefore}"''}]
  ''
  + screens.handbookScript
  + builtins.readFile ./swarm-boxes.py
  + builtins.readFile ./combined-storage.py;
}
