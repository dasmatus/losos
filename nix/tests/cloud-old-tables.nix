# nixos-test-vms config for LosOS Cloud's tables (backend/src/cloud/tables.rs)
# on a box that kept them with SQLite before:
#
#   * an update from a build whose LosOS Cloud is running with SQLite fails
#     no unit, and LosOS Repos takes the boards in on the way;
#   * the files an older build left, writes not yet folded in and all, come
#     over with every row, and stay as they were beside the new ones;
#   * a device keeps its password, a file its id, a share its person;
#   * the server, the photo pass and the look-up of who may see a document
#     have them open at once, and nothing there belongs to anyone else;
#   * LosOS Repos takes LosOS Cloud's boards in while LosOS Cloud runs;
#   * a power cut in the middle of uploads damages neither file.
#
# nix build .#checks.x86_64-linux.losos-cloud-old-tables
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
  # The pages are not under test; one file stands in.
  stubUi = pkgs.runCommand "stub-admin-ui" { } ''
    mkdir -p $out
    echo "admin ui" > $out/index.html
  '';
  # What a stopped older build leaves: the rows still in the write-ahead log.
  # An older build at work: it has cloud.db open with SQLite, and writes.
  olderCloud = pkgs.writers.writePython3 "older-cloud" { } (
    builtins.readFile ./cloud-old-tables/older_cloud.py
  );
  oldBuild = pkgs.writers.writePython3Bin "old-build" { } (
    builtins.readFile ./cloud-old-tables/old_build.py
  );
in
pkgs.testers.nixosTest {
  name = "losos-cloud-old-tables";
  globalTimeout = 3600;

  nodes.box =
    { lib, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/containers.nix
        ../../modules/tls.nix
        ../../modules/daemon.nix
        ../../modules/identity.nix
        ../../modules/credentials.nix
        ../../modules/chat.nix
        ../../modules/cloud.nix
        ../../modules/repos.nix
      ];
      losos = {
        hostName = "mattbox";
        backend.package = lososPkgs.losos-ctl;
        admin.ui = stubUi;
        git.enable = true;
        tpm.enable = false;
        cloud.enable = true;
        cloud.photos.faces = false;
      };
      networking.hostName = "mattbox";
      # The script puts the old files there first, then starts them.
      systemd.services.losos-cloud.wantedBy = lib.mkForce [ ];
      systemd.timers.losos-cloud-photos.wantedBy = lib.mkForce [ ];
      specialisation.older.configuration.systemd.services = {
        losos-cloud.serviceConfig.ExecStart = lib.mkForce "${olderCloud} /var/lib/losos-cloud/cloud.db";
        # An update restarts LosOS Repos as well, which wants the import.
        losos-repos.environment.OLDER_BUILD = "1";
      };
      # Taken away once lososd starts again with the files there.
      systemd.services.lososd.serviceConfig.InaccessiblePaths = [
        "-/var/lib/losos-cloud/cloud.db"
        "-/var/lib/losos-cloud/.mesh/mesh.db"
      ];
      users.users.notshared = {
        isNormalUser = true;
        uid = 1000;
        group = "notshared";
        homeMode = "700";
      };
      users.groups.notshared.gid = 1000;
      systemd.tmpfiles.rules = [ "d /home/notshared/data 0700 notshared notshared -" ];
      environment.systemPackages = [
        oldBuild
        pkgs.jq
        pkgs.sqlite
        (import ./cloud-tables.nix {
          inherit pkgs;
          inherit (lososPkgs) losos-copy-db;
        })
      ];
      virtualisation = {
        memorySize = 3072;
        cores = 2;
      };
    };

  testScript = ''
    OLD = "${./cloud-old-tables}"
  ''
  + builtins.readFile ./patient-boot.py
  + builtins.readFile ./cloud-old-tables/script.py;
}
