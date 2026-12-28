# nixos-test-vms config for LosOS Forum's and Mesh CI's tables on a box that
# kept them with SQLite before (backend/src/forum/store, backend/src/ci/db):
#
#   * the files an older build left, writes not yet folded in and all, come
#     over with every row, inside the services' own sandboxes, and stay as
#     they were beside the new ones;
#   * both files are copied while their services run, the Forum's while it
#     writes, as the accounts that own them, and a copy goes back in;
#   * a power cut in the middle of the Forum's writes damages neither file.
#
# One box and no edge: nothing is built here, so the runner stays off.
#
# nix build .#checks.x86_64-linux.losos-older-tables
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  # The admin pages are not under test; one file stands in.
  stubUi = pkgs.runCommand "stub-admin-ui" { } ''
    mkdir -p $out
    echo "admin ui" > $out/index.html
  '';
  leave = pkgs.writers.writePython3Bin "leave-older-tables" { } (
    builtins.readFile ./older-tables/leave.py
  );
in
pkgs.testers.nixosTest {
  name = "losos-older-tables";
  globalTimeout = 3600;

  nodes.box =
    { lib, ... }:
    {
      imports = map (name: ../../modules/${name}.nix) [
        "options"
        "containers"
        "daemon"
        "repos"
        "forum"
        "ci"
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        backend.plugins = lososPkgs.losos-plugins;
        admin.ui = stubUi;
        identity.enable = false;
        git.enable = true;
        # What Mesh CI needs to be there: a box that shares, in a mesh.
        sharingMyStorage = true;
        cluster.enable = true;
        shared.fscrypt.enable = false;
        edgeGateway = {
          tunnel.enable = true;
          applianceId = "mattbox";
          registrarUrl = "http://127.0.0.1:9";
          tokenFile = "/var/secrets/edge-token";
        };
        ci.pm = pkgs.hello;
        ci.pmPlugin = pkgs.hello // {
          baseImageName = "none";
          baseImage = pkgs.hello;
          baseImageContents = [ ];
        };
      };
      lososInternal.forum.gateDir = "/run/losos-test-gate";
      # The script puts the old files there first, then starts them.
      systemd.services.losos-forum.wantedBy = lib.mkForce [ ];
      systemd.services.losos-ci.wantedBy = lib.mkForce [ ];
      systemd.services.losos-ci-runner.enable = lib.mkForce false;
      users.groups.shared.gid = 1001;
      users.users.shared = {
        uid = 1001;
        isNormalUser = true;
        group = "shared";
        homeMode = "700";
      };
      systemd.tmpfiles.rules = [
        "d /var/secrets 0700 root root -"
        "f /var/secrets/edge-token 0600 root root - token-of-mattbox-0123456789abcdef012345"
      ];
      environment.systemPackages = [
        leave
        lososPkgs.losos-copy-db
        pkgs.sqlite
      ];
      virtualisation = {
        memorySize = 2048;
        cores = 2;
      };
    };

  testScript = ''
    OLD_FORUM = "${../../backend/src/forum/store/tests/older.sql}"
    OLD_CI = "${../../backend/src/ci/db/tests/older.sql}"
  ''
  + builtins.readFile ./patient-boot.py
  + builtins.readFile ./older-tables/script.py;
}
