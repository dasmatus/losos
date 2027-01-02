# nixos-test-vms config for a rebuild that one service makes fail
# (backend/plugins/problems/src/model/state.rs,
# handbook/docs/manual/problem-reports.md).
#
# A switch to a new system ends with an error when any unit is down, and so
# do nixos-rebuild's unit and the box's own rebuild unit around it. The box
# here switches for real, to a system with a service that never starts, in
# units named and nested as nixos-rebuild does it. The test asserts that
#
#   * the Problems list has one entry, for the service, and its report holds
#     the service's own log and the switch, without the box's name;
#   * a dismissed entry is back once another rebuild fails because of it;
#   * a rebuild that fails for a reason of its own has its own entry.
#
# The laptop's picture is in the derivation's output (screens/).
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  screens = import ./screens { inherit pkgs; };
in

pkgs.testers.nixosTest {
  name = "losos-problems-rebuild";

  nodes = {
    box = {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/problems.nix
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = lososPkgs.losos-admin-ui;
        git.enable = false;
        report.clientId = "Iv23test";
      };
      specialisation.broken.configuration.systemd.services.eva-sync = {
        wantedBy = [ "multi-user.target" ];
        # Between two tries when the switch looks, as a real one often is.
        serviceConfig.Restart = "on-failure";
        serviceConfig.RestartSec = 600;
        script = ''
          echo "eva-sync: no calendar to read"
          exit 3
        '';
      };
      virtualisation = {
        memorySize = 1536;
        cores = 2;
        vlans = [ 1 ];
      };
    };

    laptop = {
      imports = [ screens.browser ];
      environment.systemPackages = [ pkgs.curl ];
      virtualisation.vlans = [ 1 ];
    };
  };

  testScript = builtins.readFile ./problems-rebuild/test.py;
}
