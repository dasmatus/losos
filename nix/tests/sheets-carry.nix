# LosOS Sheets on a box that kept its workbooks in SQLite.
#
# The workbook is written by SQLite itself and left as a power cut leaves
# it, with changes only in its log. Asserted, in order:
#
#   1. a backup taken before the new build ever opened it leaves the file as
#      it was;
#   2. the service opens it in its sandbox with every cell and style, keeps
#      the old file beside it, and an edit is there after the machine loses
#      power;
#   3. that older backup goes back over the newer workbook with every cell
#      and style, a workbook made since is gone, and the folder is LosOS
#      Sheets' own, with no workbook others can read;
#   4. a backup taken while someone types holds every edit confirmed before
#      it began, with none missing in between;
#   5. a workbook the engine cannot read is in that backup with every byte,
#      and the backup ends as failed with a line that names it.
#
# The steps are nix/tests/sheets-carry.py.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in

pkgs.testers.nixosTest {
  name = "losos-sheets-carry";

  nodes.machine =
    { lib, pkgs, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/configuration.nix
        ../../modules/daemon.nix
        ../../modules/fscrypt.nix
        ../../modules/backup.nix
        ../../modules/sheets.nix
      ];

      losos.backend.package = lososPkgs.losos-ctl;
      losos.sheets.enable = true;
      losos.tpm.enable = false;
      losos.gpu.enable = false;
      losos.mdns.enable = lib.mkForce false;
      networking.networkmanager.enable = lib.mkForce false;

      # The socket belongs to nginx's group; the test asks it directly.
      services.nginx = {
        enable = true;
        virtualHosts."losos-front".default = true;
      };
      # The old workbook is there before the service first starts.
      systemd.services.losos-sheets.wantedBy = lib.mkForce [ ];

      # Stands in for whatever bucket the owner uses.
      services.rustfs = {
        enable = true;
        settings.RUSTFS_VOLUMES = "/var/bucket";
        environmentFile = toString (
          pkgs.writeText "bucket-credentials" ''
            RUSTFS_ACCESS_KEY=boxbackup
            RUSTFS_SECRET_KEY=boxbackup-secret-123
          ''
        );
      };

      environment.systemPackages = [
        pkgs.rustfs-cli
        pkgs.jq
        pkgs.sqlite
      ];
      environment.etc."old-workbook.sql".source =
        ../../backend/src/sheets/store/file/old-workbook.sql;

      virtualisation = {
        memorySize = 2048;
        cores = 2;
        diskSize = 4096;
      };
    };

  testScript = builtins.readFile ./sheets-carry.py;
}
