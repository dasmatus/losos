# nixos-test-vms config for the admin pages on lososd's GraphQL API.
#
# The browser checks of admin-ui/app answer the pages from stubs. Here the
# pages ask a booted box: the real lososd with its plugins, nginx, LosOS
# Login and the built admin UI. A laptop on the LAN claims the box and opens
# every page (graphql-pages/walk.ts), as the owner and as a person with only
# their own account. A question the schema refuses, a server error or a page
# that throws fails the run. Then a background is chosen on the Look pane,
# to see a write arrive.
#
# nix/tests/graphql.nix holds the answers themselves against the REST routes.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
  ui = import ./admin-ui-without-lab.nix lososPkgs.losos-admin-ui;
  driver = pkgs.playwright-driver;

  walk = pkgs.writeShellScriptBin "walk-pages" ''
    export PLAYWRIGHT_BROWSERS_PATH=${driver.browsers-chromium}
    export FONTCONFIG_FILE=${import ./fonts.nix { inherit pkgs; }}
    export PLAYWRIGHT_CORE=${driver}/index.mjs
    exec ${pkgs.bun}/bin/bun ${./graphql-pages/walk.ts} "$@"
  '';

  # The data domains as modules/configuration.nix makes them.
  domain = name: id: {
    users.groups.${name}.gid = id;
    users.users.${name} = {
      uid = id;
      isNormalUser = true;
      group = name;
      homeMode = "700";
    };
    systemd.tmpfiles.rules = [ "d /home/${name}/data 0700 ${name} ${name} -" ];
  };

  # A write through a page: the pane tells the person once the box has it.
  plan = pkgs.writeText "plan.json" (
    builtins.toJSON {
      shots = [
        {
          name = "look-tide";
          path = "/settings/look";
          waitFor = {
            role = "radiogroup";
            name = "Your background";
          };
          steps = [
            {
              click = {
                role = "radio";
                name = "Tide";
              };
            }
            { waitText = "Background set."; }
          ];
        }
      ];
    }
  );
in
pkgs.testers.nixosTest {
  name = "losos-graphql-pages";
  globalTimeout = 3 * 3600;

  nodes = {
    box = _: {
      imports = [
        ./patient.nix
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/config-repo.nix
        ../../modules/problems.nix
        ../../modules/setup.nix
        ../../modules/cloud.nix
        ../../modules/repos.nix
        ../../modules/chat.nix
        ../../modules/calls.nix
        ../../modules/office.nix
        ../../modules/forum.nix
        ../../modules/log-reader.nix
        (domain "notshared" 1000)
        (domain "shared" 1001)
      ];
      networking.hostName = "mattbox";
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = ui;
        cloud.enable = true;
        git.enable = true;
        shared.fscrypt.enable = false;
        office.enable = true;
        office.folder = "/var/lib/losos-documents";
      };
      environment.systemPackages = [ pkgs.gitMinimal ];
      virtualisation = {
        memorySize = 4096;
        diskSize = 4096;
        cores = 2;
        vlans = [ 1 ];
      };
    };

    laptop = _: {
      imports = [
        ./patient.nix
        screens.browser
      ];
      environment.systemPackages = [
        walk
        pkgs.curl
      ];
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = builtins.readFile ./patient-boot.py + builtins.readFile ./graphql-pages/main.py + ''
    run("${plan}")
  '';
}
