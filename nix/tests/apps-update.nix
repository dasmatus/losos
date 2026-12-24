# nixos-test-vms config for what a stack gives an app over its life
# (modules/stacks.nix, modules/apps/from-podman.nix). One box, one image
# built here, everything on `notshared`'s rootless Docker. The test checks:
#
#   1. an app from before apps ran on Docker (a held Podman project, a
#      record, data owned by notshared) is moved over at boot, its data in
#      its place and its old files gone;
#   2. a secret and a config arrive as files only the service's user reads,
#      and are Swarm's: nowhere in what the box keeps of the stack;
#   3. a health check decides: a service that never passes its own is not
#      called running;
#   4. an update that does not work, on another port and with another image
#      under the same tag, goes back to the old version and says so;
#   5. an update with a new secret works, and the old secret goes;
#   6. a service with no port and no data is replaced start first: its new
#      copy runs before the old one stops;
#   7. one of the box's own apps goes once the box no longer lists it.
#
# Slow without KVM: a daemon's first start under TCG takes minutes.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  inherit (import ./apps-update-apps.nix { inherit pkgs; }) bodies old;
in
pkgs.testers.nixosTest {
  name = "losos-apps-update";

  nodes.box = _: {
    imports = [
      ../../modules/options.nix
      ../../modules/daemon.nix
      ../../modules/apps
    ];
    losos = {
      backend.package = lososPkgs.losos-ctl;
      identity.enable = false;
      git.enable = false;
    };
    users.groups.notshared.gid = 1000;
    users.users.notshared = {
      uid = 1000;
      isNormalUser = true;
      group = "notshared";
      homeMode = "700";
    };
    systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];
    # The app an older box left behind, laid before anything looks for it.
    systemd.services.old-app = {
      wantedBy = [ "multi-user.target" ];
      before = [
        "losos-apps-from-podman.service"
        "lososd.service"
      ];
      after = [ "systemd-tmpfiles-setup.service" ];
      unitConfig.ConditionPathExists = "!/var/lib/old-app-laid";
      serviceConfig.Type = "oneshot";
      script = "${old}; touch /var/lib/old-app-laid";
    };
    environment.systemPackages = [ pkgs.jq ];
    virtualisation = {
      memorySize = 3072;
      cores = 2;
      diskSize = 4096;
    };
  };

  testScript = ''
    BODIES = "${bodies}"
  ''
  + builtins.readFile ./apps-update.py;
}
