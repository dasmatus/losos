# modules/store/watch.nix: every record lososd writes or removes starts
# losos-store-sync. The worker is a stand-in that notes which records it saw;
# the units are the box's. store-watch.py writes the files in lososd's order
# (backend/src/store.rs), over and over: a removal the box missed left the
# service running with its page open.
{ pkgs }:

pkgs.testers.nixosTest {
  name = "losos-store-watch";

  nodes.box =
    { lib, pkgs, ... }:
    {
      imports = [
        ../../modules/apps/internal-options.nix
        ../../modules/store/watch.nix
      ];

      options.losos.store = {
        enable = lib.mkEnableOption "the store";
        stateDir = lib.mkOption { type = lib.types.str; };
      };

      config = {
        losos.store.enable = true;
        losos.store.stateDir = "/var/lib/losos/store";
        lososInternal.apps.traefikDir = "/var/lib/losos-apps/traefik";
        lososInternal.store.syncScript = pkgs.writeShellApplication {
          name = "seen";
          text = "ls /var/lib/losos/store/installed > /run/seen";
        };
        users.users.notshared = {
          isNormalUser = true;
          uid = 1000;
        };
        systemd.targets.losos-store-quadlets.wantedBy = [ "multi-user.target" ];
        systemd.tmpfiles.rules = [ "d /var/lib/losos/store/installed 0755 root root -" ];
        environment.etc."store-watch.py".source = ./store-watch.py;
      };
    };

  testScript = ''
    box.wait_for_unit("multi-user.target")
    box.wait_for_unit("losos-store-watch.path")
    print(box.succeed("${pkgs.python3}/bin/python3 -I /etc/store-watch.py"))
  '';
}
