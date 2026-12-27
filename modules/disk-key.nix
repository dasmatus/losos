# losos-disk-key (disk-key.sh): one place that adds and removes the ways into
# the encrypted disk.
{ pkgs }:
pkgs.writeShellApplication {
  name = "losos-disk-key";
  runtimeInputs = [
    pkgs.clevis
    pkgs.coreutils
    pkgs.cryptsetup
    pkgs.curl
    pkgs.diffutils
    pkgs.jq
    pkgs.systemd
  ];
  text = builtins.readFile ./disk-key.sh;
}
