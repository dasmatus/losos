# nixos-test-vms config: a secret outlives a power cut right after it is
# saved (modules/credentials-keep.nix, losos-project/common's losos-credentials).
#
# One box without a TPM, on the VM's own ext4 disk, runs lososd and the boot
# unit that seals the box's secrets. Each case saves a secret, cuts the
# power, starts the box again and opens the file. The cut comes at once, when
# a rename may still be missing, and 10 seconds later, when ext4 has written
# the rename out but not yet the bytes, which left an empty file.
#   1. a value the boot unit made for itself;
#   2. a plaintext file an older build kept, sealed and then deleted, so a
#      lost sealed copy was the only one;
#   3. the bucket's secret key an owner saves through lososd's API.
{ pkgs }:

let
  lososPkgs = import ../packages.nix { inherit pkgs; };
in
pkgs.testers.nixosTest {
  name = "losos-power-cut-secrets";

  nodes.box =
    { lib, config, ... }:
    {
      imports = [
        ../../modules/options.nix
        ../../modules/daemon.nix
        ../../modules/fscrypt.nix
        ../../modules/backup.nix
      ];
      losos = {
        hostName = "mattbox";
        tpm.enable = false;
        shared.fscrypt.enable = false;
        git.enable = false;
        backend.package = lososPkgs.losos-ctl;
        credentials.entries = {
          made = {
            app = "test";
            description = "Made by the box.";
            format = "hex-32";
          };
          adopted = {
            app = "test";
            description = "Kept as plaintext by an older build.";
            legacy = [ "/var/secrets/adopted" ];
          };
        };
      };
      systemd.services.lososd.path = lib.mkForce [
        pkgs.coreutils
        config.systemd.package
      ];
      # The backup scripts name its pg_dump; no database runs here.
      services.postgresql.package = pkgs.postgresql;
      virtualisation = {
        memorySize = 1024;
        cores = 2;
      };
    };

  testScript = builtins.readFile ./power-cut-secrets.py;
}
