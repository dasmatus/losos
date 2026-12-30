# nixos-test-vms config for Settings › Mesh's Hive section
# (admin-ui/app/src/screens/settings/hive-section.tsx, backend/plugins/hive).
#
# `mattbox` runs the real lososd, nginx, LosOS Login, the built admin UI and
# hivemind; `garage` runs hivemind alone and shares its storage; a laptop
# on the LAN has the browser. In the browser, the owner of mattbox:
#
#   1. sees no paired box yet, and shows mattbox's own pairing code;
#   2. types garage's name and the code garage shows, and garage is listed;
#      both services now hold the pairing (`losos-hivemind ask peers`);
#   3. once the edge's heartbeat names garage among the candidates (written
#      here as announce writes it), garage's row says it serves this box's
#      people.
#
# The output holds the pull request's pictures. `before`, a path to an
# earlier admin-ui/app, builds that UI and only takes the Mesh page:
#
#   nix build --impure --expr '(import ./nix/tests/hive-pane.nix {
#     pkgs = (builtins.getFlake (toString ./.)).inputs.nixpkgs.legacyPackages.x86_64-linux;
#     before = /path/to/main/admin-ui/app; })'
{
  pkgs,
  before ? null,
}:

let
  inherit (pkgs) lib;
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  after = before == null;
  hivemind = lososPkgs.losos-hivemind;

  ui = import ./admin-ui-without-lab.nix (
    lososPkgs.losos-admin-ui.overrideAttrs (_: lib.optionalAttrs (!after) { src = before; })
  );

  # Every box named as mDNS would name it; the test network has none.
  names =
    { nodes, ... }:
    {
      networking.extraHosts =
        lib.concatMapStrings
          (n: ''
            ${nodes.${n}.networking.primaryIPAddress} ${n}.local
          '')
          [
            "mattbox"
            "garage"
          ];
    };

  hive =
    name: sharing:
    { ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/credentials.nix
        ../../modules/hivemind.nix
        names
      ];
      losos = {
        hostName = name;
        tpm.enable = false;
        sharingMyStorage = sharing;
        # What runs hivemind on a box that keeps no one else's files.
        sharingLocally = !sharing;
        hivemind.package = hivemind;
      };
      networking.hostName = name;
      environment.systemPackages = [ hivemind ];
      virtualisation.vlans = [ 1 ];
    };

  ready = {
    role = "switch";
    name = "Join the mesh";
  };
  plan =
    shots:
    builtins.toJSON {
      width = 1280;
      height = 900;
      variants = [
        {
          locale = "en-US";
          colorScheme = "light";
          dpr = 2;
          hideCaret = true;
        }
      ];
      inherit shots;
    };
  section = what: {
    name = what;
    path = "/mesh";
    waitFor = ready;
    fullPage = true;
  };
in
pkgs.testers.nixosTest {
  name = if after then "losos-hive-pane" else "losos-hive-pane-before";

  nodes = {
    mattbox =
      { lib, ... }:
      {
        imports = [
          (hive "mattbox" false)
          ../../modules/containers.nix
          ../../modules/tls.nix
          ../../modules/daemon.nix
          ../../modules/identity.nix
        ];
        losos = {
          backend.package = lososPkgs.losos-ctl;
          backend.plugins = lososPkgs.losos-plugins;
          admin.ui = ui;
          git.enable = false;
        };
        systemd.services.lososd.path = lib.mkForce [
          pkgs.coreutils
          hivemind
        ];
        virtualisation = {
          memorySize = 1536;
          cores = 2;
        };
      };

    garage = hive "garage" true;

    laptop =
      { ... }:
      {
        imports = [ screens.browser ];
        environment.systemPackages = [ pkgs.curl ];
        environment.etc."losos-test/plan-mesh.json".text = plan [
          (
            section (if after then "hive-empty" else "mesh")
            // lib.optionalAttrs after {
              steps = [
                { waitText = "No paired boxes yet"; }
                {
                  click = {
                    role = "button";
                    name = "Show a code";
                  };
                }
                { waitFor.selector = "[data-testid=hive-code]"; }
              ];
            }
          )
        ];
        environment.etc."losos-test/plan-moved.json".text = plan [
          (section "hive-moved" // { steps = [ { waitText = "Serving this box's people"; } ]; })
        ];
        virtualisation.vlans = [ 1 ];
      };
  };

  testScript = ''
    AFTER = ${if after then "True" else "False"}
    PLAN_PAIRED = '${plan [ (section "hive-paired") ]}'
  ''
  + builtins.readFile ./hive-pane.py;
}
